use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{Value, json};

const TICK: Duration = Duration::from_millis(20);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Process {
    pub pid: u32,
    pub peak_working_set: u64,
    pub cpu_seconds: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tree {
    pub processes: Vec<Process>,
    pub peak_together: u64,
}

impl Tree {
    pub(crate) fn cpu_seconds(&self) -> f64 {
        self.processes.iter().map(|process| process.cpu_seconds).sum()
    }

    pub(crate) fn json(&self) -> Value {
        json!({
            "peak_working_set_together": self.peak_together,
            "cpu_seconds": self.cpu_seconds(),
            "processes": self.processes.iter().map(|process| json!({"pid": process.pid, "peak_working_set": process.peak_working_set, "cpu_seconds": process.cpu_seconds})).collect::<Vec<_>>(),
        })
    }
}

pub(crate) struct Sampler {
    stop: Arc<AtomicBool>,
    thread: JoinHandle<Tree>,
}

impl Sampler {
    pub(crate) fn start(pids: &[u32]) -> Sampler {
        let stop = Arc::new(AtomicBool::new(false));
        let (flag, pids) = (stop.clone(), pids.to_vec());
        let thread = std::thread::spawn(move || sys::watch(&pids, &flag, TICK));
        Sampler { stop, thread }
    }

    pub(crate) fn finish(self) -> Tree {
        self.stop.store(true, Ordering::SeqCst);
        self.thread.join().unwrap_or_default()
    }
}

#[cfg(windows)]
mod sys {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::{Process, Tree};

    #[repr(C)]
    #[derive(Default)]
    struct ProcessMemoryCounters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut ProcessMemoryCounters, size: u32) -> i32;
        fn GetProcessTimes(process: *mut c_void, created: *mut u64, exited: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    }

    const QUERY_LIMITED_INFORMATION: u32 = 0x1000;
    const VM_READ: u32 = 0x0010;

    fn counters(handle: *mut c_void) -> Option<ProcessMemoryCounters> {
        let mut counters = ProcessMemoryCounters { cb: size_of::<ProcessMemoryCounters>() as u32, ..Default::default() };
        (unsafe { K32GetProcessMemoryInfo(handle, &mut counters, counters.cb) } != 0).then_some(counters)
    }

    fn cpu_seconds(handle: *mut c_void) -> f64 {
        let (mut created, mut exited, mut kernel, mut user) = (0u64, 0u64, 0u64, 0u64);
        let read = unsafe { GetProcessTimes(handle, &mut created, &mut exited, &mut kernel, &mut user) };
        if read == 0 { 0.0 } else { (kernel + user) as f64 / 10_000_000.0 }
    }

    pub(super) fn watch(pids: &[u32], stop: &AtomicBool, tick: Duration) -> Tree {
        let handles: Vec<(u32, usize)> = pids
            .iter()
            .filter_map(|&pid| {
                let handle = unsafe { OpenProcess(QUERY_LIMITED_INFORMATION | VM_READ, 0, pid) };
                (!handle.is_null()).then_some((pid, handle as usize))
            })
            .collect();
        let mut peak_together = 0u64;
        while !stop.load(Ordering::SeqCst) {
            let now: u64 = handles.iter().filter_map(|&(_, handle)| counters(handle as *mut c_void)).map(|counters| counters.working_set_size as u64).sum();
            peak_together = peak_together.max(now);
            std::thread::sleep(tick);
        }
        let processes = handles
            .iter()
            .map(|&(pid, handle)| {
                let handle = handle as *mut c_void;
                let process = Process { pid, peak_working_set: counters(handle).map_or(0, |counters| counters.peak_working_set_size as u64), cpu_seconds: cpu_seconds(handle) };
                unsafe { CloseHandle(handle) };
                process
            })
            .collect();
        Tree { processes, peak_together }
    }
}

#[cfg(not(windows))]
mod sys {
    use std::process::Command;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::{Process, Tree};

    fn resident(pid: u32) -> Option<u64> {
        let out = Command::new("ps").args(["-o", "rss=", "-p", &pid.to_string()]).output().ok()?;
        String::from_utf8_lossy(&out.stdout).trim().parse::<u64>().ok().map(|kilobytes| kilobytes * 1024)
    }

    pub(super) fn watch(pids: &[u32], stop: &AtomicBool, tick: Duration) -> Tree {
        let mut peaks = vec![0u64; pids.len()];
        let mut peak_together = 0u64;
        while !stop.load(Ordering::SeqCst) {
            let mut together = 0;
            for (peak, &pid) in peaks.iter_mut().zip(pids) {
                let now = resident(pid).unwrap_or(0);
                *peak = (*peak).max(now);
                together += now;
            }
            peak_together = peak_together.max(together);
            std::thread::sleep(tick.max(Duration::from_millis(50)));
        }
        Tree { processes: pids.iter().zip(peaks).map(|(&pid, peak_working_set)| Process { pid, peak_working_set, cpu_seconds: 0.0 }).collect(), peak_together }
    }
}

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};

use super::lockfile::{Lockfile, lock_info, lock_path};
use super::platform::{host_name, user_id};

const CLAIMANT: &str = "KELVIN_LOCK_CLAIMANT";

struct Claimant {
    child: Child,
    output: BufReader<ChildStdout>,
    valid: bool,
}

fn start_claimant(file: &Path) -> Claimant {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "project::lock_race_tests::claimant_process", "--nocapture", "--test-threads=1"])
        .env(CLAIMANT, file)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    while !line.contains("claimant valid=") {
        line.clear();
        assert_ne!(output.read_line(&mut line).unwrap(), 0, "the claimant process ended without a report");
    }
    Claimant { valid: line.trim_end().ends_with("true"), child, output }
}

impl Claimant {
    fn finish(mut self) {
        drop(self.child.stdin.take());
        std::io::copy(&mut self.output, &mut std::io::sink()).unwrap();
        self.child.wait().unwrap();
    }
}

#[test]
fn claimant_process() {
    let Some(file) = std::env::var_os(CLAIMANT).map(PathBuf::from) else { return };
    let mut lock = Lockfile::new(&file);
    if !lock.valid() && lock.is_locked_by_me() && !lock.held_by_other_process() {
        lock.override_lock(true);
    }
    println!("claimant valid={}", lock.valid());
    std::io::stdin().read_line(&mut String::new()).unwrap();
}

#[test]
#[ignore = "bug: two processes that both pass the probe both take a dead owner's lock"]
fn two_claimants_that_both_passed_the_probe_do_not_both_take_a_dead_owners_lock() {
    let root = crate::test_ref::scratch("lock-race");
    let file = root.join("board.kicad_pcb");
    std::fs::write(&file, "(kicad_pcb)").unwrap();
    std::fs::write(lock_path(&file), lock_info(&user_id(), &host_name())).unwrap();
    let mut first = Lockfile::new(&file);
    assert!(!first.valid() && first.is_locked_by_me() && !first.held_by_other_process());
    let second = start_claimant(&file);
    assert!(second.valid, "the second process takes the lock while the first is between its probe and its takeover");
    first.override_lock(true);
    let both_own_it = first.valid();
    second.finish();
    assert!(!both_own_it, "the first process also owns the lock the second one holds");
}

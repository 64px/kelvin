use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::journal::{self, Guard, Phase, Txn, Work};
use super::target::{app_program, cli_program, foreign, installed_version, validate_unit};
use super::unpack;

const RENAME_LIMIT: Duration = Duration::from_secs(90);
const GAP_LIMIT: Duration = Duration::from_secs(2);
const SMOKE_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(100);
const WAITING_REASON: &str = "the new version did not open when it was started";

pub(super) struct Limits {
    pub exit: Duration,
    pub start: Duration,
    pub verify: fn(&Path) -> Result<(), String>,
}

pub(super) const LIMITS: Limits = Limits { exit: Duration::from_secs(60), start: Duration::from_secs(120), verify: intact };

pub(super) struct Stop {
    pub refuse: bool,
    pub reason: String,
}

pub(super) fn note(log: &Path, message: &str) {
    use std::io::Write;
    let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs());
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
        let _ = writeln!(file, "{at} {message}");
    }
}

pub(super) fn refuse(refused: &Path, version: &str, reason: &str) {
    use std::io::Write;
    if let Some(parent) = refused.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(refused) {
        let _ = writeln!(file, "{version}\t{}", reason.replace(['\n', '\t'], " "));
    }
}

fn retry<T>(limit: Duration, mut operation: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    let started = Instant::now();
    let mut pause = Duration::from_millis(50);
    loop {
        match operation() {
            Ok(done) => return Ok(done),
            Err(error) if !cfg!(windows) || error.kind() == std::io::ErrorKind::NotFound || started.elapsed() >= limit => return Err(error),
            Err(_) => {
                std::thread::sleep(pause);
                pause = (pause * 2).min(Duration::from_secs(2));
            }
        }
    }
}

fn named(action: &str, path: &Path, error: std::io::Error) -> String {
    format!("{action} {}: {error}", path.display())
}

pub(super) fn remove(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Err(_) => Ok(()),
        Ok(meta) if meta.is_dir() => retry(RENAME_LIMIT, || std::fs::remove_dir_all(path)).map_err(|error| named("could not remove", path, error)),
        Ok(_) => retry(RENAME_LIMIT, || std::fs::remove_file(path)).map_err(|error| named("could not remove", path, error)),
    }
}

fn rename_within(from: &Path, to: &Path, limit: Duration) -> Result<(), String> {
    retry(limit, || std::fs::rename(from, to)).map_err(|error| format!("could not move {} to {}: {error}", from.display(), to.display()))?;
    for path in [from, to] {
        if let Some(parent) = path.parent() {
            journal::sync_dir(parent)?;
        }
    }
    Ok(())
}

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    rename_within(from, to, RENAME_LIMIT)
}

#[cfg(unix)]
fn exchange_atomically(a: &Path, b: &Path) -> std::io::Result<bool> {
    use std::ffi::{CString, c_char, c_int, c_uint};
    use std::os::unix::ffi::OsStrExt;
    let (a, b) = (CString::new(a.as_os_str().as_bytes())?, CString::new(b.as_os_str().as_bytes())?);
    #[cfg(target_os = "macos")]
    let status = {
        unsafe extern "C" {
            fn renamex_np(from: *const c_char, to: *const c_char, flags: c_uint) -> c_int;
        }
        unsafe { renamex_np(a.as_ptr(), b.as_ptr(), 2) }
    };
    #[cfg(target_os = "linux")]
    let status = {
        unsafe extern "C" {
            fn renameat2(old_directory: c_int, old: *const c_char, new_directory: c_int, new: *const c_char, flags: c_uint) -> c_int;
        }
        unsafe { renameat2(-100, a.as_ptr(), -100, b.as_ptr(), 2) }
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    let status: c_int = {
        let _ = (&a, &b, std::mem::size_of::<*const c_char>(), std::mem::size_of::<c_uint>());
        return Ok(false);
    };
    if status != 0 {
        let error = std::io::Error::last_os_error();
        let unsupported: [i32; 3] = if cfg!(target_os = "macos") { [45, 22, 78] } else { [95, 22, 38] };
        return match error.raw_os_error() {
            Some(code) if unsupported.contains(&code) => Ok(false),
            _ => Err(error),
        };
    }
    for path in [a, b] {
        if let Some(parent) = Path::new(std::ffi::OsStr::from_bytes(path.as_bytes())).parent() {
            journal::sync_dir(parent).map_err(std::io::Error::other)?;
        }
    }
    Ok(true)
}

#[cfg(windows)]
fn exchange_atomically(_a: &Path, _b: &Path) -> std::io::Result<bool> {
    Ok(false)
}

fn exchange_or_stop(a: &Path, b: &Path) -> std::io::Result<bool> {
    match exchange_atomically(a, b)? {
        false if cfg!(target_os = "macos") => Err(std::io::Error::other("this volume cannot exchange two folders in one step, so Kelvin does not replace the app by itself")),
        done => Ok(done),
    }
}

fn swap_in(txn: &Txn) -> Result<(), String> {
    swap_through(txn, exchange_or_stop, rename_within)
}

fn swap_through(txn: &Txn, atomic: impl FnOnce(&Path, &Path) -> std::io::Result<bool>, mut mv: impl FnMut(&Path, &Path, Duration) -> Result<(), String>) -> Result<(), String> {
    let (root, staged, old) = (&txn.root, txn.staged(), txn.old());
    if !staged.exists() {
        return Err(format!("the new version is missing: {}", staged.display()));
    }
    if old.exists() {
        return Err(format!("{} is in the way", old.display()));
    }
    if atomic(root, &staged).map_err(|error| format!("could not exchange {} and {}: {error}", root.display(), staged.display()))? {
        return Ok(());
    }
    mv(root, &old, RENAME_LIMIT)?;
    if let Err(error) = mv(&staged, root, GAP_LIMIT) {
        return Err(match mv(&old, root, RENAME_LIMIT) {
            Ok(()) => error,
            Err(restore) => format!("{error}; and the old version could not be put back: {restore}"),
        });
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
enum Seen {
    Missing,
    Version(String),
    Unreadable,
}

fn seen(path: &Path) -> Seen {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Seen::Missing,
        Err(_) => return Seen::Unreadable,
        Ok(_) => {}
    }
    let program = |path: PathBuf| std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file());
    if !(program(app_program(path)) && program(cli_program(path))) {
        return Seen::Unreadable;
    }
    installed_version(path).map_or(Seen::Unreadable, Seen::Version)
}

fn is(seen: &Seen, version: &str) -> bool {
    matches!(seen, Seen::Version(found) if found == version)
}

pub(super) enum Where {
    Old,
    New,
    Other,
    Unknown,
}

pub(super) fn state_of(txn: &Txn) -> Where {
    match seen(&txn.root) {
        found if is(&found, &txn.old_version) => Where::Old,
        found if is(&found, &txn.version) => Where::New,
        Seen::Version(_) => Where::Other,
        _ => Where::Unknown,
    }
}

pub(super) fn backup_of(txn: &Txn) -> Option<PathBuf> {
    [txn.old(), txn.staged()].into_iter().find(|path| is(&seen(path), &txn.old_version))
}

pub(super) fn restore(guard: &Guard, txn: &Txn) -> Result<(), String> {
    if txn.phase != Phase::Pending {
        let (root, staged, old) = (&txn.root, txn.staged(), txn.old());
        let (here, beside, aside) = (seen(root), seen(&staged), seen(&old));
        let nothing_moved = is(&here, &txn.old_version) && aside == Seen::Missing;
        let exchanged = is(&here, &txn.version) && aside == Seen::Missing && is(&beside, &txn.old_version);
        let renamed = is(&here, &txn.version) && beside == Seen::Missing && is(&aside, &txn.old_version);
        let in_the_gap = here == Seen::Missing && is(&aside, &txn.old_version);
        if exchanged {
            if !exchange_atomically(root, &staged).map_err(|error| error.to_string())? {
                return Err("this system cannot undo the exchange; the old version is kept in the update folder".to_owned());
            }
        } else if renamed {
            rename(root, &txn.failed())?;
            if let Err(error) = rename(&old, root) {
                return Err(match rename(&txn.failed(), root) {
                    Ok(()) => error,
                    Err(back) => format!("{error}; and the new version could not be put back: {back}"),
                });
            }
        } else if in_the_gap {
            rename(&old, root)?;
        } else if !nothing_moved {
            return Err(format!("the install is in a state that Kelvin does not recognise; nothing was changed and everything is kept in {}", txn.stage().display()));
        }
        remove(&txn.stage())?;
    }
    journal::clear(guard, txn)
}

fn finished(child: &mut Child, limit: Duration) -> Option<std::process::ExitStatus> {
    let started = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) if started.elapsed() >= limit => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(_) => return None,
        }
    }
}

fn smoke(root: &Path) -> Result<(), String> {
    for (program, argument) in [(cli_program(root), "version"), (app_program(root), "--version")] {
        let mut child = Command::new(&program).arg(argument).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|error| format!("the new version does not start: {error}"))?;
        match finished(&mut child, SMOKE_LIMIT) {
            Some(status) if status.success() => {}
            Some(status) => return Err(format!("the new version stopped at once ({status})")),
            None => return Err("the new version did not answer".to_owned()),
        }
    }
    Ok(())
}

pub(super) const LAUNCH_VARIABLE: &str = "KELVIN_UPDATE_LAUNCH";

fn launch(txn: &Txn, arguments: &[String], id: Option<&str>) -> std::io::Result<Child> {
    let directory = txn.cwd.as_deref().filter(|directory| directory.is_dir()).or(txn.root.parent());
    spawn_detached(&app_program(&txn.root), arguments, directory, id.map(|id| (LAUNCH_VARIABLE, id)))
}

pub(super) fn spawn_detached(program: &Path, arguments: &[String], directory: Option<&Path>, variable: Option<(&str, &str)>) -> std::io::Result<Child> {
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(directory) = directory {
        command.current_dir(directory);
    }
    if let Some((name, value)) = variable {
        command.env(name, value);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0008 | 0x0000_0200);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command.spawn()
}

fn intact(backup: &Path) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        return unpack::verify_bundle(backup).map_err(|fault| fault.to_string());
    }
    match foreign(backup)? {
        found if found.is_empty() => Ok(()),
        found => Err(format!("it holds files that are not Kelvin's ({})", found.iter().take(3).cloned().collect::<Vec<_>>().join(", "))),
    }
}

pub(super) fn commit(guard: &Guard, txn: &Txn) -> Vec<String> {
    commit_with(guard, txn, &intact)
}

fn commit_with(guard: &Guard, txn: &Txn, verify: &dyn Fn(&Path) -> Result<(), String>) -> Vec<String> {
    let work = &guard.work;
    let mut problems = Vec::new();
    let stage = txn.stage();
    let keep = if std::fs::symlink_metadata(&stage).is_err() {
        None
    } else {
        match backup_of(txn) {
            None => Some(format!("the old version could not be identified; everything stays in {}", stage.display())),
            Some(backup) => verify(&backup).err().map(|error| format!("the old version could not be checked ({error}); it stays in {}", stage.display())),
        }
    };
    match keep {
        Some(reason) => problems.push(reason),
        None => {
            if let Err(error) = remove(&stage) {
                problems.push(error);
                return problems;
            }
        }
    }
    if let Err(error) = remove(&work.0.join(&txn.version)) {
        problems.push(error);
    }
    if let Err(error) = journal::clear(guard, txn) {
        problems.push(error);
    }
    problems
}

fn advance(guard: &Guard, txn: &mut Txn, phase: Phase) -> Result<(), String> {
    txn.phase = phase;
    journal::write(guard, txn)
}

fn launch_old(txn: &Txn, log: &Path) {
    if let Some(arguments) = &txn.relaunch {
        match validate_unit(&txn.root) {
            Ok(()) => {
                if let Err(error) = launch(txn, arguments, None) {
                    note(log, &format!("the old version did not start: {error}"));
                }
            }
            Err(error) => note(log, &format!("the old version was not started again: {error}")),
        }
    }
}

fn give_back(guard: &Guard, txn: &mut Txn, reason: &str, blame: bool, limits: &Limits) -> Result<(), String> {
    let log = guard.work.log();
    note(&log, &format!("rolling back: {reason}"));
    if let Err(error) = advance(guard, txn, Phase::RollingBack) {
        note(&log, &format!("the record of the rollback could not be written: {error}"));
    }
    let Some(_alone) = journal::wait_alone(&guard.work, limits.exit) else {
        let error = "Kelvin is open, so the old version could not be put back; the next start tries again".to_owned();
        note(&log, &error);
        return Err(format!("{reason}; {error}"));
    };
    match restore(guard, txn) {
        Ok(()) => {
            note(&log, "the old version is back");
            if blame {
                refuse(&guard.work.refused(), &txn.version, reason);
            }
            launch_old(txn, &log);
            Ok(())
        }
        Err(error) => {
            note(&log, &format!("the old version could not be put back, the next start tries again: {error}"));
            Err(format!("{reason}; and the old version could not be put back: {error}"))
        }
    }
}

enum Watched {
    Opened,
    Stopped(String),
    Environment(String),
    Unconfirmed(&'static str),
}

fn supervise(work: &Work, txn: &Txn, arguments: &[String], limit: Duration) -> Watched {
    let acknowledged = work.ack(&txn.id);
    let _ = std::fs::remove_file(&acknowledged);
    if let Err(error) = std::fs::File::create_new(work.launch(&txn.id)) {
        if error.kind() != std::io::ErrorKind::AlreadyExists {
            return Watched::Environment(format!("the start could not be recorded: {error}"));
        }
    }
    let mut child = match launch(txn, arguments, Some(&txn.id)) {
        Ok(child) => child,
        Err(error) => return Watched::Environment(format!("the new version did not start: {error}")),
    };
    let started = Instant::now();
    loop {
        if acknowledged.exists() {
            return Watched::Opened;
        }
        match child.try_wait() {
            Ok(Some(_)) if acknowledged.exists() => return Watched::Opened,
            Ok(Some(_)) if journal::others_running(work) => {
                let _ = std::fs::remove_file(work.launch(&txn.id));
                return Watched::Unconfirmed("the new version handed over to a copy of Kelvin that is already open");
            }
            Ok(Some(status)) => return Watched::Stopped(format!("the new version stopped before it opened ({status})")),
            Ok(None) if started.elapsed() >= limit => return Watched::Unconfirmed("the new version runs but has not confirmed that it opened"),
            Ok(None) => std::thread::sleep(POLL),
            Err(error) => return Watched::Environment(format!("the new version cannot be watched: {error}")),
        }
    }
}

pub(super) fn run(guard: &Guard, mut txn: Txn, limits: &Limits, fill: impl FnOnce(&Txn) -> Result<(), Stop>) -> Result<(), String> {
    let (work, log) = (&guard.work, guard.work.log());
    note(&log, &format!("installing {} over {}", txn.version, txn.root.display()));
    if txn.phase == Phase::RollingBack {
        return give_back(guard, &mut txn, WAITING_REASON, false, limits);
    }
    if txn.phase != Phase::Pending {
        return Err("there is no update waiting".to_owned());
    }
    let nothing_changed = |guard: &Guard, txn: &Txn, reason: String, refuse_it: bool| -> Result<(), String> {
        note(&guard.work.log(), &format!("nothing was changed: {reason}"));
        match restore(guard, txn) {
            Ok(()) => {
                if refuse_it {
                    refuse(&guard.work.refused(), &txn.version, &reason);
                }
                launch_old(txn, &guard.work.log());
            }
            Err(error) => note(&guard.work.log(), &error),
        }
        Err(reason)
    };
    if let Err(error) = std::fs::create_dir(txn.stage()) {
        return nothing_changed(guard, &txn, format!("{}: {error}", txn.stage().display()), false);
    }
    if let Err(error) = advance(guard, &mut txn, Phase::Staging) {
        let _ = remove(&txn.stage());
        txn.phase = Phase::Pending;
        return nothing_changed(guard, &txn, error, false);
    }
    if let Err(Stop { refuse, reason }) = fill(&txn) {
        return nothing_changed(guard, &txn, reason, refuse);
    }
    let Some(alone) = journal::wait_alone(work, limits.exit) else {
        return nothing_changed(guard, &txn, "Kelvin is still open, so the update waits".to_owned(), false);
    };
    if let Err(error) = validate_unit(&txn.root) {
        return nothing_changed(guard, &txn, error, false);
    }
    if let Err(error) = advance(guard, &mut txn, Phase::Swapping).and_then(|()| swap_in(&txn)) {
        return nothing_changed(guard, &txn, error, false);
    }
    if let Err(error) = advance(guard, &mut txn, Phase::Swapped) {
        drop(alone);
        return give_back(guard, &mut txn, &format!("the update could not be recorded: {error}"), false, limits).and(Err(error));
    }
    note(&log, "the new version is in place");
    if let Err(reason) = smoke(&txn.root) {
        drop(alone);
        return give_back(guard, &mut txn, &reason, true, limits).and(Err(reason));
    }
    drop(alone);
    let Some(arguments) = txn.relaunch.clone() else {
        note(&log, "the new version is installed; the old one stays until it opens once");
        return Ok(());
    };
    match supervise(work, &txn, &arguments, limits.start) {
        Watched::Opened => {
            for problem in commit_with(guard, &txn, &limits.verify) {
                note(&log, &format!("cleaning up: {problem}"));
            }
            note(&log, "the new version opened; the old one is deleted");
            Ok(())
        }
        Watched::Stopped(reason) => give_back(guard, &mut txn, &reason, true, limits).and(Err(reason)),
        Watched::Environment(reason) => give_back(guard, &mut txn, &reason, false, limits).and(Err(reason)),
        Watched::Unconfirmed(why) => {
            note(&log, &format!("{why}; it stays and the old one is kept until it does"));
            Ok(())
        }
    }
}

pub(super) fn spawn_helper(helper: &Path, folder: &Path, id: &str) -> Result<(), String> {
    spawn_detached(helper, &["update".to_owned(), "--swap".to_owned(), id.to_owned()], Some(folder), None).map(|_| ()).map_err(|error| format!("{}: {error}", helper.display()))
}

#[cfg(test)]
#[path = "swap_tests.rs"]
mod tests;

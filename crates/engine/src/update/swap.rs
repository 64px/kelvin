use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::journal::{self, Lock, Phase, Txn, Work};
use super::target::{app_program, cli_program};

const RENAME_LIMIT: Duration = Duration::from_secs(90);
const SMOKE_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(100);

pub(super) struct Limits {
    pub exit: Duration,
    pub start: Duration,
}

pub(super) const LIMITS: Limits = Limits { exit: Duration::from_secs(60), start: Duration::from_secs(120) };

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

#[cfg(unix)]
pub(super) fn alive(pid: u32) -> bool {
    if cfg!(target_os = "linux") {
        return Path::new("/proc").join(pid.to_string()).exists();
    }
    Command::new("kill").args(["-0", &pid.to_string()]).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|status| status.success())
}

#[cfg(windows)]
pub(super) fn alive(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    unsafe {
        let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if handle.is_null() {
            return false;
        }
        let running = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
        CloseHandle(handle);
        running
    }
}

pub(super) fn wait_for_exit(pid: u32, limit: Duration) -> bool {
    let started = Instant::now();
    while alive(pid) {
        if started.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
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

pub(super) fn rename(from: &Path, to: &Path) -> Result<(), String> {
    retry(RENAME_LIMIT, || std::fs::rename(from, to)).map_err(|error| format!("could not move {} to {}: {error}", from.display(), to.display()))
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
    if status == 0 {
        return Ok(true);
    }
    let error = std::io::Error::last_os_error();
    let unsupported: [i32; 3] = if cfg!(target_os = "macos") { [45, 22, 78] } else { [95, 22, 38] };
    match error.raw_os_error() {
        Some(code) if unsupported.contains(&code) => Ok(false),
        _ => Err(error),
    }
}

#[cfg(windows)]
fn exchange_atomically(_a: &Path, _b: &Path) -> std::io::Result<bool> {
    Ok(false)
}

fn exchange(txn: &Txn) -> Result<(), String> {
    exchange_through(&txn.root, &txn.staged(), &txn.previous(), &txn.stage(), exchange_atomically, rename)
}

fn exchange_through(root: &Path, staged: &Path, previous: &Path, stage: &Path, atomic: impl FnOnce(&Path, &Path) -> std::io::Result<bool>, mut mv: impl FnMut(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    if !staged.exists() {
        return Err(format!("the new version is missing: {}", staged.display()));
    }
    if previous.exists() {
        return Err(format!("{} is in the way", previous.display()));
    }
    if atomic(root, staged).unwrap_or(false) {
        mv(staged, previous)?;
        let _ = std::fs::remove_dir(stage);
        return Ok(());
    }
    mv(root, previous)?;
    if let Err(error) = mv(staged, root) {
        return Err(match mv(previous, root) {
            Ok(()) => error,
            Err(restore) => format!("{error}; and the old version could not be put back: {restore}"),
        });
    }
    let _ = std::fs::remove_dir(stage);
    Ok(())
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
    let mut child = Command::new(cli_program(root)).arg("version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|error| format!("the new version does not start: {error}"))?;
    match finished(&mut child, SMOKE_LIMIT) {
        Some(status) if status.success() => Ok(()),
        Some(status) => Err(format!("the new version stopped at once ({status})")),
        None => Err("the new version did not answer".to_owned()),
    }
}

fn launch(root: &Path, arguments: &[String]) -> std::io::Result<Child> {
    spawn_detached(&app_program(root), arguments, root.parent())
}

pub(super) fn spawn_detached(program: &Path, arguments: &[String], directory: Option<&Path>) -> std::io::Result<Child> {
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(directory) = directory {
        command.current_dir(directory);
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

pub(super) fn refuse(refused: &Path, version: &str, reason: &str) {
    use std::io::Write;
    if let Some(parent) = refused.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(refused) {
        let _ = writeln!(file, "{version}\t{}", reason.replace(['\n', '\t'], " "));
    }
}

fn carry_over(from: &Path, to: &Path, problems: &mut Vec<String>) {
    let Ok(entries) = std::fs::read_dir(from) else { return };
    for entry in entries.flatten() {
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        match (std::fs::symlink_metadata(&target), entry.file_type()) {
            (Err(_), _) => {
                if let Err(error) = rename(&source, &target) {
                    problems.push(error);
                }
            }
            (Ok(there), Ok(kind)) if there.is_dir() && kind.is_dir() => carry_over(&source, &target, problems),
            _ => {}
        }
    }
}

pub(super) fn commit(work: &Work, txn: &Txn) -> Vec<String> {
    let mut problems = Vec::new();
    if !cfg!(target_os = "macos") {
        carry_over(&txn.previous(), &txn.root, &mut problems);
    }
    match remove(&txn.previous()) {
        Ok(()) => {
            journal::clear(work, txn);
            if let Err(error) = remove(&work.0.join(&txn.version)) {
                problems.push(error);
            }
        }
        Err(error) => problems.push(error),
    }
    problems
}

fn advance(work: &Work, txn: &mut Txn, phase: Phase) -> Result<(), String> {
    txn.phase = phase;
    journal::write(work, txn)
}

fn launch_old(txn: &Txn, log: &Path) {
    if let Some(arguments) = &txn.relaunch
        && let Err(error) = launch(&txn.root, arguments)
    {
        note(log, &format!("the old version did not start: {error}"));
    }
}

fn give_back(work: &Work, txn: &mut Txn, reason: &str) -> Result<(), String> {
    let log = work.log();
    note(&log, &format!("rolling back: {reason}"));
    txn.phase = Phase::RollingBack;
    if let Err(error) = journal::write(work, txn) {
        note(&log, &format!("the record of the rollback could not be written: {error}"));
    }
    match journal::revert(work, txn) {
        Ok(()) => {
            note(&log, "the old version is back");
            refuse(&work.refused(), &txn.version, reason);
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
    Unconfirmed,
}

fn supervise(work: &Work, txn: &Txn, arguments: &[String], limit: Duration) -> Watched {
    let acknowledged = work.ack(txn);
    let _ = std::fs::remove_file(&acknowledged);
    let mut child = match launch(&txn.root, arguments) {
        Ok(child) => child,
        Err(error) => return Watched::Stopped(format!("the new version did not start: {error}")),
    };
    let started = Instant::now();
    loop {
        if acknowledged.exists() {
            return Watched::Opened;
        }
        match child.try_wait() {
            Ok(Some(_)) if acknowledged.exists() => return Watched::Opened,
            Ok(Some(status)) => return Watched::Stopped(format!("the new version stopped before it opened ({status})")),
            Ok(None) if started.elapsed() >= limit => return Watched::Unconfirmed,
            Ok(None) => std::thread::sleep(POLL),
            Err(error) => return Watched::Stopped(format!("the new version cannot be watched: {error}")),
        }
    }
}

pub(super) fn run(work: &Work, mut txn: Txn, limits: &Limits, stage: impl FnOnce(&Txn) -> Result<(), (bool, String)>) -> Result<(), String> {
    let log = work.log();
    let Some(_lock) = Lock::take(&work.lock()) else { return Err("another update is running".to_owned()) };
    note(&log, &format!("installing {} over {}", txn.version, txn.root.display()));
    if txn.phase == Phase::RollingBack {
        if let Some(pid) = txn.pid
            && !wait_for_exit(pid, limits.exit)
        {
            return Err("Kelvin did not close".to_owned());
        }
        return give_back(work, &mut txn, "the new version did not open when it was started");
    }
    advance(work, &mut txn, Phase::Staging)?;
    if let Err((refused, reason)) = stage(&txn) {
        note(&log, &format!("nothing was changed: {reason}"));
        let _ = journal::revert(work, &txn);
        if refused {
            refuse(&work.refused(), &txn.version, &reason);
        }
        launch_old(&txn, &log);
        return Err(reason);
    }
    if let Some(pid) = txn.pid
        && !wait_for_exit(pid, limits.exit)
    {
        note(&log, "Kelvin did not close; nothing was changed");
        let _ = journal::revert(work, &txn);
        return Err("Kelvin did not close".to_owned());
    }
    if let Err(error) = advance(work, &mut txn, Phase::Swapping).and_then(|()| exchange(&txn)) {
        note(&log, &format!("nothing was changed: {error}"));
        let _ = journal::revert(work, &txn);
        launch_old(&txn, &log);
        return Err(error);
    }
    if let Err(error) = advance(work, &mut txn, Phase::Swapped) {
        return give_back(work, &mut txn, &format!("the update could not be recorded: {error}")).and(Err(error));
    }
    note(&log, "the new version is in place");
    if let Err(reason) = smoke(&txn.root) {
        return give_back(work, &mut txn, &reason).and(Err(reason));
    }
    let Some(arguments) = txn.relaunch.clone() else {
        note(&log, "the new version is installed; the old one stays until it opens once");
        return Ok(());
    };
    match supervise(work, &txn, &arguments, limits.start) {
        Watched::Opened => {
            for problem in commit(work, &txn) {
                note(&log, &format!("cleaning up: {problem}"));
            }
            note(&log, "the new version opened; the old one is deleted");
            Ok(())
        }
        Watched::Stopped(reason) => give_back(work, &mut txn, &reason).and(Err(reason)),
        Watched::Unconfirmed => {
            note(&log, "the new version runs but has not confirmed that it opened; it stays and the old one is kept until it does");
            Ok(())
        }
    }
}

pub(super) fn spawn_helper(helper: &Path, folder: &Path) -> Result<(), String> {
    spawn_detached(helper, &["update".to_owned(), "--swap".to_owned()], Some(folder)).map(|_| ()).map_err(|error| format!("{}: {error}", helper.display()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::update::target::fake_package;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-swap-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn root_of(parent: &Path) -> PathBuf {
        parent.join("apps").join(if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" })
    }

    fn seen(root: &Path) -> String {
        crate::update::target::installed_version(root).unwrap_or_else(|_| "nothing".to_owned())
    }

    fn fixture(name: &str) -> (PathBuf, Txn) {
        let parent = folder(name);
        let txn = Txn::new("0.3.0", &root_of(&parent), None, None);
        fake_package(&txn.root, "0.2.1");
        fake_package(&txn.staged(), "0.3.0");
        (parent, txn)
    }

    #[test]
    fn the_staged_version_takes_the_place_of_the_install_and_the_old_one_is_kept_beside_it_by_an_atomic_exchange_where_the_system_has_one() {
        let (parent, txn) = fixture("exchange");
        exchange(&txn).unwrap();
        assert_eq!((seen(&txn.root), seen(&txn.previous()), txn.stage().exists()), ("0.3.0".to_owned(), "0.2.1".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn without_an_atomic_exchange_two_renames_do_the_same() {
        let (parent, txn) = fixture("renames");
        exchange_through(&txn.root, &txn.staged(), &txn.previous(), &txn.stage(), |_, _| Ok(false), rename).unwrap();
        assert_eq!((seen(&txn.root), seen(&txn.previous()), txn.stage().exists()), ("0.3.0".to_owned(), "0.2.1".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    #[test]
    fn two_folders_change_places_in_one_step_and_the_old_one_is_never_missing() {
        let parent = folder("atomic");
        let (one, two) = (parent.join("one"), parent.join("two"));
        std::fs::create_dir_all(&one).unwrap();
        std::fs::create_dir_all(&two).unwrap();
        std::fs::write(one.join("name"), "one").unwrap();
        std::fs::write(two.join("name"), "two").unwrap();
        match exchange_atomically(&one, &two) {
            Ok(true) => assert_eq!((std::fs::read_to_string(one.join("name")).unwrap(), std::fs::read_to_string(two.join("name")).unwrap()), ("two".to_owned(), "one".to_owned())),
            other => panic!("this system has no atomic exchange for folders: {other:?}"),
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_missing_new_version_or_a_previous_folder_in_the_way_leaves_the_install_as_it_was() {
        let (parent, txn) = fixture("absent");
        std::fs::remove_dir_all(txn.stage()).unwrap();
        assert!(exchange(&txn).unwrap_err().contains("missing"));
        fake_package(&txn.staged(), "0.3.0");
        std::fs::create_dir_all(txn.previous()).unwrap();
        std::fs::write(txn.previous().join("mine"), "x").unwrap();
        assert!(exchange(&txn).unwrap_err().contains("in the way"));
        assert_eq!((seen(&txn.root), txn.previous().join("mine").exists()), ("0.2.1".to_owned(), true));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_swap_that_fails_after_the_old_version_moved_aside_puts_it_back() {
        let (parent, txn) = fixture("half");
        let (root, staged) = (txn.root.clone(), txn.staged());
        let refused = exchange_through(&txn.root, &txn.staged(), &txn.previous(), &txn.stage(), |_, _| Ok(false), |from, to| if from == staged && to == root { Err("the disk said no".to_owned()) } else { rename(from, to) });
        assert_eq!(refused.unwrap_err(), "the disk said no");
        assert_eq!((seen(&txn.root), seen(&txn.staged()), txn.previous().exists()), ("0.2.1".to_owned(), "0.3.0".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn what_the_old_package_held_and_the_new_one_does_not_is_carried_into_the_install_and_nothing_is_overwritten() {
        let (parent, txn) = fixture("carry");
        exchange(&txn).unwrap();
        let previous = txn.previous();
        std::fs::write(previous.join("notes.txt"), "a user's file").unwrap();
        std::fs::create_dir_all(previous.join("projects")).unwrap();
        std::fs::write(previous.join("projects").join("board.txt"), "a board").unwrap();
        std::fs::write(previous.join("VERSION"), "an old VERSION file").unwrap();
        let work = Work(parent.join("cache"));
        journal::write(&work, &txn).unwrap();
        std::fs::create_dir_all(work.0.join(&txn.version)).unwrap();
        std::fs::write(work.0.join(&txn.version).join("SHA256SUMS"), "kept for the install").unwrap();
        assert!(commit(&work, &txn).is_empty());
        assert!(!work.0.join(&txn.version).exists(), "the signed download is deleted once the new version has opened");
        if cfg!(target_os = "macos") {
            assert!(!txn.root.join("notes.txt").exists(), "nothing is put into a signed app bundle");
        } else {
            assert_eq!(std::fs::read_to_string(txn.root.join("notes.txt")).unwrap(), "a user's file");
            assert_eq!(std::fs::read_to_string(txn.root.join("projects").join("board.txt")).unwrap(), "a board");
            assert_eq!(seen(&txn.root), "0.3.0", "the new VERSION file is kept");
        }
        assert!(!previous.exists() && !work.journal().exists());
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_process_that_has_ended_is_not_waited_for() {
        let mut child = Command::new(if cfg!(windows) { "cmd" } else { "true" }).args(if cfg!(windows) { vec!["/c", "exit"] } else { vec![] }).spawn().unwrap();
        let pid = child.id();
        child.wait().unwrap();
        assert!(wait_for_exit(pid, Duration::from_secs(10)));
    }

    #[test]
    fn a_process_that_still_runs_is_waited_for_only_until_the_limit() {
        let mut child = if cfg!(windows) { Command::new("cmd").args(["/c", "ping -n 6 127.0.0.1 >nul"]).spawn() } else { Command::new("sleep").arg("5").spawn() }.unwrap();
        assert!(!wait_for_exit(child.id(), Duration::from_millis(300)));
        let _ = child.kill();
        let _ = child.wait();
    }

    #[cfg(unix)]
    mod scripted {
        use super::*;
        use std::os::unix::fs::PermissionsExt;

        const LIMITS: Limits = Limits { exit: Duration::from_secs(5), start: Duration::from_secs(3) };

        fn program(root: &Path, which: &str, script: &str) {
            let path = if which == "cli" { cli_program(root) } else { app_program(root) };
            std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }

        struct Setup {
            parent: PathBuf,
            work: Work,
            txn: Txn,
        }

        fn setup(name: &str, new_cli: &str, new_app: &str, relaunch: bool) -> Setup {
            let (parent, mut txn) = fixture(name);
            let work = Work(parent.join("cache"));
            let ack = work.ack(&txn);
            program(&txn.root, "cli", "exit 0");
            program(&txn.root, "app", &format!("touch '{}'", parent.join("old-started").display()));
            program(&txn.staged(), "cli", new_cli);
            program(&txn.staged(), "app", &new_app.replace("ACK", &ack.display().to_string()));
            txn.relaunch = relaunch.then(Vec::new);
            Setup { parent, work, txn }
        }

        fn wait_for(path: &Path) -> bool {
            let started = Instant::now();
            while !path.exists() && started.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
            path.exists()
        }

        fn staged_already(_: &Txn) -> Result<(), (bool, String)> {
            Ok(())
        }

        #[test]
        fn a_new_version_that_runs_and_confirms_the_first_frame_replaces_the_old_one_and_the_old_one_is_deleted() {
            let Setup { parent, work, txn } = setup("opens", "exit 0", "touch 'ACK'", true);
            run(&work, txn.clone(), &LIMITS, staged_already).unwrap();
            assert_eq!((seen(&txn.root), txn.previous().exists(), work.journal().exists(), work.refused().exists()), ("0.3.0".to_owned(), false, false, false));
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_that_does_not_even_answer_is_rolled_back_and_its_number_is_refused() {
            let Setup { parent, work, txn } = setup("silent", "exit 3", "touch 'ACK'", false);
            let error = run(&work, txn.clone(), &LIMITS, staged_already).unwrap_err();
            assert!(error.contains("stopped at once"), "{error}");
            assert_eq!((seen(&txn.root), txn.previous().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false));
            assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"));
            assert!(!parent.join("old-started").exists(), "a plain quit does not start Kelvin again");
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_that_stops_before_the_first_frame_even_with_exit_code_zero_is_rolled_back_and_the_old_one_is_started_again() {
            let Setup { parent, work, txn } = setup("crashes", "exit 0", "exit 0", true);
            let error = run(&work, txn.clone(), &LIMITS, staged_already).unwrap_err();
            assert!(error.contains("stopped before it opened"), "{error}");
            assert_eq!((seen(&txn.root), txn.previous().exists()), ("0.2.1".to_owned(), false));
            assert!(wait_for(&parent.join("old-started")), "the old version is started again");
            assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"));
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_that_runs_but_never_confirms_is_not_killed_and_the_old_one_is_kept_until_it_does() {
            let Setup { parent, work, txn } = setup("hangs", "exit 0", "sleep 6", true);
            let started = Instant::now();
            run(&work, txn.clone(), &Limits { exit: Duration::from_secs(5), start: Duration::from_secs(1) }, staged_already).unwrap();
            assert!(started.elapsed() < Duration::from_secs(5), "the helper gives up watching");
            assert_eq!((seen(&txn.root), seen(&txn.previous()), work.journal().exists()), ("0.3.0".to_owned(), "0.2.1".to_owned(), true));
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_plain_quit_installs_without_starting_anything_and_keeps_the_old_version_until_the_new_one_opened() {
            let Setup { parent, work, txn } = setup("quiet", "exit 0", "touch 'ACK'", false);
            run(&work, txn.clone(), &LIMITS, staged_already).unwrap();
            assert_eq!((seen(&txn.root), seen(&txn.previous())), ("0.3.0".to_owned(), "0.2.1".to_owned()));
            assert_eq!(journal::read(&work).unwrap().unwrap().phase, Phase::Swapped);
            assert!(!work.ack(&txn).exists() && !parent.join("old-started").exists());
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_stage_that_fails_changes_nothing_records_a_permanent_refusal_and_leaves_no_folder() {
            let Setup { parent, work, txn } = setup("rejected", "exit 0", "touch 'ACK'", false);
            let error = run(&work, txn.clone(), &LIMITS, |_| Err((true, "the archive was changed".to_owned()))).unwrap_err();
            assert_eq!(error, "the archive was changed");
            assert_eq!((seen(&txn.root), txn.stage().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false));
            assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"));
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_second_helper_while_one_runs_does_nothing() {
            let Setup { parent, work, txn } = setup("twice", "exit 0", "touch 'ACK'", false);
            let mut running = Command::new("sleep").arg("5").spawn().unwrap();
            std::fs::create_dir_all(&work.0).unwrap();
            std::fs::write(work.lock(), running.id().to_string()).unwrap();
            assert_eq!(run(&work, txn.clone(), &LIMITS, staged_already).unwrap_err(), "another update is running");
            assert_eq!((seen(&txn.root), work.journal().exists()), ("0.2.1".to_owned(), false));
            let _ = running.kill();
            let _ = running.wait();
            let _ = std::fs::remove_dir_all(&parent);
        }
    }
}

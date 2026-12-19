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
mod tests {
    use super::*;
    use crate::update::target::fake_unit;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-swap-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn root_of(parent: &Path) -> PathBuf {
        parent.join("apps").join(if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" })
    }

    fn seen_version(root: &Path) -> String {
        installed_version(root).unwrap_or_else(|_| "nothing".to_owned())
    }

    fn break_version(root: &Path) {
        let file = if cfg!(target_os = "macos") { root.join("Contents").join("Info.plist") } else { root.join("VERSION") };
        std::fs::write(file, "not a version\n").unwrap();
    }

    fn made_stage(txn: &Txn) {
        std::fs::create_dir_all(txn.stage()).unwrap();
    }

    fn fixture(name: &str) -> (PathBuf, Txn) {
        let parent = folder(name);
        let mut txn = Txn::new("0.3.0", "0.2.1", &root_of(&parent), None);
        fake_unit(&txn.root, "0.2.1");
        made_stage(&txn);
        fake_unit(&txn.staged(), "0.3.0");
        txn.phase = Phase::Staging;
        (parent, txn)
    }

    fn work_of(parent: &Path) -> (Work, Guard) {
        let work = Work(parent.join("cache"));
        let guard = journal::lock(&work).unwrap().unwrap();
        (work, guard)
    }

    #[test]
    fn the_staged_version_takes_the_place_of_the_install_and_the_old_one_is_kept_in_the_update_folder_by_an_atomic_exchange_where_the_system_has_one() {
        let (parent, txn) = fixture("exchange");
        swap_in(&txn).unwrap();
        assert_eq!(seen_version(&txn.root), "0.3.0");
        assert!(backup_of(&txn).is_some_and(|backup| backup.starts_with(txn.stage())), "the old version is inside the folder that this transaction made");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn without_an_atomic_exchange_two_renames_do_the_same_and_the_old_version_is_kept_in_the_same_folder() {
        let (parent, txn) = fixture("renames");
        swap_through(&txn, |_, _| Ok(false), |from, to, limit| rename_within(from, to, limit)).unwrap();
        assert_eq!((seen_version(&txn.root), seen_version(&txn.old())), ("0.3.0".to_owned(), "0.2.1".to_owned()));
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
        assert!(exchange_atomically(&one, &parent.join("absent")).is_err(), "a real failure of the exchange is an error and not a quiet fall back to two renames");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_swap_that_fails_leaves_the_install_as_it_was_and_never_touches_what_was_in_the_way() {
        let (parent, txn) = fixture("absent");
        std::fs::create_dir_all(txn.old()).unwrap();
        std::fs::write(txn.old().join("mine"), "x").unwrap();
        assert!(swap_in(&txn).unwrap_err().contains("in the way"));
        assert_eq!((seen_version(&txn.root), txn.old().join("mine").exists()), ("0.2.1".to_owned(), true));
        std::fs::remove_dir_all(txn.old()).unwrap();
        let failing = swap_through(&txn, |_, _| Err(std::io::Error::other("the disk said no")), rename_within);
        assert!(failing.unwrap_err().contains("the disk said no"));
        assert_eq!((seen_version(&txn.root), seen_version(&txn.staged())), ("0.2.1".to_owned(), "0.3.0".to_owned()));
        std::fs::remove_dir_all(txn.staged()).unwrap();
        let mut moved = Vec::new();
        let missing = swap_through(&txn, |_, _| Ok(false), |from, to, _| {
            moved.push((from.to_owned(), to.to_owned()));
            Ok(())
        });
        assert!(missing.unwrap_err().contains("is missing") && moved.is_empty(), "a missing new version is found before the install is moved aside: {moved:?}");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_swap_that_fails_after_the_old_version_moved_aside_puts_it_back() {
        let (parent, txn) = fixture("half");
        let (root, staged) = (txn.root.clone(), txn.staged());
        let refused = swap_through(&txn, |_, _| Ok(false), |from, to, limit| if from == staged && to == root { Err("the disk said no".to_owned()) } else { rename_within(from, to, limit) });
        assert_eq!(refused.unwrap_err(), "the disk said no");
        assert_eq!((seen_version(&txn.root), seen_version(&txn.staged()), txn.old().exists()), ("0.2.1".to_owned(), "0.3.0".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    fn after_exchange(name: &str, phase: Phase) -> (PathBuf, Txn) {
        let (parent, mut txn) = fixture(name);
        swap_in(&txn).unwrap();
        txn.phase = phase;
        (parent, txn)
    }

    fn after_renames(name: &str, phase: Phase) -> (PathBuf, Txn) {
        let (parent, mut txn) = fixture(name);
        swap_through(&txn, |_, _| Ok(false), rename_within).unwrap();
        txn.phase = phase;
        (parent, txn)
    }

    #[test]
    fn a_swap_is_undone_from_every_state_that_a_crash_can_leave_and_the_folder_that_the_transaction_made_goes_with_it() {
        for (label, build) in [("exchanged", after_exchange as fn(&str, Phase) -> (PathBuf, Txn)), ("renamed", after_renames)] {
            let (parent, txn) = build(label, Phase::Swapping);
            let (_work, guard) = work_of(&parent);
            restore(&guard, &txn).unwrap();
            assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false), "{label}");
            let _ = std::fs::remove_dir_all(&parent);
        }
        let (parent, txn) = fixture("nothing-moved");
        let (_work, guard) = work_of(&parent);
        restore(&guard, &txn).unwrap();
        assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false), "a crash while staging");
        let _ = std::fs::remove_dir_all(&parent);

        let (parent, mut txn) = fixture("gap");
        std::fs::create_dir_all(txn.stage()).unwrap();
        std::fs::rename(&txn.root, txn.old()).unwrap();
        txn.phase = Phase::Swapping;
        let (_work, guard) = work_of(&parent);
        assert!(!txn.root.exists());
        restore(&guard, &txn).unwrap();
        assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false), "a crash between the two renames of the fall back");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_state_that_is_not_one_of_those_stops_and_keeps_every_folder_and_the_record() {
        let (parent, mut txn) = after_renames("unknown", Phase::Swapped);
        break_version(&txn.root);
        let (work, guard) = work_of(&parent);
        journal::write(&guard, &txn).unwrap();
        let error = restore(&guard, &txn).unwrap_err();
        assert!(error.contains("does not recognise") && error.contains("kept"), "{error}");
        assert!(txn.old().exists() && txn.stage().exists() && work.journal().exists(), "an unreadable version of the install deletes nothing");

        txn.phase = Phase::Staging;
        fake_unit(&txn.root, "0.2.1");
        fake_unit(&txn.old(), "0.2.1");
        fake_unit(&txn.staged(), "0.3.0");
        let error = restore(&guard, &txn).unwrap_err();
        assert!(error.contains("does not recognise"), "an old version in two places is not a state that Kelvin made: {error}");
        assert!(txn.stage().exists(), "{error}");
        let _ = std::fs::remove_dir_all(&parent);

        let (parent, txn) = after_exchange("third-version", Phase::Swapping);
        fake_unit(&txn.staged(), "0.9.9");
        let (_work, guard) = work_of(&parent);
        let error = restore(&guard, &txn).unwrap_err();
        assert!(error.contains("does not recognise"), "{error}");
        assert_eq!((seen_version(&txn.root), seen_version(&txn.staged())), ("0.3.0".to_owned(), "0.9.9".to_owned()), "a folder that is not the old version is never exchanged into the install");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_pending_record_has_nothing_to_undo_and_removing_it_touches_no_folder_beside_the_install() {
        let parent = folder("pending");
        let txn = Txn::new("0.3.0", "0.2.1", &root_of(&parent), None);
        fake_unit(&txn.root, "0.2.1");
        std::fs::create_dir_all(txn.stage()).unwrap();
        std::fs::write(txn.stage().join("mine"), "not made by this transaction").unwrap();
        let (_work, guard) = work_of(&parent);
        restore(&guard, &txn).unwrap();
        assert!(txn.stage().join("mine").exists(), "a folder with this name that the record does not say it made is not deleted");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn committing_deletes_the_folder_that_held_the_old_version_and_the_download_and_keeps_an_old_install_that_holds_a_users_file() {
        let (parent, txn) = after_exchange("commit", Phase::Swapped);
        let (work, guard) = work_of(&parent);
        std::fs::create_dir_all(work.0.join(&txn.version)).unwrap();
        std::fs::write(work.0.join(&txn.version).join("SHA256SUMS"), "kept for the install").unwrap();
        journal::write(&guard, &txn).unwrap();
        assert!(commit_with(&guard, &txn, &|_| Ok(())).is_empty());
        assert!(!txn.stage().exists() && !work.0.join(&txn.version).exists() && !work.journal().exists());
        assert_eq!(seen_version(&txn.root), "0.3.0");
        let _ = std::fs::remove_dir_all(&parent);

        let (parent, txn) = after_exchange("commit-user-file", Phase::Swapped);
        let backup = backup_of(&txn).unwrap();
        std::fs::write(backup.join("notes.txt"), "a user's file added after the check").unwrap();
        let (_work, guard) = work_of(&parent);
        let problems = commit_with(&guard, &txn, &|_| Err("it holds a file that is not Kelvin's".to_owned()));
        assert!(problems.iter().any(|problem| problem.contains("could not be checked") && problem.contains("stays in")), "{problems:?}");
        assert_eq!(std::fs::read_to_string(backup.join("notes.txt")).unwrap(), "a user's file added after the check", "the file is not lost");
        assert!(txn.stage().exists());
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_check_of_an_old_install_before_it_is_deleted_names_a_users_file_where_there_is_no_signature_to_check() {
        let (parent, txn) = after_exchange("intact", Phase::Swapped);
        let backup = backup_of(&txn).unwrap();
        assert_eq!(intact(&backup), Ok(()));
        std::fs::write(backup.join("notes.txt"), "a user's file").unwrap();
        assert!(intact(&backup).unwrap_err().contains("notes.txt"));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn an_old_version_that_cannot_be_identified_is_kept_with_everything_else_in_its_folder_and_never_deleted_on_a_guess() {
        let (parent, txn) = after_exchange("unidentified", Phase::Swapped);
        let (work, guard) = work_of(&parent);
        std::fs::remove_file(txn.old().join("VERSION")).ok();
        std::fs::remove_file(app_program(&txn.old())).ok();
        std::fs::remove_file(app_program(&txn.staged())).ok();
        let problems = commit_with(&guard, &txn, &|_| Ok(()));
        assert!(problems.iter().any(|problem| problem.contains("could not be identified")), "{problems:?}");
        assert!(txn.stage().exists(), "the folder that may hold the old version stays");
        assert!(!work.journal().exists(), "the record is cleared, and what was kept is named in the message");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn an_old_folder_without_its_program_is_not_taken_for_the_old_version_and_a_folder_that_cannot_be_read_is_unreadable_and_not_missing() {
        let parent = folder("seen");
        let root = root_of(&parent);
        assert_eq!(seen(&root), Seen::Missing);
        fake_unit(&root, "0.2.1");
        assert_eq!(seen(&root), Seen::Version("0.2.1".to_owned()));
        std::fs::remove_file(app_program(&root)).unwrap();
        assert_eq!(seen(&root), Seen::Unreadable, "a version file without its program is not a version that can run");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::create_dir_all(parent.join("locked").join("inner")).unwrap();
            std::fs::set_permissions(parent.join("locked"), std::fs::Permissions::from_mode(0o000)).unwrap();
            let outcome = seen(&parent.join("locked").join("inner"));
            std::fs::set_permissions(parent.join("locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
            if !std::env::var("USER").is_ok_and(|user| user == "root") {
                assert_eq!(outcome, Seen::Unreadable, "a folder that cannot be read is not a folder that is gone");
            }
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    mod scripted {
        use super::*;
        use std::os::unix::fs::PermissionsExt;

        const LIMITS: Limits = Limits { exit: Duration::from_secs(2), start: Duration::from_secs(3), verify: trusting };
        fn trusting(_: &Path) -> Result<(), String> {
            Ok(())
        }
        const NEW_APP_OK: &str = "if [ \"$1\" = --version ]; then exit 0; fi; touch 'ACK'";
        const NEW_APP_QUITS: &str = "exit 0";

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

        fn setup(name: &str, relaunch: bool) -> Setup {
            let parent = folder(name);
            let work = Work(parent.join("cache"));
            let txn = Txn::new("0.3.0", "0.2.1", &root_of(&parent), relaunch.then(Vec::new));
            fake_unit(&txn.root, "0.2.1");
            program(&txn.root, "cli", "exit 0");
            program(&txn.root, "app", &format!("touch '{}'", parent.join("old-started").display()));
            Setup { parent, work, txn }
        }

        fn wait_for(path: &Path) -> bool {
            let started = Instant::now();
            while !path.exists() && started.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
            path.exists()
        }

        fn fill(new_cli: &str, new_app: &str, ack: &Path) -> impl FnOnce(&Txn) -> Result<(), Stop> {
            let (cli, app) = (new_cli.to_owned(), new_app.replace("ACK", &ack.display().to_string()));
            move |txn| {
                fake_unit(&txn.staged(), "0.3.0");
                program(&txn.staged(), "cli", &cli);
                program(&txn.staged(), "app", &app);
                Ok(())
            }
        }

        fn install(setup: &Setup, new_cli: &str, new_app: &str, limits: &Limits) -> Result<(), String> {
            let guard = journal::lock(&setup.work).unwrap().expect("the lock is free");
            run(&guard, setup.txn.clone(), limits, fill(new_cli, new_app, &setup.work.ack(&setup.txn.id)))
        }

        fn phase_of(work: &Work) -> Option<Phase> {
            let guard = journal::lock(work).unwrap().unwrap();
            journal::read(&guard).unwrap().map(|txn| txn.phase)
        }

        #[test]
        fn the_old_version_is_started_again_only_from_a_folder_that_is_still_a_package() {
            let Setup { parent, work, txn } = setup("not-a-package", true);
            let started = parent.join("old-started");
            launch_old(&txn, &work.log());
            assert!(wait_for(&started), "an old install that is whole is started again");
            if cfg!(target_os = "macos") {
                break_version(&txn.root);
            } else {
                std::fs::remove_file(txn.root.join(crate::update::target::MARKER)).unwrap();
            }
            launch_old(&txn, &work.log());
            let log = std::fs::read_to_string(work.log()).unwrap();
            assert!(log.contains("was not started again"), "{log}");
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn the_old_version_is_started_again_in_the_folder_that_the_failed_start_was_made_in() {
            let Setup { parent, work, mut txn } = setup("cwd", true);
            let here = parent.join("project folder");
            std::fs::create_dir_all(&here).unwrap();
            txn.cwd = Some(here.clone());
            let record = parent.join("cwd-record");
            program(&txn.root, "app", &format!("pwd > '{}'", record.display()));
            launch_old(&txn, &work.log());
            let started = Instant::now();
            while std::fs::read_to_string(&record).unwrap_or_default().trim().is_empty() && started.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
            let seen = std::fs::read_to_string(&record).unwrap();
            assert_eq!(std::fs::canonicalize(seen.trim()).unwrap(), std::fs::canonicalize(&here).unwrap(), "a relative project argument means what it meant when it was typed");
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_that_runs_and_confirms_the_first_frame_replaces_the_old_one_and_the_old_one_is_deleted() {
            let setup = setup("opens", true);
            install(&setup, "exit 0", NEW_APP_OK, &LIMITS).unwrap();
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), txn.stage().exists(), work.journal().exists(), work.refused().exists()), ("0.3.0".to_owned(), false, false, false));
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_whose_command_line_program_or_whose_window_program_does_not_even_answer_is_rolled_back_and_its_number_is_refused() {
            for (label, cli, app) in [("cli", "exit 3", NEW_APP_OK), ("app", "exit 0", "exit 5")] {
                let setup = setup(&format!("silent-{label}"), false);
                let error = install(&setup, cli, app, &LIMITS).unwrap_err();
                assert!(error.contains("stopped at once"), "{label}: {error}");
                let Setup { parent, work, txn } = setup;
                assert_eq!((seen_version(&txn.root), txn.stage().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false), "{label}");
                assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"), "{label}");
                assert!(!parent.join("old-started").exists(), "a plain quit does not start Kelvin again");
                let _ = std::fs::remove_dir_all(&parent);
            }
        }

        #[test]
        fn a_new_version_that_stops_before_the_first_frame_even_with_exit_code_zero_is_rolled_back_and_the_old_one_is_started_again() {
            let setup = setup("crashes", true);
            let error = install(&setup, "exit 0", NEW_APP_QUITS, &LIMITS).unwrap_err();
            assert!(error.contains("stopped before it opened"), "{error}");
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false));
            assert!(wait_for(&parent.join("old-started")), "the old version is started again");
            assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"));
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_that_hands_its_start_to_a_copy_that_is_already_open_is_a_success_and_not_a_crash() {
            let setup = setup("handoff", true);
            let (work, root) = (setup.work.clone(), setup.txn.root.clone());
            let winner = std::thread::spawn(move || {
                while seen_version(&root) != "0.3.0" {
                    std::thread::sleep(Duration::from_millis(20));
                }
                let presence = journal::join(&work, Duration::from_secs(3)).unwrap();
                std::thread::sleep(Duration::from_secs(2));
                drop(presence);
            });
            install(&setup, "exit 0", "if [ \"$1\" = --version ]; then exit 0; fi; sleep 1; exit 0", &LIMITS).unwrap();
            winner.join().unwrap();
            let Setup { parent, work, txn } = setup;
            assert_eq!((phase_of(&work), seen_version(&txn.root), work.refused().exists()), (Some(Phase::Swapped), "0.3.0".to_owned(), false), "the update stays and is not refused; the copy that opened confirms it");
            assert!(!work.launch(&txn.id).exists(), "a start that was handed over is not a start that failed, so the next launch is not judged by it");
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_state_folder_that_cannot_take_the_record_of_the_start_is_the_machines_fault_and_not_the_releases() {
            let Setup { parent, work, txn } = setup("record-fails", true);
            std::fs::create_dir_all(&work.0).unwrap();
            std::fs::set_permissions(&work.0, std::fs::Permissions::from_mode(0o555)).unwrap();
            let watched = supervise(&work, &txn, &[], Duration::from_secs(1));
            std::fs::set_permissions(&work.0, std::fs::Permissions::from_mode(0o755)).unwrap();
            if !std::env::var("USER").is_ok_and(|user| user == "root") {
                assert!(matches!(watched, Watched::Environment(_)), "a full disk or a locked folder is not a verdict on the version");
            }
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn an_install_waits_while_a_copy_of_kelvin_runs_and_changes_nothing() {
            let setup = setup("open-copy", true);
            let open_copy = journal::join(&setup.work, Duration::from_millis(100)).unwrap();
            let error = install(&setup, "exit 0", NEW_APP_OK, &Limits { exit: Duration::from_millis(300), start: Duration::from_secs(3), verify: trusting }).unwrap_err();
            assert!(error.contains("still open"), "{error}");
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), txn.stage().exists(), work.refused().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false, false), "nothing is left and the release is not refused");
            assert!(wait_for(&parent.join("old-started")), "the user who asked to restart gets Kelvin back");
            drop(open_copy);
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_new_version_that_runs_but_never_confirms_is_not_killed_and_the_old_one_is_kept_until_it_does() {
            let setup = setup("hangs", true);
            let started = Instant::now();
            install(&setup, "exit 0", "if [ \"$1\" = --version ]; then exit 0; fi; sleep 6", &Limits { exit: Duration::from_secs(5), start: Duration::from_secs(1), verify: trusting }).unwrap();
            assert!(started.elapsed() < Duration::from_secs(5), "the helper gives up watching");
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), phase_of(&work), backup_of(&txn).is_some()), ("0.3.0".to_owned(), Some(Phase::Swapped), true));
            assert!(work.launch(&txn.id).exists(), "the start is on record, so a start that never opens is judged at the next one");
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_plain_quit_installs_without_starting_anything_and_keeps_the_old_version_until_the_new_one_opened() {
            let setup = setup("quiet", false);
            install(&setup, "exit 0", NEW_APP_OK, &LIMITS).unwrap();
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), phase_of(&work), backup_of(&txn).is_some()), ("0.3.0".to_owned(), Some(Phase::Swapped), true));
            assert!(!work.ack(&txn.id).exists() && !work.launch(&txn.id).exists() && !parent.join("old-started").exists());
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_stage_that_fails_changes_nothing_records_a_permanent_refusal_only_for_a_bad_package_and_leaves_no_folder() {
            for (refuse_it, label) in [(true, "bad"), (false, "disk")] {
                let setup = setup(&format!("rejected-{label}"), false);
                let guard = journal::lock(&setup.work).unwrap().unwrap();
                let error = run(&guard, setup.txn.clone(), &LIMITS, |_| Err(Stop { refuse: refuse_it, reason: "the archive was changed".to_owned() })).unwrap_err();
                assert_eq!(error, "the archive was changed");
                assert_eq!((seen_version(&setup.txn.root), setup.txn.stage().exists(), setup.work.journal().exists()), ("0.2.1".to_owned(), false, false));
                assert_eq!(setup.work.refused().exists(), refuse_it, "{label}: a full disk or a read error must not blacklist a release");
                let _ = std::fs::remove_dir_all(&setup.parent);
            }
        }

        #[cfg(not(target_os = "macos"))]
        #[test]
        fn an_install_folder_with_a_file_that_is_not_in_the_package_is_never_replaced_and_the_file_stays() {
            let setup = setup("foreign", false);
            std::fs::write(setup.txn.root.join("my-notes.txt"), "a user's file").unwrap();
            let error = install(&setup, "exit 0", NEW_APP_OK, &LIMITS).unwrap_err();
            assert!(error.contains("my-notes.txt") && error.contains("release page"), "{error}");
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), txn.stage().exists(), std::fs::read_to_string(txn.root.join("my-notes.txt")).unwrap()), ("0.2.1".to_owned(), false, "a user's file".to_owned()));
            assert!(!work.refused().exists(), "the release is fine; this install is the reason");
            let _ = std::fs::remove_dir_all(&parent);
        }

        #[test]
        fn a_second_helper_while_one_runs_cannot_start_and_a_record_in_another_phase_is_not_installed_again() {
            let setup = setup("twice", false);
            let first = journal::lock(&setup.work).unwrap().unwrap();
            assert!(journal::lock(&setup.work).unwrap().is_none(), "the second helper does not get the install lock");
            drop(first);
            let guard = journal::lock_within(&setup.work, Duration::from_secs(3)).unwrap().unwrap();
            let mut swapped = setup.txn.clone();
            swapped.phase = Phase::Swapped;
            assert_eq!(run(&guard, swapped, &LIMITS, |_| Ok(())).unwrap_err(), "there is no update waiting");
            let _ = std::fs::remove_dir_all(&setup.parent);
        }
    }
}

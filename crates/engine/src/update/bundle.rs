use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use ed25519_compact::PublicKey;

use super::journal::{self, Guard, Phase, Txn, Work};
use super::swap::{self, Stop};
use super::target::{self, Install};
use super::{Failure, Launch, Ready, trust, unpack};
use crate::update_check;

fn verified_archive(folder: &Path, stage: &Path, key: &PublicKey) -> Result<PathBuf, Stop> {
    let (keep, bad) = (|reason: String| Stop { refuse: false, reason }, |reason: String| Stop { refuse: true, reason });
    let name = unpack::ASSET.ok_or_else(|| keep("there is no automatic update for this computer".to_owned()))?;
    let read = |file: &str| std::fs::read(folder.join(file)).map_err(|error| keep(format!("{}: {error}", folder.join(file).display())));
    let (sums, signature) = (read(trust::SUMS)?, read(trust::SIGNATURE)?);
    trust::verify_sums(&sums, &signature, key).map_err(bad)?;
    let expected = trust::expected_hash(&String::from_utf8_lossy(&sums), name).map_err(bad)?;
    let copy = stage.join("archive");
    if trust::copy_hashed(&folder.join(name), &copy).map_err(keep)? != expected {
        return Err(bad(format!("{name} does not match its checksum in SHA256SUMS")));
    }
    Ok(copy)
}

type Extract = fn(&Path, &Path, &std::ffi::OsStr, &str, &Path) -> Result<PathBuf, unpack::Fault>;

fn fill(work: &Work, key: &PublicKey, txn: &Txn, extract: Extract) -> Result<(), Stop> {
    let keep = |reason: String| Stop { refuse: false, reason };
    let fault = |fault: unpack::Fault| Stop { refuse: fault.refuses(), reason: fault.to_string() };
    target::validate_unit(&txn.root).map_err(keep)?;
    let installed = target::installed_version(&txn.root).map_err(keep)?;
    if installed != txn.old_version {
        return Err(keep(format!("the install is version {installed} and no longer the {} that the update was made for", txn.old_version)));
    }
    if !update_check::version_is_newer(&txn.version, &installed) {
        return Err(keep(format!("{} is not newer than the installed {installed}", txn.version)));
    }
    let archive = verified_archive(&work.0.join(&txn.version), &txn.stage(), key)?;
    let name = txn.root.file_name().ok_or_else(|| keep("the install folder has no name".to_owned()))?;
    let staged = extract(&archive, &txn.stage(), name, &txn.version, &work.0).map_err(fault)?;
    if staged != txn.staged() {
        return Err(keep("the new version was unpacked to an unexpected place".to_owned()));
    }
    let version = unpack::check_signature(&staged).and_then(|()| unpack::staged_version(&staged)).map_err(fault)?;
    if version != txn.version {
        return Err(Stop { refuse: true, reason: format!("the package says it is version {version}, not {}", txn.version) });
    }
    Ok(())
}

static PRESENT: OnceLock<std::fs::File> = OnceLock::new();
static LAUNCH: OnceLock<String> = OnceLock::new();

pub(super) fn hold(work: &Work) -> Result<(), String> {
    if PRESENT.get().is_none() {
        let file = journal::join(work, Duration::from_secs(20)).inspect_err(|error| swap::note(&work.log(), error))?;
        let _ = PRESENT.set(file);
    }
    Ok(())
}

pub(super) fn open_elsewhere(work: &Work) -> bool {
    journal::others_running(work)
}

fn start_helper(work: &Work, root: &Path, id: &str) -> Result<(), String> {
    let folder = work.0.join(format!("helper-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let program = target::cli_program(root);
    let helper = folder.join(program.file_name().ok_or("the command line program has no name")?);
    std::fs::copy(&program, &helper).map_err(|error| format!("{}: {error}", helper.display()))?;
    swap::spawn_helper(&helper, &folder, id)
}

#[derive(Debug)]
enum Live {
    Nothing,
    Swapped(Txn),
    Rollback(Txn),
}

fn settle(guard: &Guard, root: &Path, running: &str) -> Result<Live, String> {
    let work = &guard.work;
    let Some(txn) = journal::read(guard)? else { return Ok(Live::Nothing) };
    if txn.root != root {
        return Err(format!("the update record belongs to {}, not to this install; nothing was changed", txn.root.display()));
    }
    match txn.phase {
        Phase::Pending if journal::young(guard) => Err("an update is starting in another copy of Kelvin".to_owned()),
        Phase::Pending => {
            journal::clear(guard, &txn)?;
            Ok(Live::Nothing)
        }
        Phase::Staging => swap::restore(guard, &txn).map(|()| Live::Nothing),
        Phase::Swapping | Phase::RollingBack => match swap::state_of(&txn) {
            swap::Where::Old => swap::restore(guard, &txn).map(|()| Live::Nothing),
            swap::Where::New if txn.phase == Phase::RollingBack && swap::backup_of(&txn).is_some() => Ok(Live::Rollback(txn)),
            swap::Where::New if running == txn.version && swap::backup_of(&txn).is_some() => {
                let mut txn = txn;
                txn.phase = Phase::Swapped;
                journal::write(guard, &txn)?;
                swap::note(&work.log(), "the helper stopped after it put the new version in place; the new version carries on");
                Ok(Live::Swapped(txn))
            }
            _ => Err(format!("the install is in a state that Kelvin does not recognise; nothing was changed and everything is kept in {}", txn.stage().display())),
        },
        Phase::Swapped => match swap::state_of(&txn) {
            swap::Where::New => Ok(Live::Swapped(txn)),
            swap::Where::Old | swap::Where::Other => {
                swap::note(&work.log(), &format!("the install is no longer the version that was installed; the update record is dropped and what it kept stays in {}", txn.stage().display()));
                journal::clear(guard, &txn)?;
                Ok(Live::Nothing)
            }
            swap::Where::Unknown => Err(format!("the install is not the version that the update record names; nothing was changed and everything is kept in {}", txn.stage().display())),
        },
    }
}

fn note_problems(work: &Work, problems: Vec<String>) {
    for problem in problems {
        swap::note(&work.log(), &format!("cleaning up: {problem}"));
    }
}

fn start_rollback(guard: &Guard, mut txn: Txn, relaunch: Option<Vec<String>>) -> bool {
    let work = &guard.work;
    txn.phase = Phase::RollingBack;
    txn.relaunch = relaunch;
    txn.cwd = std::env::current_dir().ok();
    let _ = hold(work);
    match journal::write(guard, &txn).and_then(|()| start_helper(work, &txn.root, &txn.id)) {
        Ok(()) => true,
        Err(error) => {
            swap::note(&work.log(), &format!("the rollback could not start: {error}"));
            false
        }
    }
}

#[derive(Debug)]
enum Decision {
    Nothing,
    Commit(Txn),
    Rollback(Txn),
    Register(Txn),
}

fn decide(guard: &Guard, root: &Path, running: &str) -> Result<Decision, String> {
    let work = &guard.work;
    Ok(match settle(guard, root, running)? {
        Live::Nothing => Decision::Nothing,
        Live::Rollback(txn) => Decision::Rollback(txn),
        Live::Swapped(txn) if work.ack(&txn.id).exists() => Decision::Commit(txn),
        Live::Swapped(txn) if work.launch(&txn.id).exists() => {
            if journal::others_running(work) || swap::backup_of(&txn).is_none() { Decision::Nothing } else { Decision::Rollback(txn) }
        }
        Live::Swapped(txn) => Decision::Register(txn),
    })
}

fn judge(guard: Guard, root: &Path, running: &str, start: Option<Vec<String>>) -> Launch {
    let work = guard.work.clone();
    match decide(&guard, root, running) {
        Err(error) => {
            swap::note(&work.log(), &error);
            Launch::Open
        }
        Ok(Decision::Nothing) => Launch::Open,
        Ok(Decision::Rollback(txn)) => {
            if start_rollback(&guard, txn, start) { Launch::Left } else { Launch::Open }
        }
        Ok(Decision::Commit(txn)) => {
            let spawned = std::thread::Builder::new().name("kelvin-update-commit".into()).spawn(move || note_problems(&guard.work, swap::commit(&guard, &txn)));
            if let Err(error) = spawned {
                eprintln!("kelvin: {error}");
            }
            Launch::Open
        }
        Ok(Decision::Register(txn)) => {
            if start.is_some() {
                match std::fs::File::create_new(work.launch(&txn.id)) {
                    Ok(_) => {
                        let _ = LAUNCH.set(txn.id);
                    }
                    Err(error) => swap::note(&work.log(), &format!("the start could not be recorded: {error}")),
                }
            }
            Launch::Open
        }
    }
}

fn publish(guard: &Guard, root: &Path, running: &str, ready: &Ready, relaunch: Option<Vec<String>>) -> Result<Txn, Failure> {
    let work = &guard.work;
    match settle(guard, root, running).map_err(Failure::Interrupted)? {
        Live::Nothing => {}
        Live::Swapped(previous) if work.ack(&previous.id).exists() => note_problems(work, swap::commit(guard, &previous)),
        Live::Swapped(_) => return Err(Failure::Interrupted("the last update has not been confirmed yet; it stays until it opens once".to_owned())),
        Live::Rollback(_) => return Err(Failure::Interrupted("an update is being undone".to_owned())),
    }
    let installed = target::installed_version(root).map_err(Failure::Manual)?;
    if !update_check::version_is_newer(&ready.version, &installed) {
        return Err(Failure::Interrupted(format!("{} is not newer than the installed {installed}", ready.version)));
    }
    let txn = Txn::new(&ready.version, &installed, root, relaunch);
    journal::write(guard, &txn).map_err(Failure::Interrupted)?;
    Ok(txn)
}

pub(super) fn install(install: &Install, work: &Work, ready: &Ready, relaunch: Option<Vec<String>>) -> Result<(), Failure> {
    let name = unpack::ASSET.ok_or_else(|| Failure::Manual("there is no automatic update for this computer".to_owned()))?;
    if !work.0.join(&ready.version).join(name).is_file() {
        return Err(Failure::Interrupted("the downloaded update no longer fits this install".to_owned()));
    }
    let guard = journal::lock(work).map_err(Failure::Interrupted)?.ok_or_else(|| Failure::Interrupted("another Kelvin is working on an update".to_owned()))?;
    let txn = publish(&guard, &install.root, &update_check::running(), ready, relaunch)?;
    let _ = hold(work);
    start_helper(work, &install.root, &txn.id).map_err(|error| {
        if let Err(cleared) = journal::clear(&guard, &txn) {
            swap::note(&work.log(), &cleared);
        }
        Failure::Interrupted(error)
    })
}

fn helper_work() -> Result<Work, String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let folder = exe.parent().filter(|folder| folder.file_name().is_some_and(|name| name.to_string_lossy().starts_with("helper-")));
    let work = folder.and_then(Path::parent).ok_or("this command runs only from the copy that Kelvin starts for an update")?;
    Ok(Work(work.to_path_buf()))
}

pub(super) fn belongs_here(txn: &Txn, work: &Work) -> bool {
    target::bundle_state(&txn.root).is_ok_and(|expected| expected == work.0)
}

fn claimed(guard: &Guard, id: &str) -> Result<Txn, String> {
    let txn = match journal::read(guard)? {
        Some(txn) if txn.id == id && matches!(txn.phase, Phase::Pending | Phase::RollingBack) => txn,
        Some(_) => return Err("the update that this copy was started for is no longer the one waiting".to_owned()),
        None => return Err("there is no update waiting".to_owned()),
    };
    if !belongs_here(&txn, &guard.work) {
        return Err("the update record belongs to another install".to_owned());
    }
    Ok(txn)
}

pub(super) fn run_helper(id: &str, key: &PublicKey) -> Result<(), String> {
    let work = helper_work()?;
    let guard = journal::lock_within(&work, Duration::from_secs(30))?.ok_or("another Kelvin is working on an update")?;
    let txn = claimed(&guard, id)?;
    swap::run(&guard, txn, &swap::LIMITS, |txn| fill(&work, key, txn, unpack::extract))
}

pub(super) fn recover(install: &Install, work: &Work) {
    match journal::lock(work) {
        Ok(Some(guard)) => {
            judge(guard, &install.root, &update_check::running(), None);
        }
        Ok(None) => {}
        Err(error) => swap::note(&work.log(), &error),
    }
}

fn helper_launch_id() -> Option<String> {
    std::env::var(swap::LAUNCH_VARIABLE).ok().filter(|id| journal::valid_id(id))
}

pub(super) fn begin_launch(install: &Install, work: &Work, running: &str) -> Launch {
    if let Some(id) = helper_launch_id() {
        let _ = LAUNCH.set(id);
        let _ = hold(work);
        return Launch::Open;
    }
    match journal::lock(work) {
        Ok(Some(guard)) => {
            let arguments = std::env::args_os().skip(1).map(|argument| argument.to_string_lossy().into_owned()).collect();
            if judge(guard, &install.root, running, Some(arguments)) == Launch::Left {
                return Launch::Left;
            }
        }
        Ok(None) => {}
        Err(error) => swap::note(&work.log(), &error),
    }
    let _ = hold(work);
    Launch::Open
}

fn acknowledge(work: &Work, launch: Option<&str>) -> Result<bool, String> {
    let Some(id) = launch else { return Ok(false) };
    super::write_file(&work.ack(id), b"").map(|()| true).map_err(|failure| failure.to_string())
}

fn commit_if_confirmed(guard: &Guard, root: &Path, id: &str) {
    match journal::read(guard) {
        Ok(Some(txn)) if txn.id == id && txn.phase == Phase::Swapped && txn.root == root => note_problems(&guard.work, swap::commit(guard, &txn)),
        Ok(_) => {}
        Err(error) => swap::note(&guard.work.log(), &error),
    }
}

pub(super) fn started(install: &Install, work: &Work) {
    let id = match acknowledge(work, LAUNCH.get().map(String::as_str)) {
        Ok(true) => LAUNCH.get().cloned().unwrap_or_default(),
        Ok(false) => return,
        Err(error) => {
            swap::note(&work.log(), &format!("the new version could not record that it opened: {error}"));
            return;
        }
    };
    let root = install.root.clone();
    if let Ok(Some(guard)) = journal::lock(work) {
        let spawned = std::thread::Builder::new().name("kelvin-update-commit".into()).spawn(move || commit_if_confirmed(&guard, &root, &id));
        if let Err(error) = spawned {
            eprintln!("kelvin: {error}");
        }
    }
}

pub(super) fn tidy(work: &Work, running: &str) {
    let Ok(Some(guard)) = journal::lock(work) else { return };
    let txn = match journal::read(&guard) {
        Ok(txn) => txn,
        Err(error) => {
            swap::note(&work.log(), &error);
            return;
        }
    };
    let refused = super::refused_versions(work);
    for entry in std::fs::read_dir(&work.0).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if name.starts_with("mount-") && is_folder {
            let _ = std::fs::remove_dir(&path);
        } else if name.starts_with("helper-") && is_folder {
            let _ = std::fs::remove_dir_all(&path);
        } else if kelvin_launcher::version::valid_version(&name) && is_folder {
            let in_use = txn.as_ref().is_some_and(|txn| txn.version == name);
            if !in_use && (!update_check::version_is_newer(&name, running) || refused.contains(&name)) {
                super::forget(&path);
            }
        } else if let Some(id) = name.strip_prefix("ack-").or_else(|| name.strip_prefix("launch-"))
            && txn.as_ref().is_none_or(|txn| txn.id != id)
        {
            super::forget(&path);
        }
    }
}

#[cfg(all(test, not(target_os = "macos")))]
#[path = "bundle_tests.rs"]
mod tests;

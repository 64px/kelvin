use std::ffi::OsStr;
use std::fs::File;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use kelvin_launcher::layout::{self, AFTER_VARIABLE, LAUNCH_VARIABLE, Standing};
use kelvin_launcher::version::{Version, valid_version};

use super::journal::{self, Work};
use super::target::{Install, differences, installed_version};
use super::{Failure, Ready, swap, trust, unpack};

static PRESENT: OnceLock<File> = OnceLock::new();

pub(super) fn failpoint(step: &str) {
    if super::local_source().is_ok_and(|source| source.is_some()) && std::env::var("KELVIN_UPDATE_CRASH_AT").is_ok_and(|at| at == step) {
        std::process::exit(86);
    }
}

fn failure(fault: unpack::Fault) -> Failure {
    if fault.refuses() { Failure::Rejected(fault.to_string()) } else { Failure::Interrupted(fault.to_string()) }
}

fn named(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}

fn sync_file(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        std::fs::OpenOptions::new().write(true).open(path)?.sync_all()
    }
    #[cfg(not(windows))]
    {
        File::open(path)?.sync_all()
    }
}

pub(super) fn sync_tree(root: &Path) -> Result<(), String> {
    let mut stack = vec![root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for entry in std::fs::read_dir(&directory).map_err(|error| named(&directory, error))? {
            let entry = entry.map_err(|error| named(&directory, error))?;
            if entry.file_type().map_err(|error| named(&entry.path(), error))?.is_dir() {
                stack.push(entry.path());
            } else {
                sync_file(&entry.path()).map_err(|error| named(&entry.path(), error))?;
            }
        }
        layout::sync_dir(&directory).map_err(|error| named(&directory, error))?;
    }
    Ok(())
}

fn private(folder: &Path) -> std::io::Result<()> {
    std::fs::create_dir(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

pub(super) fn stage(folder: &Path, archive: &Path, expected: &str, version: &str) -> Result<(), Failure> {
    let (interrupted, unit) = (Failure::Interrupted, folder.join("unit"));
    super::forget(&unit);
    for entry in std::fs::read_dir(folder).map_err(|error| interrupted(named(folder, error)))?.flatten() {
        if entry.file_name().to_string_lossy().starts_with("stage-") {
            super::forget(&entry.path());
        }
    }
    let scratch = folder.join(format!("stage-{}", journal::fresh_id()));
    private(&scratch).map_err(|error| interrupted(named(&scratch, error)))?;
    let copy = scratch.join("archive");
    if trust::copy_hashed(archive, &copy).map_err(interrupted)? != expected {
        super::forget(&scratch);
        return Err(Failure::Interrupted(format!("{} changed after it was checked", archive.display())));
    }
    let extracted = scratch.join("x");
    std::fs::create_dir(&extracted).map_err(|error| interrupted(named(&extracted, error)))?;
    let staged = unpack::extract(&copy, &extracted, OsStr::new(""), version, folder).map_err(failure)?;
    let found = unpack::staged_version(&staged).map_err(failure)?;
    if found != version {
        return Err(Failure::Rejected(format!("the package says it is version {found}, not {version}")));
    }
    failpoint("extracted");
    sync_tree(&staged).map_err(interrupted)?;
    std::fs::rename(&staged, &unit).map_err(|error| interrupted(named(&unit, error)))?;
    layout::sync_dir(folder).map_err(|error| interrupted(named(folder, error)))?;
    super::forget(&scratch);
    Ok(())
}

pub(super) fn join(install: &Install, version: &str) -> Result<(), String> {
    if PRESENT.get().is_some() {
        return Ok(());
    }
    let file = layout::hold(&install.state, version, Duration::from_secs(20)).inspect_err(|error| swap::note(&Work(install.state.clone()).log(), &format!("this copy could not record that it runs: {error}")))?;
    let _ = PRESENT.set(file);
    Ok(())
}

fn newest(install: &Install) -> Option<String> {
    layout::candidates(&install.root).into_iter().next().map(|candidate| candidate.version)
}

pub(super) fn held(install: &Install, running: &str) -> String {
    newest(install).filter(|installed| newer(installed, running)).unwrap_or_else(|| running.to_owned())
}

fn newer(version: &str, than: &str) -> bool {
    matches!((Version::parse(version), Version::parse(than)), (Some(version), Some(than)) if version > than)
}

pub(super) fn install(install: &Install, work: &Work, running: &str, ready: &Ready, relaunch: Option<Vec<String>>) -> Result<(), Failure> {
    let interrupted = Failure::Interrupted;
    std::fs::create_dir_all(&work.0).map_err(|error| interrupted(named(&work.0, error)))?;
    let _guard = journal::lock(work).map_err(interrupted)?.ok_or_else(|| interrupted("another Kelvin is working on an update".to_owned()))?;
    let held = newest(install).into_iter().chain([running.to_owned()]).find(|held| !newer(&ready.version, held));
    if let Some(held) = held {
        return Err(interrupted(format!("{} is not newer than the installed {held}", ready.version)));
    }
    if layout::standing(&install.state, &ready.version) == Standing::Bad {
        return Err(interrupted(format!("{} did not open on this computer and is not installed again", ready.version)));
    }
    let (folder, target) = (work.0.join(&ready.version), install.root.join(layout::app_folder_name(&ready.version)));
    let unit = folder.join("unit");
    if std::fs::symlink_metadata(&target).is_ok() {
        return Err(interrupted(format!("{} is in the install folder already", target.display())));
    }
    let found = installed_version(&unit).map_err(|error| interrupted(format!("the downloaded version cannot be read: {error}")))?;
    let changed = differences(&unit, false).map_err(interrupted)?;
    if found != ready.version || !changed.is_empty() {
        super::forget(&folder);
        return Err(interrupted("the downloaded files changed; the update is downloaded again".to_owned()));
    }
    layout::write_mark(&install.state, &ready.version, "pending", "").map_err(|error| interrupted(named(&install.state, error)))?;
    failpoint("marked");
    std::fs::rename(&unit, &target).map_err(|error| {
        let _ = layout::remove_mark(&install.state, &ready.version, "pending");
        interrupted(named(&target, error))
    })?;
    layout::sync_dir(&install.root).map_err(|error| interrupted(named(&install.root, error)))?;
    failpoint("moved");
    super::forget(&folder);
    match relaunch {
        Some(arguments) => start(install, running, &arguments),
        None => Ok(()),
    }
}

fn start(install: &Install, running: &str, arguments: &[String]) -> Result<(), Failure> {
    let directory = std::env::current_dir().ok().filter(|directory| directory.is_dir());
    let launcher = layout::gui_launcher(&install.root);
    swap::spawn_detached(&launcher, arguments, directory.as_deref().or(Some(&install.root)), Some((AFTER_VARIABLE, running)))
        .map(|_| ())
        .map_err(|error| Failure::Interrupted(format!("the new version is installed but could not be started: {}", named(&launcher, error))))
}

pub(super) fn confirm(install: &Install, running: &str) -> bool {
    confirm_for(install, running, std::env::var(LAUNCH_VARIABLE).ok().as_deref())
}

fn confirm_for(install: &Install, running: &str, launched: Option<&str>) -> bool {
    if launched == Some(running) {
        match layout::confirm(&install.state, running) {
            Ok(()) => return true,
            Err(error) => swap::note(&Work(install.state.clone()).log(), &format!("the new version could not record that it opened: {}", named(&install.state, error))),
        }
    }
    false
}

fn trash(install: &Install, folder: &Path, version: &str) -> Result<(), String> {
    let holder = layout::presence(&install.state, version);
    let file = std::fs::OpenOptions::new().create(true).read(true).write(true).open(&holder).map_err(|error| named(&holder, error))?;
    file.try_lock().map_err(|_| format!("{} is running", folder.display()))?;
    let away = install.state.join(format!("trash-{}", journal::fresh_id()));
    std::fs::rename(folder, &away).map_err(|error| named(folder, error))?;
    drop(file);
    swap::remove(&away)
}

fn keep_note(install: &Install, version: &str, folder: &Path, found: &[String]) {
    let (seen, shown) = (install.state.join(format!("kept-{version}")), install.state.join(format!("kept-{version}.shown")));
    if seen.exists() || shown.exists() {
        return;
    }
    let names = found.iter().take(3).cloned().collect::<Vec<_>>().join(", ");
    let text = format!("Kelvin {version} was replaced, and its old folder {} stays because it holds files that are not Kelvin's ({names}).", folder.display());
    if let Err(error) = std::fs::write(&seen, text) {
        swap::note(&Work(install.state.clone()).log(), &named(&seen, error));
    }
}

pub(super) fn notices(install: &Install) -> Vec<String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(&install.state).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("kept-") && !name.ends_with(".shown") {
            let shown = install.state.join(format!("{name}.shown"));
            if let Ok(text) = std::fs::read_to_string(entry.path())
                && std::fs::rename(entry.path(), shown).is_ok()
            {
                found.push(text);
            }
        }
    }
    found
}

fn drop_stale(install: &Install, work: &Work, running: &str) {
    let refused = super::refused_versions(work);
    let installed = newest(install).filter(|installed| newer(installed, running)).unwrap_or_else(|| running.to_owned());
    for entry in std::fs::read_dir(&install.state).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        let stale = match name.rsplit_once('.') {
            Some((version, "pending" | "ok")) if valid_version(version) => !install.root.join(layout::app_folder_name(version)).is_dir(),
            _ if is_folder && valid_version(&name) => !newer(&name, &installed) || refused.contains(&name),
            _ => is_folder && name.starts_with("trash-"),
        };
        if stale && let Err(error) = swap::remove(&entry.path()) {
            swap::note(&work.log(), &format!("cleaning up: {error}"));
        }
    }
}

pub(super) fn tidy(install: &Install, work: &Work, running: &str) {
    let guard = match journal::lock(work) {
        Ok(Some(guard)) => guard,
        Ok(None) => return,
        Err(error) => {
            swap::note(&work.log(), &error);
            return;
        }
    };
    drop_stale(install, work, running);
    let all = layout::candidates(&install.root);
    let previous = all.iter().filter(|candidate| candidate.standing.known_good() && newer(running, &candidate.version)).map(|candidate| candidate.version.clone()).next();
    for candidate in &all {
        let kept = candidate.version == running || candidate.standing == Standing::Pending || (candidate.standing.known_good() && (newer(&candidate.version, running) || Some(&candidate.version) == previous.as_ref()));
        if kept {
            continue;
        }
        match differences(&candidate.folder, true) {
            Ok(found) if found.is_empty() => {
                if let Err(error) = trash(install, &candidate.folder, &candidate.version) {
                    swap::note(&work.log(), &format!("cleaning up: {error}"));
                }
            }
            Ok(found) => keep_note(install, &candidate.version, &candidate.folder, &found),
            Err(error) => swap::note(&work.log(), &format!("cleaning up: {} is kept: {error}", candidate.folder.display())),
        }
    }
    drop(guard);
}

#[cfg(all(test, not(target_os = "macos")))]
#[path = "side_tests.rs"]
mod tests;

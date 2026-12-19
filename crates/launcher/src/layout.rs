use std::fs::{File, OpenOptions, TryLockError};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::version::{Version, valid_version};

pub const APP_PREFIX: &str = "app-";
pub const STATE: &str = "state";
pub const LAUNCH_VARIABLE: &str = "KELVIN_UPDATE_LAUNCH";
pub const AFTER_VARIABLE: &str = "KELVIN_UPDATE_AFTER";

pub fn app_folder_name(version: &str) -> String {
    format!("{APP_PREFIX}{version}")
}

pub fn version_of_folder(name: &str) -> Option<&str> {
    name.strip_prefix(APP_PREFIX).filter(|version| valid_version(version))
}

pub fn program_name(name: &str) -> String {
    if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() }
}

pub fn gui_launcher(root: &Path) -> PathBuf {
    root.join(if cfg!(windows) { "Kelvin.exe" } else { "kelvin" })
}

pub fn cli_launcher(root: &Path) -> PathBuf {
    root.join(program_name("kelvin-cli"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Trusted,
    Confirmed,
    Pending,
    Bad,
}

impl Standing {
    pub fn known_good(self) -> bool {
        matches!(self, Standing::Trusted | Standing::Confirmed)
    }
}

pub fn mark(state: &Path, version: &str, kind: &str) -> PathBuf {
    state.join(format!("{version}.{kind}"))
}

pub fn presence(state: &Path, version: &str) -> PathBuf {
    state.join(format!("running-{version}"))
}

pub fn standing(state: &Path, version: &str) -> Standing {
    let there = |kind: &str| std::fs::symlink_metadata(mark(state, version, kind)).is_ok();
    if there("bad") {
        Standing::Bad
    } else if there("ok") {
        Standing::Confirmed
    } else if there("pending") {
        Standing::Pending
    } else {
        Standing::Trusted
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub version: String,
    pub folder: PathBuf,
    pub standing: Standing,
}

pub fn candidates(root: &Path) -> Vec<Candidate> {
    let state = root.join(STATE);
    let mut found: Vec<(Version, Candidate)> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let version = version_of_folder(&name)?.to_owned();
            entry.file_type().ok()?.is_dir().then_some(())?;
            let ordered = Version::parse(&version)?;
            Some((ordered, Candidate { standing: standing(&state, &version), folder: entry.path(), version }))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, candidate)| candidate).collect()
}

pub fn sync_dir(path: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        File::open(path)?.sync_all()
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        OpenOptions::new().write(true).custom_flags(0x0200_0000).open(path)?.sync_all()
    }
}

pub fn write_mark(state: &Path, version: &str, kind: &str, text: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(state)?;
    let path = mark(state, version, kind);
    let mut file = OpenOptions::new().create(true).truncate(true).write(true).open(&path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    sync_dir(state)
}

pub fn remove_mark(state: &Path, version: &str, kind: &str) -> std::io::Result<()> {
    match std::fs::remove_file(mark(state, version, kind)) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

pub fn confirm(state: &Path, version: &str) -> std::io::Result<()> {
    write_mark(state, version, "ok", "")
}

pub fn refuse(state: &Path, version: &str, reason: &str) -> std::io::Result<()> {
    std::fs::create_dir_all(state)?;
    let mut file = OpenOptions::new().create(true).append(true).open(state.join("refused.txt"))?;
    writeln!(file, "{version}\t{}", reason.replace(['\n', '\t', '\r'], " "))
}

pub fn mark_bad(state: &Path, version: &str, reason: &str) -> std::io::Result<()> {
    write_mark(state, version, "bad", reason)?;
    refuse(state, version, reason)
}

pub fn hold(state: &Path, version: &str, limit: Duration) -> Result<File, String> {
    std::fs::create_dir_all(state).map_err(|error| format!("{}: {error}", state.display()))?;
    let path = presence(state, version);
    let file = OpenOptions::new().create(true).read(true).write(true).open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let started = Instant::now();
    loop {
        match file.try_lock_shared() {
            Ok(()) => return Ok(file),
            Err(TryLockError::WouldBlock) if started.elapsed() < limit => std::thread::sleep(Duration::from_millis(50)),
            Err(TryLockError::WouldBlock) => return Err(format!("{} is locked", path.display())),
            Err(TryLockError::Error(error)) => return Err(format!("{}: {error}", path.display())),
        }
    }
}

pub fn running_versions(state: &Path) -> Vec<String> {
    let mut running = Vec::new();
    for entry in std::fs::read_dir(state).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(version) = name.strip_prefix("running-").filter(|version| valid_version(version)) else { continue };
        if in_use(&entry.path()) {
            running.push(version.to_owned());
        }
    }
    running
}

pub fn in_use(presence_file: &Path) -> bool {
    let Ok(file) = OpenOptions::new().read(true).open(presence_file) else { return false };
    match file.try_lock() {
        Ok(()) => {
            let _ = file.unlock();
            false
        }
        Err(TryLockError::WouldBlock) => true,
        Err(TryLockError::Error(_)) => false,
    }
}

pub fn wait_gone(state: &Path, version: &str, limit: Duration) -> bool {
    let started = Instant::now();
    while in_use(&presence(state, version)) {
        if started.elapsed() >= limit {
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    true
}

pub fn others_running(state: &Path) -> bool {
    !running_versions(state).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-layout-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn versions_are_found_newest_first_by_number_and_only_by_a_plain_folder_name() {
        let root = folder("order");
        for name in ["app-0.2.1", "app-0.10.0", "app-0.2.0", "app-1.0.0-rc.1", "app-1.0.0", "app-1.2", "app-0.2.1.old", "other"] {
            std::fs::create_dir_all(root.join(name)).unwrap();
        }
        std::fs::write(root.join("app-9.9.9"), "a file").unwrap();
        let found: Vec<String> = candidates(&root).into_iter().map(|candidate| candidate.version).collect();
        assert_eq!(found, ["1.0.0", "1.0.0-rc.1", "0.10.0", "0.2.1", "0.2.0"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_marker_decides_what_a_version_is_and_a_bad_mark_wins() {
        let root = folder("standing");
        let state = root.join(STATE);
        assert_eq!(standing(&state, "0.2.1"), Standing::Trusted);
        write_mark(&state, "0.2.1", "pending", "").unwrap();
        assert_eq!(standing(&state, "0.2.1"), Standing::Pending);
        confirm(&state, "0.2.1").unwrap();
        assert_eq!(standing(&state, "0.2.1"), Standing::Confirmed);
        mark_bad(&state, "0.2.1", "it did not open\nat all").unwrap();
        assert_eq!(standing(&state, "0.2.1"), Standing::Bad);
        assert_eq!(std::fs::read_to_string(state.join("refused.txt")).unwrap(), "0.2.1\tit did not open at all\n");
        assert!(Standing::Trusted.known_good() && Standing::Confirmed.known_good() && !Standing::Pending.known_good() && !Standing::Bad.known_good());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn waiting_for_a_version_to_leave_ends_when_its_last_copy_closes_and_gives_up_at_the_limit() {
        let root = folder("wait");
        let state = root.join(STATE);
        assert!(wait_gone(&state, "0.2.0", Duration::from_millis(100)));
        let held = hold(&state, "0.2.0", Duration::from_millis(200)).unwrap();
        assert!(!wait_gone(&state, "0.2.0", Duration::from_millis(150)));
        let closer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(held);
        });
        assert!(wait_gone(&state, "0.2.0", Duration::from_secs(5)));
        closer.join().unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_presence_waits_for_a_cleanup_that_holds_the_version_for_a_moment_and_gives_up_at_its_limit() {
        let root = folder("hold");
        let state = root.join(STATE);
        std::fs::create_dir_all(&state).unwrap();
        let cleanup = OpenOptions::new().create(true).read(true).write(true).open(presence(&state, "0.2.0")).unwrap();
        cleanup.try_lock().unwrap();
        assert!(hold(&state, "0.2.0", Duration::from_millis(100)).is_err(), "a version that stays held is not waited for for good");
        let release = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(200));
            drop(cleanup);
        });
        assert!(hold(&state, "0.2.0", Duration::from_secs(5)).is_ok(), "a short hold of the cleanup is waited for");
        release.join().unwrap();
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_running_copy_of_any_version_is_seen_and_a_closed_one_is_not() {
        let root = folder("presence");
        let state = root.join(STATE);
        assert!(!others_running(&state));
        let first = hold(&state, "0.2.0", Duration::from_millis(200)).unwrap();
        let second = hold(&state, "0.2.0", Duration::from_millis(200)).unwrap();
        assert_eq!(running_versions(&state), ["0.2.0"]);
        assert!(others_running(&state) && in_use(&presence(&state, "0.2.0")) && !in_use(&presence(&state, "0.2.1")));
        drop(first);
        assert!(others_running(&state), "a second copy of the same version still runs");
        drop(second);
        assert!(!others_running(&state));
        let _ = std::fs::remove_dir_all(&root);
    }
}

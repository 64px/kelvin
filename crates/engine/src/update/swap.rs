use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use super::target::{app_program, cli_program};

const EXIT_LIMIT: Duration = Duration::from_secs(60);
const RENAME_LIMIT: Duration = Duration::from_secs(90);
const SMOKE_LIMIT: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Job {
    pub root: PathBuf,
    pub staged: PathBuf,
    pub previous: PathBuf,
    pub version: String,
    pub pid: Option<u32>,
    pub relaunch: Option<Vec<String>>,
    pub marker: PathBuf,
    pub refused: PathBuf,
    pub installed: PathBuf,
    pub log: PathBuf,
    pub start_limit: Duration,
}

pub(super) fn arguments(job: &Job) -> Vec<String> {
    let path = |path: &Path| path.to_string_lossy().into_owned();
    let mut arguments: Vec<String> = [
        ("--root", path(&job.root)),
        ("--staged", path(&job.staged)),
        ("--previous", path(&job.previous)),
        ("--version", job.version.clone()),
        ("--marker", path(&job.marker)),
        ("--refused", path(&job.refused)),
        ("--installed", path(&job.installed)),
        ("--log", path(&job.log)),
        ("--start-limit", job.start_limit.as_secs().to_string()),
    ]
    .into_iter()
    .flat_map(|(flag, value)| [flag.to_owned(), value])
    .collect();
    if let Some(pid) = job.pid {
        arguments.extend(["--pid".to_owned(), pid.to_string()]);
    }
    if let Some(launch) = &job.relaunch {
        arguments.push("--relaunch".to_owned());
        for argument in launch {
            arguments.extend(["--launch-arg".to_owned(), argument.clone()]);
        }
    }
    arguments
}

pub(super) fn parse(arguments: &[String]) -> Result<Job, String> {
    let mut values = std::collections::BTreeMap::new();
    let mut relaunch = false;
    let mut launch = Vec::new();
    let mut rest = arguments.iter();
    while let Some(flag) = rest.next() {
        match flag.as_str() {
            "--relaunch" => relaunch = true,
            "--launch-arg" => launch.push(rest.next().ok_or("--launch-arg takes a value")?.clone()),
            name if name.starts_with("--") => {
                values.insert(name.to_owned(), rest.next().ok_or_else(|| format!("{name} takes a value"))?.clone());
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    let take = |name: &str| values.get(name).cloned().ok_or_else(|| format!("{name} is missing"));
    Ok(Job {
        root: take("--root")?.into(),
        staged: take("--staged")?.into(),
        previous: take("--previous")?.into(),
        version: take("--version")?,
        pid: values.get("--pid").map(|pid| pid.parse().map_err(|_| "--pid is not a number".to_owned())).transpose()?,
        relaunch: relaunch.then_some(launch),
        marker: take("--marker")?.into(),
        refused: take("--refused")?.into(),
        installed: take("--installed")?.into(),
        log: take("--log")?.into(),
        start_limit: Duration::from_secs(take("--start-limit")?.parse().map_err(|_| "--start-limit is not a number".to_owned())?),
    })
}

fn note(log: &Path, message: &str) {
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

fn wait_for_exit(pid: u32, limit: Duration) -> bool {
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

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    retry(RENAME_LIMIT, || std::fs::rename(from, to)).map_err(|error| format!("could not move {} to {}: {error}", from.display(), to.display()))
}

fn exchange(root: &Path, staged: &Path, previous: &Path) -> Result<(), String> {
    exchange_through(root, staged, previous, rename)
}

fn exchange_through(root: &Path, staged: &Path, previous: &Path, mut mv: impl FnMut(&Path, &Path) -> Result<(), String>) -> Result<(), String> {
    if !staged.exists() {
        return Err(format!("the new version is missing: {}", staged.display()));
    }
    remove(previous)?;
    mv(root, previous)?;
    if let Err(error) = mv(staged, root) {
        return Err(match mv(previous, root) {
            Ok(()) => error,
            Err(restore) => format!("{error}; and the old version could not be put back: {restore}"),
        });
    }
    Ok(())
}

fn roll_back(root: &Path, previous: &Path) -> Result<(), String> {
    let failed = super::target::sibling(root, ".", ".failed")?;
    remove(&failed)?;
    if root.exists() {
        rename(root, &failed)?;
    }
    rename(previous, root)?;
    let _ = remove(&failed);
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

pub(super) fn commit(previous: &Path, installed: &Path) {
    let _ = remove(previous);
    let _ = std::fs::remove_file(installed);
}

fn undo(job: &Job, reason: &str) {
    note(&job.log, &format!("rolling back: {reason}"));
    match roll_back(&job.root, &job.previous) {
        Ok(()) => note(&job.log, "the old version is back"),
        Err(error) => note(&job.log, &format!("the old version could not be put back: {error}")),
    }
    refuse(&job.refused, &job.version, reason);
    let _ = std::fs::remove_file(&job.installed);
    if let Some(arguments) = &job.relaunch {
        if let Err(error) = launch(&job.root, arguments) {
            note(&job.log, &format!("the old version did not start: {error}"));
        }
    }
}

fn supervise(job: &Job, arguments: &[String]) -> Result<(), String> {
    let _ = std::fs::remove_file(&job.marker);
    let mut child = launch(&job.root, arguments).map_err(|error| format!("the new version did not start: {error}"))?;
    let started = Instant::now();
    loop {
        if job.marker.exists() {
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(status)) if status.success() || job.marker.exists() => return Ok(()),
            Ok(Some(status)) => return Err(format!("the new version stopped before it opened ({status})")),
            Ok(None) if started.elapsed() >= job.start_limit => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("the new version did not open within {} seconds", job.start_limit.as_secs()));
            }
            Ok(None) => std::thread::sleep(POLL),
            Err(error) => return Err(format!("the new version cannot be watched: {error}")),
        }
    }
}

pub(super) fn run(job: &Job) -> Result<(), String> {
    note(&job.log, &format!("installing {} over {}", job.version, job.root.display()));
    if let Some(pid) = job.pid
        && !wait_for_exit(pid, EXIT_LIMIT)
    {
        note(&job.log, "Kelvin did not close; nothing was changed");
        return Err("Kelvin did not close".to_owned());
    }
    if let Err(error) = exchange(&job.root, &job.staged, &job.previous) {
        note(&job.log, &format!("nothing was changed: {error}"));
        if let Some(arguments) = &job.relaunch {
            let _ = launch(&job.root, arguments);
        }
        return Err(error);
    }
    note(&job.log, "the new version is in place");
    if let Err(reason) = smoke(&job.root) {
        undo(job, &reason);
        return Err(reason);
    }
    if let Some(stage) = job.staged.parent() {
        let _ = std::fs::remove_dir(stage);
    }
    let supervised = if job.relaunch.is_some() { "supervised" } else { "unsupervised" };
    let _ = std::fs::write(&job.installed, format!("{}\n{}\n{supervised}\n", job.version, job.previous.display()));
    if let Some(arguments) = &job.relaunch {
        if let Err(reason) = supervise(job, arguments) {
            undo(job, &reason);
            return Err(reason);
        }
        commit(&job.previous, &job.installed);
        note(&job.log, "the new version opened; the old one is deleted");
    } else {
        note(&job.log, "the new version is installed; the old one stays until it opens once");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-swap-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn version(root: &Path, text: &str) {
        std::fs::create_dir_all(root).unwrap();
        std::fs::write(root.join("VERSION"), text).unwrap();
    }

    fn read(root: &Path) -> String {
        std::fs::read_to_string(root.join("VERSION")).unwrap_or_default()
    }

    #[test]
    fn the_staged_version_takes_the_place_of_the_install_and_the_old_one_is_kept_beside_it() {
        let parent = folder("exchange");
        let (root, staged, previous) = (parent.join("Kelvin"), parent.join(".stage").join("Kelvin"), parent.join(".Kelvin.previous"));
        version(&root, "old");
        version(&staged, "new");
        version(&previous, "leftover of an earlier update");
        exchange(&root, &staged, &previous).unwrap();
        assert_eq!((read(&root), read(&previous), staged.exists()), ("new".to_owned(), "old".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_missing_new_version_leaves_the_install_as_it_was() {
        let parent = folder("missing");
        let (root, staged, previous) = (parent.join("Kelvin"), parent.join(".stage").join("Kelvin"), parent.join(".Kelvin.previous"));
        version(&root, "old");
        assert!(exchange(&root, &staged, &previous).unwrap_err().contains("missing"));
        assert_eq!((read(&root), previous.exists()), ("old".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_swap_that_fails_after_the_old_version_moved_aside_puts_it_back() {
        let parent = folder("half");
        let (root, staged, previous) = (parent.join("Kelvin"), parent.join(".stage").join("Kelvin"), parent.join(".Kelvin.previous"));
        version(&root, "old");
        version(&staged, "new");
        let refused = exchange_through(&root, &staged, &previous, |from, to| if from == staged && to == root { Err("the disk said no".to_owned()) } else { rename(from, to) });
        assert_eq!(refused.unwrap_err(), "the disk said no");
        assert_eq!((read(&root), read(&staged), previous.exists()), ("old".to_owned(), "new".to_owned(), false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn rolling_back_restores_the_old_version_and_drops_the_failed_one() {
        let parent = folder("rollback");
        let (root, previous) = (parent.join("Kelvin"), parent.join(".Kelvin.previous"));
        version(&root, "new, broken");
        version(&previous, "old");
        roll_back(&root, &previous).unwrap();
        assert_eq!((read(&root), previous.exists(), parent.join(".Kelvin.failed").exists()), ("old".to_owned(), false, false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn the_helper_reads_back_exactly_the_job_it_was_given() {
        let job = Job {
            root: "/a/Kelvin".into(),
            staged: "/a/.s/Kelvin".into(),
            previous: "/a/.Kelvin.previous".into(),
            version: "0.3.0".to_owned(),
            pid: Some(4242),
            relaunch: Some(vec!["--flag".to_owned(), "/my projects/board.kicad_pro".to_owned()]),
            marker: "/c/started".into(),
            refused: "/c/refused.txt".into(),
            installed: "/c/installed.txt".into(),
            log: "/c/helper.log".into(),
            start_limit: Duration::from_secs(90),
        };
        assert_eq!(parse(&arguments(&job)).unwrap(), job);
        let quiet = Job { pid: None, relaunch: None, ..job };
        assert_eq!(parse(&arguments(&quiet)).unwrap(), quiet);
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
    fn program(root: &Path, which: &str, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        let path = if which == "cli" { cli_program(root) } else { app_program(root) };
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    #[cfg(unix)]
    struct Install {
        parent: PathBuf,
        job: Job,
    }

    #[cfg(unix)]
    fn install(name: &str, new_cli: &str, new_app: &str, relaunch: bool) -> Install {
        let parent = folder(name);
        let (root, staged) = (parent.join("Kelvin"), parent.join(".Kelvin-update").join("Kelvin"));
        let (marker, old_started) = (parent.join("started"), parent.join("old-started"));
        program(&root, "cli", "exit 0");
        program(&root, "app", &format!("touch '{}'", old_started.display()));
        std::fs::write(root.join("VERSION"), "old").unwrap();
        program(&staged, "cli", new_cli);
        program(&staged, "app", &new_app.replace("MARKER", &marker.display().to_string()));
        std::fs::write(staged.join("VERSION"), "new").unwrap();
        let job = Job {
            root,
            staged,
            previous: parent.join(".Kelvin.previous"),
            version: "9.9.9".to_owned(),
            pid: None,
            relaunch: relaunch.then(Vec::new),
            marker,
            refused: parent.join("refused.txt"),
            installed: parent.join("installed.txt"),
            log: parent.join("helper.log"),
            start_limit: Duration::from_secs(3),
        };
        Install { parent, job }
    }

    #[cfg(unix)]
    fn wait_for(path: &Path) -> bool {
        let started = Instant::now();
        while !path.exists() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        path.exists()
    }

    #[cfg(unix)]
    #[test]
    fn a_new_version_that_runs_and_opens_replaces_the_old_one_and_the_old_one_is_deleted() {
        let Install { parent, job } = install("opens", "exit 0", "touch 'MARKER'", true);
        run(&job).unwrap();
        assert_eq!((read(&job.root), job.previous.exists(), job.installed.exists(), job.refused.exists()), ("new".to_owned(), false, false, false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    #[test]
    fn a_new_version_that_does_not_even_answer_is_rolled_back_and_its_number_is_refused() {
        let Install { parent, job } = install("silent", "exit 3", "touch 'MARKER'", false);
        let error = run(&job).unwrap_err();
        assert!(error.contains("stopped at once"), "{error}");
        assert_eq!((read(&job.root), job.previous.exists(), job.installed.exists()), ("old".to_owned(), false, false));
        assert!(std::fs::read_to_string(&job.refused).unwrap().starts_with("9.9.9\t"));
        assert!(!parent.join("old-started").exists(), "a plain quit does not start Kelvin again");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    #[test]
    fn a_new_version_that_stops_before_it_opens_is_rolled_back_and_the_old_one_is_started_again() {
        let Install { parent, job } = install("crashes", "exit 0", "exit 9", true);
        let error = run(&job).unwrap_err();
        assert!(error.contains("stopped before it opened"), "{error}");
        assert_eq!((read(&job.root), job.previous.exists()), ("old".to_owned(), false));
        assert!(wait_for(&parent.join("old-started")), "the old version is started again");
        assert!(std::fs::read_to_string(&job.refused).unwrap().starts_with("9.9.9\t"));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    #[test]
    fn a_new_version_that_never_opens_is_given_up_after_the_limit() {
        let Install { parent, mut job } = install("hangs", "exit 0", "sleep 20", true);
        job.start_limit = Duration::from_secs(1);
        let started = Instant::now();
        let error = run(&job).unwrap_err();
        assert!(error.contains("did not open within 1 seconds"), "{error}");
        assert!(started.elapsed() < Duration::from_secs(10));
        assert_eq!(read(&job.root), "old");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(unix)]
    #[test]
    fn a_plain_quit_installs_without_starting_anything_and_keeps_the_old_version_until_the_new_one_opened() {
        let Install { parent, job } = install("quiet", "exit 0", "touch 'MARKER'", false);
        run(&job).unwrap();
        assert_eq!((read(&job.root), read(&job.previous)), ("new".to_owned(), "old".to_owned()));
        assert!(std::fs::read_to_string(&job.installed).unwrap().ends_with("unsupervised\n"));
        assert!(!job.marker.exists() && !parent.join("old-started").exists());
        let _ = std::fs::remove_dir_all(&parent);
    }
}

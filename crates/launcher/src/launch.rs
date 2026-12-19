use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use crate::layout::{self, AFTER_VARIABLE, Candidate, LAUNCH_VARIABLE, STATE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Gui,
    Cli,
}

pub struct Limits {
    pub confirm: Duration,
}

pub const LIMITS: Limits = Limits { confirm: Duration::from_secs(120) };

const POLL: Duration = Duration::from_millis(100);
const WAIT: Duration = Duration::from_secs(30);

fn program(folder: &Path, role: Role) -> PathBuf {
    folder.join("bin").join(layout::program_name(if role == Role::Gui { "kelvin-app" } else { "kelvin" }))
}

fn spawn(folder: &Path, role: Role, args: &[OsString], watch: Option<&str>) -> std::io::Result<Child> {
    let mut command = Command::new(program(folder, role));
    command.args(args).env_remove(LAUNCH_VARIABLE).env_remove(AFTER_VARIABLE);
    if let Some(version) = watch {
        command.env(LAUNCH_VARIABLE, version);
    }
    if role == Role::Gui {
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
    }
    command.spawn()
}

enum Watched {
    Confirmed,
    Alive,
    Handoff,
    Failed(String),
}

fn supervise(state: &Path, version: &str, mut child: Child, limit: Duration) -> Watched {
    let started = Instant::now();
    loop {
        if layout::mark(state, version, "ok").exists() {
            return Watched::Confirmed;
        }
        match child.try_wait() {
            Ok(Some(_)) if layout::mark(state, version, "ok").exists() => return Watched::Confirmed,
            Ok(Some(_)) if layout::others_running(state) => return Watched::Handoff,
            Ok(Some(status)) => return Watched::Failed(format!("it stopped before it opened a window ({status})")),
            Ok(None) if started.elapsed() >= limit => return Watched::Alive,
            Ok(None) => std::thread::sleep(POLL),
            Err(error) => return Watched::Failed(format!("it cannot be watched: {error}")),
        }
    }
}

fn run_gui(state: &Path, all: &[Candidate], args: &[OsString], limits: &Limits) -> Result<i32, String> {
    let mut last = None;
    for (index, candidate) in all.iter().enumerate() {
        if candidate.standing == layout::Standing::Bad {
            continue;
        }
        if candidate.standing.known_good() {
            spawn(&candidate.folder, Role::Gui, args, None).map_err(|error| format!("Kelvin {} did not start: {error}", candidate.version))?;
            return Ok(0);
        }
        let watched = match spawn(&candidate.folder, Role::Gui, args, Some(&candidate.version)) {
            Ok(child) => supervise(state, &candidate.version, child, limits.confirm),
            Err(error) => Watched::Failed(format!("it cannot be started: {error}")),
        };
        match watched {
            Watched::Confirmed | Watched::Alive | Watched::Handoff => return Ok(0),
            Watched::Failed(reason) => {
                let reason = format!("Kelvin {} did not open: {reason}", candidate.version);
                if !all[index + 1..].iter().any(|older| older.standing.known_good()) {
                    return Err(reason);
                }
                if let Err(error) = layout::mark_bad(state, &candidate.version, &reason) {
                    return Err(format!("{reason}; and that could not be recorded: {error}"));
                }
                last = Some(reason);
            }
        }
    }
    Err(last.unwrap_or_else(|| "no version of Kelvin can be started".to_owned()))
}

fn run_cli(state: &Path, all: &[Candidate], args: &[OsString]) -> Result<i32, String> {
    let chosen = all.iter().find(|candidate| candidate.standing.known_good()).or_else(|| all.iter().find(|candidate| candidate.standing != layout::Standing::Bad));
    let candidate = chosen.ok_or("no version of Kelvin can be started")?;
    let _present = layout::hold(state, &candidate.version, Duration::from_secs(2));
    let mut child = spawn(&candidate.folder, Role::Cli, args, None).map_err(|error| format!("Kelvin {} did not start: {error}", candidate.version))?;
    let status = child.wait().map_err(|error| error.to_string())?;
    Ok(status.code().unwrap_or(1))
}

pub fn start(root: &Path, role: Role, args: &[OsString], limits: &Limits) -> Result<i32, String> {
    let all = layout::candidates(root);
    if all.is_empty() {
        return Err(format!("no version of Kelvin was found in {}", root.display()));
    }
    match role {
        Role::Gui => run_gui(&root.join(STATE), &all, args, limits),
        Role::Cli => run_cli(&root.join(STATE), &all, args),
    }
}

pub fn note(root: &Path, message: &str) {
    let state = root.join(STATE);
    if std::fs::create_dir_all(&state).is_err() {
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(state.join("launcher.log")) {
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs());
        let _ = writeln!(file, "{at} {message}");
    }
}

pub fn run(role: Role, show: impl Fn(&str)) -> i32 {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let exe = std::env::current_exe().map_err(|error| error.to_string());
    let outcome = exe.and_then(|exe| {
        let root = exe.parent().ok_or("the launcher has no folder")?.to_path_buf();
        if let Some(version) = std::env::var(AFTER_VARIABLE).ok().filter(|version| crate::version::valid_version(version)) {
            layout::wait_gone(&root.join(STATE), &version, WAIT);
        }
        start(&root, role, &args, &LIMITS).inspect_err(|message| note(&root, message))
    });
    match outcome {
        Ok(code) => code,
        Err(message) => {
            eprintln!("kelvin: {message}");
            show(&message);
            1
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::layout::{Standing, confirm, hold, standing, write_mark};
    use std::os::unix::fs::PermissionsExt;

    const QUICK: Limits = Limits { confirm: Duration::from_millis(600) };

    struct Setup {
        root: PathBuf,
        report: PathBuf,
    }

    fn setup(name: &str) -> Setup {
        let root = std::env::temp_dir().join(format!("kelvin-launch-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join(STATE)).unwrap();
        let report = root.join("report");
        Setup { root, report }
    }

    fn script(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, format!("#!/bin/sh\n{text}\n")).unwrap();
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    impl Setup {
        fn version(&self, version: &str, marker: Option<&str>, gui: &str, cli: &str) {
            let folder = self.root.join(layout::app_folder_name(version));
            script(&folder.join("bin").join("kelvin-app"), gui);
            script(&folder.join("bin").join("kelvin"), cli);
            if let Some(marker) = marker {
                write_mark(&self.root.join(STATE), version, marker, "").unwrap();
            }
        }

        fn started(&self) -> String {
            let started = Instant::now();
            while !self.report.exists() && started.elapsed() < Duration::from_secs(5) {
                std::thread::sleep(Duration::from_millis(20));
            }
            std::thread::sleep(Duration::from_millis(100));
            std::fs::read_to_string(&self.report).unwrap_or_default()
        }

        fn records(&self, version: &str) -> String {
            format!("echo \"{version} watch=$KELVIN_UPDATE_LAUNCH args=$*\" >> '{}'", self.report.display())
        }
    }

    #[test]
    fn a_version_that_was_never_installed_by_an_update_starts_at_once_with_the_arguments_and_without_a_watch() {
        let setup = setup("trusted");
        setup.version("0.2.1", None, &setup.records("0.2.1"), "exit 0");
        setup.version("0.2.0", None, &setup.records("0.2.0"), "exit 0");
        let code = start(&setup.root, Role::Gui, &["a b".into(), "c".into()], &QUICK).unwrap();
        assert_eq!((code, setup.started()), (0, "0.2.1 watch= args=a b c\n".to_owned()));
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_version_that_the_launcher_starts_never_inherits_the_watch_or_the_wait_of_the_start_that_made_the_launcher() {
        let setup = setup("inherit");
        let echo = format!("echo \"watch=$KELVIN_UPDATE_LAUNCH after=$KELVIN_UPDATE_AFTER\" >> '{}'", setup.report.display());
        setup.version("0.2.1", None, &echo, "exit 0");
        unsafe {
            std::env::set_var(LAUNCH_VARIABLE, "0.2.1");
            std::env::set_var(AFTER_VARIABLE, "0.2.0");
        }
        let code = start(&setup.root, Role::Gui, &[], &QUICK).unwrap();
        unsafe {
            std::env::remove_var(LAUNCH_VARIABLE);
            std::env::remove_var(AFTER_VARIABLE);
        }
        assert_eq!((code, setup.started()), (0, "watch= after=\n".to_owned()));
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_pending_version_is_started_under_watch_and_is_confirmed_by_the_first_frame_and_not_by_staying_alive() {
        let setup = setup("confirm");
        let state = setup.root.join(STATE);
        let ack = format!("{}; touch '{}'", setup.records("0.2.1"), layout::mark(&state, "0.2.1", "ok").display());
        setup.version("0.2.1", Some("pending"), &ack, "exit 0");
        setup.version("0.2.0", None, &setup.records("0.2.0"), "exit 0");
        assert_eq!(start(&setup.root, Role::Gui, &[], &QUICK).unwrap(), 0);
        assert_eq!((setup.started(), standing(&state, "0.2.1")), ("0.2.1 watch=0.2.1 args=\n".to_owned(), Standing::Confirmed));
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_pending_version_that_stops_before_it_confirms_is_marked_bad_and_the_one_before_it_runs() {
        let setup = setup("fallback");
        let state = setup.root.join(STATE);
        setup.version("0.2.1", Some("pending"), "exit 0", "exit 0");
        setup.version("0.2.0", None, &setup.records("0.2.0"), "exit 0");
        assert_eq!(start(&setup.root, Role::Gui, &["project".into()], &QUICK).unwrap(), 0);
        assert_eq!(setup.started(), "0.2.0 watch= args=project\n", "the old version got the arguments of the start");
        assert_eq!(standing(&state, "0.2.1"), Standing::Bad);
        assert!(std::fs::read_to_string(state.join("refused.txt")).unwrap().starts_with("0.2.1\tKelvin 0.2.1 did not open"));
        assert_eq!(layout::candidates(&setup.root).iter().map(|candidate| candidate.standing).collect::<Vec<_>>(), [Standing::Bad, Standing::Trusted]);
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_pending_version_that_hands_its_start_to_a_copy_that_is_open_is_not_marked_bad() {
        let setup = setup("handoff");
        let state = setup.root.join(STATE);
        setup.version("0.2.1", Some("pending"), "exit 0", "exit 0");
        setup.version("0.2.0", None, &setup.records("0.2.0"), "exit 0");
        let _open = hold(&state, "0.2.0", Duration::from_millis(100)).unwrap();
        assert_eq!(start(&setup.root, Role::Gui, &[], &QUICK).unwrap(), 0);
        assert_eq!((standing(&state, "0.2.1"), setup.report.exists()), (Standing::Pending, false), "it stays pending and the old version is not started a second time");
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_pending_version_with_nothing_older_to_fall_back_to_is_reported_and_stays_pending() {
        let setup = setup("alone");
        let state = setup.root.join(STATE);
        setup.version("0.2.1", Some("pending"), "exit 3", "exit 0");
        let error = start(&setup.root, Role::Gui, &[], &QUICK).unwrap_err();
        assert!(error.contains("0.2.1 did not open"), "{error}");
        assert_eq!(standing(&state, "0.2.1"), Standing::Pending, "a start that failed once does not brick the only version");
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_pending_version_that_runs_but_has_not_confirmed_is_left_running_and_stays_pending() {
        let setup = setup("slow");
        let state = setup.root.join(STATE);
        setup.version("0.2.1", Some("pending"), &format!("{}; sleep 3", setup.records("0.2.1")), "exit 0");
        setup.version("0.2.0", None, &setup.records("0.2.0"), "exit 0");
        assert_eq!(start(&setup.root, Role::Gui, &[], &QUICK).unwrap(), 0);
        assert_eq!((setup.started(), standing(&state, "0.2.1")), ("0.2.1 watch=0.2.1 args=\n".to_owned(), Standing::Pending));
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_bad_version_is_never_started_and_a_confirmed_one_needs_no_watch() {
        let setup = setup("bad");
        let state = setup.root.join(STATE);
        setup.version("0.3.0", Some("pending"), &setup.records("0.3.0"), "exit 0");
        layout::mark_bad(&state, "0.3.0", "no").unwrap();
        setup.version("0.2.1", None, &setup.records("0.2.1"), "exit 0");
        confirm(&state, "0.2.1").unwrap();
        assert_eq!(start(&setup.root, Role::Gui, &[], &QUICK).unwrap(), 0);
        assert_eq!(setup.started(), "0.2.1 watch= args=\n");
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn the_command_line_launcher_runs_the_newest_known_good_version_waits_and_returns_its_exit_code() {
        let setup = setup("cli");
        setup.version("0.2.1", Some("pending"), "exit 0", "exit 9");
        setup.version("0.2.0", None, "exit 0", "echo \"$*\" > \"$0.args\"; exit 4");
        let code = start(&setup.root, Role::Cli, &["version".into(), "--json".into()], &QUICK).unwrap();
        assert_eq!(code, 4);
        let args = std::fs::read_to_string(setup.root.join("app-0.2.0/bin/kelvin.args")).unwrap();
        assert_eq!(args, "version --json\n");
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_folder_without_any_version_says_so() {
        let setup = setup("empty");
        assert!(start(&setup.root, Role::Gui, &[], &QUICK).unwrap_err().contains("no version of Kelvin"));
        let _ = std::fs::remove_dir_all(&setup.root);
    }

    #[test]
    fn a_command_line_run_holds_the_presence_of_its_version_while_it_runs_so_that_no_cleanup_takes_the_folder_from_under_it() {
        let setup = setup("cli-presence");
        let release = setup.root.join("release");
        setup.version("0.2.1", None, "exit 0", &format!("touch '{}'; while [ ! -e '{}' ]; do sleep 0.05; done", setup.report.display(), release.display()));
        let (root, state) = (setup.root.clone(), setup.root.join(STATE));
        let runner = std::thread::spawn(move || start(&root, Role::Cli, &[], &QUICK));
        setup.started();
        assert!(layout::in_use(&layout::presence(&state, "0.2.1")), "the version is in use while its command runs");
        std::fs::write(&release, b"").unwrap();
        assert_eq!(runner.join().unwrap().unwrap(), 0);
        assert!(!layout::in_use(&layout::presence(&state, "0.2.1")), "and is free when the command ends");
        let _ = std::fs::remove_dir_all(&setup.root);
    }
}

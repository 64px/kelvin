#![cfg(not(target_os = "macos"))]

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn install(root: &Path) -> PathBuf {
    let launcher = |name: &str| root.join(if cfg!(windows) { format!("{name}.exe") } else { name.to_owned() });
    let unit = root.join(format!("app-{VERSION}"));
    std::fs::create_dir_all(unit.join("bin")).expect("the install folder is made");
    std::fs::create_dir_all(root.join("state")).expect("the state folder is made");
    std::fs::write(launcher(if cfg!(windows) { "Kelvin" } else { "kelvin" }), b"launcher").expect("the launcher is written");
    std::fs::write(launcher("kelvin-cli"), b"cli launcher").expect("the command line launcher is written");
    std::fs::write(unit.join("VERSION"), format!("{VERSION}\n")).expect("VERSION is written");
    std::fs::write(unit.join("KELVIN-PACKAGE"), "dev.kelvin.Kelvin\n").expect("the package marker is written");
    std::fs::write(unit.join("KELVIN-FILES"), "kelvin-files 2\n").expect("the file list is written");
    let program = unit.join("bin").join(if cfg!(windows) { "kelvin-app.exe" } else { "kelvin-app" });
    std::fs::copy(env!("CARGO_BIN_EXE_kelvin-app"), &program).expect("the app is copied into the install folder");
    std::fs::copy(&program, unit.join("bin").join(if cfg!(windows) { "kelvin.exe" } else { "kelvin" })).expect("the command line program is written");
    program
}

fn mark(root: &Path, kind: &str) -> PathBuf {
    root.join("state").join("marks").join(format!("{VERSION}.{kind}"))
}

#[test]
#[ignore = "interactive: opens the app's window on the desktop of whoever runs it"]
fn a_desktop_start_that_the_launcher_watches_writes_its_window_mark_and_is_confirmed_by_the_first_frame_of_its_window() {
    let base = std::env::temp_dir().join(format!("kelvin-desktop-ack-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let root = base.join("Kelvin");
    let program = install(&root);
    let own = base.join("own");
    std::fs::create_dir_all(&own).expect("the settings folder is made");
    let mut command = Command::new(&program);
    for name in ["APPDATA", "LOCALAPPDATA", "HOME", "USERPROFILE", "XDG_CONFIG_HOME", "XDG_CACHE_HOME", "XDG_DATA_HOME", "KICAD_CONFIG_HOME", "KICAD_CACHE_HOME"] {
        command.env(name, &own);
    }
    command.env("KELVIN_CACHE_DIR", base.join("cache")).env("KELVIN_OFFLINE", "1").env("KELVIN_UPDATE_LAUNCH", VERSION).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    let mut child = command.spawn().expect("the app starts");
    let started = Instant::now();
    while !mark(&root, "ok").exists() && started.elapsed() < Duration::from_secs(90) && child.try_wait().expect("the app is watched").is_none() {
        std::thread::sleep(Duration::from_millis(100));
    }
    let confirmed = mark(&root, "ok").exists();
    let windowed = mark(&root, "window").exists();
    let ended = child.try_wait().expect("the app is watched");
    let _ = child.kill();
    let _ = child.wait();
    let _ = std::fs::remove_dir_all(&base);
    assert!(windowed, "a start for a window says so before it draws");
    assert!(confirmed, "the first frame of the window confirms the version (the app ended with {ended:?})");
}

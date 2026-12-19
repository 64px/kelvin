use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_RETURN};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, SetForegroundWindow, WM_CLOSE};
use windows::core::BOOL;

const DEFAULT_APP: &str = "C:/kelvin-build/interactive-bin/kelvin-app.exe";
const DEFAULT_CONFIG: &str = "C:/kelvin-build/kicad-config";

struct Search {
    process: u32,
    window: Option<HWND>,
}

unsafe extern "system" fn first_visible(window: HWND, parameter: LPARAM) -> BOOL {
    let search = unsafe { &mut *(parameter.0 as *mut Search) };
    let mut process = 0;
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    if process == search.process && unsafe { IsWindowVisible(window) }.as_bool() {
        search.window = Some(window);
        return BOOL(0);
    }
    BOOL(1)
}

fn window_of(process: u32) -> Option<HWND> {
    let mut search = Search { process, window: None };
    let _ = unsafe { EnumWindows(Some(first_visible), LPARAM(&mut search as *mut Search as isize)) };
    search.window
}

fn key(code: VIRTUAL_KEY, unit: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: code, wScan: unit, dwFlags: flags, time: 0, dwExtraInfo: 0 } } }
}

fn send(inputs: &[INPUT]) {
    unsafe { SendInput(inputs, std::mem::size_of::<INPUT>() as i32) };
}

fn tap(code: VIRTUAL_KEY) {
    send(&[key(code, 0, KEYBD_EVENT_FLAGS(0)), key(code, 0, KEYEVENTF_KEYUP)]);
}

fn type_text(text: &str) {
    for unit in text.encode_utf16() {
        send(&[key(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE), key(VIRTUAL_KEY(0), unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP)]);
        std::thread::sleep(Duration::from_millis(30));
    }
}

fn board_files(project: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(project).unwrap().flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "kicad_pcb" || extension == "kicad_sch")).map(|path| (path.clone(), std::fs::read(&path).unwrap())).collect();
    files.sort();
    files
}

#[test]
#[ignore = "interactive: opens kelvin-app on the desktop of the user, starts the tour from the command palette, then closes the window; run C:/kelvin-build/run-interactive-tests.cmd one interactive_closing_the_window_during_the_tour; KELVIN_TOUR_APP names the program, KELVIN_TOUR_CONFIG the settings folder that is copied"]
fn interactive_closing_the_window_during_the_tour_ends_the_program_and_changes_no_board_or_schematic_file() {
    let program = PathBuf::from(std::env::var("KELVIN_TOUR_APP").unwrap_or_else(|_| DEFAULT_APP.to_owned()));
    let config = PathBuf::from(std::env::var("KELVIN_TOUR_CONFIG").unwrap_or_else(|_| DEFAULT_CONFIG.to_owned()));
    let scratch = crate::test_ref::scratch("tour-window");
    let demo = PathBuf::from(std::env::var("KELVIN_REF").expect("KELVIN_REF is set")).join("kicad").join("demos").join("pic_programmer");
    crate::test_ref::copy_dir(&demo, &scratch.join("pic_programmer"));
    crate::test_ref::copy_dir(&config, &scratch.join("config"));
    let project = scratch.join("pic_programmer");
    let before = board_files(&project);
    let mut child = Command::new(&program).arg(project.join("pic_programmer.kicad_pro")).env("KICAD_CONFIG_HOME", scratch.join("config")).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().expect("kelvin-app starts");
    let started = Instant::now();
    let mut window = None;
    while window.is_none() && started.elapsed() < Duration::from_secs(60) && child.try_wait().unwrap().is_none() {
        window = window_of(child.id());
        std::thread::sleep(Duration::from_millis(250));
    }
    let outcome = window.map(|window| {
        std::thread::sleep(Duration::from_secs(5));
        let _ = unsafe { SetForegroundWindow(window) };
        std::thread::sleep(Duration::from_millis(500));
        send(&[key(VK_CONTROL, 0, KEYBD_EVENT_FLAGS(0)), key(VIRTUAL_KEY(u16::from(b'K')), 0, KEYBD_EVENT_FLAGS(0)), key(VIRTUAL_KEY(u16::from(b'K')), 0, KEYEVENTF_KEYUP), key(VK_CONTROL, 0, KEYEVENTF_KEYUP)]);
        std::thread::sleep(Duration::from_secs(1));
        type_text("take the tour");
        std::thread::sleep(Duration::from_secs(1));
        tap(VK_RETURN);
        std::thread::sleep(Duration::from_secs(10));
        let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        let closing = Instant::now();
        loop {
            if let Some(status) = child.try_wait().unwrap() {
                return Some(status);
            }
            if closing.elapsed() > Duration::from_secs(20) {
                return None;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    });
    let _ = child.kill();
    let _ = child.wait();
    let after = board_files(&project);
    let _ = std::fs::remove_dir_all(&scratch);
    let status = outcome.expect("kelvin-app opened a window within 60 s").expect("the program ended within 20 s of the close request");
    println!("interactive: the program ended with {status:?}");
    assert!(status.success(), "the program ended cleanly: {status:?}");
    assert_eq!(after, before, "no board or schematic file changed");
}

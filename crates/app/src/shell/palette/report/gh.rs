use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::shell::agentbar::agents::find_program;

pub const STATUS_WAIT: Duration = Duration::from_secs(8);
pub const CREATE_WAIT: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Gh {
    Ready(PathBuf),
    LoggedOut,
    Missing,
}

struct Ran {
    ok: bool,
    out: String,
    err: String,
}

fn run(program: &Path, args: &[&OsStr], wait: Duration) -> Result<Ran, String> {
    let mut command = Command::new(program);
    command.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).env("GH_PROMPT_DISABLED", "1").env("NO_COLOR", "1");
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let mut child = command.spawn().map_err(|error| format!("gh did not start: {error}"))?;
    fn drain(stream: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<String> {
        std::thread::spawn(move || {
            let mut text = String::new();
            match stream {
                Some(mut stream) => stream.read_to_string(&mut text).map_or_else(|error| format!("unreadable: {error}"), |_| text),
                None => text,
            }
        })
    }
    let (out, err) = (drain(child.stdout.take()), drain(child.stderr.take()));
    let started = Instant::now();
    let status = loop {
        match child.try_wait().map_err(|error| error.to_string())? {
            Some(status) => break status,
            None if started.elapsed() >= wait => {
                let stopped = child.kill().and_then(|()| child.wait());
                return Err(match stopped {
                    Ok(_) => format!("gh did not answer within {wait:?} and was stopped"),
                    Err(error) => format!("gh did not answer within {wait:?} and could not be stopped: {error}"),
                });
            }
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    };
    Ok(Ran { ok: status.success(), out: out.join().map_err(|_| "gh output was lost".to_owned())?, err: err.join().map_err(|_| "gh output was lost".to_owned())? })
}

pub fn status(dirs: &[PathBuf]) -> Gh {
    let Some(program) = find_program("gh", dirs) else { return Gh::Missing };
    match run(&program, &[OsStr::new("auth"), OsStr::new("status")], STATUS_WAIT) {
        Ok(ran) if ran.ok => Gh::Ready(program),
        _ => Gh::LoggedOut,
    }
}

pub fn create_issue(program: &Path, repo: &str, title: &str, body: &str, wait: Duration) -> Result<String, String> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let file = std::env::temp_dir().join(format!("kelvin-report-{}-{nanos}.md", std::process::id()));
    std::fs::write(&file, body).map_err(|error| format!("the report could not be written to {}: {error}", file.display()))?;
    let ran = run(program, &[OsStr::new("issue"), OsStr::new("create"), OsStr::new("--repo"), OsStr::new(repo), OsStr::new("--title"), OsStr::new(title), OsStr::new("--body-file"), file.as_os_str()], wait);
    if let Err(error) = std::fs::remove_file(&file) {
        eprintln!("kelvin: the report file {} was not removed: {error}", file.display());
    }
    let ran = ran?;
    let url = ran.out.lines().rev().map(str::trim).find(|line| line.starts_with("https://"));
    match url {
        Some(url) if ran.ok => Ok(url.to_owned()),
        _ => {
            let said = if ran.err.trim().is_empty() { ran.out.trim() } else { ran.err.trim() };
            Err(if said.is_empty() { "gh did not say why".to_owned() } else { said.lines().take(4).collect::<Vec<_>>().join(" ") })
        }
    }
}

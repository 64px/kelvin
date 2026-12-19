use std::ffi::OsStr;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

use super::draft::issue_number_url;
use crate::shell::agentbar::agents::find_program;

pub const LOGIN_WAIT: Duration = Duration::from_secs(20);
pub const CREATE_WAIT: Duration = Duration::from_secs(60);
const HOST: &str = "github.com";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Filed(String),
    Rejected(String),
    Unknown(String),
}

enum Stop {
    NotStarted(String),
    TimedOut(Duration),
    Cancelled,
}

struct Ran {
    ok: bool,
    out: String,
    err: String,
}

pub fn native(path: &Path, windows: bool) -> bool {
    !windows || path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("exe"))
}

pub fn find(dirs: &[PathBuf], windows: bool) -> Option<PathBuf> {
    find_program("gh", dirs).filter(|path| native(path, windows))
}

fn run(program: &Path, args: &[&OsStr], stdin: Option<&str>, cancel: &AtomicBool, wait: Duration) -> Result<Ran, Stop> {
    let started = Instant::now();
    let mut command = Command::new(program);
    command.args(args).stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() }).stdout(Stdio::piped()).stderr(Stdio::piped()).env("GH_PROMPT_DISABLED", "1").env("NO_COLOR", "1");
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
    let mut child = command.spawn().map_err(|error| Stop::NotStarted(format!("gh did not start: {error}")))?;
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        let text = text.to_owned();
        std::thread::spawn(move || {
            if pipe.write_all(text.as_bytes()).is_err() {
                eprintln!("kelvin: gh closed its input before the report was written");
            }
        });
    }
    let (send, receive) = channel();
    for (index, stream) in [child.stdout.take().map(|pipe| Box::new(pipe) as Box<dyn Read + Send>), child.stderr.take().map(|pipe| Box::new(pipe) as Box<dyn Read + Send>)].into_iter().enumerate() {
        let send = send.clone();
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut stream) = stream {
                if let Err(error) = stream.read_to_string(&mut text) {
                    text = format!("unreadable: {error}");
                }
            }
            if send.send((index, text)).is_err() {
                eprintln!("kelvin: gh output arrived after the report stopped waiting");
            }
        });
    }
    let stop = |child: &mut std::process::Child, why: Stop| {
        if let Err(error) = child.kill().and_then(|()| child.wait()) {
            eprintln!("kelvin: gh could not be stopped: {error}");
        }
        why
    };
    let status = loop {
        match child.try_wait().map_err(|error| Stop::NotStarted(error.to_string()))? {
            Some(status) => break status,
            None if cancel.load(Ordering::SeqCst) => return Err(stop(&mut child, Stop::Cancelled)),
            None if started.elapsed() >= wait => return Err(stop(&mut child, Stop::TimedOut(wait))),
            None => std::thread::sleep(Duration::from_millis(20)),
        }
    };
    let mut got: [String; 2] = Default::default();
    for _ in 0..2 {
        let left = wait.saturating_sub(started.elapsed());
        match receive.recv_timeout(left) {
            Ok((index, text)) => got[index] = text,
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => return Err(Stop::TimedOut(wait)),
        }
    }
    let [out, err] = got;
    Ok(Ran { ok: status.success(), out, err })
}

fn said(ran: &Ran) -> String {
    let words = if ran.err.trim().is_empty() { ran.out.trim() } else { ran.err.trim() };
    if words.is_empty() { "gh did not say why".to_owned() } else { words.lines().take(4).collect::<Vec<_>>().join(" ") }
}

pub fn login(program: &Path, cancel: &AtomicBool, wait: Duration) -> Result<String, String> {
    let args = ["api", "--hostname", HOST, "user", "--jq", ".login"].map(OsStr::new);
    match run(program, &args, None, cancel, wait) {
        Ok(ran) if ran.ok => {
            let login = ran.out.trim().to_owned();
            if !login.is_empty() && login.len() <= 39 && login.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                Ok(login)
            } else {
                Err("gh did not name the account that is signed in to github.com".to_owned())
            }
        }
        Ok(ran) => Err(said(&ran)),
        Err(Stop::NotStarted(why)) => Err(why),
        Err(Stop::TimedOut(wait)) => Err(format!("gh did not answer within {wait:?}")),
        Err(Stop::Cancelled) => Err("stopped".to_owned()),
    }
}

pub fn create_issue(program: &Path, repo: &str, title: &str, body: &str, cancel: &AtomicBool, wait: Duration) -> Outcome {
    let args = [OsStr::new("issue"), OsStr::new("create"), OsStr::new("--repo"), OsStr::new(repo), OsStr::new("--title"), OsStr::new(title), OsStr::new("--body-file"), OsStr::new("-")];
    match run(program, &args, Some(body), cancel, wait) {
        Err(Stop::NotStarted(why)) => Outcome::Rejected(why),
        Err(Stop::TimedOut(wait)) => Outcome::Unknown(format!("gh did not answer within {wait:?} and was stopped")),
        Err(Stop::Cancelled) => Outcome::Unknown("you stopped gh while it was filing".to_owned()),
        Ok(ran) if !ran.ok => Outcome::Rejected(said(&ran)),
        Ok(ran) => match ran.out.lines().rev().map(str::trim).find(|line| issue_number_url(line, repo)) {
            Some(url) => Outcome::Filed(url.to_owned()),
            None => Outcome::Unknown("gh finished without an issue address for this repository".to_owned()),
        },
    }
}

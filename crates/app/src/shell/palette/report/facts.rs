use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

use kelvin_engine::pcb::board::Board;
use kelvin_engine::pcb::track::BoardTrack;

use crate::shell::feedback::{DocId, Problem};

const SECRET_STARTS: [&str; 10] = ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_", "glpat-", "sk-", "xox", "AKIA"];
const SECRET_NAMES: [&str; 7] = ["token", "key", "secret", "password", "passwd", "auth", "credential"];
const RUN_BREAKS: &str = "()[]<>\"',;";
const NOTE_CHARS: usize = 200;

#[derive(Clone, Debug, Default)]
pub struct Identity {
    homes: Vec<String>,
    user: Option<String>,
}

impl Identity {
    pub fn of_this_computer() -> Identity {
        let var = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        let homes = ["HOME", "USERPROFILE"].iter().filter_map(|name| var(name)).collect::<Vec<_>>();
        let user = ["USER", "USERNAME", "LOGNAME"].iter().find_map(|name| var(name));
        Identity::new(homes, user)
    }

    pub fn new(homes: Vec<String>, user: Option<String>) -> Identity {
        let mut spelled = Vec::new();
        for home in homes.iter().map(|home| home.trim_end_matches(['/', '\\'])).filter(|home| home.len() > 1) {
            for variant in [home.to_owned(), home.replace('\\', "/"), home.replace('/', "\\")] {
                if !spelled.contains(&variant) {
                    spelled.push(variant);
                }
            }
        }
        spelled.sort_by_key(|home| std::cmp::Reverse(home.len()));
        Identity { homes: spelled, user: user.filter(|user| !user.is_empty()) }
    }

    pub fn redact(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for home in &self.homes {
            text = replace_ignoring_case(&text, home, "~");
        }
        if let Some(user) = &self.user {
            text = replace_word(&text, user, "<user>");
        }
        scrub_secrets(&text)
    }
}

fn replace_ignoring_case(text: &str, needle: &str, with: &str) -> String {
    let (haystack, needle) = (text.to_ascii_lowercase(), needle.to_ascii_lowercase());
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    while let Some(found) = haystack[from..].find(&needle) {
        out.push_str(&text[from..from + found]);
        out.push_str(with);
        from += found + needle.len();
    }
    out.push_str(&text[from..]);
    out
}

fn replace_word(text: &str, word: &str, with: &str) -> String {
    let (haystack, word) = (text.to_ascii_lowercase(), word.to_ascii_lowercase());
    let joins = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    while let Some(found) = haystack[from..].find(&word) {
        let (start, end) = (from + found, from + found + word.len());
        let alone = !text[..start].chars().next_back().is_some_and(joins) && !text[end..].chars().next().is_some_and(joins);
        out.push_str(&text[from..start]);
        out.push_str(if alone { with } else { &text[start..end] });
        from = end;
    }
    out.push_str(&text[from..]);
    out
}

fn is_uuid(run: &str) -> bool {
    let parts: Vec<&str> = run.split('-').collect();
    parts.len() == 5 && parts.iter().zip([8, 4, 4, 4, 12]).all(|(part, len)| part.len() == len && part.chars().all(|c| c.is_ascii_hexdigit()))
}

fn path_run(run: &str) -> Option<String> {
    if run.starts_with("\\\\") && run.len() > 2 {
        return Some("<network path>".to_owned());
    }
    let bytes = run.as_bytes();
    let drive = bytes.len() > 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && (bytes[2] == b'\\' || bytes[2] == b'/');
    let rooted = bytes.len() > 2 && bytes[0] == b'/' && bytes[1].is_ascii_alphanumeric() && run[1..].contains('/');
    if !drive && !rooted {
        return None;
    }
    let slashed = run.replace('\\', "/");
    let below_root = if drive { &slashed[3..] } else { &slashed[1..] };
    let mut parts = below_root.splitn(3, '/');
    let first = parts.next().unwrap_or_default().to_ascii_lowercase();
    let (user, rest) = (parts.next(), parts.next());
    if (first == "users" || first == "home") && user.is_some() {
        return Some(rest.map_or_else(|| "~other".to_owned(), |rest| format!("~other/{rest}")));
    }
    Some("<path>".to_owned())
}

fn secret_run(run: &str, after_bearer: bool) -> Option<String> {
    if let Some(path) = path_run(run) {
        return Some(path);
    }
    if let Some((name, value)) = run.split_once(['=', ':']).filter(|(name, _)| name.len() > 1)
        && let Some(path) = path_run(value)
    {
        return Some(format!("{}{path}", &run[..name.len() + 1]));
    }
    if let Some(at) = run.find('@') {
        let (name, host) = (&run[..at], &run[at + 1..]);
        if !name.is_empty() && host.contains('.') && !host.starts_with('.') {
            return Some("<email>".to_owned());
        }
    }
    if let Some((name, value)) = run.split_once('=').or_else(|| run.split_once(':')) {
        let name = name.to_ascii_lowercase();
        if !value.is_empty() && SECRET_NAMES.iter().any(|secret| name.ends_with(secret)) {
            return Some(format!("{}{}<token>", &run[..name.len()], &run[name.len()..name.len() + 1]));
        }
    }
    let plain = run.chars().all(|c| c.is_ascii_alphanumeric() || "_-+=".contains(c));
    let long = run.len() >= 32 && plain && run.chars().any(|c| c.is_ascii_digit()) && run.chars().any(|c| c.is_ascii_alphabetic()) && !is_uuid(run);
    let known = SECRET_STARTS.iter().any(|start| run.starts_with(start) && run.len() > start.len() + 6);
    (known || long || after_bearer && run.len() >= 8 && plain).then(|| "<token>".to_owned())
}

fn scrub_secrets(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut run = String::new();
    let mut bearer = false;
    let mut labelled = false;
    let mut flush = |run: &mut String, out: &mut String| {
        if run.is_empty() {
            return;
        }
        let after = bearer;
        let core = run.trim_end_matches(['.', '!', '?']);
        let tail = &run[core.len()..];
        let value_follows = labelled;
        let lower = core.to_ascii_lowercase();
        labelled = lower.strip_suffix([':', '=']).is_some_and(|name| SECRET_NAMES.iter().any(|secret| name.ends_with(secret)));
        bearer = run.eq_ignore_ascii_case("bearer") || run.eq_ignore_ascii_case("token");
        if value_follows && !labelled {
            out.push_str("<token>");
            out.push_str(tail);
        } else {
            match secret_run(core, after) {
                Some(replacement) => out.push_str(&replacement),
                None => out.push_str(core),
            }
            out.push_str(tail);
        }
        run.clear();
    };
    for c in text.chars() {
        if c.is_whitespace() || RUN_BREAKS.contains(c) {
            flush(&mut run, &mut out);
            out.push(c);
        } else {
            run.push(c);
        }
    }
    flush(&mut run, &mut out);
    out
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BoardFacts {
    pub file: String,
    pub items: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProblemFact {
    pub id: u64,
    pub summary: String,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Facts {
    pub version: String,
    pub kicad: String,
    pub system: String,
    pub graphics: String,
    pub problems: Vec<ProblemFact>,
    pub board: Option<BoardFacts>,
}

#[derive(Clone, Copy)]
pub struct Choice<'a> {
    pub board: bool,
    pub problems: bool,
    pub removed: &'a BTreeSet<u64>,
}

pub struct Gathered<'a> {
    pub version: &'a str,
    pub kicad: &'a str,
    pub graphics: Option<&'a str>,
    pub problems: &'a VecDeque<Problem>,
    pub document: Option<&'a DocId>,
    pub board: Option<(&'a Path, &'a Board)>,
}

fn items_of(board: &Board) -> String {
    let tracks = board.tracks.iter().filter(|item| matches!(item, BoardTrack::Track(_))).count();
    let vias = board.tracks.len() - tracks;
    format!("{} footprints, {tracks} tracks, {vias} vias, {} zones, {} nets, {} copper layers", board.footprints.len(), board.zones.len(), board.nets.len().saturating_sub(1), board.copper_layer_count)
}

fn summary_of(problem: &Problem) -> String {
    let after = problem.command.map_or_else(String::new, |command| format!(" (after {command})"));
    let times = if problem.count > 1 { format!(" \u{d7}{}", problem.count) } else { String::new() };
    format!("{}: {}{after}{times}", problem.kind, problem.class)
}

impl Facts {
    pub fn gather(identity: &Identity, from: Gathered) -> Facts {
        let redact = |text: &str| identity.redact(text);
        let os = match std::env::consts::OS {
            "macos" => "macOS",
            other => other,
        };
        let problems = from
            .problems
            .iter()
            .rev()
            .map(|problem| {
                let here = from.document.is_some() && problem.document.as_ref() == from.document;
                let note = here.then(|| redact(problem.note.lines().next().unwrap_or_default()).chars().take(NOTE_CHARS).collect());
                ProblemFact { id: problem.id, summary: summary_of(problem), note }
            })
            .collect();
        Facts {
            version: from.version.to_owned(),
            kicad: from.kicad.to_owned(),
            system: format!("{os}, {}", std::env::consts::ARCH),
            graphics: from.graphics.map_or_else(|| "unknown".to_owned(), redact),
            problems,
            board: from.board.map(|(path, board)| BoardFacts { file: redact(&path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())), items: items_of(board) }),
        }
    }

    pub fn lines(&self, choice: Choice) -> Vec<(&'static str, String)> {
        let mut rows = vec![("Version", self.version.clone()), ("KiCad compatibility", self.kicad.clone()), ("System", self.system.clone()), ("Graphics", self.graphics.clone())];
        if let Some(facts) = self.board.as_ref().filter(|_| choice.board) {
            rows.push(("Board file", facts.file.clone()));
            rows.push(("Board items", facts.items.clone()));
        }
        rows
    }

    pub fn shown_problems(&self, choice: Choice) -> Vec<(u64, String)> {
        if !choice.problems {
            return Vec::new();
        }
        self.problems
            .iter()
            .filter(|problem| !choice.removed.contains(&problem.id))
            .map(|problem| {
                let text = match problem.note.as_ref().filter(|_| choice.board) {
                    Some(note) => format!("{} \u{2014} {note}", problem.summary),
                    None => problem.summary.clone(),
                };
                (problem.id, text)
            })
            .collect()
    }

    pub fn text(&self, choice: Choice) -> String {
        let mut out = String::from("**Facts**\n");
        for (label, value) in self.lines(choice) {
            out.push_str(&format!("- {label}: {value}\n"));
        }
        let problems = self.shown_problems(choice);
        if choice.problems {
            out.push_str(&format!("- Recent problems ({}):\n", problems.len()));
            for (_, text) in problems {
                out.push_str(&format!("  - {text}\n"));
            }
        }
        out.trim_end().to_owned()
    }
}

use std::collections::VecDeque;
use std::path::Path;

use kelvin_engine::pcb::board::Board;
use kelvin_engine::pcb::track::BoardTrack;

use crate::shell::feedback::PROBLEMS_KEPT;

const SECRET_STARTS: [&str; 10] = ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_", "glpat-", "sk-", "xox", "AKIA"];
const SECRET_NAMES: [&str; 7] = ["token", "key", "secret", "password", "passwd", "auth", "credential"];
const RUN_BREAKS: &str = "()[]<>\"',;";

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

fn secret_run(run: &str, after_bearer: bool) -> Option<String> {
    if let Some(at) = run.find('@') {
        let (name, host) = (&run[..at], &run[at + 1..]);
        if !name.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.') {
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
    let mut flush = |run: &mut String, out: &mut String| {
        if run.is_empty() {
            return;
        }
        let after = bearer;
        bearer = run.eq_ignore_ascii_case("bearer") || run.eq_ignore_ascii_case("token");
        match secret_run(run, after) {
            Some(replacement) => out.push_str(&replacement),
            None => out.push_str(run),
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
pub struct Facts {
    pub version: String,
    pub system: String,
    pub graphics: String,
    pub last_refused: Option<String>,
    pub log: Vec<String>,
    pub board: Option<BoardFacts>,
}

pub struct Gathered<'a> {
    pub version: &'a str,
    pub graphics: Option<&'a str>,
    pub problems: &'a VecDeque<String>,
    pub board: Option<(&'a Path, &'a Board)>,
}

fn items_of(board: &Board) -> String {
    let tracks = board.tracks.iter().filter(|item| matches!(item, BoardTrack::Track(_))).count();
    let vias = board.tracks.len() - tracks;
    format!("{} footprints, {tracks} tracks, {vias} vias, {} zones, {} nets, {} copper layers", board.footprints.len(), board.zones.len(), board.nets.len().saturating_sub(1), board.copper_layer_count)
}

impl Facts {
    pub fn gather(identity: &Identity, from: Gathered) -> Facts {
        let redact = |text: &str| identity.redact(text);
        let os = match std::env::consts::OS {
            "macos" => "macOS",
            other => other,
        };
        let skip = from.problems.len().saturating_sub(PROBLEMS_KEPT);
        let log: Vec<String> = from.problems.iter().skip(skip).map(|line| redact(line.lines().next().unwrap_or_default())).collect();
        Facts {
            version: redact(from.version),
            system: format!("{os}, {}", std::env::consts::ARCH),
            graphics: from.graphics.map_or_else(|| "unknown".to_owned(), redact),
            last_refused: log.last().cloned(),
            log,
            board: from.board.map(|(path, board)| BoardFacts { file: redact(&path.file_name().map_or_else(String::new, |name| name.to_string_lossy().into_owned())), items: items_of(board) }),
        }
    }

    pub fn rows(&self, board: bool) -> Vec<(&'static str, String)> {
        let mut rows = vec![("Version", self.version.clone()), ("System", self.system.clone()), ("Graphics", self.graphics.clone())];
        rows.push(("Last problem", self.last_refused.clone().unwrap_or_else(|| "none".to_owned())));
        rows.push(("Recent problems", if self.log.is_empty() { "none".to_owned() } else { self.log.join("\n") }));
        if let Some(facts) = self.board.as_ref().filter(|_| board) {
            rows.push(("Board file", facts.file.clone()));
            rows.push(("Board items", facts.items.clone()));
        }
        rows
    }

    pub fn text(&self, board: bool) -> String {
        let mut out = String::from("**Facts**\n");
        for (label, value) in self.rows(board) {
            if label == "Recent problems" {
                out.push_str(&format!("- {label}:\n```\n{value}\n```\n"));
            } else {
                out.push_str(&format!("- {label}: {value}\n"));
            }
        }
        out.trim_end().to_owned()
    }
}

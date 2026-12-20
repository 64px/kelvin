use crate::shell::web_help::escape;

pub const URL_CAP: usize = 7000;
const REPLY_TITLE_MAX: usize = 120;
const TOO_LONG: &str = "\n\n(This report was cut to fit the link. Use Copy report in Kelvin and paste the full text here.)";
pub const TITLE_MAX: usize = 256;

pub const BRIEF: &str = "You write a bug report for the people who make Kelvin, a PCB design tool. Use only the user's line and the facts below. Do not guess. You have no tools. Do not repeat the facts. Answer in exactly this form and nothing else:\nTITLE: one line\nSTEPS: numbered steps to reproduce, or unknown\nEXPECTED: what should have happened\nACTUAL: what happened";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub title: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub url: String,
    pub cut: bool,
    pub title: String,
    pub body: String,
}

pub fn prompt(line: &str, facts: &str) -> String {
    format!("{BRIEF}\n\nUser's line: {line}\n\n{facts}")
}

fn section(line: &str) -> Option<(&'static str, &str)> {
    let words = line.trim_start_matches(|c: char| c == '*' || c == '#' || c.is_whitespace());
    ["TITLE", "STEPS", "EXPECTED", "ACTUAL"].into_iter().find_map(|name| {
        words.get(..name.len()).filter(|head| head.eq_ignore_ascii_case(name))?;
        let rest = words.get(name.len()..)?.trim_start_matches('*');
        rest.strip_prefix(':').map(|rest| (name, rest.trim_start_matches('*').trim()))
    })
}

pub fn parse_reply(text: &str) -> Option<Reply> {
    let mut found: Vec<(&'static str, String)> = Vec::new();
    for line in text.lines() {
        match section(line) {
            Some((name, rest)) => found.push((name, rest.to_owned())),
            None => {
                if let Some((_, held)) = found.last_mut() {
                    if !line.trim().starts_with("```") {
                        held.push('\n');
                        held.push_str(line.trim_end());
                    }
                }
            }
        }
    }
    let names: Vec<&str> = found.iter().map(|(name, _)| *name).collect();
    if names != ["TITLE", "STEPS", "EXPECTED", "ACTUAL"] {
        return None;
    }
    let title = found[0].1.trim().to_owned();
    if title.is_empty() || title.chars().count() > REPLY_TITLE_MAX || title.contains('\n') {
        return None;
    }
    let parts: Vec<String> = found[1..].iter().map(|(name, held)| format!("**{}**\n{}", capitalized(name), held.trim())).collect();
    parts.iter().all(|part| part.lines().count() > 1).then(|| Reply { title, body: parts.join("\n\n") })
}

fn capitalized(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let mut chars = lower.chars();
    chars.next().map_or_else(String::new, |first| first.to_ascii_uppercase().to_string() + chars.as_str())
}

pub fn full_body(body: &str, facts: &str) -> String {
    let body = body.trim_end();
    if body.is_empty() { facts.to_owned() } else { format!("{body}\n\n{facts}") }
}

fn address(tracker: &str, title: &str, body: &str) -> String {
    format!("{tracker}/issues/new?title={}&body={}", escape(title), escape(body))
}

pub fn issue_link(tracker: &str, title: &str, body: &str) -> Option<Link> {
    if tracker.is_empty() {
        return None;
    }
    let title: String = title.chars().take(TITLE_MAX).collect();
    let whole = address(tracker, &title, body);
    if whole.len() <= URL_CAP {
        return Some(Link { url: whole, cut: false, title, body: body.to_owned() });
    }
    let chars: Vec<char> = body.chars().collect();
    let cut_body = |kept: usize| format!("{}{TOO_LONG}", chars[..kept].iter().collect::<String>());
    let shortened = |kept: usize| address(tracker, &title, &cut_body(kept));
    let (mut low, mut high) = (0, chars.len());
    while low < high {
        let middle = (low + high).div_ceil(2);
        if shortened(middle).len() <= URL_CAP { low = middle } else { high = middle - 1 }
    }
    Some(Link { url: shortened(low), cut: true, body: cut_body(low), title })
}

pub fn copy_text(title: &str, body: &str) -> String {
    format!("{title}\n\n{body}")
}

pub fn repo_of(tracker: &str) -> Option<&str> {
    tracker.strip_prefix("https://").map(|repo| repo.trim_end_matches('/')).filter(|repo| repo.starts_with("github.com/") && repo.matches('/').count() == 2)
}

pub fn issue_number_url(url: &str, repo: &str) -> bool {
    url.strip_prefix(&format!("https://{repo}/issues/")).is_some_and(|number| !number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
}

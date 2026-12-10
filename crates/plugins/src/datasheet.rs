use std::collections::HashMap;
use std::path::PathBuf;

use kelvin_engine::core::Engine;
use kelvin_engine::parts::PartError;
use kelvin_engine::parts::datasheet::text::{Page, outline, pages};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::Failure;
use crate::outputs::{self, Reach};
use crate::policy::{Level, Permissions};

const OP: &str = "kelvin.datasheet";
const PAGE_BYTES: usize = 3 * 1024;
const SNIPPET: usize = 100;
const DEFAULT_MAX: usize = 5;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DatasheetArgs {
    file: String,
    #[serde(default)]
    find: Option<Vec<String>>,
    #[serde(default)]
    page: Option<usize>,
    #[serde(default)]
    max: Option<usize>,
    #[serde(default)]
    from: Option<usize>,
}

pub(crate) fn datasheet(engine: &Engine, reach: &Reach, cache: &mut HashMap<PathBuf, Vec<Page>>, permissions: &Permissions, args: DatasheetArgs) -> Result<Value, Failure> {
    if args.page.is_some() && args.find.is_some() {
        return Err(Failure::new("bad arguments", OP, "page and find name two modes; give page or find, not both", "give page or find alone, or neither for the outline"));
    }
    if args.find.as_ref().is_some_and(|phrases| phrases.is_empty()) {
        return Err(Failure::new("bad arguments", OP, "`find` is empty", "give at least one phrase in find, or leave find out for the outline"));
    }
    if args.find.as_ref().is_some_and(|phrases| phrases.iter().any(|phrase| phrase.split_whitespace().next().is_none())) {
        return Err(Failure::new("bad arguments", OP, "`find` holds an empty phrase", "give the words to search for, such as [\"absolute maximum\"]"));
    }
    if args.page.is_none() && args.from.is_some() {
        return Err(Failure::new("bad arguments", OP, "`from` pages the text of one page", "give page with from, or leave from out"));
    }
    if args.file.starts_with("http://") || args.file.starts_with("https://") {
        return Err(Failure::new("cannot read the datasheet", OP, format!("{} is a web address, not a file path", args.file), "save the PDF into the project folder, then give its path inside the project, such as \"datasheet.pdf\""));
    }
    let chosen = reach.reads.iter().find(|path| path.as_os_str() == args.file.as_str()).cloned();
    let path = match chosen {
        Some(path) if path.is_absolute() => path,
        Some(path) => outputs::project_dir(engine, OP)?.join(path),
        None => outputs::inside(engine, OP, &args.file)?,
    };
    let inside = outputs::project_dir(engine, OP).is_ok_and(|dir| crate::policy::inside_project(&dir, &path));
    if !inside && let Some(level) = permissions.level() {
        level.require(Level::All, OP)?;
    }
    let doc = match cache.get(&path).cloned() {
        Some(doc) => doc,
        None => {
            let bytes = std::fs::read(&path).map_err(|error| missing(engine, &args.file, error))?;
            if !bytes.starts_with(b"%PDF-") {
                return Err(not_pdf(&args.file, &bytes));
            }
            let read = pages(&bytes).map_err(extract_error)?;
            cache.insert(path.clone(), read.clone());
            read
        }
    };
    if let Some(page) = args.page {
        return page_reply(&args.file, &doc, page, args.from.unwrap_or(0));
    }
    if let Some(phrases) = args.find {
        return find_reply(&args.file, &doc, &phrases, args.max.unwrap_or(DEFAULT_MAX));
    }
    let headings: Vec<Value> = outline(&doc).into_iter().map(|(page, title)| json!({ "page": page, "title": title })).collect();
    Ok(json!({ "file": args.file, "pages": doc.len(), "outline": headings }))
}

fn missing(engine: &Engine, file: &str, error: std::io::Error) -> Failure {
    let mut cause = format!("{file}: {error}");
    if let Ok(dir) = outputs::project_dir(engine, OP) {
        let mut pdfs: Vec<String> = std::fs::read_dir(&dir)
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("pdf")))
            .filter_map(|path| path.file_name().map(|name| name.to_string_lossy().into_owned()))
            .collect();
        pdfs.sort();
        pdfs.truncate(10);
        if pdfs.is_empty() {
            cause.push_str("; no PDF is in the project folder");
        } else {
            cause.push_str(&format!("; PDFs in the project folder: {}", pdfs.join(", ")));
        }
    }
    Failure::new("cannot read the datasheet", OP, cause, "give the path of a datasheet PDF inside the project folder, such as \"datasheet.pdf\", or save the PDF there first")
}

fn not_pdf(file: &str, bytes: &[u8]) -> Failure {
    let hint = "give the path of a datasheet PDF, such as \"datasheet.pdf\"";
    if bytes.is_empty() {
        return Failure::new("cannot read the datasheet", OP, format!("{file} is empty, not a PDF"), hint);
    }
    let shown = String::from_utf8_lossy(&bytes[..bytes.len().min(4)]);
    Failure::new("cannot read the datasheet", OP, format!("{file} is not a PDF; it starts with {shown:?}"), hint)
}

fn extract_error(error: PartError) -> Failure {
    let text = error.to_string();
    if text.contains("encrypted") {
        return Failure::new("cannot read the datasheet", OP, "the PDF is encrypted and needs a password; save an unlocked copy in the project", "save an unlocked copy of the PDF into the project folder, then call again");
    }
    Failure::new("cannot read the datasheet", OP, text, "give a readable PDF with a text layer; a scanned PDF cannot be read")
}

fn find_reply(file: &str, doc: &[Page], phrases: &[String], max: usize) -> Result<Value, Failure> {
    let total_text: usize = doc.iter().map(|page| page.text().chars().count()).sum();
    let mut found: Vec<Value> = Vec::new();
    let mut any_missing = false;
    for phrase in phrases {
        let needle = folded_phrase(phrase);
        let mut hits: Vec<Value> = Vec::new();
        let mut total = 0usize;
        for (index, page) in doc.iter().enumerate() {
            if let Some(snippet) = snippet_in(&joined(page), &needle) {
                total += 1;
                if hits.len() < max {
                    hits.push(json!({ "page": index + 1, "snippet": snippet }));
                }
            }
        }
        any_missing |= total == 0;
        found.push(json!({ "phrase": phrase, "hits": hits, "total": total }));
    }
    let mut reply = json!({ "file": file, "pages": doc.len(), "found": found });
    if any_missing && total_text < 200 {
        reply["note"] = json!("no page holds this; the PDF may be scanned (no text layer)");
    }
    Ok(reply)
}

fn folded_phrase(phrase: &str) -> Vec<char> {
    phrase.split_whitespace().flat_map(|word| word.chars().flat_map(|c| c.to_lowercase())).collect()
}

fn snippet_in(text: &str, needle: &[char]) -> Option<String> {
    let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars: Vec<char> = collapsed.chars().collect();
    let mut folded: Vec<char> = Vec::with_capacity(chars.len());
    let mut origin: Vec<usize> = Vec::with_capacity(chars.len());
    for (index, c) in chars.iter().enumerate() {
        for lowered in c.to_lowercase() {
            folded.push(lowered);
            origin.push(index);
        }
    }
    if needle.is_empty() || folded.len() < needle.len() {
        return None;
    }
    let at = folded.windows(needle.len()).position(|window| window == needle)?;
    let start = origin[at];
    let end = origin[at + needle.len() - 1] + 1;
    let from = start.saturating_sub((SNIPPET - (end - start).min(SNIPPET)) / 2);
    let to = (from + SNIPPET).min(chars.len());
    let from = to.saturating_sub(SNIPPET);
    let mut snippet = String::new();
    if from > 0 {
        snippet.push_str("...");
    }
    snippet.extend(&chars[from..to]);
    if to < chars.len() {
        snippet.push_str("...");
    }
    Some(snippet)
}

fn joined(page: &Page) -> String {
    page.lines.iter().map(|line| line.cells.iter().map(|cell| cell.text.as_str()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

fn page_reply(file: &str, doc: &[Page], number: usize, from: usize) -> Result<Value, Failure> {
    if number == 0 || number > doc.len() {
        return Err(Failure::new("page out of range", OP, format!("page {number} is not in the document; the valid pages are 1 to {}", doc.len()), format!("give a page between 1 and {}, or leave page out for the outline", doc.len())));
    }
    let lines: Vec<String> = doc[number - 1]
        .lines
        .iter()
        .map(|line| {
            if line.cells.len() >= 2 {
                line.cells.iter().map(|cell| cell.text.as_str()).collect::<Vec<_>>().join(" | ")
            } else {
                line.text()
            }
        })
        .collect();
    if from > 0 && from >= lines.len() {
        return Err(Failure::new("bad arguments", OP, format!("`from` {from} is past the end of page {number}, which has {} lines", lines.len()), "leave `from` out to start at the first line"));
    }
    let mut taken = 0usize;
    let mut bytes = 0usize;
    for line in &lines[from..] {
        let cost = line.len() + usize::from(taken > 0);
        if taken > 0 && bytes + cost > PAGE_BYTES {
            break;
        }
        bytes += cost;
        taken += 1;
    }
    let mut reply = json!({ "file": file, "page": number, "pages": doc.len(), "text": lines[from..from + taken].join("\n") });
    if from + taken < lines.len() {
        reply["next_from"] = json!(from + taken);
    }
    Ok(reply)
}

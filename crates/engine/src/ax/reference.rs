use serde::Serialize;

use crate::core::{ArgDef, ArgKind, COMMANDS, Effect, FileArg, PROJECT_OPS, QUERIES, VCS_COMMANDS, VCS_QUERIES};

use super::Hint;
use super::edit::schematic_side;
use super::error::AxError;
use super::units::{Measure, doc_kind, measure};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Doc {
    pub name: String,
    pub via: &'static str,
    pub about: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<DocArg>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DocArg {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub need: &'static str,
    pub about: String,
}

fn script_refused(effects: &[Effect], args: &[ArgDef]) -> bool {
    effects.iter().any(|effect| matches!(effect, Effect::RunsSimulator | Effect::RunsGit | Effect::DownloadsPart)) || args.iter().any(|def| matches!(def.file, Some(FileArg::Path | FileArg::TextPath)))
}

pub fn engine_docs() -> Vec<Doc> {
    let queries = QUERIES.iter().chain(VCS_QUERIES).map(|def| doc(def.name, if script_refused(def.effects, def.args) { "plan" } else { "query" }, def.description, def.args));
    let commands = COMMANDS.iter().map(|def| doc(def.name, if script_refused(def.effects, def.args) { "plan" } else { "edit" }, def.description, def.args));
    let vcs = VCS_COMMANDS.iter().map(|def| doc(def.name, "plan", def.description, def.args));
    let projects = PROJECT_OPS.iter().map(|def| doc(def.name, "plan", def.description, def.args));
    queries.chain(commands).chain(vcs).chain(projects).collect()
}

fn doc(name: &str, via: &'static str, about: &str, args: &[ArgDef]) -> Doc {
    let mut seen = std::collections::HashSet::new();
    let args = args.iter().filter(|def| seen.insert(def.name)).map(|def| arg(def, about, schematic_side(name))).collect();
    Doc { name: name.to_owned(), via, about: in_units(&squash(about)), args }
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn in_units(text: &str) -> String {
    ["in schematic units (100 nm)", "in schematic units", "in internal units"].iter().fold(text.to_owned(), |text, phrase| text.replace(phrase, "in nanometres"))
}

fn default_with_mm(default: &str, unit: Measure) -> String {
    match (unit, default.parse::<f64>()) {
        (Measure::Nm, Ok(value)) => format!("{default} (\"{}mm\")", value / 1e6),
        (Measure::Sch, Ok(value)) => format!("{} (\"{}mm\")", value * 100.0, value / 1e4),
        (Measure::Mm, Ok(value)) => format!("{} (\"{value}mm\")", value * 1e6),
        _ => default.to_owned(),
    }
}

fn arg(def: &ArgDef, about: &str, schematic: bool) -> DocArg {
    let kind = match def.kind {
        ArgKind::Id => "id",
        ArgKind::Ids => "id[]",
        ArgKind::Text => "text",
        ArgKind::Texts => "text[]",
        ArgKind::Integer | ArgKind::Length => "int",
        ArgKind::Box => "[x1,y1,x2,y2]",
        ArgKind::Json => "json",
        ArgKind::Bool => "bool",
        ArgKind::Point => "[x,y]",
        ArgKind::Points => "[x,y][]",
        ArgKind::Anchor => "[x,y] or \"REF:PIN\"",
        ArgKind::Anchors => "anchor[]",
        ArgKind::Angle => "0|90|180|270",
        ArgKind::FieldEdits => "{reference,field,value}[]",
        ArgKind::Number => "number",
    };
    let unit = measure(about, def, schematic);
    let kind = doc_kind(unit, def.kind).unwrap_or(kind);
    let kind = if def.values.is_empty() { kind.to_owned() } else { def.values.join("|") };
    let need = match (def.required, def.default) {
        (true, _) => "required",
        (false, Some(_)) => "has default",
        (false, None) => "optional",
    };
    let description = match unit {
        Measure::Mm => squash(def.description).replace("in millimetres", "in nanometres"),
        _ => in_units(&squash(def.description)),
    };
    let about = match def.default {
        Some(default) => format!("{description} Default {}.", default_with_mm(default, unit)),
        None => description,
    };
    DocArg { name: def.name.to_owned(), kind, need, about }
}

const STOP_WORDS: [&str; 12] = ["a", "an", "the", "to", "of", "on", "and", "or", "for", "with", "by", "from"];

pub fn unknown_name(error: AxError, name: &str, what: &str) -> AxError {
    let words = name.replace(['.', '_'], " ");
    let docs = engine_docs();
    match search(&docs, &words, 1, 0) {
        (0, _) => AxError { hint: format!("search with words of what the {what} does, such as the object (track, zone, symbol) and the action (move, set, add)"), ..error },
        (_, closest) => {
            let nearest = closest.first().map(|doc| doc.name.clone()).unwrap_or_default();
            AxError { hint: format!("the nearest {what} is `{nearest}`; search shows its arguments"), ..error }.then(Hint::new("search", "names with these words").arg("query", nearest))
        }
    }
}

pub fn search<'d>(docs: &'d [Doc], query: &str, limit: usize, from: usize) -> (usize, Vec<&'d Doc>) {
    let exact = query.trim().to_lowercase();
    let intents: Vec<Vec<&Doc>> = query.split([';', ',']).map(|intent| ranked(docs, intent, &exact)).filter(|found| !found.is_empty()).collect();
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    let mut left: Vec<std::slice::Iter<&Doc>> = intents.iter().map(|intent| intent.iter()).collect();
    loop {
        let before = found.len();
        for candidates in &mut left {
            if let Some(&doc) = candidates.find(|doc| seen.insert(doc.name.as_str())) {
                found.push(doc);
            }
        }
        if found.len() == before {
            break;
        }
    }
    let total = found.len();
    let found = found.into_iter().skip(from).take(limit).collect();
    (total, found)
}

const RECIPES: &str = include_str!("recipes.tsv");

fn query_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .filter(|word| !word.is_empty() && !STOP_WORDS.contains(&word.as_str()))
        .collect()
}

pub fn recipe_for(query: &str) -> Option<(&'static str, &'static str)> {
    let words = query_words(query);
    let mut best: Option<(usize, &'static str, &'static str)> = None;
    for line in RECIPES.lines() {
        let mut cols = line.split('\t');
        let (Some(wanted), Some(title), Some(calls)) = (cols.next(), cols.next(), cols.next()) else { continue };
        let wanted_words = query_words(wanted);
        let matched = wanted_words.iter().filter(|word| words.iter().any(|held| held == *word || stem(held) == stem(word))).count();
        if matched >= 2 && best.as_ref().is_none_or(|(held, _, _)| matched > *held) {
            best = Some((matched, title, calls));
        }
    }
    best.map(|(_, title, calls)| (title, calls))
}

fn stem(word: &str) -> &str {
    word.strip_suffix("ing").filter(|stem| stem.len() > 3).or_else(|| word.strip_suffix('s').filter(|stem| stem.len() > 2)).unwrap_or(word)
}

fn ranked<'d>(docs: &'d [Doc], intent: &str, exact: &str) -> Vec<&'d Doc> {
    let words: Vec<String> =
        intent.split(|c: char| !c.is_alphanumeric()).map(str::to_lowercase).filter(|word| !word.is_empty() && !STOP_WORDS.contains(&word.as_str())).collect();
    let prepared: Vec<(Vec<String>, Vec<String>)> = docs
        .iter()
        .map(|doc| {
            let parts: Vec<String> = doc.name.to_lowercase().split(['.', '_', ' ']).map(|part| stem(part).to_owned()).collect();
            let about: Vec<String> = doc.about.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|word| !word.is_empty()).map(str::to_owned).collect();
            (parts, about)
        })
        .collect();
    let weights: Vec<u32> = words
        .iter()
        .map(|word| {
            let stem = stem(word);
            let seen = prepared.iter().filter(|(parts, about)| parts.iter().any(|part| part == stem) || about.iter().any(|about| about.starts_with(stem))).count();
            ((((docs.len() + 1) as f64).ln() - ((seen + 1) as f64).ln()) * 100.0) as u32
        })
        .collect();
    let mut scored: Vec<(u32, usize, &Doc)> = docs
        .iter()
        .zip(&prepared)
        .filter_map(|(doc, (parts, about))| {
            let name = doc.name.to_lowercase();
            let named = |word: &str| parts.iter().any(|part| part == &stem(word));
            let (mut matched, mut score) = (0, 0);
            for (word, weight) in words.iter().zip(&weights) {
                let stem = stem(word);
                let hit = if named(word) || named(stem) {
                    10
                } else if parts.iter().any(|part| part.starts_with(stem)) {
                    6
                } else if about.iter().any(|about| about.starts_with(stem)) {
                    2
                } else {
                    0
                };
                if hit > 0 {
                    matched += 1;
                    score += hit * 100_000 + weight;
                }
            }
            if name == exact {
                score += 100_000_000;
            }
            (matched > 0).then_some((score, matched, doc))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(a.2.name.len().cmp(&b.2.name.len())).then(a.2.name.cmp(&b.2.name)));
    scored.into_iter().map(|(_, _, doc)| doc).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_matches_whole_name_parts_before_the_text() {
        let docs = engine_docs();
        let (_, found) = search(&docs, "move footprint", 50, 0);
        let names: Vec<&str> = found.iter().map(|doc| doc.name.as_str()).collect();
        assert_eq!(names[0], "footprint_item.move");
        assert!(names.contains(&"item.move"));
        assert!(!names.iter().any(|name| name.contains("remove")), "{names:?}");
        assert_eq!(search(&docs, "item.move", 1, 0).1[0].name, "item.move");
    }

    #[test]
    fn each_intent_of_a_query_gets_its_best_matches_and_a_dotted_name_matches_its_parts() {
        let docs = engine_docs();
        let names = |query: &str, limit: usize| -> Vec<String> { search(&docs, query, limit, 0).1.iter().map(|doc| doc.name.clone()).collect() };
        let found = names("refill zones; move footprint field text position", 4);
        assert!(found.contains(&"zone.fill".to_string()), "{found:?}");
        let found = names("edit footprint reference text field position; set track width", 8);
        assert!(found.contains(&"board.edit_footprint_fields".to_string()) && found.contains(&"board_item.set_track_via_properties".to_string()), "{found:?}");
        assert_eq!(names("board_item.move", 1), ["board_item.move_exact"]);
    }

    #[test]
    fn search_finds_project_and_git_operations() {
        let docs = engine_docs();
        let names = |query: &str| -> Vec<String> { search(&docs, query, 5, 0).1.iter().map(|doc| doc.name.clone()).collect() };
        let names10 = |query: &str| -> Vec<String> { search(&docs, query, 10, 0).1.iter().map(|doc| doc.name.clone()).collect() };
        assert_eq!(names("archive the project")[0], "project.archive", "{:?}", names("archive the project"));
        assert!(names10("commit history").iter().any(|name| name == "vcs.log"), "{:?}", names10("commit history"));
        assert!(names("import eagle").iter().any(|name| name == "project.import"), "{:?}", names("import eagle"));
        for name in ["project.archive", "project.import", "vcs.log", "vcs.commit"] {
            assert_eq!(docs.iter().find(|doc| doc.name == name).map(|doc| doc.via), Some("plan"), "{name}");
        }
    }

    const SEARCH_NEEDS: &str = include_str!("search_needs.tsv");

    #[test]
    fn search_finds_the_command_for_a_need_in_the_top_three() {
        let docs = engine_docs();
        let mut hit = 0;
        let mut misses = Vec::new();
        let mut rows = 0;
        for line in SEARCH_NEEDS.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            assert!(cols.len() >= 2, "search_needs row: {line:?}");
            rows += 1;
            let top: Vec<String> = search(&docs, cols[0], 3, 0).1.iter().map(|doc| doc.name.clone()).collect();
            if cols[1..].iter().any(|want| top.iter().any(|held| held == want)) {
                hit += 1;
            } else {
                misses.push(format!("{} -> {top:?} (want {:?})", cols[0], &cols[1..]));
            }
        }
        assert_eq!(rows, 50);
        assert!(hit >= 42, "top-3 hit {hit}/50; misses:\n{}", misses.join("\n"));
    }

    #[test]
    fn recipes_name_no_benchmark_task() {
        let banned: Vec<String> = ["C", "U2", "pic", "multi", "Stick"].iter().zip(["50", ".14", "_programmer", "channel", "Hub"]).map(|(head, tail)| (*head).to_owned() + tail).collect();
        for banned in &banned {
            assert!(!RECIPES.contains(banned.as_str()), "recipes name {banned}");
        }
        assert!(RECIPES.lines().count() >= 20, "{}", RECIPES.lines().count());
        for line in RECIPES.lines() {
            assert_eq!(line.split('\t').count(), 3, "recipe row: {line:?}");
        }
        assert_eq!(recipe_for("create a new project and add a symbol").map(|(title, _)| title), Some("start a design"));
    }
}

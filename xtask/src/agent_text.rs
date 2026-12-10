use std::fs;
use std::path::Path;
use std::process::ExitCode;

use kelvin_engine::project::backup::sha256_hex;
use serde_json::{Map, Value, json};

const INSTRUCTIONS_CEILING: usize = 7_000;
const ALWAYS_ON_CEILING: usize = 7_000;

#[derive(Clone, Debug)]
pub(crate) struct SourceText {
    pub name: String,
    pub text: String,
}

#[derive(Clone, Debug)]
struct Served {
    tools_bytes: Vec<u8>,
    instructions: String,
}

#[derive(Clone, Debug)]
struct Pinned {
    sha256: String,
    tools_list_bytes: usize,
    instructions_bytes: usize,
    tools_list_ceiling_bytes: usize,
    instructions_ceiling_bytes: usize,
    always_on_ceiling_bytes: usize,
}

fn parse_rust_string(source: &str, start: usize) -> Result<(String, usize), String> {
    let bytes = source.as_bytes();
    let mut at = start;
    let mut hashes = 0usize;
    if bytes.get(at) == Some(&b'r') {
        at += 1;
        while bytes.get(at) == Some(&b'#') {
            hashes += 1;
            at += 1;
        }
        if bytes.get(at) != Some(&b'"') {
            return Err("expected a string literal".into());
        }
    } else if bytes.get(at) != Some(&b'"') {
        return Err("expected a string literal".into());
    }
    at += 1;
    let mut text = String::new();
    loop {
        if at >= bytes.len() {
            return Err("unterminated string literal".into());
        }
        if hashes > 0 {
            if bytes[at] == b'"' && bytes[at + 1..].iter().take(hashes).filter(|byte| **byte == b'#').count() == hashes {
                return Ok((text, at + 1 + hashes));
            }
            let ch_len = source[at..].chars().next().map_or(1, |ch| ch.len_utf8());
            text.push_str(&source[at..at + ch_len]);
            at += ch_len;
            continue;
        }
        match bytes[at] {
            b'"' => return Ok((text, at + 1)),
            b'\\' => {
                at += 1;
                let escaped = *bytes.get(at).ok_or("unterminated escape in string literal")?;
                at += 1;
                match escaped {
                    b'n' => text.push('\n'),
                    b'r' => text.push('\r'),
                    b't' => text.push('\t'),
                    b'\\' => text.push('\\'),
                    b'"' => text.push('"'),
                    b'\'' => text.push('\''),
                    b'0' => text.push('\0'),
                    b'\n' | b'\r' => {
                        if escaped == b'\r' && bytes.get(at) == Some(&b'\n') {
                            at += 1;
                        }
                        while bytes.get(at).is_some_and(|byte| byte.is_ascii_whitespace()) {
                            at += 1;
                        }
                    }
                    b'u' => {
                        if bytes.get(at) != Some(&b'{') {
                            return Err("bad unicode escape in string literal".into());
                        }
                        at += 1;
                        let from = at;
                        while bytes.get(at).is_some_and(|byte| byte.is_ascii_hexdigit()) {
                            at += 1;
                        }
                        let digits = &source[from..at];
                        if bytes.get(at) != Some(&b'}') || digits.is_empty() {
                            return Err("bad unicode escape in string literal".into());
                        }
                        at += 1;
                        let code = u32::from_str_radix(digits, 16).map_err(|_| "bad unicode escape in string literal".to_string())?;
                        text.push(char::from_u32(code).ok_or("bad unicode escape in string literal")?);
                    }
                    b'x' => {
                        let digits = source.get(at..at + 2).ok_or("bad hex escape in string literal")?;
                        let code = u32::from_str_radix(digits, 16).map_err(|_| "bad hex escape in string literal".to_string())?;
                        text.push(char::from_u32(code).ok_or("bad hex escape in string literal")?);
                        at += 2;
                    }
                    other => return Err(format!("unsupported escape \\{} in string literal", other as char)),
                }
            }
            _ => {
                let ch_len = source[at..].chars().next().map_or(1, |ch| ch.len_utf8());
                text.push_str(&source[at..at + ch_len]);
                at += ch_len;
            }
        }
    }
}

fn literal_after(source: &str, marker: &str) -> Result<String, String> {
    let at = source.find(marker).ok_or_else(|| format!("{marker:?} not found"))? + marker.len();
    let bytes = source.as_bytes();
    let mut start = at;
    while start < bytes.len() && bytes[start].is_ascii_whitespace() {
        start += 1;
    }
    if bytes.get(start) == Some(&b'r') {
        let mut probe = start + 1;
        while bytes.get(probe) == Some(&b'#') {
            probe += 1;
        }
        if bytes.get(probe) != Some(&b'"') {
            return Err(format!("{marker:?} is not followed by a string literal"));
        }
    } else if bytes.get(start) != Some(&b'"') {
        return Err(format!("{marker:?} is not followed by a string literal"));
    }
    Ok(parse_rust_string(source, start)?.0)
}

struct JsonParser<'a> {
    source: &'a str,
    at: usize,
}

impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        let bytes = self.source.as_bytes();
        while self.at < bytes.len() && bytes[self.at].is_ascii_whitespace() {
            self.at += 1;
        }
    }

    fn peek(&mut self) -> Result<u8, String> {
        self.skip_ws();
        self.source.as_bytes().get(self.at).copied().ok_or_else(|| "unexpected end of the schema literal".to_string())
    }

    fn eat(&mut self, byte: u8) -> Result<(), String> {
        if self.peek()? == byte {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected {} in the schema literal at byte {} near {:?}", byte as char, self.at, &self.source[self.at.saturating_sub(40)..(self.at + 40).min(self.source.len())]))
        }
    }

    fn starts_with(&mut self, word: &str) -> bool {
        self.skip_ws();
        self.source[self.at..].starts_with(word)
    }

    fn value(&mut self) -> Result<Value, String> {
        match self.peek()? {
            b'"' | b'r' => {
                let (text, end) = parse_rust_string(self.source, self.at)?;
                self.at = end;
                Ok(json!(text))
            }
            b'{' => self.object(),
            b'[' => self.array(),
            b'o' if self.starts_with("object(") => self.object_call(),
            b'j' if self.starts_with("json!(") => {
                self.at += "json!(".len();
                let inner = self.value()?;
                self.eat(b')')?;
                Ok(inner)
            }
            _ => self.literal(),
        }
    }

    fn object(&mut self) -> Result<Value, String> {
        self.eat(b'{')?;
        let mut map = Map::new();
        if self.peek()? == b'}' {
            self.at += 1;
            return Ok(Value::Object(map));
        }
        loop {
            let key = match self.peek()? {
                b'"' | b'r' => {
                    let (text, end) = parse_rust_string(self.source, self.at)?;
                    self.at = end;
                    text
                }
                byte => return Err(format!("expected an object key in the schema literal, found {}", byte as char)),
            };
            self.eat(b':')?;
            let value = self.value()?;
            map.insert(key, value);
            match self.peek()? {
                b',' => {
                    self.at += 1;
                    if self.peek()? == b'}' {
                        self.at += 1;
                        break;
                    }
                }
                b'}' => {
                    self.at += 1;
                    break;
                }
                byte => return Err(format!("expected , or }} in the schema literal, found {}", byte as char)),
            }
        }
        Ok(Value::Object(map))
    }

    fn array(&mut self) -> Result<Value, String> {
        self.eat(b'[')?;
        let mut items = Vec::new();
        if self.peek()? == b']' {
            self.at += 1;
            return Ok(Value::Array(items));
        }
        loop {
            items.push(self.value()?);
            match self.peek()? {
                b',' => {
                    self.at += 1;
                    if self.peek()? == b']' {
                        self.at += 1;
                        break;
                    }
                }
                b']' => {
                    self.at += 1;
                    break;
                }
                byte => return Err(format!("expected , or ] in the schema literal, found {}", byte as char)),
            }
        }
        Ok(Value::Array(items))
    }

    fn object_call(&mut self) -> Result<Value, String> {
        self.at += "object(".len();
        let properties = self.value()?;
        self.eat(b',')?;
        self.eat(b'&')?;
        let required = self.array()?;
        if self.peek()? == b',' {
            self.at += 1;
        }
        self.eat(b')')?;
        let mut schema = json!({ "type": "object", "properties": properties });
        if required.as_array().is_some_and(|items| !items.is_empty()) {
            schema["required"] = required;
        }
        Ok(schema)
    }

    fn literal(&mut self) -> Result<Value, String> {
        self.skip_ws();
        let bytes = self.source.as_bytes();
        let from = self.at;
        while self.at < bytes.len() && !bytes[self.at].is_ascii_whitespace() && !matches!(bytes[self.at], b',' | b'}' | b']' | b')') {
            self.at += 1;
        }
        let word = &self.source[from..self.at];
        match word {
            "true" => Ok(json!(true)),
            "false" => Ok(json!(false)),
            "null" => Ok(Value::Null),
            _ if word.parse::<i64>().is_ok() => Ok(json!(word.parse::<i64>().expect("just parsed"))),
            _ if word.parse::<f64>().is_ok() => Ok(json!(word.parse::<f64>().expect("just parsed"))),
            _ => Err(format!("unsupported literal {word:?} in the schema literal")),
        }
    }
}

fn parse_at(source: &str, marker: &str) -> Result<Value, String> {
    let at = source.find(marker).ok_or_else(|| format!("{marker:?} not found"))?;
    JsonParser { source, at }.value()
}

fn parse_json_macro_after(source: &str, marker: &str) -> Result<Value, String> {
    let at = source.find(marker).ok_or_else(|| format!("{marker:?} not found"))?;
    let macro_at = source[at..].find("json!(").ok_or_else(|| format!("no json!( after {marker:?}"))? + at;
    JsonParser { source, at: macro_at }.value()
}

fn segment<'a>(source: &'a str, from: &str, to: &str) -> Result<&'a str, String> {
    let begin = source.find(from).ok_or_else(|| format!("{from:?} not found"))?;
    let rest = &source[begin..];
    let end = rest.find(to).map_or(rest.len(), |at| at);
    Ok(&rest[..end])
}

struct Surface {
    open_description: String,
    do_description: String,
    open_schema: Value,
    do_schema: Value,
    attached_open_description: String,
    attached_do_suffix: String,
}

fn surface(root: &Path) -> Result<Surface, String> {
    let path = root.join("crates/cli/src/surface.rs");
    let source = fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let squashed: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
    if !squashed.contains("const INSTRUCTIONS: &str = kelvin_ax::do_tool::INSTRUCTIONS;") {
        return Err("crates/cli/src/surface.rs no longer serves kelvin_ax::do_tool::INSTRUCTIONS as its instructions; update the collector in xtask/src/agent_text.rs".into());
    }
    let open_description = literal_after(&source, "const OPEN: &str =")?;
    let do_description = literal_after(&source, "const DO: &str =")?;
    let open_segment = segment(&source, "fn open_schema()", "\nfn do_schema")?;
    let open_schema = parse_at(&format!("fn open_schema(){open_segment}"), "object(")?;
    let do_segment = segment(&source, "fn do_schema", "\npub(crate) fn tools")?;
    let mut do_schema = parse_at(&format!("fn do_schema{do_segment}"), "object(")?;
    let path_property = parse_json_macro_after(do_segment, "\"path\"] = ")?;
    do_schema["properties"]["path"] = path_property;
    let attached = segment(&source, "pub(crate) fn attached()", "\nfn local_call")?;
    let attached_open_description = literal_after(attached, "description:")?;
    let attached_do_suffix = literal_after(attached, "format!(")?;
    Ok(Surface { open_description, do_description, open_schema, do_schema, attached_open_description, attached_do_suffix })
}

fn served(root: &Path) -> Result<Served, String> {
    let surface = surface(root)?;
    let tool = |name: &str| kelvin_ax::ax::TOOLS.iter().find(|def| def.name == name).ok_or_else(|| format!("tool {name} is not in kelvin_ax::ax::TOOLS"));
    let mut listed = vec![
        json!({ "name": "open", "description": surface.open_description, "inputSchema": surface.open_schema }),
        json!({ "name": "do", "description": surface.do_description, "inputSchema": surface.do_schema }),
    ];
    for name in ["render", "search"] {
        let def = tool(name)?;
        listed.push(json!({ "name": def.name, "description": def.description, "inputSchema": (def.schema)() }));
    }
    let tools_bytes = serde_json::to_vec(&json!({ "tools": listed })).map_err(|e| format!("serializing tools/list: {e}"))?;
    Ok(Served { tools_bytes, instructions: kelvin_ax::do_tool::INSTRUCTIONS.to_string() })
}

fn hash_of(served: &Served) -> String {
    let mut input = served.tools_bytes.clone();
    input.extend_from_slice(served.instructions.as_bytes());
    sha256_hex(&input)
}

fn sources(root: &Path) -> Result<Vec<SourceText>, String> {
    let surface = surface(root)?;
    let mut out = vec![
        SourceText { name: "instructions".into(), text: kelvin_ax::do_tool::INSTRUCTIONS.to_string() },
        SourceText { name: "instructions legacy".into(), text: kelvin_ax::codemode::INSTRUCTIONS.to_string() },
        SourceText { name: "surface open description".into(), text: surface.open_description.clone() },
        SourceText { name: "surface do description".into(), text: surface.do_description.clone() },
        SourceText { name: "surface open schema".into(), text: serde_json::to_string(&surface.open_schema).map_err(|e| e.to_string())? },
        SourceText { name: "surface do schema".into(), text: serde_json::to_string(&surface.do_schema).map_err(|e| e.to_string())? },
        SourceText { name: "tool attached open description".into(), text: surface.attached_open_description.clone() },
        SourceText { name: "tool attached do suffix".into(), text: surface.attached_do_suffix.clone() },
    ];
    for def in kelvin_ax::ax::TOOLS {
        out.push(SourceText { name: format!("tool {} description", def.name), text: def.description.to_string() });
        out.push(SourceText { name: format!("tool {} schema", def.name), text: serde_json::to_string(&(def.schema)()).map_err(|e| e.to_string())? });
    }
    out.push(SourceText { name: "tool execute description".into(), text: kelvin_ax::codemode::EXECUTE.to_string() });
    out.push(SourceText { name: "tool execute schema".into(), text: serde_json::to_string(&kelvin_ax::codemode::execute_schema()).map_err(|e| e.to_string())? });
    out.push(SourceText { name: "tool plugin description".into(), text: kelvin_ax::codemode::PLUGIN.to_string() });
    out.push(SourceText { name: "tool plugin schema".into(), text: serde_json::to_string(&kelvin_ax::codemode::plugin_schema()).map_err(|e| e.to_string())? });
    let mut search = String::new();
    for doc in kelvin_ax::codemode::docs() {
        search.push_str(&format!("{} {} {}\n", doc.name, doc.via, doc.about));
        for arg in &doc.args {
            search.push_str(&format!("{} {} {} {}\n", arg.name, arg.kind, arg.need, arg.about));
        }
    }
    out.push(SourceText { name: "search docs".into(), text: search });
    out.push(SourceText { name: "skill".into(), text: kelvin_ax::ax::shell::skill() });
    let types_path = root.join("crates/plugins/kelvin.d.ts");
    let types = fs::read_to_string(&types_path).map_err(|e| format!("read {}: {e}", types_path.display()))?;
    out.push(SourceText { name: "kelvin.d.ts".into(), text: types });
    Ok(out)
}

fn contains_token(line: &str, entry: &str) -> bool {
    let haystack: Vec<char> = line.to_lowercase().chars().collect();
    let needle: Vec<char> = entry.to_lowercase().chars().collect();
    if needle.is_empty() || needle.len() > haystack.len() {
        return false;
    }
    let boundary = |ch: char| !(ch.is_alphanumeric() || ch == '_');
    (0..=haystack.len() - needle.len()).any(|at| haystack[at..at + needle.len()] == needle[..] && (at == 0 || boundary(haystack[at - 1])) && (at + needle.len() == haystack.len() || boundary(haystack[at + needle.len()])))
}

fn deny_matches(sources: &[SourceText], denied: &[String]) -> Vec<String> {
    let mut problems = Vec::new();
    for source in sources {
        for (index, line) in source.text.lines().enumerate() {
            for entry in denied {
                if contains_token(line, entry) {
                    problems.push(format!("{}:{}: denied name {entry:?} in agent text", source.name, index + 1));
                }
            }
        }
    }
    problems
}

fn parse_deny(text: &str) -> Vec<String> {
    text.lines().map(str::trim).filter(|line| !line.is_empty()).map(str::to_string).collect()
}

fn parse_pin(text: &str) -> Result<Pinned, String> {
    let mut fields: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let (key, value) = line.split_once('=').ok_or_else(|| format!("agent-text-hash.txt line {line:?} is not key=value"))?;
        fields.insert(key.trim().to_string(), value.trim().to_string());
    }
    let get = |key: &str| fields.get(key).cloned().ok_or_else(|| format!("agent-text-hash.txt has no {key} line"));
    let number = |key: &str| -> Result<usize, String> { get(key)?.parse().map_err(|_| format!("agent-text-hash.txt {key} is not a number")) };
    Ok(Pinned {
        sha256: get("sha256")?,
        tools_list_bytes: number("tools_list_bytes")?,
        instructions_bytes: number("instructions_bytes")?,
        tools_list_ceiling_bytes: number("tools_list_ceiling_bytes")?,
        instructions_ceiling_bytes: fields.get("instructions_ceiling_bytes").map_or(Ok(INSTRUCTIONS_CEILING), |value| value.parse().map_err(|_| "agent-text-hash.txt instructions_ceiling_bytes is not a number".to_string()))?,
        always_on_ceiling_bytes: fields.get("always_on_ceiling_bytes").map_or(Ok(ALWAYS_ON_CEILING), |value| value.parse().map_err(|_| "agent-text-hash.txt always_on_ceiling_bytes is not a number".to_string()))?,
    })
}

fn pin_text(sha256: &str, tools_bytes: usize, instructions_bytes: usize, existing: Option<&Pinned>) -> String {
    let tools_ceiling = existing.map_or((tools_bytes * 105 + 99) / 100, |pin| pin.tools_list_ceiling_bytes);
    let always_on_ceiling = existing.map_or_else(|| ((tools_bytes + instructions_bytes) * 105 + 99) / 100, |pin| pin.always_on_ceiling_bytes).max(ALWAYS_ON_CEILING);
    format!("sha256={sha256}\ntools_list_bytes={tools_bytes}\ninstructions_bytes={instructions_bytes}\ntools_list_ceiling_bytes={tools_ceiling}\ninstructions_ceiling_bytes={}\nalways_on_ceiling_bytes={always_on_ceiling}\n", existing.map_or(INSTRUCTIONS_CEILING, |pin| pin.instructions_ceiling_bytes))
}

fn evaluate_hash(sha256: &str, tools_bytes: usize, instructions_bytes: usize, pin: &Pinned, text_changes: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if sha256 != pin.sha256 {
        problems.push(format!("agent text hash {sha256} does not match the pinned hash {} in xtask/checks/agent-text-hash.txt; run `cargo xtask agent-text --update` and add a one-line reason naming the new hash to docs/ax/text-changes.md", pin.sha256));
    }
    if tools_bytes != pin.tools_list_bytes || instructions_bytes != pin.instructions_bytes {
        problems.push(format!("agent text byte counts are tools/list {tools_bytes} B and instructions {instructions_bytes} B, pinned as {} B and {} B in xtask/checks/agent-text-hash.txt", pin.tools_list_bytes, pin.instructions_bytes));
    }
    if !text_changes.lines().any(|line| line.contains(&pin.sha256)) {
        problems.push(format!("no line in docs/ax/text-changes.md names the pinned hash {}; add the one-line reason for this text", pin.sha256));
    }
    if tools_bytes > pin.tools_list_ceiling_bytes {
        problems.push(format!("tools/list is {tools_bytes} B, over its ceiling of {} B in xtask/checks/agent-text-hash.txt", pin.tools_list_ceiling_bytes));
    }
    if instructions_bytes > pin.instructions_ceiling_bytes {
        problems.push(format!("instructions are {instructions_bytes} B, over the always-on instructions ceiling of {} B", pin.instructions_ceiling_bytes));
    }
    if tools_bytes + instructions_bytes > pin.always_on_ceiling_bytes {
        problems.push(format!("always-on text (tools/list plus instructions) is {} B, over the ceiling of {} B", tools_bytes + instructions_bytes, pin.always_on_ceiling_bytes));
    }
    problems
}

fn check_at(root: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let denied_path = root.join("xtask/checks/agent-text-deny.txt");
    let denied_text = fs::read_to_string(&denied_path).map_err(|e| format!("read {}: {e}", denied_path.display()))?;
    let denied = parse_deny(&denied_text);
    problems.extend(deny_matches(&sources(root)?, &denied));
    let served = served(root)?;
    let pin_path = root.join("xtask/checks/agent-text-hash.txt");
    let pin_text = fs::read_to_string(&pin_path).map_err(|e| format!("read {}: {e}", pin_path.display()))?;
    let pin = parse_pin(&pin_text)?;
    let changes_path = root.join("docs/ax/text-changes.md");
    let text_changes = fs::read_to_string(&changes_path).unwrap_or_default();
    problems.extend(evaluate_hash(&hash_of(&served), served.tools_bytes.len(), served.instructions.len(), &pin, &text_changes));
    problems.extend(crate::bench_agent::scoreboard::check_file(root));
    Ok(problems)
}

fn update_at(root: &Path) -> Result<(), String> {
    let served = served(root)?;
    let pin_path = root.join("xtask/checks/agent-text-hash.txt");
    let existing = fs::read_to_string(&pin_path).ok().and_then(|text| parse_pin(&text).ok());
    let text = pin_text(&hash_of(&served), served.tools_bytes.len(), served.instructions.len(), existing.as_ref());
    fs::write(&pin_path, &text).map_err(|e| format!("write {}: {e}", pin_path.display()))?;
    println!("agent-text: pinned hash {} (tools/list {} B, instructions {} B); add a one-line reason naming this hash to docs/ax/text-changes.md", hash_of(&served), served.tools_bytes.len(), served.instructions.len());
    Ok(())
}

pub fn run(args: &[&str]) -> ExitCode {
    let root = match crate::bench_agent::repo_top() {
        Ok(root) => root,
        Err(error) => {
            eprintln!("agent-text: {error}");
            return ExitCode::FAILURE;
        }
    };
    let outcome = match args {
        [] => match check_at(&root) {
            Ok(problems) => {
                for problem in &problems {
                    println!("{problem}");
                }
                if problems.is_empty() {
                    match served(&root) {
                        Ok(served) => println!("agent-text: ok, hash {} (tools/list {} B, instructions {} B), no denied names", hash_of(&served), served.tools_bytes.len(), served.instructions.len()),
                        Err(error) => println!("agent-text: {error}"),
                    }
                    Ok(ExitCode::SUCCESS)
                } else {
                    println!("agent-text: {} problems", problems.len());
                    Ok(ExitCode::FAILURE)
                }
            }
            Err(error) => Err(error),
        },
        ["--update"] => update_at(&root).map(|()| ExitCode::SUCCESS),
        _ => Err("usage: cargo xtask agent-text [--update]".into()),
    };
    match outcome {
        Ok(code) => code,
        Err(error) => {
            eprintln!("agent-text: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn fixture_root() -> PathBuf {
        let root = std::env::temp_dir().join(format!("kelvin-agent-text-a9c-{}", std::process::id()));
        if root.exists() {
            fs::remove_dir_all(&root).unwrap();
        }
        let surface_dir = root.join("crates/cli/src");
        fs::create_dir_all(&surface_dir).unwrap();
        fs::write(
            surface_dir.join("surface.rs"),
            concat!(
                "pub(crate) const INSTRUCTIONS: &str = kelvin_ax::do_tool::INSTRUCTIONS;\n",
                "const OPEN: &str = \"Opens a design.\";\n",
                "const DO: &str = \"Changes the design.\";\n",
                "fn open_schema() -> Value {\n",
                "    object(json!({ \"path\": { \"type\": \"string\" } }), &[\"path\"])\n",
                "}\n",
                "fn do_schema(takes_path: bool) -> Value {\n",
                "    let mut schema = object(json!({ \"code\": { \"type\": \"string\" }, \"items\": object(json!({ \"command\": { \"type\": \"string\" } }), &[\"command\"]) }), &[]);\n",
                "    if takes_path { schema[\"properties\"][\"path\"] = json!({ \"type\": \"string\", \"description\": \"Opens.\" }); }\n",
                "    schema\n",
                "}\n",
                "pub(crate) fn attached() -> Vec<Tool<Remote>> {\n",
                "    vec![Tool { name: \"open\".to_owned(), description: \"The digest of the design the app has open.\".to_owned() }, Tool { name: \"do\".to_owned(), description: format!(\"{DO} Attached: waits.\") }]\n",
                "}\n",
                "fn local_call() {}\n",
            ),
        )
        .unwrap();
        let types_dir = root.join("crates/plugins");
        fs::create_dir_all(&types_dir).unwrap();
        fs::write(types_dir.join("kelvin.d.ts"), "declare const kelvin: object;\n").unwrap();
        root
    }

    #[test]
    fn a_benchmark_part_in_agent_text_fails_the_check() {
        let root = fixture_root();
        let collected = sources(&root).unwrap();
        let names: BTreeSet<&str> = collected.iter().map(|source| source.name.as_str()).collect();
        for expected in ["instructions", "instructions legacy", "surface open description", "surface do description", "surface open schema", "surface do schema", "tool attached do suffix", "tool execute description", "tool plugin description", "search docs", "skill", "kelvin.d.ts"] {
            assert!(names.contains(expected), "collector is missing {expected}: {names:?}");
        }
        let mut mutated = collected.clone();
        for source in &mut mutated {
            source.text.push_str("\nC50");
        }
        let problems = deny_matches(&mutated, &["C50".to_string()]);
        let hit: BTreeSet<&str> = problems.iter().map(|problem| problem.split(':').next().unwrap_or_default()).collect();
        assert_eq!(hit.len(), collected.len(), "{problems:?}");
        assert!(problems.iter().all(|problem| problem.contains("C50")), "{problems:?}");
        let neutral = SourceText { name: "neutral".into(), text: "board.route {from:\"R4.1\", to:\"U7.3\"} kelvin.drc.local({parts:[\"Q2\"]}) nets:{\"1\":\"SIG\"} ref C501".into() };
        assert!(deny_matches(&[neutral], &["C50".to_string()]).is_empty());
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_text_change_without_the_hash_and_the_reason_fails() {
        let old = "board.route {from:\"R4.1\"}";
        let changed = "board.route {from:\"R4.2\"}";
        assert_eq!(old.len(), changed.len());
        let pin = Pinned {
            sha256: sha256_hex(old.as_bytes()),
            tools_list_bytes: old.len(),
            instructions_bytes: 0,
            tools_list_ceiling_bytes: 10_000,
            instructions_ceiling_bytes: 7_000,
            always_on_ceiling_bytes: 20_000,
        };
        let problems = evaluate_hash(&sha256_hex(changed.as_bytes()), changed.len(), 0, &pin, "");
        assert!(problems.iter().any(|problem| problem.contains("does not match the pinned hash")), "{problems:?}");
        assert!(problems.iter().any(|problem| problem.contains("text-changes.md")), "{problems:?}");
        let reason = format!("- {} changed one example pin\n", pin.sha256);
        assert!(evaluate_hash(&pin.sha256.clone(), pin.tools_list_bytes, 0, &pin, &reason).is_empty());
    }
}

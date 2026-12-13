use std::path::Path;

use kelvin_ax::ax::Syntax;
use kelvin_ax::do_tool::{self, Answer};
use kelvin_engine::ax::toon;
use serde_json::{Value, json};

use crate::mcp::{Hints, Tool, ToolOutput};
use crate::session::{Remote, Session, agent_create, agent_open, agent_project, agent_query, agent_tools, agent_vcs, forward};

type Inner<S> = fn(&mut S, &str, Value) -> Result<ToolOutput, String>;

const OPEN: &str = "Design digest in mm: board, layers, counts, pours, net classes, reference ranges, sheets, unrouted. `do` can open path itself. focus adds one item, check adds violations (erc for schematic).";

const DO_HEAD: &str = "Read or edit via code (JavaScript body, kelvin.*), plan (ordered commands), plugin or undo. ";
const DO_PATH: &str = "path opens a design on the first call; create: true makes a new project there. ";
const DO_ATTACHED: &str = "The user reviews each proposal or lets changes apply in memory and reviews the run. Saving in run mode waits for approval. Cancelling withdraws a pending proposal. ";
const DO_TAIL: &str = "After a change it runs DRC and ERC and returns what got worse or better than the saved files, new violations as #handles any name takes. save: true writes only if files gain no error, keep design rules, and no pad leaves its net; a refusal says why and, where allowed on purpose, the accept: [..] that allows it. preview: true changes nothing. verify narrows checks; none skips them and the save guards. wait/limit/job/stop/discard/from: long runs, see instructions. plugin scaffold returns two files' text; overwrite them, then test or run {id, params}, with save: true on the run.";

fn object(properties: Value, required: &[&str]) -> Value {
    let mut schema = json!({ "type": "object", "properties": properties });
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

fn open_schema() -> Value {
    object(
        json!({
            "path": { "type": "string" },
            "focus": { "type": "string", "description": "One part, pad, net or symbol." },
            "check": { "type": "boolean", "description": "Add the violations." },
            "erc": { "type": "boolean", "description": "With check: the schematic." },
            "discard": { "type": "boolean", "description": "Lose unsaved changes; read files again." },
        }),
        &["path"],
    )
}

fn do_schema(takes_path: bool) -> Value {
    let mut schema = object(
        json!({
            "code": { "type": "string", "description": "`return` the answer." },
            "plan": { "type": "array", "items": object(json!({ "command": { "type": "string" }, "args": { "type": "object" } }), &["command"]), "description": "Engine commands, in order." },
            "plugin": { "type": "object", "description": "action list/scaffold/test/run/reload, id, params." },
            "undo": { "type": "string" },
            "checkpoint": { "type": "string" },
            "preview": { "type": "boolean" },
            "verify": { "enum": ["drc", "erc", "both", "none"], "description": "none skips checks and gates; writes unchecked." },
            "save": { "type": "boolean" },
            "accept": { "type": "array", "items": { "enum": ["rules", "capped", "no_check"] }, "description": "Held reasons a save refusal names." },
            "key": { "type": "string" },
            "limit": { "type": "integer" },
            "wait": { "type": "integer" },
            "job": { "type": "string" },
            "from": { "type": "integer" },
            "stop": { "type": "boolean" },
            "discard": { "type": "boolean" },
            "why": { "type": "string", "description": "Activity shown in Kelvin (80 characters)." },
        }),
        &[],
    );
    if takes_path {
        schema["properties"]["path"] = json!({ "type": "string", "description": "Opened first: a project folder or design file." });
        schema["properties"]["create"] = json!({ "type": "boolean", "description": "New empty project at path." });
        schema["properties"]["recover"] = json!({ "type": "boolean" });
    }
    schema
}

fn do_description(attached: bool) -> String {
    format!("{DO_HEAD}{}{DO_TAIL}", if attached { DO_ATTACHED } else { DO_PATH })
}

fn default_hints(name: &str) -> Hints {
    match name {
        "search" => Hints { read_only: true, destructive: false, idempotent: true, open_world: false },
        "render" => Hints { read_only: false, destructive: false, idempotent: true, open_world: false },
        _ => Hints::unspecified(),
    }
}

pub(crate) fn tools() -> Vec<Tool<Session>> {
    let mut kept: Vec<Tool<Session>> = agent_tools().into_iter().filter(|tool| matches!(tool.name.as_str(), "render" | "search")).map(|tool| Tool { call: local_call, title: if tool.name == "search" { "Search" } else { "Render" }, hints: default_hints(&tool.name), ..tool }).collect();
    let mut tools = vec![
        Tool { name: "open".to_owned(), title: "Open", description: OPEN.to_owned(), input_schema: open_schema(), hints: Hints { read_only: false, destructive: true, idempotent: true, open_world: false }, call: open_local },
        Tool { name: "do".to_owned(), title: "Do", description: do_description(false), input_schema: do_schema(true), hints: Hints { read_only: false, destructive: false, idempotent: false, open_world: false }, call: do_local },
    ];
    tools.append(&mut kept);
    tools
}

pub(crate) fn attached() -> Vec<Tool<Remote>> {
    let attach_open = object(json!({ "focus": { "type": "string" }, "check": { "type": "boolean" }, "erc": { "type": "boolean" } }), &[]);
    let mut tools = vec![
        Tool { name: "open".to_owned(), title: "Open", description: "The digest of the design the app has open: board, layers, counts, pours, net classes, reference ranges, sheets, unrouted. `focus` adds one part, pad, net or symbol; `check` adds the violations.".to_owned(), input_schema: attach_open, hints: Hints { read_only: true, destructive: false, idempotent: true, open_world: false }, call: open_remote },
        Tool { name: "do".to_owned(), title: "Do", description: do_description(true), input_schema: do_schema(false), hints: Hints { read_only: false, destructive: false, idempotent: false, open_world: false }, call: do_remote },
    ];
    tools.extend(agent_tools().into_iter().filter(|tool| matches!(tool.name.as_str(), "render" | "search")).map(|tool| { let hints = default_hints(&tool.name); let title = if tool.name == "search" { "Search" } else { "Render" }; Tool { name: tool.name, title, description: tool.description, input_schema: tool.input_schema, hints, call: forward_do } }));
    tools
}

fn local_call(session: &mut Session, tool: &str, args: Value) -> Result<ToolOutput, String> {
    session.syntax = Syntax::Do;
    let tools = agent_tools();
    let def = tools.iter().find(|def| def.name == tool).ok_or_else(|| format!("no tool {tool}"))?;
    (def.call)(session, tool, args)
}

fn same_project(one: &Path, other: &Path) -> bool {
    let stem = |path: &Path| std::fs::canonicalize(path).ok().map(|path| path.with_extension(""));
    stem(one).is_some_and(|one| stem(other) == Some(one))
}

const UNSAVED: &str = "the open design has unsaved changes. Save them (do {save: true}), take them back (do {undo: \"undo\"}), or open with discard: true to lose them";

fn is_open(session: &Session, asked: &str) -> bool {
    session.opened.as_deref().is_some_and(|opened| same_project(opened, &kelvin_ax::ax::design_file(Path::new(asked)).unwrap_or_else(|| asked.into())))
}

fn open_local(session: &mut Session, _: &str, args: Value) -> Result<ToolOutput, String> {
    session.syntax = Syntax::Do;
    let discard = args["discard"] == true;
    let same = !discard && args["path"].as_str().is_some_and(|asked| is_open(session, asked));
    let unsaved = session.has_unsaved();
    if unsaved && !discard && !same {
        return Err(UNSAVED.to_owned());
    }
    let digest = if same && (unsaved || session.engine.as_ref().is_some_and(|engine| engine.disk_changes().is_empty())) {
        let note = if unsaved { "note: this is the open design with its unsaved changes; discard: true reads the files again" } else { "note: this design is already open; undo history is kept; discard: true reads the files again" };
        let mut digest = local_call(session, "summary", json!({}))?;
        digest.text = format!("{note}\n{}", digest.text);
        digest
    } else {
        agent_open(session, "open", json!({ "path": args["path"] }))?
    };
    let mut reply = open_more(session, local_call, &args, digest)?;
    if let Some(engine) = &session.engine {
        if discard {
            session.recovery.keep_current(engine);
        }
        if let Some(note) = session.recovery.note(engine) {
            reply.text = format!("{note}\n{}", reply.text);
        }
    }
    Ok(reply)
}

fn forward_do(remote: &mut Remote, tool: &str, mut args: Value) -> Result<ToolOutput, String> {
    if !matches!(tool, "execute" | "plugin") {
        args["syntax"] = json!("do");
    }
    forward(remote, tool, args)
}

fn open_remote(remote: &mut Remote, _: &str, args: Value) -> Result<ToolOutput, String> {
    let digest = forward_do(remote, "summary", json!({}))?;
    open_more(remote, forward_do, &args, digest)
}

fn open_more<S>(state: &mut S, inner: Inner<S>, args: &Value, mut digest: ToolOutput) -> Result<ToolOutput, String> {
    if let Some(focus) = args["focus"].as_str() {
        let detail = inner(state, "summary", json!({ "of": focus }))?;
        digest.text = format!("{}\n{}", digest.text, detail.text);
    }
    if args["check"].as_bool() == Some(true) {
        let erc = args["erc"].as_bool() == Some(true);
        let report = inner(state, "check", if erc { json!({ "erc": true }) } else { json!({}) })?;
        digest.text = format!("{}\n{}", digest.text, report.text);
    }
    Ok(digest)
}

fn answer_of(output: ToolOutput) -> Answer {
    Answer { text: output.text, png_base64: output.png_base64 }
}

fn output_of(answer: Answer) -> ToolOutput {
    ToolOutput { text: answer.text, png_base64: answer.png_base64 }
}

fn do_local(session: &mut Session, _: &str, mut args: Value) -> Result<ToolOutput, String> {
    session.syntax = Syntax::Do;
    let path = args.as_object_mut().and_then(|given| given.remove("path")).filter(|path| !path.is_null());
    let create = match args.as_object_mut().and_then(|given| given.remove("create")).filter(|value| !value.is_null()) {
        None => false,
        Some(Value::Bool(value)) => value,
        Some(other) => return Err(format!("do: create takes true or false, not {other}")),
    };
    let path = path.map(|path| path.as_str().map(str::to_owned).ok_or("do: path is the text of a file or folder path")).transpose()?;
    let recover = match args.as_object_mut().and_then(|given| given.remove("recover")) {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => value,
        Some(other) => return Err(format!("do: recover takes true or false, not {other}")),
    };
    if recover && (create || args.as_object().is_some_and(|given| !given.is_empty())) {
        return Err("do: recover takes no other argument than path".to_owned());
    }
    let mut created = String::new();
    let mut retried_create = false;
    if create {
        let Some(path) = path else { return Err("do: create: true needs a path to make the new project at".to_owned()) };
        let (key, no_action) = do_tool::validate_create(&args)?;
        let before = key.as_deref().map(|key| session.keys.created(key, &path, &args)).transpose()?.flatten();
        let digest = match before {
            Some(Some(first)) => return Ok(output_of(first)),
            Some(_) => {
                retried_create = true;
                None
            }
            None => {
                if session.has_unsaved() && !is_open(session, &path) {
                    return Err(UNSAVED.to_owned());
                }
                let digest = agent_create(session, "open", json!({ "path": path }))?;
                if let Some(key) = key {
                    session.keys.store_created(key, path, &args);
                }
                Some(digest)
            }
        };
        if no_action && let Some(digest) = digest {
            session.keys.store_created_reply(&digest.text, &digest.png_base64);
            return Ok(digest);
        }
        let stem = session.opened.as_ref().and_then(|opened| opened.file_stem()).map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default();
        let files = ["kicad_pro", "kicad_sch", "kicad_pcb"].map(|extension| format!("{stem}.{extension}"));
        if !retried_create {
            created = format!("{}\n", toon::to_string(&json!({ "created": files })));
        }
    } else if let Some(path) = path
        && !is_open(session, &path)
    {
        if session.has_unsaved() {
            return Err(UNSAVED.to_owned());
        }
        if let Some(key) = args["key"].as_str() {
            session.keys.check_new_project(key)?;
        }
        agent_open(session, "open", json!({ "path": path }))?;
    }
    if recover {
        return if session.has_unsaved() { Err(UNSAVED.to_owned()) } else { session.recover() };
    }
    let mut keys = std::mem::take(&mut session.keys);
    let outcome = do_tool::run(session, &mut keys, |session, tool, mut args| {
        if let Some(map) = args.as_object_mut() {
            map.remove("why");
        }
        match tool {
            "query" => agent_query(session, args),
            "vcs" => agent_vcs(session, args),
            "project" => agent_project(session, args),
            _ => local_call(session, tool, args),
        }
    }.map(answer_of), args).map(output_of).map_err(|error| format!("{created}{error}"));
    session.keys = keys;
    session.keep_copy(false);
    let mut reply = outcome?;
    reply.text.insert_str(0, &created);
    if let Some(engine) = &session.engine
        && let Some(note) = session.recovery.note(engine)
    {
        reply.text = format!("{note}\n{}", reply.text);
    }
    if create {
        session.keys.store_created_reply(&reply.text, &reply.png_base64);
    }
    Ok(reply)
}

fn do_remote(remote: &mut Remote, _: &str, args: Value) -> Result<ToolOutput, String> {
    let mut keys = std::mem::take(&mut remote.keys);
    let outcome = do_tool::run(remote, &mut keys, |remote, tool, args| forward_do(remote, tool, args).map(answer_of), args).map(output_of);
    remote.keys = keys;
    outcome
}

#[cfg(test)]
mod tests {
    use kelvin_ax::access::{Access, Level};
    use serde_json::{Value, json};

    use crate::session::Session;

    #[test]
    fn open_of_the_open_design_keeps_the_undo_history() {
        let dir = crate::replay::scratch("cli-reopen");
        let board = dir.join("t.kicad_pcb");
        std::fs::write(&board, "(kicad_pcb (version 20260206) (generator \"pcbnew\") (generator_version \"10.0\") (general (thickness 1.6)) (paper \"A4\") (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user)))").unwrap();
        std::fs::write(dir.join("t.kicad_pro"), "{}").unwrap();
        let mut session = Session::new(None);
        let tools = super::tools();
        let mut call = |name: &str, args: Value| (tools.iter().find(|tool| tool.name == name).unwrap().call)(&mut session, name, args).map(|out| out.text);
        call("open", json!({ "path": board })).unwrap();
        call("do", json!({ "plan": [{ "command": "board.set_page_settings", "args": { "title": "agent" } }], "save": true, "verify": "none" })).unwrap();
        let again = call("open", json!({ "path": board })).unwrap();
        assert!(again.starts_with("note: this design is already open"), "{again}");
        call("do", json!({ "undo": "undo", "save": true, "verify": "none" })).unwrap();
        assert!(!std::fs::read_to_string(&board).unwrap().contains("agent"), "the undo reached back past the second open");
        let fresh = call("open", json!({ "path": board, "discard": true })).unwrap();
        assert!(!fresh.starts_with("note:"), "{fresh}");
        drop(session);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_file_outside_the_project_is_refused_below_level_all() {
        let dir = crate::replay::scratch("cli-plan-outside");
        let board = dir.join("t.kicad_pcb");
        std::fs::write(&board, "(kicad_pcb (version 20260206) (generator \"pcbnew\") (generator_version \"10.0\") (general (thickness 1.6)) (paper \"A4\") (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user)))").unwrap();
        std::fs::write(dir.join("t.kicad_pro"), "{}").unwrap();
        let outside = dir.parent().unwrap().join(format!("kelvin-outside-{}", std::process::id()));
        std::fs::create_dir_all(&outside).unwrap();
        std::fs::write(outside.join("x.net"), "(export (version D))").unwrap();
        let mut session = Session::new(None);
        let tools = super::tools();
        let plan = |netlist: &str| json!({ "plan": [{ "command": "board.import_netlist", "args": { "netlist": netlist } }], "verify": "none" });
        let refused = {
            let mut call = |name: &str, args: Value| (tools.iter().find(|tool| tool.name == name).unwrap().call)(&mut session, name, args).map(|out| out.text);
            call("open", json!({ "path": board })).unwrap();
            call("do", plan("../x.net")).unwrap()
        };
        assert!(refused.contains("board.import_netlist") && refused.contains("inside the project folder") && refused.contains("stopped at step 1"), "{refused}");
        #[cfg(unix)]
        {
            let link = dir.join("link.net");
            std::os::unix::fs::symlink(outside.join("x.net"), &link).unwrap();
            let mut call = |name: &str, args: Value| (tools.iter().find(|tool| tool.name == name).unwrap().call)(&mut session, name, args).map(|out| out.text);
            let refused = call("do", plan(&link.display().to_string())).unwrap();
            assert!(refused.contains("inside the project folder"), "{refused}");
        }
        session.access = Access::new(Level::All);
        let missing = outside.join("missing.net");
        let mut call = |name: &str, args: Value| (tools.iter().find(|tool| tool.name == name).unwrap().call)(&mut session, name, args).map(|out| out.text);
        let allowed = call("do", plan(&missing.display().to_string())).unwrap();
        assert!(!allowed.contains("inside the project folder") && !allowed.contains("needs level"), "{allowed}");
        assert!(allowed.contains("board.import_netlist") && allowed.contains("stopped at step 1"), "{allowed}");
        std::fs::remove_dir_all(&outside).ok();
        drop(session);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refused_create_requests_leave_the_path_session_and_retry_key_untouched() {
        let dir = crate::replay::scratch("cli-create-preview");
        let path = dir.join("project/New.kicad_pro");
        let change = super::tools().into_iter().find(|tool| tool.name == "do").unwrap();
        let mut session = Session::new(None);
        for mut args in [
            json!({"preview":true}),
            json!({"preview":true,"code":"return 7"}),
            json!({"preview":true,"code":"throw Error('stop')"}),
            json!({"preview":"yes"}),
            json!({"unexpected":true}),
            json!({"plan":[{"command":"unknown"}]}),
            json!({"plan":[{"command":"unknown"}],"code":"return 1"}),
            json!({"recover":true}),
            json!({"verify":"maybe"}),
        ] {
            args["path"] = json!(path);
            args["create"] = json!(true);
            args["key"] = json!("first");
            let result = (change.call)(&mut session, "do", args.clone());
            assert!(!path.parent().unwrap().exists(), "created a directory for {args}");
            assert!(result.is_err() && session.opened.is_none() && session.engine.is_none(), "{args}");
        }
        (change.call)(&mut session, "do", json!({"path":path,"create":true,"key":"first"})).unwrap();
        for extension in ["kicad_pro", "kicad_sch", "kicad_pcb"] {
            assert!(std::fs::metadata(path.with_extension(extension)).unwrap().len() > 0);
        }
        drop(session);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_retried_keyed_create_returns_the_first_result() {
        let dir = crate::replay::scratch("cli-create-retry");
        let change = super::tools().into_iter().find(|tool| tool.name == "do").unwrap();
        let mut session = Session::new(None);
        let mut call = |args: Value| (change.call)(&mut session, "do", args).map(|out| out.text);
        let bare = json!({ "path": dir.join("bare.kicad_pro"), "create": true, "key": "bare" });
        let first = call(bare.clone()).unwrap();
        assert_eq!(call(bare).unwrap(), format!("repeated: true\n{first}"));
        let coded = json!({ "path": dir.join("coded.kicad_pro"), "create": true, "key": "coded", "code": "return 7" });
        let first = call(coded.clone()).unwrap();
        assert!(first.contains("created[3]") && first.contains("result: 7"), "{first}");
        let mut different = coded.clone();
        different["code"] = json!("return 8");
        assert!(call(different).unwrap_err().contains("different request"));
        assert_eq!(call(coded).unwrap(), format!("repeated: true\n{first}"));
        let throws = json!({ "path": dir.join("throws.kicad_pro"), "create": true, "key": "throws", "code": "throw new Error('boom')" });
        for first in [true, false] {
            let failed = call(throws.clone()).unwrap_err();
            assert_eq!(failed.contains("created[3]"), first, "{failed}");
            assert!(failed.contains("boom"), "{failed}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn always_on_texts() -> Vec<String> {
        let mut texts: Vec<String> = super::tools().iter().map(|tool| tool.description.clone()).collect();
        texts.extend(super::attached().iter().map(|tool| tool.description.clone()));
        texts.push(kelvin_ax::do_tool::instructions(false));
        texts.push(kelvin_ax::do_tool::instructions(true));
        texts
    }

    fn dotted_names(text: &str, prefix: &str) -> Vec<String> {
        let mut names = Vec::new();
        let mut rest = text;
        while let Some(at) = rest.find(prefix) {
            let bounded = at == 0 || !rest[..at].chars().last().is_some_and(|held: char| held.is_ascii_alphanumeric() || held == '_' || held == '.');
            let tail = &rest[at..];
            let end = tail.find(|held: char| !(held.is_ascii_alphanumeric() || held == '_' || held == '.')).unwrap_or(tail.len());
            let name = tail[..end].trim_end_matches('.').to_owned();
            if bounded && name.len() > prefix.len() && !names.contains(&name) {
                names.push(name);
            }
            rest = &tail[end.max(1)..];
        }
        names
    }

    #[test]
    fn every_name_in_the_always_on_text_exists() {
        let known: Vec<String> = kelvin_ax::codemode::docs().iter().map(|doc| doc.name.clone()).collect();
        let resolves = |name: &str| known.iter().any(|held| held == name || held == &format!("kelvin.{name}"));
        for text in always_on_texts() {
            let mut names = dotted_names(&text, "kelvin.");
            names.extend(dotted_names(&text, "board."));
            names.extend(dotted_names(&text, "zone."));
            names.extend(dotted_names(&text, "item."));
            for name in names {
                assert!(resolves(&name), "the always-on text names {name}, which does not exist: {text}");
            }
        }
        let property_names = |schema: &Value| -> Vec<String> { schema["inputSchema"]["properties"].as_object().map(|props| props.keys().cloned().collect()).unwrap_or_default() };
        let local = super::tools().into_iter().find(|tool| tool.name == "do").unwrap();
        let local_keys = property_names(&crate::mcp::list_entry(&local));
        for key in ["code", "plan", "plugin", "undo", "path", "create", "recover", "save", "preview", "verify", "accept", "wait", "limit", "job", "stop", "discard", "from"] {
            assert!(local_keys.iter().any(|held| held == key), "the local do schema has no {key}");
        }
        let attached = super::attached().into_iter().find(|tool| tool.name == "do").unwrap();
        let attached_keys = property_names(&crate::mcp::list_entry(&attached));
        for key in ["code", "plan", "plugin", "undo", "save", "preview", "verify", "accept", "wait", "limit", "job", "stop", "discard", "from"] {
            assert!(attached_keys.iter().any(|held| held == key), "the attached do schema has no {key}");
        }
        assert!(!kelvin_ax::do_tool::instructions(true).contains("recover"), "the attached instructions name recover, which the attached do does not take");
    }

    #[test]
    fn the_text_does_not_name_a_benchmark_part() {
        let denied = ["rail_mismatch", "missing_3d", "ref-range-delimiter", "repeat_sheet"];
        for text in always_on_texts() {
            for word in &denied {
                assert!(!text.contains(word), "the always-on text names {word}: {text}");
            }
        }
    }
}

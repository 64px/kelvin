use serde_json::{Map, Value, json};

pub struct ToolDef {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
}

pub const SCRIPTED: [&str; 2] = ["find", "query"];

pub const TOOLS: [ToolDef; 10] = [
    ToolDef {
        name: "summary",
        description: "Open design: board, layers, counts, unrouted, DRC and ERC totals, sheets. `of` details a part (U1), pad (U1.3), net or symbol. Lengths in mm; run `next` hints as written.",
        schema: summary_schema,
    },
    ToolDef {
        name: "find",
        description: "Lists the parts, symbols, power symbols, pads, holes (pad and via drills), nets, tracks, vias, zones, shapes (also called graphics), pins, wires, labels, sheets or fields that match every filter given, nearest first with `near`. `ref` on nets, tracks and vias means those on the part's pads. With `near` and no `kind`, lists every kind around the target. Tracks, vias, zones and shapes carry an `id`; other kinds show it when `fields` asks.",
        schema: find_schema,
    },
    ToolDef {
        name: "check",
        description: "DRC on the board, a `box`, `near` a target, or `parts`; ERC with `erc`; review with `review`. Violations by rule: place, items, fix. Scoped checks skip board-wide rules.",
        schema: check_schema,
    },
    ToolDef {
        name: "render",
        description: "PNG. Crop by part, pad, net, symbol, box or last violation.",
        schema: render_schema,
    },
    ToolDef {
        name: "edit",
        description: "Runs commands. Undo covers design edits only. Files stay on disk. Use execute units. preview:true writes nothing.",
        schema: edit_schema,
    },
    ToolDef { name: "query", description: "Runs a read-only engine query by name, such as one `search` lists with `via: query`. Ids and lengths in `args` follow `edit`.", schema: query_schema },
    ToolDef {
        name: "search",
        description: "Find by task, name or guide:design. Separate requests with ;. Use the listed tool prefix.",
        schema: search_schema,
    },
    ToolDef {
        name: "open",
        description: "Opens a design. Only discard:true abandons unsaved edits.",
        schema: open_schema,
    },
    ToolDef { name: "save", description: "Writes changed documents like KiCad; a changed sheet writes all sheets.", schema: save_schema },
    ToolDef { name: "undo", description: "Undo the last change; `redo: true` redoes it.", schema: undo_schema },
];


fn mm_box() -> Value {
    json!({ "type": "array", "items": { "type": "number" }, "description": "[x1,y1,x2,y2] mm" })
}

fn place() -> Value {
    json!({ "type": ["string", "array"], "items": { "type": "number" }, "description": "Name or [x,y] mm." })
}

fn object(properties: Value, required: &[&str]) -> Value {
    let mut schema = json!({ "type": "object", "properties": properties });
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

fn summary_schema() -> Value {
    object(json!({ "of": { "type": "string", "description": "Part, pad, net, symbol, or `id:<uuid>`." } }), &[])
}

fn find_schema() -> Value {
    object(
        json!({
            "kind": { "enum": ["part", "symbol", "power", "pad", "hole", "net", "track", "via", "zone", "shape", "graphic", "pin", "label", "sheet", "field", "text", "wire"] },
            "ref": { "type": "string", "description": "Ref glob." },
            "value": { "type": "string", "description": "Value glob." },
            "net": { "type": "string", "description": "Net glob." },
            "name": { "type": "string", "description": "Name glob." },
            "text": { "type": "string", "description": "Text glob." },
            "field": { "type": "string", "description": "Field name glob." },
            "layer": { "type": "string", "description": "Layer." },
            "near": place(),
            "radius": { "type": "number", "description": "Around near (mm)." },
            "box": mm_box(),
            "fields": { "type": "array", "items": { "type": "string" }, "description": "Columns." },
            "limit": { "type": "integer", "description": "Default 50." },
            "from": { "type": "integer", "minimum": 0 },
        }),
        &[],
    )
}

fn check_schema() -> Value {
    object(
        json!({
            "erc": { "type": "boolean" },
            "review": { "type": "boolean" },
            "checks": { "type": "array", "items": { "type": "string" }, "description": "Review: power, decoupling, crystal, pairs, thermal." },
            "pin": { "type": "boolean" },
            "box": mm_box(),
            "near": place(),
            "radius": { "type": "number", "description": "mm around `near`. Default 5." },
            "parts": { "type": "array", "items": { "type": "string" }, "description": "Parts, pads or ids; keeps their violations." },
            "per_rule": { "type": "integer", "description": "Default 3." },
            "from": { "type": "integer" },
        }),
        &[],
    )
}

fn marks_schema() -> Value {
    json!({
        "type": "array",
        "items": {
            "required": ["label"],
            "oneOf": [{ "required": ["at"] }, { "required": ["from", "to"] }, { "required": ["box"] }],
            "properties": { "box": { "minItems": 4, "maxItems": 4 } },
        },
        "description": "mm, color?",
    })
}

fn render_schema() -> Value {
    object(
        json!({
            "view": { "enum": ["board", "schematic", "3d", "footprint", "symbol"], "default": "board" },
            "focus": { "type": "string" },
            "violation": { "type": "integer" },
            "finding": { "type": "string" },
            "box": mm_box(),
            "sheet": { "type": "string", "description": "Page number." },
            "annotate": { "type": "array", "items": { "enum": ["refs", "nets", "drc", "ratsnest", "pads"] } },
            "size": { "type": "integer", "minimum": 64 },
            "marks": marks_schema(),
            "save": { "type": "string", "description": ".png path" },
            "overwrite": { "type": "boolean" },
            "show": { "type": "boolean" },
            "save_size": { "type": "integer" },
            "changes": { "type": "boolean" },
            "side": { "enum": ["front", "back", "top", "bottom"], "description": "2D not mirrored" },
            "layers": { "type": "array", "items": { "type": "string" } },
            "of": { "type": "string" },
            "look": { "enum": ["text"] },
        }),
        &[],
    )
}

fn edit_schema() -> Value {
    object(
        json!({
            "calls": {
                "type": "array",
                "items": object(json!({ "command": { "type": "string" }, "args": { "type": "object" } }), &["command"]),
            },
            "preview": { "type": "boolean" },
        }),
        &["calls"],
    )
}

fn query_schema() -> Value {
    object(json!({ "name": { "type": "string" }, "args": { "type": "object" }, "from": { "type": "integer" }, "limit": { "type": "integer", "description": "Items per list. Default 50." } }), &["name"])
}

fn search_schema() -> Value {
    object(json!({ "query": { "type": "string" }, "detail": { "type": "boolean" }, "limit": { "type": "integer", "default": 5 }, "from": { "type": "integer" } }), &["query"])
}

fn open_schema() -> Value {
    object(json!({ "path": { "type": "string" }, "discard": { "type": "boolean" } }), &["path"])
}

fn save_schema() -> Value {
    object(json!({}), &[])
}

fn undo_schema() -> Value {
    object(json!({ "redo": { "type": "boolean" } }), &[])
}

const ATTACHED_DO_ARGS: [&str; 20] = ["code", "look", "plan", "setup", "plugin", "undo", "checkpoint", "preview", "verify", "save", "accept", "key", "limit", "wait", "job", "from", "why", "expected_rules", "select", "snapshot"];
const STANDALONE_DO_ARGS: [&str; 5] = ["deliver", "replace_missing", "drop_copper", "stop", "discard"];
const ATTACHED_OPEN_ARGS: [&str; 3] = ["focus", "check", "erc"];
const APP_HOLDS: &str = "this server is attached to the app, which holds the design";

fn property<'a>(schema: &'a mut Value, name: &str) -> Option<&'a mut Map<String, Value>> {
    schema.get_mut("properties")?.get_mut(name)?.as_object_mut()
}

fn keyword(schema: &mut Value, name: &str, key: &str, value: Value) {
    if let Some(held) = property(schema, name) {
        held.insert(key.to_owned(), value);
    }
}

pub fn constrain_do(schema: &mut Value) {
    let creates = property(schema, "create").is_some();
    if let Some(properties) = schema.get_mut("properties").and_then(Value::as_object_mut) {
        properties.remove("discard");
        if creates {
            properties.insert("drop_copper".to_owned(), json!({ "type": "boolean" }));
            properties.insert("replace_missing".to_owned(), json!({ "type": "boolean" }));
        } else {
            properties.remove("stop");
            properties.remove("drop_copper");
        }
    }
    keyword(schema, "undo", "pattern", json!("^(undo|redo|all|to:.+)$"));
    keyword(schema, "job", "pattern", json!("^[jr][0-9]+$"));
    keyword(schema, "from", "minimum", json!(0));
    for (name, said) in [
        ("key", "retry key"),
        ("snapshot", "params.snapshot"),
        ("select", "JSON pointers"),
        ("recover", "true also saves"),
        ("plugin", "action list/scaffold/test/run/reload"),
        ("expected_rules", "rule_id or rule_diff"),
        ("deliver", "save: folder, layout, bom_fields"),
    ] {
        keyword(schema, name, "description", json!(said));
    }
    if let Some(held) = property(schema, "why") {
        held.remove("description");
    }
}

pub fn constrain_open(schema: &mut Value) {
    keyword(schema, "check", "description", json!("Add violations"));
    keyword(schema, "discard", "description", json!("Drop unsaved edits"));
}

fn asks(value: &Value) -> bool {
    !matches!(value, Value::Null | Value::Bool(false))
}

pub fn attached_do_args(args: &Value) -> Result<(), String> {
    let Some(given) = args.as_object() else { return Ok(()) };
    let unknown: Vec<&str> = given
        .iter()
        .filter(|(name, value)| !ATTACHED_DO_ARGS.contains(&name.as_str()) && (asks(value) || !STANDALONE_DO_ARGS.contains(&name.as_str())))
        .map(|(name, _)| name.as_str())
        .collect();
    if unknown.is_empty() {
        return Ok(());
    }
    let takes = ATTACHED_DO_ARGS.join(", ");
    if unknown.contains(&"path") {
        return Err(format!("do has no argument path: {APP_HOLDS}; {takes} are all it takes"));
    }
    Err(format!("do has no argument {}; it takes {takes}", unknown.join(", ")))
}

pub fn attached_open_args(args: &Value) -> Result<(), String> {
    let Some(given) = args.as_object() else { return Ok(()) };
    let unknown: Vec<&str> = given.iter().filter(|(name, value)| !ATTACHED_OPEN_ARGS.contains(&name.as_str()) && asks(value)).map(|(name, _)| name.as_str()).collect();
    if unknown.is_empty() {
        return Ok(());
    }
    Err(format!("open has no argument {}: {APP_HOLDS}; ask the person to open the other project. {} are all it takes", unknown.join(", "), ATTACHED_OPEN_ARGS.join(", ")))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use regex::Regex;

    use super::*;
    use crate::do_tool::validate_create;

    fn admits(items: &Value, mark: &Value) -> bool {
        let has = |rule: &Value| rule["required"].as_array().unwrap().iter().all(|name| mark.get(name.as_str().unwrap()).is_some());
        let sized = items["properties"].as_object().unwrap().iter().all(|(name, rule)| {
            mark.get(name).and_then(Value::as_array).is_none_or(|held| {
                let length = held.len() as u64;
                rule["minItems"].as_u64().is_none_or(|least| length >= least) && rule["maxItems"].as_u64().is_none_or(|most| length <= most)
            })
        });
        has(items) && items["oneOf"].as_array().unwrap().iter().filter(|rule| has(rule)).count() == 1 && sized
    }

    #[test]
    fn contract_the_marks_schema_asks_a_label_and_one_whole_shape() {
        let items = render_schema()["properties"]["marks"]["items"].clone();
        for mark in [json!({"at":[87.5,118.5],"label":"gap"}), json!({"from":[86.5,119.5],"to":[88.5,119.5],"label":"span","color":"cyan"}), json!({"box":[95,105,115,125],"label":"zone"})] {
            assert!(admits(&items, &mark), "a mark render takes is refused: {mark}");
        }
        for mark in [json!({"at":[1,2]}), json!({"box":[1,2,3],"label":"short"}), json!({"from":[1,2],"label":"half"}), json!({"at":[1,2],"box":[1,2,3,4],"label":"two"}), json!({"label":"none"})] {
            assert!(!admits(&items, &mark), "a mark render refuses is admitted: {mark}");
        }
    }

    fn local_shape() -> Value {
        let names = ATTACHED_DO_ARGS.iter().chain(&STANDALONE_DO_ARGS).chain(&["path", "create", "recover"]).filter(|name| !["drop_copper", "replace_missing"].contains(name));
        let properties: Map<String, Value> = names.map(|name| ((*name).to_owned(), json!({}))).collect();
        json!({ "properties": properties })
    }

    #[test]
    fn contract_the_do_patterns_admit_exactly_the_words_do_reads() {
        let mut schema = local_shape();
        constrain_do(&mut schema);
        let pattern = |name: &str| Regex::new(schema["properties"][name]["pattern"].as_str().unwrap()).unwrap();
        for word in ["undo", "redo", "all", "to:v1", "back", "to:", "Undo", "undone", "redo all", ""] {
            let reads = !validate_create(&json!({ "undo": word })).unwrap_err().contains("undo takes");
            assert_eq!(pattern("undo").is_match(word), reads, "{word:?}");
        }
        for (id, ok) in [("j1", true), ("r12", true), ("1", false), ("r", false), ("job1", false), ("r1x", false)] {
            assert_eq!(pattern("job").is_match(id), ok, "{id}");
        }
    }

    #[test]
    fn contract_the_attached_do_takes_what_do_takes_less_the_standalone_keys() {
        let refusal = validate_create(&json!({ "zzz": 1 })).unwrap_err();
        let taken: BTreeSet<&str> = refusal.split_once("it takes ").unwrap().1.split(", ").filter(|name| !STANDALONE_DO_ARGS.contains(name)).collect();
        assert_eq!(ATTACHED_DO_ARGS.into_iter().collect::<BTreeSet<_>>(), taken);
        let refused = attached_do_args(&json!({ "foo": 1, "deliver": { "folder": "out" } })).unwrap_err();
        let (named, takes) = refused.split_once("; it takes ").unwrap();
        assert!(named.contains("foo") && named.contains("deliver"), "{refused}");
        assert!(!takes.split(", ").any(|name| STANDALONE_DO_ARGS.contains(&name)), "{refused}");
        assert_eq!(attached_do_args(&json!({ "code": "return 1", "deliver": null, "setup": null, "replace_missing": false, "discard": false })), Ok(()));
        for name in ["stop", "drop_copper", "discard"] {
            let error = attached_do_args(&json!({name:true})).unwrap_err();
            let (_, allowed) = error.split_once("; it takes ").unwrap();
            assert!(!allowed.split(", ").any(|key| key == name), "{error}");
        }
        let mut schema = local_shape();
        for name in ["path", "create", "recover", "deliver"] {
            schema["properties"].as_object_mut().unwrap().remove(name);
        }
        constrain_do(&mut schema);
        for name in schema["properties"].as_object().unwrap().keys() {
            assert!(ATTACHED_DO_ARGS.contains(&name.as_str()), "the attached schema offers {name}, which the call refuses");
        }
    }

    #[test]
    fn contract_an_attached_open_refuses_a_path_it_would_ignore() {
        for args in [json!({ "path": "other.kicad_pro" }), json!({ "discard": true }), json!({ "focus": "U1", "path": "" })] {
            let refused = attached_open_args(&args).unwrap_err();
            assert!(refused.contains(APP_HOLDS) && refused.contains("open the other project"), "{refused}");
        }
        assert!(attached_open_args(&json!({ "path": "x" })).unwrap_err().contains("argument path"));
        for args in [json!({}), json!({ "focus": "U1", "check": true, "erc": true }), json!({ "path": null, "discard": false })] {
            assert_eq!(attached_open_args(&args), Ok(()), "{args}");
        }
    }
}

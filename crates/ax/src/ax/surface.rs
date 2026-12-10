use serde_json::{Value, json};

pub struct ToolDef {
    pub name: &'static str,
    pub description: &'static str,
    pub schema: fn() -> Value,
}

pub const SCRIPTED: [&str; 2] = ["find", "query"];

pub const TOOLS: [ToolDef; 10] = [
    ToolDef {
        name: "summary",
        description: "The open design at a glance: board, layers, counts, unrouted, DRC and ERC totals, sheets. `of` details one part (U1), pad (U1.3), net or symbol. Lengths are mm; `next` hints run as written.",
        schema: summary_schema,
    },
    ToolDef {
        name: "find",
        description: "Lists the parts, symbols, pads, nets, tracks, vias, zones, shapes, pins, labels, sheets or fields that match every filter given, nearest first with `near`. Filters that do not apply to a kind are refused. `ref` on nets, tracks and vias means those on the part's pads. With `near` and no `kind`, lists every kind around the target. Tracks, vias, zones and shapes carry an `id`; other kinds show it when `fields` asks.",
        schema: find_schema,
    },
    ToolDef {
        name: "check",
        description: "DRC on the board, a `box`, `near` a target, or `parts`; ERC with `erc`; review with `review`. Violations by rule: place, items, fix. Scoped checks skip 18 board-wide rules and the 199-per-rule cap.",
        schema: check_schema,
    },
    ToolDef {
        name: "render",
        description: "PNG of the board, a sheet or a 3D view. `focus` crops to a part, pad, net or symbol; `violation` to one of the last check; `box` to an area; `marks` labels; `save` writes it.",
        schema: render_schema,
    },
    ToolDef {
        name: "edit",
        description: "Runs engine commands a script cannot, such as part.import (writes files), as one undo step. Names and lengths as in `execute`'s apply; `preview: true` changes nothing.",
        schema: edit_schema,
    },
    ToolDef { name: "query", description: "Runs a read-only engine query by name, such as one that `search` lists with `via: query`. Ids and lengths in `args` are read as in `edit`.", schema: query_schema },
    ToolDef {
        name: "search",
        description: "Finds kelvin calls, commands and queries by words: 5 per need, one line each with signature. Separate needs with `;`. How-to words return a recipe; an exact name, its arguments.",
        schema: search_schema,
    },
    ToolDef {
        name: "open",
        description: "Opens a .kicad_pro, .kicad_sch or .kicad_pcb and returns its summary; unsaved changes are dropped.",
        schema: open_schema,
    },
    ToolDef { name: "save", description: "Writes changed documents as KiCad does; one changed sheet writes every sheet.", schema: save_schema },
    ToolDef { name: "undo", description: "Takes back the last change; `redo: true` makes it again.", schema: undo_schema },
];


fn mm_box() -> Value {
    json!({ "type": "array", "items": { "type": "number" }, "description": "[x1, y1, x2, y2] mm." })
}

fn place() -> Value {
    json!({ "type": ["string", "array"], "items": { "type": "number" }, "description": "A name, or [x, y] mm." })
}

fn object(properties: Value, required: &[&str]) -> Value {
    let mut schema = json!({ "type": "object", "properties": properties });
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

fn summary_schema() -> Value {
    object(json!({ "of": { "type": "string", "description": "A part, pad, net, symbol or `id:<uuid>`." } }), &[])
}

fn find_schema() -> Value {
    object(
        json!({
            "kind": { "enum": ["part", "symbol", "pad", "net", "track", "via", "zone", "shape", "pin", "label", "sheet", "field"] },
            "ref": { "type": "string", "description": "Reference glob." },
            "value": { "type": "string", "description": "Value glob." },
            "net": { "type": "string", "description": "Net name glob." },
            "name": { "type": "string" },
            "text": { "type": "string" },
            "field": { "type": "string" },
            "layer": { "type": "string", "description": "Layer." },
            "near": place(),
            "radius": { "type": "number", "description": "Around near (mm)." },
            "box": mm_box(),
            "fields": { "type": "array", "items": { "type": "string" }, "description": "Columns." },
            "limit": { "type": "integer", "description": "Default 50." },
            "from": { "type": "integer" },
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

fn render_schema() -> Value {
    object(
        json!({
            "view": { "enum": ["board", "schematic", "3d", "footprint", "symbol"], "description": "Default board." },
            "focus": { "type": "string" },
            "violation": { "type": "integer" },
            "box": mm_box(),
            "sheet": { "type": "string", "description": "Page number." },
            "annotate": { "type": "array", "items": { "enum": ["refs", "nets", "drc", "ratsnest", "pads"] } },
            "size": { "type": "integer", "description": "Long side px, max 1000. Default 800." },
            "marks": { "type": "array", "description": "{at|from,to|box, label, color?} in mm." },
            "save": { "type": "string", "description": "Project .png path." },
            "show": { "type": "boolean" },
            "save_size": { "type": "integer" },
            "changes": { "type": "boolean" },
            "side": { "enum": ["top", "bottom"] },
            "layers": { "type": "array", "items": { "type": "string" } },
            "of": { "type": "string" },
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
    object(json!({ "name": { "type": "string" }, "args": { "type": "object" }, "limit": { "type": "integer", "description": "Items kept per list. Default 50." } }), &["name"])
}

fn search_schema() -> Value {
    object(json!({ "query": { "type": "string" }, "detail": { "type": "boolean", "description": "Every argument of each result." }, "limit": { "type": "integer", "description": "Default 5." }, "from": { "type": "integer" } }), &["query"])
}

fn open_schema() -> Value {
    object(json!({ "path": { "type": "string" } }), &["path"])
}

fn save_schema() -> Value {
    object(json!({}), &[])
}

fn undo_schema() -> Value {
    object(json!({ "redo": { "type": "boolean" } }), &[])
}

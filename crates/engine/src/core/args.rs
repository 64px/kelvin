use super::FileArg;
use serde_json::{Map, Value, json};

use crate::geom::V2;
use crate::kiid::Kiid;

use super::CommandError;
use super::commit::Commit;
use super::design::{Design, DocId};
use super::sch_create::screen_document;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    Id,
    Ids,
    Text,
    Texts,
    Integer,
    Length,
    Box,
    Json,
    Bool,
    Point,
    Points,
    Anchor,
    Anchors,
    Angle,
    FieldEdits,
    Number,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldEdit {
    pub reference: String,
    pub field: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Anchor {
    Point([i64; 2]),
    Pin { symbol: String, pin: String },
}

#[derive(Debug, Clone, Copy)]
pub struct ArgDef {
    pub name: &'static str,
    pub kind: ArgKind,
    pub required: bool,
    pub default: Option<&'static str>,
    pub description: &'static str,
    pub values: &'static [&'static str],
    pub file: Option<FileArg>,
}

impl ArgDef {
    pub const fn new(name: &'static str, kind: ArgKind, description: &'static str) -> ArgDef {
        ArgDef { name, kind, required: false, default: None, description, values: &[], file: None }
    }

    pub const fn required(self) -> ArgDef {
        ArgDef { required: true, ..self }
    }

    pub const fn default(self, json: &'static str) -> ArgDef {
        ArgDef { default: Some(json), ..self }
    }

    pub const fn values(self, values: &'static [&'static str]) -> ArgDef {
        ArgDef { values, ..self }
    }

    pub const fn file(self, role: FileArg) -> ArgDef {
        ArgDef { file: Some(role), ..self }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum ArgValue {
    Id(Kiid),
    Ids(Vec<Kiid>),
    Text(String),
    Texts(Vec<String>),
    Integer(i64),
    Length(i32),
    Box([i64; 4]),
    Json(Value),
    Bool(bool),
    Point([i64; 2]),
    Points(Vec<[i64; 2]>),
    Anchor(Anchor),
    Anchors(Vec<Anchor>),
    FieldEdits(Vec<FieldEdit>),
    Number(f64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Args {
    values: Vec<(&'static str, Option<ArgValue>)>,
}

impl Args {
    pub fn parse(defs: &'static [ArgDef], json: &Value) -> Result<Args, CommandError> {
        let empty = Map::new();
        let object = match json {
            Value::Null => &empty,
            Value::Object(object) => object,
            _ => return Err(CommandError::argument("args", "the arguments are a JSON object".to_string())),
        };
        if let Some(unknown) = object.keys().find(|key| !defs.iter().any(|def| def.name == *key)) {
            return Err(CommandError::argument(unknown, "the command has no argument of this name".to_string()));
        }
        let mut values = Vec::with_capacity(defs.len());
        for def in defs {
            let given = object.get(def.name).filter(|value| def.kind == ArgKind::Json || !value.is_null());
            let default = def.default.map(|text| serde_json::from_str(text).expect("a default is valid JSON"));
            let value = match given.or(default.as_ref()) {
                Some(value) => Some(parse_value(def, value).map_err(|reason| CommandError::argument(def.name, reason))?),
                None if def.required => return Err(CommandError::argument(def.name, "the argument is required".to_string())),
                None => None,
            };
            values.push((def.name, value));
        }
        Ok(Args { values })
    }

    fn get(&self, name: &str) -> Option<&ArgValue> {
        self.values.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no argument `{name}` in the table")).1.as_ref()
    }

    pub fn declares(&self, name: &str) -> bool {
        self.values.iter().any(|(n, _)| *n == name)
    }

    pub fn id(&self, name: &str) -> Kiid {
        match self.get(name) {
            Some(ArgValue::Id(id)) => *id,
            other => panic!("argument `{name}` is {other:?}, not an id"),
        }
    }

    pub fn ids(&self, name: &str) -> &[Kiid] {
        match self.get(name) {
            Some(ArgValue::Ids(ids)) => ids,
            other => panic!("argument `{name}` is {other:?}, not a list of ids"),
        }
    }

    pub fn text(&self, name: &str) -> &str {
        self.opt_text(name).unwrap_or_else(|| panic!("argument `{name}` has no value"))
    }

    pub fn opt_text(&self, name: &str) -> Option<&str> {
        match self.get(name) {
            Some(ArgValue::Text(text)) => Some(text),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not text"),
        }
    }

    pub fn texts(&self, name: &str) -> &[String] {
        match self.get(name) {
            Some(ArgValue::Texts(texts)) => texts,
            None => &[],
            other => panic!("argument `{name}` is {other:?}, not a list of text"),
        }
    }

    pub fn int(&self, name: &str) -> i64 {
        match self.get(name) {
            Some(ArgValue::Integer(value)) => *value,
            other => panic!("argument `{name}` is {other:?}, not an integer"),
        }
    }

    pub fn json(&self, name: &str) -> &Value {
        self.opt_json(name).unwrap_or_else(|| panic!("argument `{name}` has no value"))
    }

    pub fn opt_json(&self, name: &str) -> Option<&Value> {
        match self.get(name) {
            Some(ArgValue::Json(value)) => Some(value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a JSON value"),
        }
    }

    pub fn number(&self, name: &str) -> f64 {
        match self.get(name) {
            Some(ArgValue::Number(value)) => *value,
            other => panic!("argument `{name}` is {other:?}, not a number"),
        }
    }

    pub fn opt_number(&self, name: &str) -> Option<f64> {
        match self.get(name) {
            Some(ArgValue::Number(value)) => Some(*value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a number"),
        }
    }

    pub fn opt_box(&self, name: &str) -> Option<[i64; 4]> {
        match self.get(name) {
            Some(ArgValue::Box(value)) => Some(*value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a box"),
        }
    }

    pub fn opt_int(&self, name: &str) -> Option<i64> {
        match self.get(name) {
            Some(ArgValue::Integer(value)) => Some(*value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not an integer"),
        }
    }

    pub fn length(&self, name: &str) -> i32 {
        match self.get(name) {
            Some(ArgValue::Length(value)) => *value,
            other => panic!("argument `{name}` is {other:?}, not a length"),
        }
    }

    pub fn opt_length(&self, name: &str) -> Option<i32> {
        match self.get(name) {
            Some(ArgValue::Length(value)) => Some(*value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a length"),
        }
    }

    pub fn opt_id(&self, name: &str) -> Option<Kiid> {
        match self.get(name) {
            Some(ArgValue::Id(id)) => Some(*id),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not an id"),
        }
    }

    pub fn opt_ids(&self, name: &str) -> Option<&[Kiid]> {
        match self.get(name) {
            Some(ArgValue::Ids(ids)) => Some(ids),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a list of ids"),
        }
    }

    pub fn bool(&self, name: &str) -> bool {
        self.opt_bool(name).unwrap_or_else(|| panic!("argument `{name}` has no value"))
    }

    pub fn opt_bool(&self, name: &str) -> Option<bool> {
        match self.get(name) {
            Some(ArgValue::Bool(value)) => Some(*value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a boolean"),
        }
    }

    pub fn point(&self, name: &str) -> [i64; 2] {
        self.opt_point(name).unwrap_or_else(|| panic!("argument `{name}` has no value"))
    }

    pub fn opt_point(&self, name: &str) -> Option<[i64; 2]> {
        match self.get(name) {
            Some(ArgValue::Point(value)) => Some(*value),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a point"),
        }
    }

    pub fn v2(&self, name: &str) -> V2 {
        let point = self.point(name);
        V2::new(point[0] as i32, point[1] as i32)
    }

    pub fn opt_v2(&self, name: &str) -> Option<V2> {
        self.opt_point(name).map(|point| V2::new(point[0] as i32, point[1] as i32))
    }

    pub fn points(&self, name: &str) -> &[[i64; 2]] {
        match self.get(name) {
            Some(ArgValue::Points(points)) => points,
            other => panic!("argument `{name}` is {other:?}, not a list of points"),
        }
    }

    pub fn points_v2(&self, name: &str) -> Vec<V2> {
        self.points(name).iter().map(|point| V2::new(point[0] as i32, point[1] as i32)).collect()
    }

    pub fn opt_anchors(&self, name: &str) -> &[Anchor] {
        match self.get(name) {
            Some(ArgValue::Anchors(anchors)) => anchors,
            None => &[],
            other => panic!("argument `{name}` is {other:?}, not a list of anchors"),
        }
    }

    pub fn anchor(&self, name: &str) -> &Anchor {
        self.opt_anchor(name).unwrap_or_else(|| panic!("argument `{name}` has no value"))
    }

    pub fn opt_anchor(&self, name: &str) -> Option<&Anchor> {
        match self.get(name) {
            Some(ArgValue::Anchor(anchor)) => Some(anchor),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not an anchor"),
        }
    }

    pub fn anchors(&self, name: &str) -> &[Anchor] {
        match self.get(name) {
            Some(ArgValue::Anchors(anchors)) => anchors,
            other => panic!("argument `{name}` is {other:?}, not a list of anchors"),
        }
    }

    pub fn field_edits(&self, name: &str) -> &[FieldEdit] {
        match self.get(name) {
            Some(ArgValue::FieldEdits(edits)) => edits,
            other => panic!("argument `{name}` is {other:?}, not a list of field edits"),
        }
    }

    pub fn with_text(&self, name: &str, text: &str) -> Args {
        let mut args = self.clone();
        for (declared, value) in &mut args.values {
            if *declared == name {
                *value = Some(ArgValue::Text(text.to_string()));
            }
        }
        args
    }
}

pub(super) fn missing_document(names: &[String], kind: &str) -> CommandError {
    if names.is_empty() {
        CommandError::argument("document", format!("is required: the design has no {kind}"))
    } else {
        CommandError::argument("document", format!("is required: the design has {} {kind}s: {}; give one", names.len(), names.join(", ")))
    }
}

fn item_document(design: &Design, args: &Args) -> Option<DocId> {
    let id = if args.declares("ids") {
        args.opt_ids("ids").and_then(|ids| ids.first().copied())
    } else if args.declares("item") {
        args.opt_id("item")
    } else {
        None
    }?;
    match design.find_one(id) {
        Ok((doc, _)) => Some(doc),
        Err(CommandError::InsideItem { parent, .. }) => design.find_one(parent).ok().map(|(doc, _)| doc),
        Err(_) => None,
    }
}

fn resolve_document_arg(design: &Design, args: &Args, schematic: bool) -> Result<(DocId, Option<String>), CommandError> {
    if let Some(name) = args.opt_text("document") {
        let doc = if schematic { screen_document(design, name)? } else { design.document(name)? };
        return Ok((doc, None));
    }
    if let Some(doc) = item_document(design, args)
        && (!schematic || matches!(doc, DocId::Screen(_)))
    {
        return Ok((doc, Some(design.name(doc))));
    }
    let docs: Vec<DocId> = design.documents().into_iter().filter(|doc| !schematic || matches!(doc, DocId::Screen(_))).collect();
    match docs.as_slice() {
        [doc] => Ok((*doc, Some(design.name(*doc)))),
        found => {
            let names: Vec<String> = found.iter().map(|&doc| design.name(doc)).collect();
            Err(missing_document(&names, if schematic { "schematic document" } else { "document" }))
        }
    }
}

pub(super) fn schematic_document_arg(design: &Design, args: &Args) -> Result<(DocId, Option<String>), CommandError> {
    resolve_document_arg(design, args, true)
}

pub(super) fn document_arg(design: &Design, args: &Args) -> Result<(DocId, Option<String>), CommandError> {
    resolve_document_arg(design, args, false)
}

pub(super) fn schematic_document_for_commit(commit: &mut Commit, args: &Args) -> Result<DocId, CommandError> {
    let (doc, inferred) = schematic_document_arg(commit.design(), args)?;
    if let Some(name) = inferred {
        commit.output(json!({ "document": name }));
    }
    Ok(doc)
}

pub(super) fn document_for_commit(commit: &mut Commit, args: &Args) -> Result<DocId, CommandError> {
    let (doc, inferred) = document_arg(commit.design(), args)?;
    if let Some(name) = inferred {
        commit.output(json!({ "document": name }));
    }
    Ok(doc)
}

fn parse_field_edit(value: &Value) -> Result<FieldEdit, String> {
    let object = value.as_object().ok_or_else(|| format!("expected an object with reference, field, and value, found {value}"))?;
    if let Some(unknown) = object.keys().find(|key| !matches!(key.as_str(), "reference" | "field" | "value")) {
        return Err(format!("a field edit has no member {unknown:?}"));
    }
    let text = |key: &str| object.get(key).and_then(Value::as_str).map(str::to_string).ok_or_else(|| format!("a field edit needs the string {key:?}"));
    Ok(FieldEdit { reference: text("reference")?, field: text("field")?, value: text("value")? })
}

fn checked_coordinate(value: i64) -> Result<i64, String> {
    i32::try_from(value).map(i64::from).map_err(|_| format!("{value} nm does not fit a board coordinate; a length is at most 2147483647 nm"))
}

fn parse_point(value: &Value) -> Result<[i64; 2], String> {
    let list = value.as_array().filter(|list| list.len() == 2).ok_or_else(|| format!("expected [x, y], found {value}"))?;
    Ok([checked_coordinate(parse_integer(&list[0])?)?, checked_coordinate(parse_integer(&list[1])?)?])
}

fn parse_anchor(value: &Value) -> Result<Anchor, String> {
    if let Some(text) = value.as_str() {
        let (symbol, pin) = text.rsplit_once(':').filter(|(s, p)| !s.is_empty() && !p.is_empty()).ok_or_else(|| {
            format!("{text:?} is not REF:PIN, such as \"U1:3\"")
        })?;
        return Ok(Anchor::Pin { symbol: symbol.to_string(), pin: pin.to_string() });
    }
    parse_point(value).map(Anchor::Point).map_err(|_| format!("expected [x, y] or \"REF:PIN\", found {value}"))
}

fn parse_id(value: &Value) -> Result<Kiid, String> {
    let text = value.as_str().ok_or_else(|| format!("expected an id string, found {value}"))?;
    Kiid::parse(text).ok_or_else(|| format!("'{text}' is not an item id."))
}

fn parse_integer(value: &Value) -> Result<i64, String> {
    value.as_i64().ok_or_else(|| format!("expected an integer, found {value}"))
}

fn parse_value(def: &ArgDef, value: &Value) -> Result<ArgValue, String> {
    match def.kind {
        ArgKind::Id => parse_id(value).map(ArgValue::Id),
        ArgKind::Ids => {
            let list = value.as_array().ok_or_else(|| format!("expected an array of id strings, found {value}"))?;
            if list.is_empty() {
                return Err("the list holds no id".to_string());
            }
            list.iter().map(parse_id).collect::<Result<_, _>>().map(ArgValue::Ids)
        }
        ArgKind::Text => {
            let text = value.as_str().ok_or_else(|| format!("expected a string, found {value}"))?;
            if !def.values.is_empty() && !def.values.contains(&text) {
                return Err(format!("{text:?} is not one of {}", def.values.join(", ")));
            }
            Ok(ArgValue::Text(text.to_string()))
        }
        ArgKind::Texts => {
            let list = value.as_array().ok_or_else(|| format!("expected an array of strings, found {value}"))?;
            let text = |value: &Value| value.as_str().map(str::to_string).ok_or_else(|| format!("expected a string, found {value}"));
            list.iter().map(text).collect::<Result<_, _>>().map(ArgValue::Texts)
        }
        ArgKind::Integer => parse_integer(value).map(ArgValue::Integer),
        ArgKind::Length => {
            let value = parse_integer(value)?;
            i32::try_from(value).map(ArgValue::Length).map_err(|_| format!("{value} nm does not fit a board coordinate; a length is at most 2147483647 nm"))
        }
        ArgKind::Json => Ok(ArgValue::Json(value.clone())),
        ArgKind::Box => {
            let list = value.as_array().filter(|list| list.len() == 4).ok_or_else(|| format!("expected [x1, y1, x2, y2], found {value}"))?;
            let numbers: Vec<i64> = list.iter().map(parse_integer).map(|number| number.and_then(checked_coordinate)).collect::<Result<_, _>>()?;
            Ok(ArgValue::Box([numbers[0], numbers[1], numbers[2], numbers[3]]))
        }
        ArgKind::Bool => value.as_bool().map(ArgValue::Bool).ok_or_else(|| format!("expected true or false, found {value}")),
        ArgKind::Point => parse_point(value).map(ArgValue::Point),
        ArgKind::Points => {
            let list = value.as_array().filter(|list| list.len() >= 2).ok_or_else(|| format!("expected at least two [x, y] points, found {value}"))?;
            list.iter().map(parse_point).collect::<Result<_, _>>().map(ArgValue::Points)
        }
        ArgKind::Anchor => parse_anchor(value).map(ArgValue::Anchor),
        ArgKind::Anchors => {
            let list = value.as_array().filter(|list| !list.is_empty()).ok_or_else(|| format!("expected a list of anchors, found {value}"))?;
            list.iter().map(parse_anchor).collect::<Result<_, _>>().map(ArgValue::Anchors)
        }
        ArgKind::Angle => match parse_integer(value)? {
            angle @ (0 | 90 | 180 | 270) => Ok(ArgValue::Integer(angle)),
            other => Err(format!("{other} is not one of 0, 90, 180, 270")),
        },
        ArgKind::FieldEdits => {
            let list = value.as_array().filter(|list| !list.is_empty()).ok_or_else(|| format!("expected a list of field edits, found {value}"))?;
            list.iter().map(parse_field_edit).collect::<Result<_, _>>().map(ArgValue::FieldEdits)
        }
        ArgKind::Number => {
            value.as_f64().filter(|number| number.is_finite()).map(ArgValue::Number).ok_or_else(|| format!("expected a number, found {value}"))
        }
    }
}

pub fn schema(defs: &[ArgDef]) -> Value {
    let mut properties = Map::new();
    for def in defs {
        let mut property = match def.kind {
            ArgKind::Id => json!({ "type": "string", "format": "uuid" }),
            ArgKind::Ids => json!({ "type": "array", "items": { "type": "string", "format": "uuid" }, "minItems": 1 }),
            ArgKind::Text => json!({ "type": "string" }),
            ArgKind::Texts => json!({ "type": "array", "items": { "type": "string" } }),
            ArgKind::Integer | ArgKind::Length => json!({ "type": "integer" }),
            ArgKind::Json => json!({}),
            ArgKind::Box => json!({ "type": "array", "items": { "type": "integer" }, "minItems": 4, "maxItems": 4 }),
            ArgKind::Bool => json!({ "type": "boolean" }),
            ArgKind::Point => point_schema(),
            ArgKind::Points => json!({ "type": "array", "items": point_schema(), "minItems": 2 }),
            ArgKind::Anchor => anchor_schema(),
            ArgKind::Anchors => json!({ "type": "array", "items": anchor_schema(), "minItems": 1 }),
            ArgKind::Angle => json!({ "type": "integer", "enum": [0, 90, 180, 270] }),
            ArgKind::FieldEdits => json!({
                "type": "array",
                "minItems": 1,
                "items": {
                    "type": "object",
                    "properties": { "reference": { "type": "string" }, "field": { "type": "string" }, "value": { "type": "string" } },
                    "required": ["reference", "field", "value"],
                    "additionalProperties": false
                }
            }),
            ArgKind::Number => json!({ "type": "number" }),
        };
        property["description"] = json!(def.description);
        if let Some(default) = def.default {
            property["default"] = serde_json::from_str(default).expect("a default is valid JSON");
        }
        if !def.values.is_empty() {
            property["enum"] = json!(def.values);
        }
        properties.insert(def.name.to_string(), property);
    }
    let required: Vec<&str> = defs.iter().filter(|def| def.required).map(|def| def.name).collect();
    json!({ "type": "object", "properties": properties, "required": required, "additionalProperties": false })
}

fn point_schema() -> Value {
    json!({ "type": "array", "items": { "type": "integer" }, "minItems": 2, "maxItems": 2 })
}

fn anchor_schema() -> Value {
    json!({ "oneOf": [point_schema(), { "type": "string", "pattern": "^.+:.+$" }] })
}

impl Args {
    pub fn opt_texts(&self, name: &str) -> Option<&[String]> {
        match self.get(name) {
            Some(ArgValue::Texts(texts)) => Some(texts),
            None => None,
            other => panic!("argument `{name}` is {other:?}, not a list of text"),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value, json};

    use super::*;

    fn filler(def: &ArgDef, target: bool) -> Value {
        if target {
            return match def.kind {
                ArgKind::Point => json!([5_000_000_000i64, 0]),
                ArgKind::Points => json!([[0, 0], [5_000_000_000i64, 0]]),
                ArgKind::Box => json!([0, 0, 5_000_000_000i64, 0]),
                _ => json!(0),
            };
        }
        match def.kind {
            ArgKind::Id => json!("cccccccc-0000-4000-8000-000000000099"),
            ArgKind::Ids => json!(["cccccccc-0000-4000-8000-000000000099"]),
            ArgKind::Text => def.values.first().map_or_else(|| json!("x"), |value| json!(value)),
            ArgKind::Texts => json!(["x"]),
            ArgKind::Json => json!({}),
            ArgKind::Box => json!([0, 0, 1, 1]),
            ArgKind::Bool => json!(true),
            ArgKind::Point => json!([0, 0]),
            ArgKind::Points => json!([[0, 0], [1, 1]]),
            ArgKind::Anchor => json!([0, 0]),
            ArgKind::Anchors => json!([[0, 0]]),
            ArgKind::FieldEdits => json!([{ "reference": "R1", "field": "Value", "value": "x" }]),
            _ => json!(0),
        }
    }

    #[test]
    fn every_point_argument_refuses_five_billion() {
        for command in crate::core::commands::COMMANDS {
            for def in command.args {
                if !matches!(def.kind, ArgKind::Point | ArgKind::Points | ArgKind::Box) {
                    continue;
                }
                let mut object = Map::new();
                for other in command.args {
                    object.insert(other.name.to_string(), filler(other, other.name == def.name));
                }
                let error = Args::parse(command.args, &Value::Object(object)).unwrap_err();
                assert!(matches!(error, CommandError::Argument { ref name, .. } if name == def.name), "{} {}: {error:?}", command.name, def.name);
            }
        }
    }

    #[test]
    fn no_default_is_out_of_range() {
        let fits = |value: &Value| value.as_i64().is_some_and(|number| i32::try_from(number).is_ok());
        for command in crate::core::commands::COMMANDS {
            for def in command.args {
                let Some(text) = def.default else { continue };
                let value: Value = serde_json::from_str(text).unwrap();
                let ok = match def.kind {
                    ArgKind::Point => value.as_array().is_some_and(|list| list.len() == 2 && list.iter().all(fits)),
                    ArgKind::Points => value.as_array().is_some_and(|list| {
                        list.iter().all(|point| point.as_array().is_some_and(|pair| pair.len() == 2 && pair.iter().all(fits)))
                    }),
                    ArgKind::Box => value.as_array().is_some_and(|list| list.len() == 4 && list.iter().all(fits)),
                    ArgKind::Length => fits(&value),
                    _ => true,
                };
                assert!(ok, "{} {} default {text}", command.name, def.name);
            }
        }
    }

    #[test]
    fn a_length_of_2_pow_32_plus_1_is_refused() {
        static LENGTH_DEFS: &[ArgDef] = &[ArgDef::new("len", ArgKind::Length, "A length.")];
        let error = Args::parse(LENGTH_DEFS, &json!({ "len": 4_294_967_297i64 })).unwrap_err();
        assert!(matches!(error, CommandError::Argument { ref name, .. } if name == "len"), "{error:?}");
        let args = Args::parse(LENGTH_DEFS, &json!({ "len": 2_147_483_647 })).unwrap();
        assert_eq!(args.length("len"), i32::MAX);
        assert_eq!(args.opt_length("len"), Some(i32::MAX));
        static POINT_DEFS: &[ArgDef] = &[ArgDef::new("at", ArgKind::Point, "A point."), ArgDef::new("pts", ArgKind::Points, "Points.")];
        let args = Args::parse(POINT_DEFS, &json!({ "at": [3, -4], "pts": [[0, 0], [1, 1]] })).unwrap();
        assert_eq!(args.v2("at"), V2::new(3, -4));
        assert_eq!(args.opt_v2("at"), Some(V2::new(3, -4)));
        assert_eq!(args.points_v2("pts"), vec![V2::ZERO, V2::new(1, 1)]);
    }
}

#[cfg(test)]
#[path = "argument_validation_tests.rs"]
mod argument_validation_tests;

use kelvin_engine::ax::{AxError, CheckArgs, DEFAULT_RADIUS_MM, Inspected, Place, Query, facade_lengths};
use kelvin_engine::core::Engine;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::Failure;
use crate::policy::{Permission, Permissions};

fn failed(target: &str, error: AxError) -> Failure {
    let fault = serde_json::to_value(error.error).ok().and_then(|value| value.as_str().map(|name| name.replace('_', " "))).unwrap_or_default();
    let target = match error.target {
        Some(own) => format!("{target} {own}"),
        None => target.to_string(),
    };
    Failure::new(&fault, target, error.cause, error.hint)
}

fn plain<T: Serialize>(value: T) -> Value {
    let mut value = serde_json::to_value(value).expect("facade replies serialize");
    if let Some(map) = value.as_object_mut() {
        map.remove("next");
    }
    value
}

fn parse<T: serde::de::DeserializeOwned>(target: &str, args: Value) -> Result<T, Failure> {
    serde_json::from_value(args).map_err(|error| crate::host::unreadable(target, crate::reference::signature_of(target), &error))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SummaryOf {
    #[serde(default)]
    of: Option<String>,
}

pub(crate) fn summary(engine: &Engine, permissions: &Permissions, args: SummaryOf) -> Result<Value, Failure> {
    let ax = engine.ax();
    let Some(name) = args.of else {
        let mut whole = plain(ax.summary());
        if let Some(parts) = whole.as_object_mut() {
            for (part, needed) in [("board", Permission::BoardRead), ("schematic", Permission::SchematicRead)] {
                if !permissions.has(needed) {
                    parts.remove(part);
                }
            }
        }
        return Ok(whole);
    };
    let (facts, _) = ax.inspect(&name).map_err(|error| failed("kelvin.summary", error))?;
    let needed = if matches!(facts, Inspected::Symbol(_)) { Permission::SchematicRead } else { Permission::BoardRead };
    permissions.require(needed, "kelvin.summary")?;
    let mut value = plain(facts);
    if !permissions.has(Permission::SchematicRead)
        && let Some(part) = value.as_object_mut()
    {
        part.remove("sheet");
    }
    Ok(value)
}

pub(crate) fn lengths(target: &str, args: Value) -> Result<Value, Failure> {
    facade_lengths(args).map_err(|error| failed(target, error))
}

pub(crate) fn find_needs(args: &Value) -> Permission {
    let schematic = args["kind"].as_str().is_some_and(|kind| crate::reads::SCHEMATIC_ONLY.contains(&kind));
    if schematic { Permission::SchematicRead } else { Permission::BoardRead }
}

pub(crate) fn find(engine: &Engine, args: Value) -> Result<Value, Failure> {
    let mut query: Query = parse("kelvin.find", args)?;
    query.limit.get_or_insert(usize::MAX);
    engine.ax().find(&query).map(plain).map_err(|error| failed("kelvin.find", error))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ItemOf {
    id: String,
}

pub(crate) fn item(engine: &Engine, permissions: &Permissions, args: ItemOf) -> Result<Value, Failure> {
    let ax = engine.ax();
    let uuid = ax.id_named(&args.id).map_err(|error| failed("kelvin.item", error))?;
    permissions.require(crate::reads::document_of(engine, &uuid.to_string()), "kelvin.item")?;
    if let Some((kind, row)) = ax.row_of(uuid).map_err(|error| failed("kelvin.item", error))? {
        let mut value = plain(row);
        value["kind"] = Value::from(kind.singular());
        value["id"] = Value::from(uuid.to_string());
        return Ok(value);
    }
    let id = uuid.to_string();
    let mut value = serde_json::json!({ "id": id, "properties_nm": crate::reads::properties(engine, &id)? });
    if let Some(kind) = engine.query("item", &serde_json::json!({ "id": id })).ok().and_then(|found| found["kind"].as_str().map(str::to_owned)) {
        value["kind"] = Value::from(kind);
    }
    Ok(value)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NearOf {
    place: Place,
    #[serde(default)]
    radius: Option<f64>,
    #[serde(default)]
    limit: Option<usize>,
}

pub(crate) fn near(engine: &Engine, args: NearOf) -> Result<Value, Failure> {
    engine.ax().near(&args.place, args.radius.unwrap_or(DEFAULT_RADIUS_MM), args.limit.unwrap_or(usize::MAX)).map(plain).map_err(|error| failed("kelvin.near", error))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MeasureOf {
    a: Place,
    b: Place,
    #[serde(default)]
    layer: Option<String>,
}

pub(crate) fn measure(engine: &Engine, args: MeasureOf) -> Result<Value, Failure> {
    engine.ax().measure(&args.a, &args.b, args.layer.as_deref()).map(plain).map_err(|error| failed("kelvin.measure", error))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NeckOf {
    net: String,
    #[serde(default)]
    layer: Option<String>,
}

pub(crate) fn neck(engine: &Engine, args: NeckOf) -> Result<Value, Failure> {
    engine.ax().neck(&args.net, args.layer.as_deref()).map(plain).map_err(|error| failed("kelvin.measure.neck", error))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CoverageOf {
    #[serde(default)]
    net: Option<String>,
    layer: String,
    #[serde(default, rename = "box")]
    area: Option<[f64; 4]>,
    #[serde(default)]
    zone: Option<String>,
}

pub(crate) fn coverage(engine: &Engine, args: CoverageOf) -> Result<Value, Failure> {
    engine.ax().coverage(args.net.as_deref(), &args.layer, args.area, args.zone.as_deref()).map(plain).map_err(|error| failed("kelvin.measure.coverage", error))
}

pub(crate) fn drc_local(engine: &Engine, mut args: CheckArgs) -> Result<Value, Failure> {
    args.per_rule.get_or_insert(usize::MAX);
    engine.ax().check(&args).map(|job| plain(job.run_aside())).map_err(|error| failed("kelvin.drc.local", error))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Mode;
    use crate::tests::{engine, error, go, value};

    #[test]
    fn measure_through_the_facade_returns_the_gap_in_millimetres() {
        let mut engine = engine("measure");
        let gap = value(go(&mut engine, "const r = kelvin.footprint('R1'); const g = kelvin.measure([toMm(r.x), toMm(r.y)], 'outline'); return [g.gap_mm, g.layer, g.a.text, g.b.text]", Mode::Apply));
        assert_eq!(gap[0], json!(10.08), "{gap}");
        assert_eq!(gap[1], json!("F.Cu"), "{gap}");
        assert_eq!(gap[2], json!("point"), "{gap}");
        assert_eq!(gap[3], json!("outline"), "{gap}");
        let coverage = value(go(&mut engine, "return kelvin.measure.coverage({layer: 'F.Cu', box: [0, 0, 10, 10]})", Mode::Apply));
        assert_eq!(coverage["coverage"].as_f64(), Some(0.0), "{coverage}");
        let nanometres = error(go(&mut engine, "const r = kelvin.footprint('R1'); return kelvin.measure([r.x, r.y], 'outline')", Mode::Apply));
        assert!(nanometres.contains("nanometres"), "{nanometres}");
        let refused = error(go(&mut engine, "return kelvin.measure('no such net', 'R1')", Mode::Apply));
        assert!(refused.contains("kelvin.measure"), "{refused}");
    }
}

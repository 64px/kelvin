use super::args::{ArgDef, ArgKind, Args};
use super::commands::CommandDef;
use super::queries::QueryDef;
use super::{CommandError, Engine, ReadScope};
use serde_json::{Value, json};

pub(super) const AUTOROUTE: CommandDef = CommandDef {
    name: "board.autoroute",
    effects: &[],
    title: "Autoroute",
    description: "Routes the unrouted connections of the board, of the given nets, or of the given items, with KiCad's \
                  router, and keeps the board's design rules. Connections go shortest first. Each one is \
                  searched over the clearance field of the board: every enabled copper layer, a via wherever one fits. The \
                  router lays the found path, so the track has the widths and clearances of the board's rules, except that \
                  a pad which leaves no room for the class width gets a narrower track, never below half of that width or \
                  the board minimum: narrowed lists those. A pad can reach a pour on another layer by a short stub and via. The skipped \
                  list covers other zone and shape ends. With plan_only nothing is searched or changed, and the output says what a run would route. Tracks \
                  and vias that were on the board before the call stay as they are, the same items, unless shove or an unlock is set. Keep wins over unlock. \
                  The result is checked before it is kept: a route that would add a clearance, hole, edge, solder mask, \
                  disallow, track or via size, length, skew, via count or differential pair violation, or cut a zone off from \
                  its net, is routed again without the layer or the vias that did it, or is reported as failed. A violation \
                  that moves to another item counts as added. When the call would add a skew violation, every net of that rule \
                  that it routed is reported as failed. A net that stays partly open is not held to a minimum \
                  length or via count. Except elapsed_ms, timing and a stop by max_seconds, the result does not depend on the \
                  machine or its load. All kept tracks are one undo step. \
                  Zones that were filled are then filled again, so that they clear the new copper. No via is placed in the \
                  courtyard of an edge connector, a footprint with pads of KiCad's connect type: that is its contact area. \
                  The output gives the number routed, the vias placed, and for each connection that failed the net, its two \
                  ends, the start point and the reason. stopped is null, or says why the run ended early; not_tried lists the \
                  connections it did not reach. verified names the design rule codes the search guarantees, and with check \
                  full, warnings lists every other code that the new copper adds. A run can take minutes on a large board \
                  (the Jetson baseboard took 209 s for 8 connections): pass `max_seconds`, and read `stopped` and `failed`.",
    args: &[
        ArgDef::new("scope", ArgKind::Text, "Route the board or restrict connections to items, nets or a region.").values(&["board","selection","nets","region"]).default(r#""board""#),
        ArgDef::new("region_mm", ArgKind::Json, "Include connections with either end in [x1,y1,x2,y2] in millimetres."),
        ArgDef::new("preset", ArgKind::Text, "Choose routing effort. Explicit options override the preset.").values(&["fast","balanced","thorough"]).default(r#""balanced""#),
        ArgDef::new("moved", ArgKind::Texts, "Repair local copper around these moved footprint references. Use alone or with keep masks."),
        ArgDef::new("nets", ArgKind::Texts, "Net names: only connections of these nets are routed."),
        ArgDef::new("items", ArgKind::Ids, "Pads, footprints, tracks and vias: only connections that touch them are routed."),
        ArgDef::new("vias", ArgKind::Bool, "Try through vias: to change layers, and to pass under or over an obstacle.").default("true"),
        ArgDef::new("pairs", ArgKind::Bool, "Route the two nets of a differential pair (names ending in +/-, P/N or _P/_N) as a pair: coupled where it fits, each net alone with its own via at pad escapes, splits and necks, then the shorter net gets a meander until the lengths match. The output lists each pair with its coupled share, lengths, skew and vias.").default("false"),
        ArgDef::new("skew", ArgKind::Integer, "With pairs: the largest difference between the track lengths of a pair's two nets, in nanometres. Without it, the board's skew rule, else 150000."),
        ArgDef::new("explain", ArgKind::Bool, "For each connection that failed, add the step that gave up, the work spent, and whether the pad can be left on any layer and a via placed near either end.").default("false"),
        ArgDef::new("keep_nets", ArgKind::Texts, "Protect the existing tracks and vias of these nets. Keep wins over unlock."),
        ArgDef::new("keep_regions_mm", ArgKind::Json, "Protect whole items whose bounding boxes meet any [x1,y1,x2,y2] box in this list, in mm. Keep wins over unlock."),
        ArgDef::new("unlock_nets", ArgKind::Texts, "Allow shove on these nets except kept or file-locked items."),
        ArgDef::new("unlock_regions_mm", ArgKind::Json, "Allow shove on items meeting any [x1,y1,x2,y2] box in this list, in mm, except kept or file-locked items."),
        ArgDef::new("dry_run", ArgKind::Bool, "Run this command alone to hold the result without editing. Use its run_id with board.autoroute_accept.").default("false"),
        ArgDef::new("shove", ArgKind::Bool, "Retry the connections that still fail in shove mode. Shove mode may move, merge or replace tracks and vias that were on the board before the call, of any net.").default("false"),
        ArgDef::new("field", ArgKind::Bool, "Search each connection over the clearance field of the board (all layers, vias anywhere) and lay the found path with the router.").default("true"),
        ArgDef::new("dfm", ArgKind::Bool, "Check proposed manufacturing improvements on newly routed copper.").default("true"),
        ArgDef::new("plane_cost", ArgKind::Bool, "Avoid crossing gaps in the adjacent reference plane.").default("true"),
        ArgDef::new("via_cost", ArgKind::Integer, "The track length in nanometres that one via is worth to the field search: a longer way on one layer is taken up to this much before a via is placed.").default("30000000"),
        ArgDef::new("variants", ArgKind::Bool, "After the field search, try the fixed layer and via variants.").default("true"),
        ArgDef::new("timing", ArgKind::Bool, "Add the measured times of the stages and of the connections to the output. They differ from run to run; the rest of the output does not.").default("false"),
        ArgDef::new("max_seconds", ArgKind::Integer, "Stop searching after this many seconds, then check and keep what is routed. 0 means no limit. A stopped run is not repeatable: the result then depends on the machine.").default("0"),
        ArgDef::new("check", ArgKind::Text, "full: after the search, run the whole design rule check on the refilled result and list the new violations of codes the search does not guarantee in warnings. fast: skip that run.").values(&["full", "fast"]).default(r#""full""#),
        ArgDef::new("intent", ArgKind::Bool, "Use inferred routing priorities and constraints.").default("true"),
        ArgDef::new("confirm_hv", ArgKind::Texts, "Confirm possible high-voltage nets for this run."),
        ArgDef::new("intent_rev", ArgKind::Text, "Require the revision returned by board.autoroute_intent."),
        ArgDef::new("intent_overrides", ArgKind::Json, "Per-net overrides for role, skip, protect, soft, width_mm, min_width_mm and max_skew_mm."),
        ArgDef::new("plan_only", ArgKind::Bool, "Read the board and the rules and report what a run would route and how, without searching or changing anything.").default("false"),
    ],
    kicad_actions: &["pcbnew.InteractiveRouter.Autoroute"],
    run: super::pcb_route_auto::autoroute,
};

pub(super) fn parse(args: &Value) -> Result<Args, CommandError> {
    let mut input = args.clone();
    if input.is_null() {
        input = json!({});
    }
    if let Some(obj) = input.as_object_mut() {
        let mut scope = "board";
        for (key, name) in [("items", "selection"), ("nets", "nets"), ("region_mm", "region")] {
            if obj.get(key).is_some_and(|v| !v.is_null()) {
                if scope != "board" || obj.contains_key("moved") {
                    return Err(CommandError::argument(key, "choose only one of items, nets, region_mm or moved".into()));
                }
                scope = name;
            }
        }
        if let Some(chosen) = obj.get("scope").and_then(Value::as_str) {
            if scope != chosen {
                let reason = match chosen {
                    "selection" => "scope selection needs items",
                    "nets" => "scope nets needs nets",
                    "region" => "scope region needs region_mm",
                    _ => "scope must match the requested connections",
                };
                return Err(CommandError::argument("scope", reason.into()));
            }
        }
        obj.entry("scope").or_insert(json!(scope));
        if let Some(name) = obj.get("preset").and_then(Value::as_str) {
            let (check, variants, dfm, seconds) = match name {
                "fast" => ("fast", false, false, 30),
                "thorough" => ("full", true, true, 600),
                _ => ("full", true, true, 120),
            };
            for (key, value) in [
                ("check", json!(check)),
                ("variants", json!(variants)),
                ("dfm", json!(dfm)),
                ("max_seconds", json!(seconds)),
            ] {
                if obj.get(key).is_none_or(Value::is_null) {
                    obj.insert(key.into(), value);
                }
            }
        }
    }
    let args = Args::parse(AUTOROUTE.args, &input)?;
    if args.opt_texts("nets").is_some_and(|v| v.is_empty()) || args.opt_ids("items").is_some_and(|v| v.is_empty()) {
        return Err(CommandError::argument("scope", "select at least one net or item".into()));
    }
    Ok(args)
}

pub(super) fn preset(args: &Args) -> Value {
    json!({"name":args.text("preset"),"effective":{"check":args.opt_text("check").unwrap_or("full"),"variants":args.bool("variants"),"dfm":args.bool("dfm"),"max_seconds":args.int("max_seconds")}})
}

pub(super) const FAILED: QueryDef = QueryDef {
    name: "board.autoroute_failed",
    title: "Read open connections",
    description: "Read a page of open connections from a recent autoroute. A board edit expires earlier reports.",
    effects: &[],
    scope: ReadScope::Board,
    args: &[
        ArgDef::new("run_id", ArgKind::Text, "The run_id returned by board.autoroute.").required(),
        ArgDef::new("cursor", ArgKind::Text, "Continue from next_cursor or failed_cursor."),
        ArgDef::new("limit", ArgKind::Integer, "One to 200 connections per page, subject to a 16 KiB limit.").default("60"),
    ],
    run: failed,
};

fn failed(engine: &Engine, args: &Args) -> Result<Value, CommandError> {
    let id = args.text("run_id");
    let limit = args.int("limit");
    if !(1..=200).contains(&limit) {
        return Err(CommandError::argument("limit", "use a value from 1 to 200".into()));
    }
    let stamp = engine.stamp();
    let (_, _, rows) = engine
        .autoroute_reports
        .iter()
        .find(|(of, key, _)| *of == stamp && key == id)
        .ok_or_else(|| CommandError::argument("run_id", "this report expired or the board changed".into()))?;
    let start = match args.opt_text("cursor") {
        None => 0,
        Some(cursor) => cursor
            .strip_prefix("f_")
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|&i| i < rows.len() && cursor == format!("f_{i}"))
            .ok_or_else(|| CommandError::argument("cursor", "use the cursor from the previous page".into()))?,
    };
    Ok(page(id, rows, start, limit as usize, 16384))
}

pub(super) fn page(id: &str, rows: &[Value], start: usize, limit: usize, cap: usize) -> Value {
    let mut size = 128;
    let mut end = start;
    for row in rows.iter().skip(start).take(limit) {
        size += row.to_string().len() + 1;
        if size > cap {
            break;
        }
        end += 1;
    }
    json!({"run_id":id,"failed":&rows[start..end],"next_cursor":(end<rows.len()).then(||format!("f_{end}"))})
}

pub(super) type Reports = std::collections::VecDeque<(super::Stamp, String, std::sync::Arc<[Value]>)>;

#[derive(Debug, Clone)]
pub(super) struct Held {
    pending: Option<std::sync::Arc<super::Autorouted>>,
    reports: Reports,
}

impl Engine {
    pub(super) fn held_routes(&self) -> Held {
        Held {
            pending: self.pending_autoroute.clone(),
            reports: self.autoroute_reports.clone(),
        }
    }

    pub(super) fn restore_routes(&mut self, state: Held) {
        self.pending_autoroute = state.pending;
        self.autoroute_reports = state.reports;
    }

    pub(super) fn remember_route(&mut self, output: &Value) {
        let Some(id) = output["run_id"].as_str() else { return };
        let of = self.stamp();
        self.autoroute_reports.retain(|(stamp, key, _)| *stamp == of && key != id);
        self.autoroute_reports
            .push_front((of, id.into(), super::pcb_route_report::open_rows(output).into()));
        self.autoroute_reports.truncate(4);
    }
}

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use serde_json::Value;

pub(super) const COLUMNS: [&str; 10] = ["row_id", "metric", "op", "today", "stage_a", "stage_b", "designer", "last_green", "machine", "stage_c"];
pub(super) const SPEED: [&str; 6] = ["ms", "seconds", "lay_ms_per_conn", "first_copper_s", "cancel_latency_ms", "repair_s"];
const METRICS: [(&str, &str); 35] = [
    ("intent_bytes", "/contract/intent_bytes"),
    ("intent_full_bytes", "/contract/intent_full_bytes"),
    ("status_running_bytes", "/contract/status_running_bytes"),
    ("terminal_bytes", "/contract/terminal_bytes"),
    ("accept_bytes", "/contract/accept_bytes"),
    ("cancel_bytes", "/contract/cancel_bytes"),
    ("cancel_ms", "/contract/cancel_ms"),
    ("failed_pages_cover_all", "/contract/failed_pages_cover_all"),
    ("ms", "/kelvin/repair/ms"),
    ("untouched", "/kelvin/repair/untouched"),
    ("unconnected_after", "/kelvin/repair/open_nets"),
    ("complete", "/diag/complete"),
    ("fix_true", "/diag/fix_true"),
    ("completion", "/completion"),
    ("seconds", "/time/seconds"),
    ("vias", "/vias/placed"),
    ("via_ratio", "/vias/ratio"),
    ("length_ratio", "/length/ratio"),
    ("worst_net_ratio", "/worst_net_ratio/ratio"),
    ("drc_added", "/kicad/errors_added"),
    ("drc_new", "/kicad/drc_new"),
    ("cancel_latency_ms", "/stop/cancel_latency_ms"),
    ("kept_drc_new", "/stop/kept_drc_new"),
    ("first_copper_s", "/first_copper_s"),
    ("repair_s", "/nudge/repair_s"),
    ("unrelated_changed_pct", "/nudge/unrelated_changed_pct"),
    ("deterministic", "/repeat/deterministic"),
    ("timeout", "/timeout"),
    ("lay_ms_per_conn", "/time/lay_ms_per_conn"),
    ("existing_copper_changed", "/existing/existing_copper_changed"),
    ("rerun_changes_kept", "/existing/rerun_changes_kept"),
    ("partial_equals_manual", "/existing/partial_equals_manual"),
    ("existing_changed", "/existing/existing_changed"),
    ("peak_live_bytes", "/time/peak_live_bytes"),
    ("open_after", "/kicad/open_after"),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Stage {
    A,
    B,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Op {
    AtLeast,
    AtMost,
    Exactly,
}

#[derive(Clone, Debug)]
pub(super) struct Line {
    cells: [String; 10],
    op: Op,
}

#[derive(Clone, Debug)]
pub(super) struct Ledger {
    text: Vec<Result<Line, String>>,
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub(super) enum State {
    Green,
    Red,
    NotMeasured,
    NotCalibrated,
    Indicative,
}

pub(super) struct Verdict {
    pub row_id: String,
    pub state: State,
    pub measured: Option<f64>,
    pub target: String,
    pub was_green: bool,
}

pub(super) struct Report {
    pub verdicts: Vec<Verdict>,
    pub overclaimed: Vec<String>,
    pub changed_copper: Vec<String>,
}

impl Report {
    pub(super) fn fails(&self, close: bool) -> bool {
        !self.overclaimed.is_empty() || !self.changed_copper.is_empty() || self.verdicts.iter().any(|v| (v.state == State::Red && v.was_green) || (close && matches!(v.state, State::Red | State::NotMeasured | State::Indicative)))
    }
}

pub(super) fn filled(cell: &str) -> Option<&str> {
    Some(cell.trim()).filter(|cell| !cell.is_empty() && *cell != "-")
}

impl Line {
    pub(super) fn cell(&self, column: usize) -> &str {
        &self.cells[column]
    }

    pub(super) fn op(&self) -> Op {
        self.op
    }

    fn row_name(&self) -> &str {
        self.cells[0].strip_suffix(&format!(".{}", self.cells[1])).unwrap_or(&self.cells[0])
    }

    fn target(&self, stage: Stage) -> Option<&str> {
        match stage {
            Stage::A => filled(&self.cells[4]),
            Stage::B => filled(&self.cells[5]).or_else(|| filled(&self.cells[4])),
        }
    }

    fn holds(&self, value: f64, target: f64) -> bool {
        match self.op {
            Op::AtLeast => value >= target - 1e-9,
            Op::AtMost => value <= target + 1e-9,
            Op::Exactly => (value - target).abs() <= 1e-9,
        }
    }
}

impl Ledger {
    pub(super) fn parse(text: &str) -> Result<Ledger, String> {
        let mut lines = Vec::new();
        let mut header_seen = false;
        for (at, raw) in text.lines().enumerate() {
            if raw.starts_with('#') || raw.trim().is_empty() {
                lines.push(Err(raw.to_string()));
                continue;
            }
            let cells: Vec<String> = raw.split('\t').map(str::to_string).collect();
            let cells: [String; 10] = cells.try_into().map_err(|_| format!("line {}: a ledger line has the {} tab-separated columns {COLUMNS:?}", at + 1, COLUMNS.len()))?;
            if !header_seen {
                header_seen = true;
                if cells.iter().map(String::as_str).ne(COLUMNS) {
                    return Err(format!("line {}: the header is {COLUMNS:?}", at + 1));
                }
                lines.push(Err(raw.to_string()));
                continue;
            }
            let op = match cells[2].as_str() {
                ">=" => Op::AtLeast,
                "<=" => Op::AtMost,
                "==" => Op::Exactly,
                other => return Err(format!("line {}: {other:?} is not >=, <= or ==", at + 1)),
            };
            for column in [3, 4, 5, 6, 7, 9] {
                if let Some(cell) = filled(&cells[column])
                    && cell.parse::<f64>().is_err()
                {
                    return Err(format!("line {}: {} {cell:?} is not a number", at + 1, COLUMNS[column]));
                }
            }
            lines.push(Ok(Line { cells, op }));
        }
        Ok(Ledger { text: lines })
    }

    pub(super) fn format(&self) -> String {
        let mut out = String::new();
        for line in &self.text {
            match line {
                Ok(line) => out.push_str(&line.cells.join("\t")),
                Err(raw) => out.push_str(raw),
            }
            out.push('\n');
        }
        out
    }

    pub(super) fn lines(&self) -> impl Iterator<Item = &Line> {
        self.text.iter().filter_map(|line| line.as_ref().ok())
    }

    pub(super) fn check(&self, runs: &[Value], stage: Stage) -> Report {
        let overclaimed: BTreeMap<&str, ()> = runs.iter().filter(|run| run["overclaim"].as_u64().is_some_and(|n| n > 0)).filter_map(|run| Some((run["identity"]["row"].as_str()?, ()))).collect();
        let changed_copper: std::collections::BTreeSet<_> = runs.iter().filter_map(|run| {
            let args = &run["identity"]["args"];
            let repair = args["moved"].as_array().is_some_and(|names| !names.is_empty());
            let unlocked = repair || args["shove"] == true || ["unlock_nets", "unlock_regions_mm"].iter().any(|key| args[*key].as_array().is_some_and(|items| !items.is_empty()));
            let changed = |name: &str| run["existing"][name].as_u64().is_some_and(|count| count > 0);
            let failed = (repair && run["kelvin"]["repair"]["protected_changed"] != 0) || (!unlocked && changed("existing_changed")) || changed("existing_copper_changed") || changed("rerun_changes_kept") || run["existing"]["partial_equals_manual"] == false;
            run["identity"]["row"].as_str().filter(|_| failed)
        }).collect();
        let verdicts = self
            .lines()
            .filter_map(|line| {
                let target = line.target(stage)?;
                let row = line.row_name();
                let measured = median(runs, row, &line.cells[1]);
                let designer = designer_value(runs, row, &line.cells[1]).or_else(|| filled(&line.cells[6]).and_then(|cell| cell.parse().ok()));
                let uncalibrated = is_quality(&line.cells[1]) && matches!((designer, target.parse::<f64>()), (Some(value), Ok(bound)) if !line.holds(value, bound));
                let quiet = runs.iter().filter(|run| matches_row(run,row)).all(|run| run["identity"]["quiet"].as_bool() == Some(true));
                let invalid = runs.iter().filter(|run| matches_row(run, row)).any(|run| {
                    let name = run["identity"]["row"].as_str().unwrap_or_default();
                    overclaimed.contains_key(name) || changed_copper.contains(name)
                });
                let state = if invalid {
                    State::Red
                } else if uncalibrated {
                    State::NotCalibrated
                } else if measured.is_some() && SPEED.contains(&line.cells[1].as_str()) && !quiet {
                    State::Indicative
                } else {
                    match (measured, target.parse::<f64>()) {
                        (Some(value), Ok(bound)) if line.holds(value, bound) => State::Green,
                        (Some(_), _) => State::Red,
                        (None, _) => State::NotMeasured,
                    }
                };
                Some(Verdict { row_id: line.cells[0].clone(), state, measured, target: format!("{} {target}", line.cells[2]), was_green: filled(&line.cells[7]).is_some() })
            })
            .collect();
        Report { verdicts, changed_copper: changed_copper.into_iter().map(str::to_owned).collect(), overclaimed: overclaimed.keys().map(|row| row.to_string()).collect() }
    }

    pub(super) fn record(&mut self, runs: &[Value], stage: Stage) -> usize {
        let report = self.check(runs, stage);
        let green: BTreeMap<&str, f64> = report.verdicts.iter().filter(|v| v.state == State::Green).filter_map(|v| Some((v.row_id.as_str(), v.measured?))).collect();
        let mut raised = 0;
        for line in self.text.iter_mut().filter_map(|line| line.as_mut().ok()) {
            let Some(&value) = green.get(line.cells[0].as_str()) else { continue };
            let better = match filled(&line.cells[7]).and_then(|old| old.parse::<f64>().ok()) {
                None => true,
                Some(old) => match line.op {
                    Op::AtLeast => value > old,
                    Op::AtMost => value < old,
                    Op::Exactly => false,
                },
            };
            if better {
                let row = line.row_name().to_string();
                let machine = runs.iter().find(|run| run["identity"]["row"].as_str() == Some(row.as_str())).map(|run| format!("{}-{}", run["identity"]["machine"]["os"].as_str().unwrap_or("?"), run["identity"]["machine"]["arch"].as_str().unwrap_or("?")));
                line.cells[7] = format!("{}", (value * 10_000.0).round() / 10_000.0);
                line.cells[8] = machine.unwrap_or_else(|| "-".to_string());
                raised += 1;
            }
        }
        raised
    }
}

pub(super) fn value_of(run: &Value, metric: &str) -> Option<f64> {
    let pointer = METRICS.iter().find(|(name, _)| *name == metric).map_or_else(|| format!("/quality/result/{metric}"), |(_, pointer)| pointer.to_string());
    match run.pointer(&pointer)? {
        Value::Bool(flag) => Some(f64::from(u8::from(*flag))),
        value => value.as_f64(),
    }
}

fn is_quality(metric: &str) -> bool {
    METRICS.iter().all(|(name, _)| *name != metric)
}

fn designer_value(runs: &[Value], row: &str, metric: &str) -> Option<f64> {
    runs.iter().filter(|run| run["identity"]["row"].as_str() == Some(row)).find_map(|run| run["quality"]["designer"][metric].as_f64())
}

pub(super) fn metric_names() -> impl Iterator<Item = &'static str> {
    METRICS.iter().map(|(name, _)| *name)
}

fn matches_row(run: &Value, row: &str) -> bool {
    let Some(name) = run["identity"]["row"].as_str() else { return false };
    name == row || name.split_once(".repair-").is_some_and(|(board,motion)| matches!(motion, "move" | "rotate" | "far") && (row == "repair" || row.strip_prefix("repair.") == Some(board)))
}

fn median(runs: &[Value], row: &str, metric: &str) -> Option<f64> {
    if row == "repair" || row.starts_with("repair.") {
        let mut worst: Option<f64> = None;
        let mut moves = std::collections::BTreeSet::new();
        for run in runs.iter().filter(|run| matches_row(run,row)) {
            let name = run["identity"]["row"].as_str()?;
            moves.insert(name);
            let value = value_of(run, metric)?;
            worst = Some(worst.map_or(value, |old| if metric == "untouched" {old.min(value)} else {old.max(value)}));
        }
        return worst.filter(|_| moves.len() == if row == "repair" { 12 } else { 3 });
    }
    if row == "contract" {
        let boards: &[&str] = if matches!(metric, "cancel_ms" | "cancel_bytes") {
            &["onair"]
        } else {
            &["pic", "vme.byte0", "onair"]
        };
        let mut worst: Option<f64> = None;
        for board in boards {
            let mut measured = false;
            for run in runs
                .iter()
                .filter(|r| matches_row(r, row) && r["identity"]["board"].as_str() == Some(*board))
            {
                let value = value_of(run, metric)?;
                measured = true;
                worst = Some(worst.map_or(value, |old| {
                    if metric == "failed_pages_cover_all" {
                        old.min(value)
                    } else {
                        old.max(value)
                    }
                }));
            }
            if !measured {
                return None;
            }
        }
        return worst;
    }
    if row == "diag" && metric == "complete" {
        let mut count = 0;
        let mut complete = 0;
        for run in runs {
            for key in ["failed", "skipped", "not_tried"] {
                for entry in run["kelvin"][key].as_array().into_iter().flatten() {
                    count += 1;
                    let named = |key: &str| entry[key].as_str().is_some_and(|s| !s.is_empty());
                    if named("kind") && (named("blocker") || named("blocker_reason"))
                        && (named("fix") || named("fix_reason"))
                        && (entry["kind"] != "blocked_channel" || entry["gap_um"].is_i64() && entry["need_um"].is_i64()) {
                        complete += 1;
                    }
                }
            }
        }
        return (count > 0).then(|| f64::from(complete) / f64::from(count));
    }
    let mut values: Vec<f64> = runs.iter().filter(|run| run["identity"]["row"].as_str() == Some(row)).filter_map(|run| value_of(run, metric)).collect();
    values.sort_by(f64::total_cmp);
    (!values.is_empty()).then(|| values[(values.len() - 1) / 2])
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const TSV: &str = "# targets\nrow_id\tmetric\top\ttoday\tstage_a\tstage_b\tdesigner\tlast_green\tmachine\tstage_c\n\
sonde.seconds\tseconds\t<=\t2.76\t2.76\t2.0\t-\t1.5\tmacos-aarch64\t-\n\
sonde.completion\tcompletion\t>=\t0.958\t0.958\t1.0\t-\t-\t-\t-\n";

    fn run(seconds: f64, completion: f64, overclaim: u64) -> Value {
        json!({ "identity": { "row": "sonde", "quiet": true, "machine": { "os": "windows", "arch": "x86_64" } }, "time": { "seconds": seconds }, "completion": completion, "overclaim": overclaim })
    }

    #[test]
    fn a_row_that_was_green_and_is_red_fails_the_check() {
        let ledger = Ledger::parse(TSV).unwrap();
        let slow = ledger.check(&[run(3.0, 1.0, 0)], Stage::A);
        assert_eq!(slow.verdicts[0].state, State::Red);
        assert!(slow.fails(false));
        let never_green = ledger.check(&[run(1.0, 0.5, 0)], Stage::A);
        assert_eq!(never_green.verdicts[1].state, State::Red);
        assert!(!never_green.fails(false) && never_green.fails(true));
    }

    #[test]
    fn a_target_that_the_designer_fails_is_not_a_gate() {
        let tsv = format!("{}sonde.hv_share\thv_share\t>=\t0.56\t-\t0.7\t-\t0.72\t-\t-\n", TSV);
        let ledger = Ledger::parse(&tsv).unwrap();
        let mut measured = run(1.0, 1.0, 0);
        measured["quality"] = json!({ "designer": { "hv_share": 0.5 }, "result": { "hv_share": 0.4 } });
        let report = ledger.check(&[measured.clone()], Stage::B);
        let share = report.verdicts.iter().find(|v| v.row_id == "sonde.hv_share").unwrap();
        assert_eq!(share.state, State::NotCalibrated);
        assert!(!report.fails(false) && !report.fails(true), "seconds and completion are green");
    }

    #[test]
    fn record_never_lowers_last_green() {
        let mut ledger = Ledger::parse(TSV).unwrap();
        assert_eq!(ledger.record(&[run(2.5, 0.97, 0)], Stage::A), 1);
        let written = ledger.format();
        assert!(written.contains("sonde.seconds\tseconds\t<=\t2.76\t2.76\t2.0\t-\t1.5\tmacos-aarch64\t-"), "{written}");
        assert!(written.contains("sonde.completion\tcompletion\t>=\t0.958\t0.958\t1.0\t-\t0.97\twindows-x86_64\t-"), "{written}");
        assert_eq!(ledger.record(&[run(1.2, 0.96, 0)], Stage::A), 1);
        let written = ledger.format();
        assert!(written.contains("\t1.2\twindows-x86_64\t") && written.contains("\t0.97\twindows-x86_64\t"), "{written}");
    }

    #[test]
    fn every_cell_of_the_spec_table_has_a_ledger_row() {
        type Cell = Option<f64>;
        const SPEC: [(&str, Cell, Cell, Cell, Cell); 62] = [
            ("ecc83.completion", Some(1.0), Some(1.0), Some(1.0), None),
            ("ecc83.seconds", Some(0.21), Some(0.3), Some(0.3), None),
            ("ecc83.vias", Some(0.0), Some(0.0), Some(0.0), None),
            ("ecc83.bend_ratio", None, None, Some(1.25), None),
            ("sonde.completion", Some(0.958), Some(0.96), Some(1.0), None),
            ("sonde.seconds", Some(2.76), Some(1.0), Some(2.0), None),
            ("sonde.vias", None, None, Some(4.0), None),
            ("sonde.length_ratio", None, None, Some(1.05), None),
            ("sonde.bend_ratio", None, None, Some(1.25), None),
            ("sonde.diag_cross_ratio", None, None, Some(1.25), None),
            ("sonde.worst_net_ratio", Some(1.48), None, Some(1.6), None),
            ("sonde.drc_added", Some(2.0), Some(0.0), Some(0.0), None),
            ("sonde.deterministic", Some(0.0), Some(1.0), Some(1.0), None),
            ("pic.completion", Some(0.93), Some(0.93), Some(1.0), None),
            ("pic.seconds", Some(14.45), Some(14.45), Some(5.0), None),
            ("pic.vias", None, None, Some(10.0), None),
            ("pic.length_ratio", None, None, Some(1.1), None),
            ("pic.bend_ratio", None, None, Some(1.25), None),
            ("pic.diag_cross_ratio", None, None, Some(1.25), None),
            ("pic.drc_added", Some(6.0), Some(0.0), Some(0.0), None),
            ("mixer.completion", Some(0.908), Some(0.908), None, Some(0.98)),
            ("mixer.seconds", Some(33.96), Some(33.96), None, Some(15.0)),
            ("mixer.vias", None, None, None, Some(35.0)),
            ("mixer.length_ratio", None, None, None, Some(1.15)),
            ("mixer.drc_added", Some(19.0), Some(0.0), None, Some(0.0)),
            ("mixer.starved_thermal_new", None, None, None, Some(0.0)),
            ("stickhub.completion", Some(0.839), Some(0.839), None, Some(0.98)),
            ("stickhub.seconds", Some(72.24), Some(20.0), None, Some(20.0)),
            ("stickhub.vias", None, None, None, Some(105.0)),
            ("stickhub.skew_mm", Some(8.85), None, None, Some(0.15)),
            ("stickhub.coupled_share", None, None, None, Some(0.8)),
            ("stickhub.drc_added", Some(25.0), Some(0.0), None, Some(0.0)),
            ("interf.completion", None, None, None, Some(0.95)),
            ("interf.seconds", None, None, None, Some(25.0)),
            ("interf.vias", None, None, None, Some(110.0)),
            ("interf.drc_added", None, None, None, Some(0.0)),
            ("onair.completion", None, None, None, Some(0.97)),
            ("onair.seconds", None, None, None, Some(45.0)),
            ("onair.via_ratio", None, None, None, Some(1.25)),
            ("onair.length_ratio", None, None, None, Some(1.15)),
            ("onair.plane_gap_crossings", None, None, None, Some(0.0)),
            ("onair.drc_added", None, None, None, Some(0.0)),
            ("kit_dev.completion", None, None, None, Some(0.95)),
            ("kit_dev.seconds", None, None, None, Some(60.0)),
            ("kit_dev.via_ratio", None, None, None, Some(1.25)),
            ("kit_dev.drc_added", None, None, None, Some(0.0)),
            ("cm5.completion", None, None, None, Some(0.96)),
            ("cm5.seconds", None, None, None, Some(60.0)),
            ("cm5.via_ratio", None, None, None, Some(1.25)),
            ("cm5.drc_added", None, None, None, Some(0.0)),
            ("royalblue.completion", None, None, None, Some(0.95)),
            ("royalblue.seconds", None, None, None, Some(45.0)),
            ("royalblue.existing_changed", None, None, None, Some(0.0)),
            ("royalblue.drc_added", None, None, None, Some(0.0)),
            ("vme.byte0.completion", Some(0.111), Some(0.667), Some(1.0), None),
            ("vme.byte0.seconds", Some(46.0), Some(10.0), Some(15.0), None),
            ("vme.ddr4_24.completion", None, None, Some(0.95), None),
            ("vme.ddr4_24.seconds", None, None, Some(30.0), None),
            ("vme.lay_ms_per_conn", None, Some(5.0), None, None),
            ("thor.bga32.completion", Some(0.75), None, Some(0.95), None),
            ("thor.bga32.seconds", Some(209.0), None, Some(30.0), None),
            ("thor.bga32.peak_live_bytes", None, None, Some(536870912.0), None),
        ];
        let path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("checks/router-targets.tsv");
        let text = std::fs::read_to_string(&path).expect("read the ledger");
        let ledger = Ledger::parse(&text).expect("parse the ledger");
        let cell = |line: &Line, column: usize| filled(&line.cells[column]).map(|value| value.parse::<f64>().expect("a numeric cell"));
        for (row_id, today, stage_a, stage_b, stage_c) in SPEC {
            let line = ledger.lines().find(|line| line.cells[0] == row_id).unwrap_or_else(|| panic!("{row_id} is missing from the ledger"));
            assert_eq!(cell(line, 3), today, "{row_id} today");
            assert_eq!(cell(line, 4), stage_a, "{row_id} stage_a");
            assert_eq!(cell(line, 5), stage_b, "{row_id} stage_b");
            assert_eq!(cell(line, 9), stage_c, "{row_id} stage_c");
        }
    }

    #[test]
    fn a_speed_row_from_a_loaded_machine_is_indicative_never_red() {
        let ledger = Ledger::parse(TSV).unwrap();
        let mut loaded = run(3.0, 1.0, 0);
        loaded["identity"]["quiet"] = json!(false);
        let report = ledger.check(&[loaded], Stage::A);
        assert_eq!(report.verdicts[0].state, State::Indicative);
        assert!(!report.fails(false));
        assert!(report.fails(true));
        let report = ledger.check(&[run(3.0, 1.0, 0)], Stage::A);
        assert_eq!(report.verdicts[0].state, State::Red);
    }

    #[test]
    fn an_overclaim_makes_every_row_red() {
        let ledger = Ledger::parse(TSV).unwrap();
        let report = ledger.check(&[run(1.0, 1.0, 0), run(1.0, 1.0, 2)], Stage::A);
        assert!(report.verdicts.iter().all(|v| v.state == State::Red));
        assert!(report.fails(false));
        let mut ledger = ledger;
        assert_eq!(ledger.record(&[run(1.0, 1.0, 2)], Stage::A), 0);
    }
}

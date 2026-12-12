use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kelvin_engine::core::Engine;
use kelvin_engine::sch::netlist::spice::{OPTION_DEFAULT_FLAGS, SpiceExporter};
use kelvin_engine::sch::netlist::with_loaded;
use kelvin_engine::sim::simulator::ngspice::{CANCELLED, CancelFlag, Live, NOT_FOUND};
use kelvin_engine::sim::simulator::queries::{RunRequest, run_request, simulation_input};
use kelvin_engine::sim::spice_value::SpiceValue;
use kelvin_engine::sim::types::Type;
use serde::Deserialize;
use serde_json::{Map, Value, json};

use crate::error::Failure;

const TARGET: &str = "kelvin.sim.run";
const DEFAULT_TIMEOUT: u64 = 30;
const MAX_TIMEOUT: u64 = 300;
const DEFAULT_POINTS: usize = 64;
const MAX_POINTS: usize = 256;
const CAP_BYTES: usize = 3 * 1024;
const DETAIL_CAP_BYTES: usize = 12 * 1024;
const KEEP_NAMES: usize = 40;
const KEEP_PROBLEMS: usize = 10;

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SimRun {
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub signals: Option<Vec<String>>,
    #[serde(default)]
    pub measure: Option<Vec<String>>,
    #[serde(default)]
    pub tune: Option<Map<String, Value>>,
    #[serde(default)]
    pub fourier: Option<Vec<String>>,
    #[serde(default)]
    pub timeout: Option<u64>,
    #[serde(default)]
    pub points: Option<usize>,
    #[serde(default)]
    pub detail: Option<bool>,
    #[serde(default)]
    pub ngspice: Option<String>,
}

fn bad(cause: String, hint: &str) -> Failure {
    Failure::new("bad arguments", TARGET, cause, hint.to_string())
}

fn texts(values: &Option<Vec<String>>) -> Vec<String> {
    values.clone().unwrap_or_default()
}

fn tuners(tune: &Option<Map<String, Value>>) -> Result<Vec<(String, f64)>, Failure> {
    let Some(tune) = tune else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for (reference, value) in tune {
        let text = match value {
            Value::String(text) => text.clone(),
            Value::Number(number) => number.to_string(),
            _ => return Err(bad(format!("the tuned value of {reference} is neither a number nor text"), "tune values look like \"4.7k\" or 4700")),
        };
        out.push((reference.clone(), SpiceValue::parse(text.trim()).to_double()));
    }
    Ok(out)
}

fn fourier(values: &Option<Vec<String>>) -> Result<Vec<(String, String)>, Failure> {
    let mut out = Vec::new();
    for text in texts(values) {
        let Some((signal, fundamental)) = text.rsplit_once('=') else {
            return Err(bad(format!("'{text}' is not SIGNAL=FUNDAMENTAL"), "fourier entries look like \"V(/out)=1k\""));
        };
        out.push((signal.trim().to_string(), fundamental.trim().to_string()));
    }
    Ok(out)
}

fn round6(value: f64) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }
    format!("{value:.5e}").parse().unwrap_or(value)
}

fn num(value: f64) -> Value {
    serde_json::Number::from_f64(round6(value)).map_or(Value::Null, Value::Number)
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().map_or_else(Vec::new, |items| items.iter().filter_map(Value::as_f64).collect())
}

fn downsample(xs: &[f64], ys: &[f64], budget: usize) -> Vec<Value> {
    let n = xs.len().min(ys.len());
    if n == 0 || budget == 0 {
        return Vec::new();
    }
    if n <= budget || budget == 1 {
        let take = if budget == 1 { 1 } else { n };
        return (0..take).map(|i| json!([num(xs[i]), num(ys[i])])).collect();
    }
    let mut idx: Vec<usize> = (0..budget).map(|i| i * (n - 1) / (budget - 1)).collect();
    idx.dedup();
    let lowest = (0..n).filter(|&i| ys[i].is_finite()).reduce(|best, i| if ys[i] < ys[best] { i } else { best });
    let highest = (0..n).filter(|&i| ys[i].is_finite()).reduce(|best, i| if ys[i] > ys[best] { i } else { best });
    for at in [lowest, highest].into_iter().flatten() {
        if idx.contains(&at) {
            continue;
        }
        let slot = idx.iter().enumerate().filter(|(k, _)| *k > 0 && *k + 1 < idx.len()).min_by_key(|(_, v)| v.abs_diff(at)).map(|(k, _)| k);
        if let Some(slot) = slot {
            idx[slot] = at;
        }
    }
    idx.sort_unstable();
    idx.dedup();
    idx.into_iter().map(|i| json!([num(xs[i]), num(ys[i])])).collect()
}

fn distance(wanted: &[char], known: &[char]) -> usize {
    let mut row: Vec<usize> = (0..=known.len()).collect();
    for (i, wc) in wanted.iter().enumerate() {
        let mut next = vec![i + 1];
        for (j, kc) in known.iter().enumerate() {
            let cost = usize::from(wc != kc);
            next.push((row[j] + cost).min(row[j + 1] + 1).min(next[j] + 1));
        }
        row = next;
    }
    row[known.len()]
}

fn nearest(wanted: &str, known: &[String]) -> Vec<String> {
    let lowered: Vec<char> = wanted.to_lowercase().chars().collect();
    let mut scored: Vec<(usize, &String)> = known.iter().map(|name| (distance(&lowered, &name.to_lowercase().chars().collect::<Vec<_>>()), name)).collect();
    scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(b.1)));
    scored.into_iter().take(3).map(|(_, name)| name.clone()).collect()
}

fn short(text: &str) -> String {
    if text.chars().count() <= 300 {
        text.to_string()
    } else {
        let cut: String = text.chars().take(297).collect();
        format!("{cut}...")
    }
}

fn unit_of(signal: &str, key: &str) -> &'static str {
    if key.contains(":power") {
        "W"
    } else if signal.starts_with("V(") {
        "V"
    } else if signal.starts_with("I(") {
        "A"
    } else {
        ""
    }
}

fn names_of(value: &Value) -> Vec<String> {
    value.as_array().map_or_else(Vec::new, |items| items.iter().filter_map(Value::as_str).map(str::to_string).collect())
}

fn problems_of(reply: &Value, requested: &[String], known: &[String], extra: &[String]) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    let mut missing: Vec<&str> = Vec::new();
    for signal in requested {
        if known.iter().any(|name| name == signal) {
            continue;
        }
        missing.push(signal);
        let near = nearest(signal, known);
        if near.is_empty() {
            problems.push(short(&format!("no signal {signal}")));
        } else {
            problems.push(short(&format!("no signal {signal}; nearest: {}", near.join(", "))));
        }
    }
    for problem in names_of(&reply["problems"]) {
        if !missing.iter().any(|signal| problem.contains(signal)) && !problem.contains("has no plot") {
            problems.push(short(&problem));
        }
    }
    for message in names_of(&reply["tuner_messages"]) {
        problems.push(short(&format!("could not apply tuned value(s): {message}")));
    }
    problems.extend(extra.iter().map(|note| short(note)));
    problems.truncate(KEEP_PROBLEMS);
    problems
}

fn bounded(reply: &Value, requested: &[String], points: usize, cap: usize, cancelled: bool, extra: &[String]) -> Value {
    let mut known = names_of(&reply["signals"]);
    if known.is_empty() {
        let empty: Vec<Value> = Vec::new();
        for point in reply["operating_points"].as_array().unwrap_or(&empty) {
            if let Some(name) = point["signal"].as_str().filter(|name| !known.iter().any(|item| item.as_str() == *name)) {
                known.push(name.to_string());
            }
        }
    }
    let traced: Vec<String> = reply["traces"].as_array().map_or_else(Vec::new, |traces| traces.iter().filter_map(|trace| trace["signal"].as_str().map(str::to_string)).collect());
    let missing: Vec<String> = requested.iter().filter(|signal| !known.iter().any(|name| name == *signal) && !traced.contains(signal)).cloned().collect();
    let build = |budget: usize, keep_traces: usize, keep_measurements: usize, keep_ops: usize, keep_signals: usize| {
        let mut signals: Vec<Value> = known.iter().take(keep_signals).map(|name| json!(name)).collect();
        if known.len() > keep_signals {
            signals.push(json!(format!("{} more", known.len() - keep_signals)));
        }
        let operating_points: Vec<Value> = reply["operating_points"]
            .as_array()
            .map_or_else(Vec::new, |points| {
                points
                    .iter()
                    .take(keep_ops)
                    .map(|point| {
                        let signal = point["signal"].as_str().unwrap_or_default();
                        json!({ "name": signal, "value": point["value"].as_f64().map_or(Value::Null, num), "unit": unit_of(signal, point["key"].as_str().unwrap_or_default()) })
                    })
                    .collect()
            });
        let measurements: Vec<Value> = reply["measurements"]
            .as_array()
            .map_or_else(Vec::new, |rows| {
                rows.iter()
                    .take(keep_measurements)
                    .map(|row| json!({ "expr": row["expr"], "value": row["value"].as_f64().map_or(Value::Null, num), "unit": row["units"], "text": row["text"] }))
                    .collect()
            });
        let traces: Vec<Value> = reply["traces"]
            .as_array()
            .map_or_else(Vec::new, |rows| {
                rows.iter()
                    .take(keep_traces)
                    .map(|trace| {
                        let xs = numbers(&trace["x"]);
                        let ys = numbers(&trace["y"]);
                        let finite: Vec<f64> = ys.iter().copied().filter(|value| value.is_finite()).collect();
                        json!({
                            "signal": trace["signal"],
                            "unit": trace["y_unit"].as_str().unwrap_or_default(),
                            "min": finite.iter().copied().reduce(f64::min).map_or(Value::Null, num),
                            "max": finite.iter().copied().reduce(f64::max).map_or(Value::Null, num),
                            "final": ys.last().copied().map_or(Value::Null, num),
                            "points": downsample(&xs, &ys, budget),
                        })
                    })
                    .collect()
            });
        let mut out = json!({
            "type": reply["type"].as_str().unwrap_or_default(),
            "command": reply["command"].as_str().unwrap_or_default(),
            "ok": !cancelled,
            "signals": signals,
            "operating_points": operating_points,
            "measurements": measurements,
            "traces": traces,
            "problems": problems_of(reply, &missing, &known, extra),
        });
        if cancelled {
            out["cancelled"] = json!(true);
        }
        out
    };
    let (mut budget, mut keep_traces, mut keep_measurements, mut keep_ops, mut keep_signals) = (points.max(1), usize::MAX, usize::MAX, KEEP_NAMES, KEEP_NAMES);
    loop {
        let reply = build(budget, keep_traces, keep_measurements, keep_ops, keep_signals);
        if serde_json::to_string(&reply).map_or(usize::MAX, |text| text.len()) <= cap {
            return reply;
        }
        if budget > 8 {
            budget = (budget / 2).max(8);
        } else if keep_traces > 1 {
            keep_traces = 1;
        } else if keep_traces == 1 {
            keep_traces = 0;
        } else if keep_measurements > 10 {
            keep_measurements = 10;
        } else if keep_measurements > 0 {
            keep_measurements = 0;
        } else if keep_ops > 0 {
            keep_ops = 0;
        } else if keep_signals > 0 {
            keep_signals = 0;
        } else {
            return reply;
        }
    }
}

fn missing_models(loaded: &kelvin_engine::sch::eeschema_helpers::LoadedSchematic) -> Vec<String> {
    let found = with_loaded(loaded, |netlist| {
        let mut exporter = SpiceExporter::new(netlist, false);
        exporter.read_schematic_and_libraries();
        let mut refs: Vec<String> = Vec::new();
        for (item, model) in exporter.items() {
            if model.get_type() == Type::None && !item.ref_name.is_empty() && !item.ref_name.starts_with('#') && !refs.contains(&item.ref_name) {
                refs.push(item.ref_name.clone());
            }
        }
        Ok(refs)
    });
    found.unwrap_or_default()
}

fn failed(cause: String, loaded: &kelvin_engine::sch::eeschema_helpers::LoadedSchematic) -> Failure {
    let lacking = missing_models(loaded);
    let cause = if lacking.is_empty() {
        cause
    } else {
        format!("{cause}\nno simulation model on: {}", lacking.join(", "))
    };
    Failure::new("simulation failed", TARGET, cause, "fix the schematic, then run again; kelvin.sim.run changes nothing")
}

pub fn run(engine: &Engine, args: SimRun, stop: impl Fn() -> bool + Sync) -> Result<Value, Failure> {
    let points = args.points.unwrap_or(DEFAULT_POINTS).clamp(1, MAX_POINTS);
    let cap = if args.detail.unwrap_or(false) { DETAIL_CAP_BYTES } else { CAP_BYTES };
    let timeout = args.timeout.unwrap_or(DEFAULT_TIMEOUT).clamp(1, MAX_TIMEOUT);
    let requested = texts(&args.signals);
    let flag = Arc::new(AtomicBool::new(stop()));
    let done = AtomicBool::new(false);
    let stopped_at: Mutex<Option<Instant>> = Mutex::new(flag.load(Ordering::Relaxed).then(Instant::now));
    let live_last: Arc<Mutex<Option<Value>>> = Arc::new(Mutex::new(None));
    let capture = {
        let live_last = live_last.clone();
        Live(Some(Arc::new(move |reply: Value| {
            *live_last.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(reply);
        })))
    };
    let result = std::thread::scope(|scope| {
        let watch = scope.spawn(|| {
            while !done.load(Ordering::Relaxed) {
                if !flag.load(Ordering::Relaxed) && stop() {
                    *stopped_at.lock().unwrap_or_else(|poison| poison.into_inner()) = Some(Instant::now());
                    flag.store(true, Ordering::Relaxed);
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        });
        let result = (|| {
            let loaded = simulation_input(engine).map_err(|error| Failure::new("simulation failed", TARGET, error.to_string(), "open a schematic first; kelvin.summary() shows what is open"))?;
            let request = RunRequest {
                command: args.command.clone().filter(|command| !command.trim().is_empty()).unwrap_or_default(),
                options: OPTION_DEFAULT_FLAGS,
                timeout,
                signals: requested.clone(),
                tuners: tuners(&args.tune)?,
                measurements: texts(&args.measure),
                fourier: fourier(&args.fourier)?,
                ngspice: args.ngspice.clone(),
                cancel: CancelFlag(Some(flag.clone())),
                live: capture,
                ..RunRequest::default()
            };
            let reply = run_request(&loaded, &request);
            Ok::<_, Failure>((loaded, reply))
        })();
        done.store(true, Ordering::Relaxed);
        let _ = watch.join();
        result
    });
    let (loaded, result) = result?;
    let text = result.as_ref().err().map_or_else(String::new, ToString::to_string);
    if text.contains(CANCELLED) {
        let halted = stopped_at.lock().unwrap_or_else(|poison| poison.into_inner()).map(|at| at.elapsed());
        let mut notes = vec!["cancelled".to_string()];
        if let Some(took) = halted.filter(|took| *took > Duration::from_secs(2)) {
            notes.push(format!("stopped; ngspice took {} s to end", took.as_secs()));
        }
        let partial = live_last.lock().unwrap_or_else(|poison| poison.into_inner()).clone();
        return Ok(match partial {
            Some(reply) => bounded(&reply, &requested, points, cap, true, &notes),
            None => json!({
                "type": "",
                "command": args.command.clone().unwrap_or_default(),
                "ok": false,
                "cancelled": true,
                "signals": [],
                "operating_points": [],
                "measurements": [],
                "traces": [],
                "problems": notes,
            }),
        });
    }
    match result {
        Ok(reply) => Ok(bounded(&reply, &requested, points, cap, false, &[])),
        Err(error) => {
            let cause = error.to_string();
            if cause.contains(NOT_FOUND) || cause.contains("shared library") {
                Err(Failure::new("simulation failed", TARGET, "ngspice is not installed; install it or set `ngspice` to its path", "set ngspice to the shared library, such as /opt/homebrew/lib/libngspice.dylib, or install ngspice"))
            } else if cause.contains("no simulation command") {
                Err(Failure::new("simulation failed", TARGET, cause, "pass command, such as \".tran 1u 5m\", or add a simulation directive to the schematic"))
            } else {
                Err(failed(cause, &loaded))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use kelvin_engine::core::Engine;
    use serde_json::{Value, json};

    use super::{SimRun, bounded, downsample, run};

    fn ngspice_path() -> Option<String> {
        if kelvin_engine::sim::simulator::ngspice::Ngspice::locate_with(None).is_ok() {
            return None;
        }
        let mut candidates: Vec<PathBuf> = ["/opt/homebrew/lib/libngspice.dylib", "/opt/homebrew/lib/libngspice.0.dylib", "/usr/local/lib/libngspice.dylib", "/usr/lib/libngspice.so", "/usr/lib/libngspice.so.0"].iter().map(PathBuf::from).collect();
        if let Ok(cli) = std::env::var("KICAD_CLI") {
            if let Some(dir) = Path::new(&cli).parent() {
                candidates.push(dir.join("ngspice.dll"));
            }
        }
        candidates.into_iter().find(|path| path.is_file()).map(|path| path.display().to_string())
    }

    fn engine(fixture: &str) -> Engine {
        let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures").join(fixture).join(format!("{fixture}.kicad_sch"));
        Engine::open(&file).unwrap()
    }

    fn args(value: Value) -> SimRun {
        let mut value = value;
        if value.get("ngspice").is_none() {
            value["ngspice"] = json!(ngspice_path());
        }
        serde_json::from_value(value).unwrap()
    }

    fn script_value(engine: &mut Engine, source: &str) -> Value {
        let outcome = crate::run(engine, crate::run::Script::agent(source, crate::Permissions::all()), crate::Mode::Apply);
        match outcome.result {
            Ok(value) => value.unwrap_or(Value::Null),
            Err(failure) => panic!("{failure}"),
        }
    }

    fn operating(reply: &Value, name: &str) -> Value {
        reply["operating_points"].as_array().unwrap().iter().find(|point| point["name"] == name).unwrap_or_else(|| panic!("no operating point {name} in {reply}")).clone()
    }

    #[test]
    fn an_rc_divider_operating_point_is_the_hand_value() {
        assert!(ngspice_path().is_some() || kelvin_engine::sim::simulator::ngspice::Ngspice::locate_with(None).is_ok(), "ngspice is not installed for this test");
        let direct = engine("sim-divider");
        let reply = run(&direct, args(json!({ "command": ".op", "signals": ["V(/out)"] })), || false).unwrap();
        let point = operating(&reply, "V(/out)");
        assert!((point["value"].as_f64().unwrap() - 3.0).abs() < 1e-6, "{point}");
        assert_eq!(point["unit"], "V");
        assert_eq!(reply["ok"], true);
        assert!(serde_json::to_string(&reply).unwrap().len() <= 3 * 1024, "{reply}");
        let mut scripted = engine("sim-divider");
        let value = script_value(&mut scripted, "return kelvin.sim.run({command: '.op', signals: ['V(/out)']})");
        let point = operating(&value, "V(/out)");
        assert!((point["value"].as_f64().unwrap() - 3.0).abs() < 1e-6, "{value}");
        let measured = run(&direct, args(json!({ "command": ".tran 1u 1m", "signals": ["V(/out)"], "measure": ["MAX V(/out)"] })), || false).unwrap();
        let row = &measured["measurements"][0];
        assert_eq!(row["unit"], "V", "{measured}");
        assert!((row["value"].as_f64().unwrap() - 3.0).abs() < 1e-4, "{measured}");
        assert_eq!(measured["traces"][0]["signal"], "V(/out)");
        assert!((measured["traces"][0]["max"].as_f64().unwrap() - 3.0).abs() < 1e-4, "{measured}");
    }

    #[test]
    fn a_long_trace_is_cut_to_the_point_budget_and_keeps_its_extremes() {
        for n in [65usize, 100, 1_000, 10_000] {
            let xs: Vec<f64> = (0..n).map(|i| i as f64 * 0.001).collect();
            let ys: Vec<f64> = (0..n).map(|i| ((i * 37) % 101) as f64 - 50.0 + i as f64 * 0.0001).collect();
            let points = downsample(&xs, &ys, 64);
            assert_eq!(points.len(), 64, "n={n}");
            let values: Vec<f64> = points.iter().map(|point| point[1].as_f64().unwrap()).collect();
            let min = ys.iter().copied().reduce(f64::min).unwrap();
            let max = ys.iter().copied().reduce(f64::max).unwrap();
            assert!(values.iter().any(|value| (value - min).abs() < 1e-3), "n={n} min {min} missing");
            assert!(values.iter().any(|value| (value - max).abs() < 1e-3), "n={n} max {max} missing");
            assert_eq!(points[0][0].as_f64().unwrap(), 0.0);
            assert!((points[63][0].as_f64().unwrap() - xs[n - 1]).abs() < 1e-9);
        }
        let n = 10_000;
        let reply = json!({
            "type": "Transient", "command": ".tran 1u 10m", "signals": ["V(/out)"], "operating_points": [], "measurements": [], "problems": [], "tuner_messages": [],
            "traces": [{ "signal": "V(/out)", "y_unit": "V", "x": (0..n).map(|i| i as f64 * 0.001).collect::<Vec<_>>(), "y": (0..n).map(|i| ((i * 37) % 101) as f64 - 50.0).collect::<Vec<_>>() }],
        });
        let cut = bounded(&reply, &["V(/out)".to_string()], 64, 3 * 1024, false, &[]);
        assert_eq!(cut["traces"][0]["points"].as_array().unwrap().len(), 64);
        assert!(serde_json::to_string(&cut).unwrap().len() <= 3 * 1024);
    }

    #[test]
    fn an_unknown_signal_lists_the_near_names() {
        assert!(ngspice_path().is_some() || kelvin_engine::sim::simulator::ngspice::Ngspice::locate_with(None).is_ok(), "ngspice is not installed for this test");
        let engine = engine("sim-divider");
        let reply = run(&engine, args(json!({ "command": ".op", "signals": ["V(ouT)"] })), || false).unwrap();
        let problems = reply["problems"].as_array().unwrap().iter().map(|problem| problem.as_str().unwrap()).collect::<Vec<_>>().join("\n");
        assert!(problems.contains("V(ouT)"), "{problems}");
        assert!(problems.contains("V(/out)"), "{problems}");
        assert_eq!(reply["traces"], json!([]));
    }

    #[test]
    #[ignore = "needs the ngspice shared library: run with --ignored where ngspice is installed"]
    fn a_stopped_run_ends_and_the_design_is_untouched() {
        let args = args(json!({ "command": ".tran 1n 100m", "signals": ["V(/out)"], "timeout": 30 }));
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        let (reply, untouched, halted) = std::thread::scope(|scope| {
            let handle = scope.spawn(move || {
                let engine = engine("sim-lowpass");
                let revision = engine.revision();
                let reply = run(&engine, args, || flag.load(Ordering::Relaxed)).unwrap();
                (reply, engine.revision() == revision)
            });
            std::thread::sleep(Duration::from_millis(400));
            let asked = Instant::now();
            cancel.store(true, Ordering::Relaxed);
            let (reply, untouched) = handle.join().unwrap();
            (reply, untouched, asked.elapsed())
        });
        assert!(halted < Duration::from_secs(10), "stop took {halted:?}");
        assert_eq!(reply["cancelled"], true, "{reply}");
        assert_eq!(reply["ok"], false, "{reply}");
        assert!(untouched);
    }

    #[test]
    fn a_session_below_level_all_starts_no_simulator() {
        let mut engine = engine("sim-divider");
        let script = "return kelvin.sim.run({command: '.op\\n.control\\nshell true\\n.endc'})";
        let outcome = crate::run(&mut engine, crate::run::Script::agent(script, crate::policy::Level::Project.permissions()), crate::Mode::Apply);
        let refused = outcome.result.expect_err("the simulator can run programs").to_string();
        assert!(refused.contains("needs level all"), "{refused}");
        let run = crate::policy::operation("sim.run").unwrap();
        assert_eq!(crate::policy::level_for(&run, &json!({ "command": ".op" })), crate::policy::Level::All);
    }
}

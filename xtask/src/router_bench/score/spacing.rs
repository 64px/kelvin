use super::*;

pub(in crate::router_bench) fn mixed(board: &Board, open: &BTreeSet<String>, result: &mut Value) {
    let mut runs = BTreeMap::<_, Vec<(i64, i64)>>::new();
    let mut seen = BTreeSet::new();
    for item in &board.tracks {
        let BoardTrack::Track(track) = item else { continue };
        let name = board.net_name(track.net);
        if !matches!(name, "/AIN0" | "/CLK" | "/SPI_CLK") {
            continue;
        }
        if track.mid.is_some() {
            return;
        }
        let (a, b) = (track.start, track.end);
        let delta = b - a;
        let (mut x, mut y) = (delta.x.abs(), delta.y.abs());
        while y != 0 {
            (x, y) = (y, x % y);
        }
        if x == 0 {
            continue;
        }
        seen.insert(name);
        let sign = if (delta.x, delta.y) < (0, 0) { -1 } else { 1 };
        let axis = V2::new(delta.x / x * sign, delta.y / x * sign);
        let line = (track.layer, axis.x, axis.y, axis.cross(a), name, track.width);
        let (u, v) = (axis.dot(a), axis.dot(b));
        runs.entry(line).or_default().push((u.min(v), u.max(v)));
    }
    let mut merged = Vec::new();
    for (line, mut spans) in runs {
        spans.sort_unstable();
        let (mut start, mut end) = spans[0];
        for &(a, b) in &spans[1..] {
            if a > end {
                merged.push((line, start, end));
                start = a;
            }
            end = end.max(b);
        }
        merged.push((line, start, end));
    }
    let mut longest = 0.0_f64;
    for &((layer, x, y, offset, name, width), a, b) in &merged {
        if name != "/AIN0" {
            continue;
        }
        let norm = f64::from(x).hypot(f64::from(y));
        for &((other, dx, dy, distance, clock, w), c, d) in &merged {
            if clock == name || (layer, x, y) != (other, dx, dy) {
                continue;
            }
            let gap = offset.abs_diff(distance) as f64 / norm - f64::from(width + w) / 2.0;
            if gap < 3.0 * f64::from(width) {
                longest = longest.max((b.min(d) - a.max(c)) as f64 / norm);
            }
        }
    }
    result["analog_close_parallel_mm"] = json!(longest / 1e6);
    if ["/AIN0", "/CLK"].iter().all(|name| seen.contains(name) && !open.contains(*name)) {
        result["analog_spacing_ok"] = json!(longest <= 5e6);
    }
}

pub(in crate::router_bench) fn creepage(board: &Path, dir: &Path, limit: std::time::Duration, out: &mut Value) -> Result<(), String> {
    use super::super::strip;

    for (tag, minimum, key) in [("fixture", "2.5mm", "creepage_errors"), ("pcb", "1.5mm", "creepage_errors_pcb")] {
        let copy = strip::snapshot(board, &dir.join(format!("creepage-{tag}")));
        let rules = copy.with_extension("kicad_dru");
        if rules.exists() {
            return Err("unexpected custom rules on the high-voltage fixture".into());
        }
        let rule = format!(
            r#"(version 1)
(rule "Mains to logic"
 (condition "((A.NetName == '+230V' || A.NetName == 'MAINS_N') && (B.NetName == 'SENSE' || B.NetName == 'GND')) || ((B.NetName == '+230V' || B.NetName == 'MAINS_N') && (A.NetName == 'SENSE' || A.NetName == 'GND'))")
 (constraint creepage (min {minimum})))
"#
        );
        std::fs::write(&rules, rule).map_err(|e| format!("write {}: {e}", rules.display()))?;
        let report = strip::drc(&copy, &dir.join(format!("creepage-{tag}.json")), limit)?;
        let violations = report["violations"].as_array().ok_or("missing KiCad violation list")?;
        out[key] = json!(violations.iter().filter(|v| v["type"] == "creepage").count());
    }
    Ok(())
}

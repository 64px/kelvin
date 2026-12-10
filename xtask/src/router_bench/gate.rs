use std::collections::BTreeMap;

use super::ledger::{COLUMNS, Line, Op, filled};

fn loosens(op: Op, old: f64, new: f64) -> bool {
    match op {
        Op::AtLeast => new < old,
        Op::AtMost => new > old,
        Op::Exactly => new != old,
    }
}

fn number(cell: &str) -> Option<f64> {
    filled(cell).and_then(|cell| cell.parse().ok())
}

pub(super) fn check(base_text: &str, current_text: &str) -> Result<(Vec<String>, bool), String> {
    let base = super::ledger::Ledger::parse(base_text).map_err(|e| format!("base ledger: {e}"))?;
    let current = super::ledger::Ledger::parse(current_text).map_err(|e| format!("ledger: {e}"))?;
    let current_rows: BTreeMap<String, &Line> = current.lines().map(|line| (line.cell(0).to_string(), line)).collect();
    let base_rows: BTreeMap<String, &Line> = base.lines().map(|line| (line.cell(0).to_string(), line)).collect();
    let mut lines = Vec::new();
    let mut loosening = false;
    for old in base.lines() {
        let row_id = old.cell(0);
        let Some(new) = current_rows.get(row_id) else {
            lines.push(format!("loosening: {row_id} row removed"));
            loosening = true;
            continue;
        };
        if old.cell(1) != new.cell(1) {
            lines.push(format!("loosening: {row_id} metric {} -> {}", old.cell(1), new.cell(1)));
            loosening = true;
        }
        if old.cell(2) != new.cell(2) {
            lines.push(format!("loosening: {row_id} op {} -> {}", old.cell(2), new.cell(2)));
            loosening = true;
        }
        for column in [3usize, 4, 5, 6, 9] {
            let target = matches!(column, 4 | 5 | 9);
            match (number(old.cell(column)), number(new.cell(column))) {
                (Some(old_value), Some(new_value)) if old_value != new_value => {
                    if target {
                        let loose = loosens(old.op(), old_value, new_value);
                        lines.push(format!("{}: {row_id} {} {} -> {}", if loose { "loosening" } else { "tightening" }, COLUMNS[column], old.cell(column), new.cell(column)));
                        loosening |= loose;
                    } else {
                        lines.push(format!("changed: {row_id} {} {} -> {}", COLUMNS[column], old.cell(column), new.cell(column)));
                    }
                }
                (Some(old_value), None) => {
                    if column == 5 && number(new.cell(9)) == Some(old_value) {
                        lines.push(format!("loosening: {row_id} stage_b {} -> stage_c {} (moved from stage_b to stage_c)", old.cell(column), new.cell(9)));
                        loosening = true;
                    } else if target {
                        lines.push(format!("loosening: {row_id} {} {} -> -", COLUMNS[column], old.cell(column)));
                        loosening = true;
                    } else {
                        lines.push(format!("changed: {row_id} {} {} -> -", COLUMNS[column], old.cell(column)));
                    }
                }
                (None, Some(_)) => {
                    if target {
                        lines.push(format!("tightening: {row_id} {} - -> {}", COLUMNS[column], new.cell(column)));
                    } else {
                        lines.push(format!("changed: {row_id} {} - -> {}", COLUMNS[column], new.cell(column)));
                    }
                }
                _ => {}
            }
        }
        match (number(old.cell(7)), number(new.cell(7))) {
            (Some(old_value), Some(new_value)) if old_value != new_value => {
                let loose = loosens(old.op(), old_value, new_value);
                lines.push(format!("{}: {row_id} last_green {} -> {}", if loose { "loosening" } else { "changed" }, old.cell(7), new.cell(7)));
                loosening |= loose;
            }
            (Some(_), None) => {
                lines.push(format!("loosening: {row_id} last_green {} -> -", old.cell(7)));
                loosening = true;
            }
            (None, Some(_)) => lines.push(format!("changed: {row_id} last_green - -> {}", new.cell(7))),
            _ => {}
        }
        if old.cell(8) != new.cell(8) {
            lines.push(format!("changed: {row_id} machine {} -> {}", old.cell(8), new.cell(8)));
        }
    }
    for row_id in current_rows.keys() {
        if !base_rows.contains_key(row_id) {
            lines.push(format!("new: {row_id} row added"));
        }
    }
    Ok((lines, loosening))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "# targets\nrow_id\tmetric\top\ttoday\tstage_a\tstage_b\tdesigner\tlast_green\tmachine\tstage_c\n\
sonde.seconds\tseconds\t<=\t2.76\t2.76\t2.0\t-\t1.5\twindows-x86_64\t-\n\
sonde.completion\tcompletion\t>=\t0.958\t0.958\t1.0\t-\t-\t-\t-\n";

    #[test]
    fn loosening_a_target_fails_the_check() {
        let loosened = BASE.replace("\t2.0\t-\t1.5\t", "\t3.0\t-\t1.5\t");
        let (lines, loose) = check(BASE, &loosened).unwrap();
        assert!(loose, "{lines:?}");
        assert!(lines.iter().any(|line| line.contains("sonde.seconds") && line.contains("stage_b")), "{lines:?}");
        let moved = BASE.replace("sonde.seconds\tseconds\t<=\t2.76\t2.76\t2.0\t-\t1.5\twindows-x86_64\t-", "sonde.seconds\tseconds\t<=\t2.76\t2.76\t-\t-\t1.5\twindows-x86_64\t2.0");
        let (lines, loose) = check(BASE, &moved).unwrap();
        assert!(loose, "{lines:?}");
        assert!(lines.iter().any(|line| line.contains("moved from stage_b to stage_c")), "{lines:?}");
        let removed = BASE.replace("sonde.completion\tcompletion\t>=\t0.958\t0.958\t1.0\t-\t-\t-\t-\n", "");
        let (lines, loose) = check(BASE, &removed).unwrap();
        assert!(loose, "{lines:?}");
        assert!(lines.iter().any(|line| line.contains("sonde.completion") && line.contains("row removed")), "{lines:?}");
        let tightened = BASE.replace("\t2.76\t2.76\t2.0\t", "\t2.76\t2.0\t2.0\t");
        let (_, loose) = check(BASE, &tightened).unwrap();
        assert!(!loose);
        let raised = BASE.replace("\t1.5\twindows-x86_64\t", "\t1.2\twindows-x86_64\t");
        let (_, loose) = check(BASE, &raised).unwrap();
        assert!(!loose);
        let added = format!("{BASE}sonde.vias\tvias\t<=\t-\t-\t4\t-\t-\t-\t-\n");
        let (lines, loose) = check(BASE, &added).unwrap();
        assert!(!loose, "{lines:?}");
        assert!(lines.iter().any(|line| line.contains("new: sonde.vias row added")), "{lines:?}");
    }
}

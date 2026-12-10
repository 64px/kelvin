use serde::Serialize;

use super::{CHECKS, CheckRow};

#[derive(Debug, Clone, Serialize)]
pub struct RubricRow {
    pub area: &'static str,
    pub state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub looked_at: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub found: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<&'static str>,
}

const NOT_APPLICABLE: [(&str, &str); 5] = [
    ("power", "no power rail has a pad"),
    ("decoupling", "no active part has a power pin on a rail"),
    ("crystal", "no crystal is wired to a driver"),
    ("pairs", "no coupled pair is routed"),
    ("thermal", "no through-hole lead or small two-pad part is on the board"),
];

const NOT_CHECKED: [(&str, &str); 7] = [
    ("impedance", "no impedance is calculated from the stackup"),
    ("return paths", "return paths are not traced"),
    ("creepage", "creepage paths are not measured"),
    ("thermal vias under a hot part", "thermal vias under hot parts are not counted"),
    ("antenna keep-out", "antenna keep-out areas are not checked"),
    ("silkscreen", "silkscreen legibility and placement are not reviewed"),
    ("assembly", "assembly and test-point coverage are not reviewed"),
];

pub fn rubric(checks: &[CheckRow]) -> Vec<RubricRow> {
    let mut rows = Vec::new();
    for &(check, _) in &CHECKS {
        rows.push(match checks.iter().find(|row| row.check == check) {
            Some(row) if row.looked_at > 0 => RubricRow { area: check, state: "checked", looked_at: Some(row.looked_at), found: Some(row.found), why: None },
            Some(row) => RubricRow { area: check, state: "not applicable", looked_at: Some(row.looked_at), found: Some(row.found), why: Some(NOT_APPLICABLE.iter().find(|(name, _)| *name == check).map(|(_, why)| *why).unwrap_or("nothing to look at")) },
            None => RubricRow { area: check, state: "not checked", looked_at: None, found: None, why: Some("not requested this run") },
        });
    }
    for &(area, why) in &NOT_CHECKED {
        rows.push(RubricRow { area, state: "not checked", looked_at: None, found: None, why: Some(why) });
    }
    rows
}

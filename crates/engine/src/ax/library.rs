use serde::Serialize;

use crate::library::search::{FootprintFilter, SearchHit, search as library_search};
use crate::library::{LibraryKind, LibraryManager, split_lib_id};
use crate::pcb::footprint_courtyard::courtyard;
use crate::pcb::item::Drawing;
use crate::pcb::item_bbox::pad_bbox;
use crate::pcb::layer::{B_CRTYD, CMTS_USER, DWGS_USER, F_CRTYD};
use crate::sch::bounding_box::lib_body_bbox;
use crate::sch::lib_symbol::{LibItem, Pin, PinOrientation};
use crate::sch::pin_type_token;

use super::error::{AxError, Fault};
use super::find::Glob;
use super::{mm, sch_mm, toon};

pub const SYMBOL_CARD_BYTES: usize = 2500;
pub const FOOTPRINT_CARD_BYTES: usize = 2000;
pub const FIND_CARDS_BYTES: usize = 1500;
const MAX_PIN_ROWS: usize = 60;
const MAX_PAD_ROWS: usize = 40;
const MAX_NOTES: usize = 3;
const MAX_MODELS: usize = 3;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PinRow {
    pub n: String,
    pub name: String,
    pub kind: &'static str,
    pub unit: i32,
    pub side: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SymbolCard {
    pub id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub keywords: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub datasheet: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub footprint: String,
    pub units: i32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unit_names: Vec<String>,
    pub pins: Vec<PinRow>,
    #[serde(skip_serializing_if = "is_zero")]
    pub pins_more: usize,
    pub w_mm: f64,
    pub h_mm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibPadRow {
    pub n: String,
    pub kind: &'static str,
    pub shape: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drill: Option<f64>,
    #[serde(skip_serializing_if = "is_one")]
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ModelRow {
    pub name: String,
    pub present: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FootprintCard {
    pub id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub pads: Vec<LibPadRow>,
    #[serde(skip_serializing_if = "is_zero")]
    pub pads_more: usize,
    pub size_mm: [f64; 2],
    pub courtyard_mm: [f64; 2],
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub models: Vec<ModelRow>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hit {
    pub id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pins: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pads: Option<usize>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub footprint: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibHits {
    pub total: usize,
    pub hits: Vec<Hit>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pick {
    pub symbol: String,
    pub footprint: String,
    pub value: String,
    pub model: bool,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibRow {
    pub name: String,
    pub kind: &'static str,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LibList {
    pub libraries: Vec<LibRow>,
    #[serde(skip_serializing_if = "is_zero")]
    pub more: usize,
}

fn is_zero(value: &usize) -> bool {
    *value == 0
}

fn is_one(value: &usize) -> bool {
    *value == 1
}

fn not_found(lib_id: &str, kind: LibraryKind, error: impl std::fmt::Display) -> AxError {
    AxError::new(
        Fault::NotFound,
        Some(lib_id),
        error.to_string(),
        format!("kelvin.lib.find({lib_id:?}, {{kind: {:?}}}) searches the libraries; kelvin.lib.libraries() lists them", kind.name()),
    )
}

fn side_of(pin: &Pin) -> &'static str {
    match pin.orientation {
        PinOrientation::Right => "left",
        PinOrientation::Left => "right",
        PinOrientation::Up => "bottom",
        PinOrientation::Down => "top",
    }
}

fn pin_matches(pattern: &str, pin: &Pin) -> bool {
    pattern.split('|').any(|one| {
        let glob = Glob(one.trim());
        let name = if pin.name == "~" { "" } else { pin.name.as_str() };
        glob.matches(name) || glob.matches(&pin.number)
    })
}

fn shown(text: &str, limit: usize) -> String {
    if text.chars().count() <= limit {
        return text.to_owned();
    }
    let mut cut: String = text.chars().take(limit).collect();
    if let Some(at) = cut.rfind(' ') {
        cut.truncate(at);
    }
    cut.push('…');
    cut
}

fn bytes_of<T: Serialize>(value: &T) -> usize {
    toon::to_string(value).len()
}

pub fn symbol_card(manager: &LibraryManager, lib_id: &str, pin_pattern: Option<&str>) -> Result<SymbolCard, AxError> {
    let (nickname, name) = split_lib_id(lib_id).map_err(|error| not_found(lib_id, LibraryKind::Symbol, error))?;
    let library = manager.symbol_library(nickname).map_err(|error| not_found(lib_id, LibraryKind::Symbol, error))?;
    let detail = library.detail(name).map_err(|error| not_found(lib_id, LibraryKind::Symbol, error))?;
    let flat = library.flattened(name).map_err(|error| not_found(lib_id, LibraryKind::Symbol, error))?;
    let mut pins: Vec<PinRow> = flat
        .items
        .iter()
        .filter_map(|item| match item {
            LibItem::Pin(pin) => Some(pin),
            _ => None,
        })
        .filter(|pin| pin_pattern.is_none_or(|pattern| pin_matches(pattern, pin)))
        .map(|pin| PinRow {
            n: pin.number.clone(),
            name: if pin.name == "~" { String::new() } else { pin.name.clone() },
            kind: pin_type_token(pin.kind),
            unit: pin.unit,
            side: side_of(pin),
        })
        .collect();
    pins.sort_by(|a, b| crate::sch::lib_symbol::str_num_cmp(&a.n, &b.n));
    let total = pins.len();
    pins.truncate(MAX_PIN_ROWS);
    let bbox = lib_body_bbox(&flat, 0, 1, true, 100);
    let mut card = SymbolCard {
        id: lib_id.to_owned(),
        description: shown(&detail.info.description, 160),
        keywords: detail.info.keywords.clone(),
        datasheet: detail.datasheet.clone(),
        footprint: detail.default_footprint.clone(),
        units: detail.info.units,
        unit_names: detail.unit_names.iter().map(|unit| unit.name.clone()).filter(|name| !name.is_empty()).collect(),
        pins,
        pins_more: total.saturating_sub(MAX_PIN_ROWS),
        w_mm: sch_mm(bbox.width()),
        h_mm: sch_mm(bbox.height()),
    };
    while bytes_of(&card) > SYMBOL_CARD_BYTES && card.pins.pop().is_some() {
        card.pins_more += 1;
    }
    Ok(card)
}

pub fn footprint_card(manager: &LibraryManager, lib_id: &str) -> Result<FootprintCard, AxError> {
    let (nickname, name) = split_lib_id(lib_id).map_err(|error| not_found(lib_id, LibraryKind::Footprint, error))?;
    let library = manager.footprint_library(nickname).map_err(|error| not_found(lib_id, LibraryKind::Footprint, error))?;
    let detail = library.detail(name).map_err(|error| not_found(lib_id, LibraryKind::Footprint, error))?;
    let footprint = library.footprint(name).map_err(|error| not_found(lib_id, LibraryKind::Footprint, error))?;
    let mut grouped: Vec<LibPadRow> = Vec::new();
    for pad in &detail.pads {
        let kind = match pad.pad_type {
            "thru_hole" => "thru",
            "np_thru_hole" => "npth",
            "connect" => "connect",
            _ => "smd",
        };
        let drill = (pad.drill_width > 0).then(|| mm(pad.drill_width));
        let row = LibPadRow {
            n: pad.number.clone(),
            kind,
            shape: pad.shape.to_owned(),
            x: mm(pad.x),
            y: mm(pad.y),
            w: mm(pad.width),
            h: mm(pad.height),
            drill,
            count: 1,
        };
        match grouped.iter_mut().find(|held| held.n == row.n && held.kind == row.kind && held.shape == row.shape && held.w == row.w && held.h == row.h && held.drill == row.drill) {
            Some(held) => held.count += 1,
            None => grouped.push(row),
        }
    }
    let total = grouped.len();
    grouped.truncate(MAX_PAD_ROWS);
    let mut bounds: Option<crate::geom::box2::Box2I> = None;
    let mut grow = |item: crate::geom::box2::Box2I| match bounds.as_mut() {
        Some(held) => {
            held.merge(&item);
        }
        None => bounds = Some(item),
    };
    for pad in &footprint.pads {
        grow(pad_bbox(pad, 0));
    }
    let court = courtyard(&footprint, if footprint.layer == crate::pcb::layer::B_CU { B_CRTYD } else { F_CRTYD });
    let court_box = (court.outline_count() > 0).then(|| court.bbox(0));
    if let Some(item) = court_box {
        grow(item);
    }
    let size = |item: Option<crate::geom::box2::Box2I>| item.map_or([0.0, 0.0], |item| [mm(item.width()), mm(item.height())]);
    let notes: Vec<String> = footprint
        .drawings
        .iter()
        .filter_map(|drawing| match drawing {
            Drawing::Text(text) if text.layer == DWGS_USER || text.layer == CMTS_USER => Some(text.base.text.clone()),
            Drawing::TextBox(textbox) if textbox.layer == DWGS_USER || textbox.layer == CMTS_USER => Some(textbox.text.text.clone()),
            _ => None,
        })
        .filter(|text| !text.trim().is_empty())
        .take(MAX_NOTES)
        .map(|text| shown(text.trim(), 120))
        .collect();
    let models: Vec<ModelRow> = footprint
        .models
        .iter()
        .take(MAX_MODELS)
        .map(|model| {
            let expanded = manager.environment.expand(&model.filename, false);
            let present = std::path::Path::new(&expanded).exists() || library.dir.join(&model.filename).exists();
            ModelRow { name: model.filename.clone(), present }
        })
        .collect();
    let mut card = FootprintCard {
        id: lib_id.to_owned(),
        description: shown(&detail.info.description, 160),
        pads: grouped,
        pads_more: total.saturating_sub(MAX_PAD_ROWS),
        size_mm: size(bounds),
        courtyard_mm: size(court_box),
        notes,
        models,
    };
    while bytes_of(&card) > FOOTPRINT_CARD_BYTES && card.pads.pop().is_some() {
        card.pads_more += 1;
    }
    Ok(card)
}

pub fn find_cards(manager: &LibraryManager, kind: &str, text: &str, limit: usize, for_symbol: Option<&str>) -> Result<LibHits, AxError> {
    let kind = LibraryKind::parse(kind).ok_or_else(|| AxError::argument("kind", format!("{kind:?} is not a library kind"), "pass kind: \"symbol\" or kind: \"footprint\""))?;
    let filter = match for_symbol {
        Some(lib_id) if kind == LibraryKind::Footprint => Some(FootprintFilter::for_symbol(manager, lib_id).map_err(|error| not_found(lib_id, LibraryKind::Symbol, error))?),
        Some(_) => return Err(AxError::argument("for", "only a footprint search takes for", "pass for only with kind: \"footprint\", such as for: \"Device:R\"")),
        None => None,
    };
    let result = library_search(manager, kind, text, limit.max(1), filter.as_ref());
    let hits: Vec<Hit> = result
        .hits
        .iter()
        .map(|hit: &SearchHit| {
            let (pins, pads, footprint) = match kind {
                LibraryKind::Symbol => {
                    let default = manager
                        .symbol_library(&hit.library)
                        .and_then(|library| library.detail(&hit.name))
                        .map_or_else(|_| String::new(), |detail| detail.default_footprint);
                    (Some(hit.pins), None, default)
                }
                LibraryKind::Footprint => (None, Some(hit.pins), String::new()),
            };
            Hit { id: hit.lib_id.clone(), description: shown(&hit.description, 90), pins, pads, footprint }
        })
        .collect();
    let mut found = LibHits { total: result.total, hits };
    while bytes_of(&found) > FIND_CARDS_BYTES && found.hits.len() > 1 {
        found.hits.pop();
    }
    Ok(found)
}

pub fn libraries_list(manager: &LibraryManager, kind: Option<&str>, needle: Option<&str>) -> Result<LibList, AxError> {
    let kinds: &[LibraryKind] = match kind {
        Some("symbol") => &[LibraryKind::Symbol],
        Some("footprint") => &[LibraryKind::Footprint],
        None => &[LibraryKind::Symbol, LibraryKind::Footprint],
        Some(other) => return Err(AxError::argument("kind", format!("{other:?} is not a library kind"), "pass kind: \"symbol\" or kind: \"footprint\", or leave it out for both")),
    };
    let mut rows = Vec::new();
    for kind in kinds {
        for row in manager.chooser_rows(*kind) {
            if needle.is_some_and(|needle| !row.nickname.to_lowercase().contains(&needle.to_lowercase())) {
                continue;
            }
            let count = match kind {
                LibraryKind::Symbol => manager.loaded_symbol_library(&row.nickname).or_else(|| manager.symbol_library(&row.nickname).ok()).map_or(0, |library| library.infos.len()),
                LibraryKind::Footprint => manager.loaded_footprint_library(&row.nickname).or_else(|| manager.footprint_library(&row.nickname).ok()).map_or(0, |library| library.infos.len()),
            };
            rows.push(LibRow { name: row.nickname.clone(), kind: kind.name(), count });
        }
    }
    let more = rows.len().saturating_sub(40);
    rows.truncate(40);
    Ok(LibList { libraries: rows, more })
}

const IMPERIAL_TO_METRIC: [(&str, &str); 7] = [
    ("0402", "1005"), ("0603", "1608"), ("0805", "2012"), ("1206", "3216"), ("1210", "3225"), ("1812", "4532"), ("2512", "6432"),
];

fn metric_of(token: &str) -> Option<String> {
    pair_of(token).map(|(_, metric)| metric.to_owned())
}

fn pair_of(token: &str) -> Option<(&'static str, &'static str)> {
    IMPERIAL_TO_METRIC.iter().find(|(imperial, _)| *imperial == token).or_else(|| IMPERIAL_TO_METRIC.iter().find(|(_, metric)| *metric == token)).copied()
}

fn smd_name(prefix: &str, token: &str) -> String {
    match pair_of(token) {
        Some((imperial, metric)) => format!("{prefix}_{imperial}_{metric}Metric"),
        None => format!("{prefix}_{token}Metric"),
    }
}

fn symbol_exists(manager: &LibraryManager, lib_id: &str) -> bool {
    match split_lib_id(lib_id) {
        Ok((nickname, name)) => manager.symbol_library(nickname).is_ok_and(|library| library.infos.iter().any(|info| info.name == name)),
        Err(_) => false,
    }
}

fn footprint_exists(manager: &LibraryManager, lib_id: &str) -> bool {
    match split_lib_id(lib_id) {
        Ok((nickname, name)) => manager.footprint_library(nickname).is_ok_and(|library| library.infos.iter().any(|info| info.name == name)),
        Err(_) => false,
    }
}

fn closest(manager: &LibraryManager, kind: LibraryKind, text: &str) -> Vec<String> {
    library_search(manager, kind, text, 5, None).hits.into_iter().map(|hit| hit.lib_id).collect()
}

fn miss(manager: &LibraryManager, what: &str, wanted: &str, kind: LibraryKind, text: &str) -> AxError {
    let near = closest(manager, kind, text);
    let hint = format!("pass a closest name, or search with kelvin.lib.find({text:?}, {{kind: {:?}}})", kind.name());
    AxError::new(Fault::NotFound, Some(what), format!("{wanted} is not in the libraries"), hint).choices(near)
}

pub fn pick(manager: &LibraryManager, need: &str) -> Result<Pick, AxError> {
    let words: Vec<String> = need.split_whitespace().map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '.').to_owned()).filter(|word| !word.is_empty()).collect();
    let lower: Vec<String> = words.iter().map(|word| word.to_lowercase()).collect();
    let plain = |word: &str| -> String { word.replace(['-', '_'], "") };
    let at = |word: &str| lower.iter().position(|held| plain(held) == plain(word));
    let package = lower.iter().find(|word| metric_of(word).is_some()).cloned();
    let (symbol, footprint, kind_words): (String, String, &[&str]) = if at("cap").is_some() || at("capacitor").is_some() {
        let footprint = package.as_deref().map_or_else(String::new, |token| format!("Capacitor_SMD:{}", smd_name("C", token)));
        (
            "Device:C".to_owned(),
            footprint,
            &["cap", "capacitor"],
        )
    } else if at("res").is_some() || at("resistor").is_some() {
        let footprint = package.as_deref().map_or_else(String::new, |token| format!("Resistor_SMD:{}", smd_name("R", token)));
        (
            "Device:R".to_owned(),
            footprint,
            &["res", "resistor"],
        )
    } else if at("led").is_some() {
        let footprint = package.as_deref().map_or_else(String::new, |token| format!("LED_SMD:{}", smd_name("LED", token)));
        ("Device:LED".to_owned(), footprint, &["led"])
    } else if at("diode").is_some() {
        let code = lower.iter().find(|word| plain(word).starts_with("sod") || plain(word).starts_with("do2")).map(|word| word.to_uppercase());
        let footprint = code.as_deref().map_or_else(String::new, |code| format!("Diode_SMD:D_{code}"));
        ("Device:D".to_owned(), footprint, &["diode"])
    } else if at("ind").is_some() || at("inductor").is_some() || at("inductance").is_some() {
        let footprint = package.as_deref().map_or_else(String::new, |token| format!("Inductor_SMD:{}", smd_name("L", token)));
        (
            "Device:L".to_owned(),
            footprint,
            &["ind", "inductor", "inductance"],
        )
    } else if at("hole").is_some() || at("mounting").is_some() {
        let size = lower.iter().find(|word| matches!(word.as_str(), "m2" | "m3" | "m4" | "m5")).map_or("m2", String::as_str).to_owned();
        let drilled = match size.as_str() {
            "m3" => "3.2mm_M3",
            "m4" => "4.3mm_M4",
            "m5" => "5.3mm_M5",
            _ => "2.2mm_M2",
        };
        (
            "Mechanical:MountingHole".to_owned(),
            format!("MountingHole:MountingHole_{drilled}"),
            &["hole", "mounting"],
        )
    } else if at("button").is_some() || at("switch").is_some() {
        ("Switch:SW_Push".to_owned(), String::new(), &["button", "switch"])
    } else if at("header").is_some() {
        let dims = lower.iter().find_map(|word| {
            let (rows, cols) = word.split_once('x')?;
            Some((rows.parse::<u32>().ok()?, cols.parse::<u32>().ok()?))
        });
        match dims {
            Some((rows, cols)) => (
                format!("Connector_Generic:Conn_{rows:02}x{cols:02}"),
                format!("Connector_PinHeader_2.54mm:PinHeader_{rows}x{cols:02}_P2.54mm_Vertical"),
                &["header"],
            ),
            None => {
                return Err(AxError::argument(
                    "need",
                    format!("{need:?} names a header with no size"),
                    "write the size, such as \"header 1x04\"; kelvin.lib.find(\"conn 01x04\", {kind: \"symbol\"}) searches them",
                ));
            }
        }
    } else {
        return Err(AxError::argument(
            "need",
            format!("no kind of part in the pick table matches {need:?}"),
            "use lib.find: kelvin.lib.find(\"0603 capacitor\", {kind: \"footprint\"}) searches the libraries",
        ));
    };
    if !symbol_exists(manager, &symbol) {
        return Err(miss(manager, "symbol", &symbol, LibraryKind::Symbol, symbol.rsplit(':').next().unwrap_or(&symbol)));
    }
    if !footprint.is_empty() && !footprint_exists(manager, &footprint) {
        let text = package.clone().unwrap_or_else(|| symbol.clone());
        return Err(miss(manager, "footprint", &footprint, LibraryKind::Footprint, &text));
    }
    let consumed = |index: usize| -> bool {
        let word = plain(&lower[index]);
        kind_words.iter().any(|kind| plain(kind) == word)
            || metric_of(&lower[index]).is_some()
            || lower[index].starts_with("sod")
            || lower[index].starts_with("do2")
            || matches!(lower[index].as_str(), "m2" | "m3" | "m4" | "m5" | "smd" | "tht")
            || lower[index].contains('x') && lower[index].split('x').all(|part| part.parse::<u32>().is_ok())
    };
    let rest: Vec<&String> = words.iter().enumerate().filter(|(index, _)| !consumed(*index)).map(|(_, word)| word).collect();
    let (value, note) = match rest.split_first() {
        Some((first, others)) => ((*first).clone(), others.iter().map(|word| word.as_str()).collect::<Vec<_>>().join(" ")),
        None => (String::new(), String::new()),
    };
    let model = !footprint.is_empty() && manager.footprint(&footprint).is_ok_and(|found| !found.models.is_empty());
    Ok(Pick { symbol, footprint, value, model, note })
}

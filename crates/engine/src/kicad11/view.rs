use std::collections::HashSet;
use std::ops::Range;

use crate::sexpr::{self, FormatMode, List, Node, ParseError, ParseErrorKind};

use super::{SEXPR_BOARD_FILE_VERSION_11, SEXPR_SCHEMATIC_FILE_VERSION_11, SEXPR_SYMBOL_LIB_FILE_VERSION_11, ViewError};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    Board,
    Footprint,
    Schematic,
    SymbolLib,
}

impl Kind {
    pub(super) fn versions(self) -> (i32, i32) {
        match self {
            Kind::Board | Kind::Footprint => (crate::pcb::board::SEXPR_BOARD_FILE_VERSION, SEXPR_BOARD_FILE_VERSION_11),
            Kind::Schematic => (crate::sch::SEXPR_SCHEMATIC_FILE_VERSION, SEXPR_SCHEMATIC_FILE_VERSION_11),
            Kind::SymbolLib => (crate::sch::SEXPR_SYMBOL_LIB_FILE_VERSION, SEXPR_SYMBOL_LIB_FILE_VERSION_11),
        }
    }

    fn has_footprint_transforms(self) -> bool {
        matches!(self, Kind::Board | Kind::Footprint)
    }
}

pub(super) fn is_hidden(kind: Kind, parent: &str, child: &List) -> bool {
    let name = child.name();
    if matches!(name, "custom_property" | "start_shape" | "end_shape") {
        return true;
    }
    let first = child.atom(0).map_or("", |atom| atom.raw);
    match kind {
        Kind::Board | Kind::Footprint => match name {
            "constraint" => matches!(parent, "kicad_pcb" | "footprint"),
            "drill_chart" | "drill_map" | "stackup_table" | "grid_item" | "net_chains" => parent == "kicad_pcb",
            "link" => parent == "placement",
            "gr_ellipse" | "gr_ellipse_arc" | "fp_ellipse" | "fp_ellipse_arc" => true,
            "drill_symbol_profile" => parent == "setup",
            "height" => parent == "footprint",
            "sim_electrical_type" => parent == "pad",
            "knockout" => parent == "table_cell",
            "spec_frequency" | "dielectric_model" => parent == "layer",
            "thieving" => parent == "fill",
            "mode" => parent == "fill" && first == "thieving",
            "model" => child.child("type").is_some(),
            "generated" => child.child("type").and_then(|list| list.atom(0)).is_some_and(|atom| atom.raw != "tuning_pattern"),
            _ => false,
        },
        Kind::Schematic | Kind::SymbolLib => match name {
            "locked" => true,
            "net_chain" => parent == "kicad_sch",
            "pin_maps" | "associated_footprints" => parent == "symbol",
            "passthrough" => parent == "symbol",
            "symbol_override" => parent == "variant",
            "instances" => parent == "rule_area",
            "number_display" | "stack_icon_on_name" => parent == "pin",
            "ellipse" | "ellipse_arc" => true,
            _ => false,
        },
    }
}

pub(super) fn tree(source: &str) -> Result<List<'_>, ParseError> {
    let partial = sexpr::parse_partial(source)?;
    match partial.error {
        Some(error) if error.kind != ParseErrorKind::TrailingContent => Err(error),
        _ => Ok(partial.root),
    }
}

pub(super) fn apply(source: &str, mut edits: Vec<(Range<usize>, String)>) -> String {
    edits.sort_by_key(|(span, _)| span.start);
    let mut out = String::with_capacity(source.len());
    let mut done = 0;
    for (span, text) in edits {
        out.push_str(&source[done..span.start]);
        out.push_str(&text);
        done = span.end;
    }
    out.push_str(&source[done..]);
    out
}

fn footprints<'a, 's>(root: &'a List<'s>) -> Vec<&'a List<'s>> {
    if root.name() == "footprint" {
        return vec![root];
    }
    root.children().filter(|child| child.name() == "footprint").collect()
}

fn atom_text<'s>(list: &List<'s>, child: &str, index: usize) -> Option<&'s str> {
    list.child(child)?.atom(index).map(|atom| atom.raw)
}

pub(super) fn rename(source: &str, kind: Kind) -> Result<String, ViewError> {
    if !kind.has_footprint_transforms() {
        return Ok(source.to_owned());
    }
    let root = tree(source)?;
    let mut edits = Vec::new();
    for footprint in footprints(&root) {
        let Some(transform) = footprint.child("transform") else { continue };
        let scaled = transform.child("scale").is_some_and(|scale| scale.args().iter().filter_map(Node::as_atom).any(|atom| atom.f64() != Some(1.0)));
        if scaled {
            return Err(ViewError::ScaledFootprint);
        }
        let x = atom_text(transform, "translate", 0).unwrap_or("0");
        let y = atom_text(transform, "translate", 1).unwrap_or("0");
        let angle = atom_text(transform, "rotate", 0).filter(|angle| *angle != "0").map(|angle| format!(" {angle}"));
        edits.push((transform.span.clone(), format!("(at {x} {y}{})", angle.unwrap_or_default())));
    }
    Ok(apply(source, edits))
}

pub(super) fn hide(renamed: &str, kind: Kind, ten: i32) -> Result<String, ViewError> {
    let root = tree(renamed)?;
    let mut edits = Vec::new();
    collect_hidden(kind, &root, &mut edits);
    if let Some(version) = root.child("version").and_then(|list| list.atom(0)) {
        edits.push((version.span(), ten.to_string()));
    }
    Ok(apply(renamed, edits))
}

fn collect_hidden(kind: Kind, list: &List, edits: &mut Vec<(Range<usize>, String)>) {
    for node in &list.items {
        match node {
            Node::List(child) if is_hidden(kind, list.name(), child) => edits.push((child.span.clone(), String::new())),
            Node::List(child) => collect_hidden(kind, child, edits),
            Node::Atom(atom) if list.name() == "attr" && atom.raw == "exclude_from_sim" && kind.has_footprint_transforms() => {
                edits.push((atom.span(), String::new()));
            }
            Node::Atom(atom) if list.name() == "pad" && atom.raw == "non_component" => edits.push((atom.span(), "connect".to_owned())),
            Node::Atom(_) => {}
        }
    }
}

pub(super) fn restore(merged: &str, original: &str, kind: Kind, mode: FormatMode) -> Result<String, ViewError> {
    if !kind.has_footprint_transforms() {
        return Ok(merged.to_owned());
    }
    let before = tree(original)?;
    if !footprints(&before).iter().any(|footprint| footprint.child("transform").is_some()) {
        return Ok(merged.to_owned());
    }
    let renamed_before: HashSet<&str> = footprints(&before)
        .iter()
        .filter(|footprint| footprint.child("transform").is_none())
        .filter_map(|footprint| atom_text(footprint, "uuid", 0))
        .collect();
    let root = sexpr::parse(merged)?;
    let mut edits = Vec::new();
    for footprint in footprints(&root) {
        if atom_text(footprint, "uuid", 0).is_some_and(|uuid| renamed_before.contains(uuid)) {
            continue;
        }
        let Some(at) = footprint.child("at") else { continue };
        let arg = |index: usize| at.atom(index).map_or("0", |atom| atom.raw);
        edits.push((at.span.clone(), format!("(transform (translate {} {}) (rotate {}) (scale 1 1))", arg(0), arg(1), arg(2))));
    }
    Ok(sexpr::prettify(&apply(merged, edits), mode))
}

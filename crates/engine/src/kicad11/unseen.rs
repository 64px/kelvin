use crate::pcb::layer::{EDGE_CUTS, PcbLayerId};
use crate::sexpr::{List, Node};

use super::view::{self, Kind};

const BOLD_MULTIPLIER_VERSION: i32 = 20260826;
const IMAGE_SCALE_VERSION: i32 = 20260623;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gap {
    Ellipse,
    LineEnding,
    Thieving,
    BoldText,
    Knockout,
    DrillChart,
    DrillSymbol,
    ExtrudedModel,
    FootprintHeight,
    Image,
    PinDisplay,
    PinMap,
    StackedPinEscape,
    VariantOverride,
    RuleAreaVariant,
    Constraint,
    NetChain,
    PadSimulation,
    Dielectric,
    Generator,
    CustomProperty,
    SimulationExclusion,
    Locked,
    GridItem,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Output<'a> {
    Plot(&'a [PcbLayerId]),
    Fabrication,
    Model3d,
    DrillFiles,
    DrillMap,
    BoardOutline,
    SchematicPlot,
    Netlist,
    PartsList,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Unseen {
    pub gap: Gap,
    pub layer: Option<String>,
    pub place: String,
    pub count: usize,
}

impl Gap {
    fn label(self) -> &'static str {
        match self {
            Gap::Ellipse => "ellipses",
            Gap::LineEnding => "line end shapes",
            Gap::Thieving => "copper thieving zone fills",
            Gap::BoldText => "bold text (drawn thinner than KiCad 11 draws it)",
            Gap::Knockout => "knockout table cells",
            Gap::DrillChart => "drill charts and drill maps",
            Gap::DrillSymbol => "drill symbol settings",
            Gap::ExtrudedModel => "extruded 3D bodies",
            Gap::FootprintHeight => "footprint heights",
            Gap::Image => "reference images (size, rotation or opacity may differ)",
            Gap::PinDisplay => "pin number display settings",
            Gap::PinMap => "pin-to-pad maps",
            Gap::StackedPinEscape => "stacked pin numbers with escaped characters",
            Gap::VariantOverride => "symbol replacements in variants",
            Gap::RuleAreaVariant => "rule area variants",
            Gap::Constraint => "geometric constraints",
            Gap::NetChain => "net chain settings",
            Gap::PadSimulation => "pad simulation settings",
            Gap::Dielectric => "frequency-dependent dielectric settings",
            Gap::Generator => "via generators",
            Gap::CustomProperty => "custom properties",
            Gap::SimulationExclusion => "exclude-from-simulation marks",
            Gap::Locked => "locked marks",
            Gap::GridItem => "grid items",
        }
    }

    fn is_drawn(self) -> bool {
        matches!(self, Gap::Ellipse | Gap::LineEnding | Gap::Thieving | Gap::BoldText | Gap::Knockout | Gap::DrillChart)
    }

    fn matters_to_checks(self) -> bool {
        !matches!(self, Gap::Locked | Gap::GridItem)
    }
}

impl Unseen {
    fn on_any(&self, layers: &[PcbLayerId]) -> bool {
        match self.layer.as_deref().and_then(PcbLayerId::name_to_layer) {
            Some(layer) => layers.contains(&layer),
            None => true,
        }
    }

    fn is_on_board_body(&self) -> bool {
        self.layer
            .as_deref()
            .and_then(PcbLayerId::name_to_layer)
            .is_none_or(|layer| layer.is_copper() || layer == EDGE_CUTS || layer.name().ends_with(".Mask") || layer.name().ends_with(".Silkscreen"))
    }

    pub fn changes(&self, output: Output) -> bool {
        let gap = self.gap;
        match output {
            Output::Plot(layers) => gap.is_drawn() && self.on_any(layers),
            Output::Fabrication => gap.is_drawn() || gap == Gap::FootprintHeight,
            Output::Model3d => gap == Gap::ExtrudedModel || gap.is_drawn() && self.is_on_board_body(),
            Output::DrillFiles => false,
            Output::DrillMap => gap == Gap::DrillSymbol || gap.is_drawn() && self.on_any(&[EDGE_CUTS]),
            Output::BoardOutline => gap.is_drawn() && self.on_any(&[EDGE_CUTS]),
            Output::SchematicPlot => matches!(gap, Gap::Ellipse | Gap::LineEnding | Gap::BoldText | Gap::Image | Gap::PinDisplay),
            Output::Netlist => matches!(gap, Gap::PinMap | Gap::StackedPinEscape | Gap::VariantOverride | Gap::RuleAreaVariant),
            Output::PartsList => matches!(gap, Gap::VariantOverride | Gap::RuleAreaVariant),
        }
    }
}

fn describe<'a>(items: impl Iterator<Item = &'a Unseen>) -> String {
    let parts: Vec<String> = items
        .map(|item| {
            let layer = item.layer.as_ref().map(|layer| format!(" on {layer}")).unwrap_or_default();
            format!("{}{layer} ({} {})", item.gap.label(), item.count, item.place)
        })
        .collect();
    parts.join("; ")
}

pub fn notice(unseen: &[Unseen]) -> Option<String> {
    (!unseen.is_empty()).then(|| format!("Kelvin does not show everything in this KiCad 11 file. It does not read: {}. These stay in the file when you save. The file stays a KiCad 11 file: Kelvin cannot save it as KiCad 10.", describe(unseen.iter())))
}

pub fn refusal(unseen: &[Unseen], output: Output) -> Option<String> {
    let changing: Vec<&Unseen> = unseen.iter().filter(|item| item.changes(output)).collect();
    (!changing.is_empty()).then(|| {
        format!("Kelvin cannot make this output, because it would be wrong: it does not read these items of the KiCad 11 file: {}. Nothing was written. Make this output in KiCad 11.", describe(changing.into_iter()))
    })
}

pub fn unplaceable(unseen: &[Unseen], what: &str) -> Option<String> {
    let drawn: Vec<&Unseen> = unseen.iter().filter(|item| item.gap.is_drawn()).collect();
    (!drawn.is_empty()).then(|| format!("Kelvin cannot add {what}: it does not read these items of the KiCad 11 footprint, so the board would lack them: {}. Add it in KiCad 11.", describe(drawn.into_iter())))
}

pub fn incomplete_check(unseen: &[Unseen]) -> Option<String> {
    let relevant: Vec<&Unseen> = unseen.iter().filter(|item| item.gap.matters_to_checks()).collect();
    (!relevant.is_empty()).then(|| format!("This check is incomplete: Kelvin does not read these items of the KiCad 11 file, so it did not check them: {}. Run the check in KiCad 11 too.", describe(relevant.into_iter())))
}

pub(super) fn collect(root: &List, kind: Kind, version: i32) -> Vec<Unseen> {
    let mut found = Vec::new();
    let whole = match kind {
        Kind::Board => "on the board",
        Kind::Footprint => "in the footprint",
        Kind::Schematic => "on the sheet",
        Kind::SymbolLib => "in the library",
    };
    walk(root, "", kind, version, None, whole, &mut found);
    found
}

fn walk(list: &List, parent: &str, kind: Kind, version: i32, layer: Option<&str>, place: &str, found: &mut Vec<Unseen>) {
    let name = list.name();
    let own = list.child("layer").or_else(|| list.child("layers")).and_then(|layers| layers.atom(0)).map(|atom| atom.raw);
    let layer = own.or(layer);
    let named = named_place(list);
    let place = named.as_deref().unwrap_or(place);
    if let Some(gap) = gap_of(list, parent, kind, version) {
        add(found, gap, layer, place);
    }
    for node in &list.items {
        match node {
            Node::List(child) => walk(child, name, kind, version, layer, place, found),
            Node::Atom(atom) if name == "attr" && atom.raw == "exclude_from_sim" && matches!(kind, Kind::Board | Kind::Footprint) => add(found, Gap::SimulationExclusion, None, place),
            Node::Atom(_) => {}
        }
    }
}

fn add(found: &mut Vec<Unseen>, gap: Gap, layer: Option<&str>, place: &str) {
    let layer = layer.filter(|_| gap.is_drawn()).map(str::to_owned);
    match found.iter_mut().find(|item| item.gap == gap && item.layer == layer && item.place == place) {
        Some(item) => item.count += 1,
        None => found.push(Unseen { gap, layer, place: place.to_owned(), count: 1 }),
    }
}

fn named_place(list: &List) -> Option<String> {
    let text = |list: &List, index: usize| list.atom(index).map(|atom| atom.raw.to_owned());
    match list.name() {
        "footprint" | "symbol" => {
            let reference = list.children().find(|child| child.name() == "property" && text(child, 0).as_deref() == Some("Reference")).and_then(|property| text(property, 1));
            let name = reference.filter(|reference| !reference.is_empty() && !reference.ends_with('?')).or_else(|| text(list, 0));
            name.map(|name| format!("{} {name}", list.name()))
        }
        _ => None,
    }
}

fn gap_of(list: &List, parent: &str, kind: Kind, version: i32) -> Option<Gap> {
    let name = list.name();
    if view::is_hidden(kind, parent, list) {
        return Some(match name {
            "custom_property" => Gap::CustomProperty,
            "start_shape" | "end_shape" => Gap::LineEnding,
            "constraint" => Gap::Constraint,
            "drill_chart" | "drill_map" => Gap::DrillChart,
            "drill_symbol_profile" => Gap::DrillSymbol,
            "grid_item" => Gap::GridItem,
            "net_chains" | "net_chain" | "passthrough" => Gap::NetChain,
            "gr_ellipse" | "gr_ellipse_arc" | "fp_ellipse" | "fp_ellipse_arc" | "ellipse" | "ellipse_arc" => Gap::Ellipse,
            "height" => Gap::FootprintHeight,
            "sim_electrical_type" => Gap::PadSimulation,
            "knockout" => Gap::Knockout,
            "thieving" => Gap::Thieving,
            "mode" => return None,
            "model" => Gap::ExtrudedModel,
            "generated" => Gap::Generator,
            "locked" => Gap::Locked,
            "pin_maps" | "associated_footprints" => Gap::PinMap,
            "symbol_override" => Gap::VariantOverride,
            "spec_frequency" | "dielectric_model" => Gap::Dielectric,
            "instances" => Gap::RuleAreaVariant,
            "number_display" | "stack_icon_on_name" => Gap::PinDisplay,
            other => unreachable!("{other} is hidden without a label"),
        });
    }
    let bold = || list.items.iter().any(|node| node.as_atom().is_some_and(|atom| atom.raw == "bold")) || list.child("bold").and_then(|bold| bold.atom(0)).is_some_and(|atom| atom.raw == "yes");
    match name {
        "font" if version >= BOLD_MULTIPLIER_VERSION && bold() => Some(Gap::BoldText),
        "image" if version >= IMAGE_SCALE_VERSION => Some(Gap::Image),
        "number" if parent == "pin" && list.atom(0).is_some_and(|atom| atom.raw.starts_with('[') && atom.raw.contains('\\')) => Some(Gap::StackedPinEscape),
        _ => None,
    }
}

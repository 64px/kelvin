use std::collections::{BTreeMap, BTreeSet};

use faer::linalg::solvers::Solve;
use faer::sparse::{SparseColMat, Triplet};
use serde::Serialize;

use crate::geom::shape::ErrorLoc;
use crate::geom::shape_poly_set::ShapePolySet;
use crate::geom::vector2d::V2;
use crate::pcb::board::Board;
use crate::pcb::board_stackup::board_stackup;
use crate::pcb::item_polygons::pad_to_polygon;
use crate::pcb::layer::PcbLayerId;
use crate::pcb::pad::{Pad, PadAttrib};
use crate::pcb::setup::StackupItemType;

use super::XrayError;
use super::copper::{Barrel, barrels_of, net_copper};
use super::mesh::{Mesh, triangulate};
use super::setup::{Link, PinRef, Setup, Supply};

const DEFAULT_COPPER_MM: f64 = 0.035;
const PAD_TOLERANCE_IU: i32 = 1000;
const SEED_INSET_IU: f64 = 500.0;

/// One net on one copper layer: a triangle mesh with voltages at its corners.
#[derive(Debug, Clone, Serialize)]
pub struct LayerField {
    pub net: String,
    pub layer: String,
    #[serde(skip)]
    pub layer_id: PcbLayerId,
    pub points: Vec<[i32; 2]>,
    pub triangles: Vec<[u32; 3]>,
    pub volts: Vec<f64>,
    pub amps_per_mm2: Vec<f64>,
    pub watts: Vec<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ViaResult {
    pub net: String,
    pub at: [i32; 2],
    pub amps: f64,
    pub watts: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PinRole {
    Supply,
    Load,
    Link,
    Reference,
}

#[derive(Debug, Clone, Serialize)]
pub struct PinResult {
    pub pin: PinRef,
    pub net: String,
    pub role: PinRole,
    pub at: [i32; 2],
    pub volts: Option<f64>,
    /// Current leaving the net at this pin.
    pub amps: f64,
    pub drop: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DcResult {
    pub layers: Vec<LayerField>,
    pub vias: Vec<ViaResult>,
    pub pins: Vec<PinResult>,
    pub link_watts: Vec<(String, f64)>,
    pub notes: Vec<String>,
    pub unknowns: usize,
    pub triangles: usize,
}

struct Joined(Vec<u32>);

impl Joined {
    fn new(count: usize) -> Joined {
        Joined((0..count as u32).collect())
    }

    fn find(&mut self, mut item: u32) -> u32 {
        while self.0[item as usize] != item {
            let parent = self.0[item as usize];
            self.0[item as usize] = self.0[parent as usize];
            item = self.0[item as usize];
        }
        item
    }

    fn join(&mut self, a: u32, b: u32) {
        let (a, b) = (self.find(a), self.find(b));
        self.0[a.max(b) as usize] = a.min(b);
    }
}

struct Stack {
    layers: BTreeMap<PcbLayerId, (f64, f64)>,
}

fn stack_of(board: &Board, notes: &mut Vec<String>) -> Stack {
    let mut layers = BTreeMap::new();
    let mut depth = 0.0;
    for item in &board_stackup(board).items {
        let thickness: f64 = item.sublayers.iter().map(|sublayer| f64::from(sublayer.thickness) * 1e-6).sum();
        match item.item_type {
            StackupItemType::Copper => {
                let used = if thickness > 0.0 { thickness } else { DEFAULT_COPPER_MM };
                layers.insert(item.layer, (used, depth + used / 2.0));
                depth += used;
            }
            StackupItemType::Dielectric => depth += thickness,
            _ => {}
        }
    }
    if !board.design.has_stackup {
        notes.push("The board file has no layer stack, so 35 µm copper and even spacing are assumed.".to_string());
    }
    Stack { layers }
}

struct Terminal {
    pin: PinRef,
    net: i32,
    at: V2,
    pads: Vec<Pad>,
}

fn find_terminal(board: &Board, pin: &PinRef) -> Result<Terminal, XrayError> {
    let pads: Vec<Pad> = board
        .footprints
        .iter()
        .filter(|footprint| footprint.reference() == pin.reference)
        .flat_map(|footprint| footprint.pads.iter())
        .filter(|pad| pad.number == pin.pad)
        .cloned()
        .collect();
    let first = pads.first().ok_or_else(|| XrayError::UnknownPin(pin.clone()))?;
    let (net, at) = (first.net, first.pos);
    if net <= 0 {
        return Err(XrayError::NotOnCopper(pin.clone()));
    }
    Ok(Terminal { pin: pin.clone(), net, at, pads: pads.into_iter().filter(|pad| pad.net == net).collect() })
}

struct Patch {
    net: i32,
    layer: PcbLayerId,
    mesh: Mesh,
    first: u32,
    by_x: Vec<u32>,
}

impl Patch {
    fn between(&self, low: f64, high: f64) -> impl Iterator<Item = u32> + '_ {
        let start = self.by_x.partition_point(|&index| self.mesh.points[index as usize].0 < low);
        self.by_x[start..].iter().copied().take_while(move |&index| self.mesh.points[index as usize].0 <= high)
    }
}

fn pad_outline(pad: &Pad, layer: PcbLayerId, error: i32) -> ShapePolySet {
    let mut polygon = ShapePolySet::new();
    pad_to_polygon(pad, &mut polygon, layer, 0, error, ErrorLoc::Inside, error);
    polygon
}

fn pulled(at: V2, centre: V2) -> V2 {
    let (dx, dy) = (f64::from(centre.x - at.x), f64::from(centre.y - at.y));
    let length = dx.hypot(dy);
    if length <= SEED_INSET_IU {
        return centre;
    }
    V2::new(at.x + (dx / length * SEED_INSET_IU).round() as i32, at.y + (dy / length * SEED_INSET_IU).round() as i32)
}

fn pad_seeds(pad: &Pad, layer: PcbLayerId, error: i32, seeds: &mut Vec<V2>) {
    let polygon = pad_outline(pad, layer, error);
    seeds.push(pad.pos);
    let size = pad.padstack.copper_layer(layer).shape.size;
    let spacing = (f64::from(size.x.min(size.y)) / 4.0).max(100_000.0);
    for outline in 0..polygon.outline_count() {
        let points = polygon.coutline(outline).cpoints();
        for (index, &from) in points.iter().enumerate() {
            let to = points[(index + 1) % points.len()];
            let steps = (f64::from(to.x - from.x).hypot(f64::from(to.y - from.y)) / spacing).ceil().max(1.0) as i32;
            for step in 0..steps {
                let t = f64::from(step) / f64::from(steps);
                let at = V2::new(
                    (f64::from(from.x) + f64::from(to.x - from.x) * t).round() as i32,
                    (f64::from(from.y) + f64::from(to.y - from.y) * t).round() as i32,
                );
                seeds.push(pulled(at, pad.pos));
            }
        }
    }
}

type Stamp = (u32, u32, f64);

fn resistor(stamps: &mut Vec<Stamp>, a: u32, b: u32, conductance: f64) {
    if a != b {
        stamps.push((a, a, conductance));
        stamps.push((b, b, conductance));
        stamps.push((a.max(b), a.min(b), -conductance));
    }
}

fn element(points: &[(f64, f64)], corners: [u32; 3]) -> ([f64; 3], [f64; 3], f64) {
    let [p, q, r] = corners.map(|index| points[index as usize]);
    let b = [q.1 - r.1, r.1 - p.1, p.1 - q.1];
    let c = [r.0 - q.0, p.0 - r.0, q.0 - p.0];
    let twice_area = (b[0] * c[1] - b[1] * c[0]).abs();
    (b, c, twice_area)
}

struct Segment {
    net: i32,
    at: V2,
    a: u32,
    b: u32,
    conductance: f64,
}

struct SupplyNodes<'a> {
    supply: &'a Supply,
    pins: Vec<usize>,
    returns: Vec<usize>,
    sense: Option<usize>,
}

struct Barrelled {
    net: i32,
    at: V2,
    perimeter_mm: f64,
    nodes: Vec<(u32, f64)>,
    layers: Vec<PcbLayerId>,
}

/// The meshed board: solving it again with other temperatures costs no meshing.
pub struct Network<'a> {
    setup: &'a Setup,
    stack: Stack,
    notes: Vec<String>,
    terminals: Vec<Terminal>,
    supplies: Vec<SupplyNodes<'a>>,
    loads: Vec<(usize, f64)>,
    links: Vec<(&'a Link, Vec<usize>, Vec<usize>)>,
    patches: Vec<Patch>,
    names: BTreeMap<i32, String>,
    dof_of: Vec<u32>,
    pin_base: u32,
    count: u32,
    barrels: Vec<Barrelled>,
}

pub fn solve_dc(board: &Board, setup: &Setup) -> Result<DcResult, XrayError> {
    let celsius = setup.copper.temperature_c;
    Network::build(board, setup)?.solve(&|_, _, _| celsius)
}

impl<'a> Network<'a> {
    pub fn build(board: &Board, setup: &'a Setup) -> Result<Network<'a>, XrayError> {
    if setup.supplies.is_empty() {
        return Err(XrayError::NoSupply);
    }
    let mut notes = Vec::new();
    let mut terminals: Vec<Terminal> = Vec::new();
    let mut known: BTreeMap<PinRef, usize> = BTreeMap::new();
    let mut terminal = |pin: &PinRef| -> Result<usize, XrayError> {
        if let Some(&index) = known.get(pin) {
            return Ok(index);
        }
        terminals.push(find_terminal(board, pin)?);
        known.insert(pin.clone(), terminals.len() - 1);
        Ok(terminals.len() - 1)
    };
    let mut supplies = Vec::new();
    for supply in &setup.supplies {
        supplies.push(SupplyNodes {
            supply,
            pins: supply.pins.iter().map(&mut terminal).collect::<Result<_, _>>()?,
            returns: supply.return_pins.iter().map(&mut terminal).collect::<Result<_, _>>()?,
            sense: supply.sense.as_ref().map(&mut terminal).transpose()?,
        });
    }
    let loads = setup.loads.iter().map(|load| Ok((terminal(&load.pin)?, load.amps))).collect::<Result<Vec<_>, XrayError>>()?;
    let mut links = Vec::new();
    for link in &setup.links {
        let a = link.a.iter().map(&mut terminal).collect::<Result<Vec<_>, _>>()?;
        let b = link.b.iter().map(&mut terminal).collect::<Result<Vec<_>, _>>()?;
        links.push((link, a, b));
    }

    let stack = stack_of(board, &mut notes);
    let error = (setup.mesh.arc_error_mm * 1e6).round() as i32;
    let nets: BTreeSet<i32> = terminals.iter().map(|terminal| terminal.net).collect();
    let net_name = |net: i32| board.nets.get(net as usize).cloned().unwrap_or_default();

    let mut patches: Vec<Patch> = Vec::new();
    let mut barrels: Vec<(i32, Barrel)> = Vec::new();
    let mut vertices = 0u32;
    for &net in &nets {
        let found = barrels_of(board, net, setup.copper.via_plating_mm);
        for &layer in stack.layers.keys() {
            let copper = net_copper(board, net, layer, &found, error);
            if copper.outline_count() == 0 {
                continue;
            }
            let mut seeds = Vec::new();
            for pad in terminals.iter().filter(|terminal| terminal.net == net).flat_map(|terminal| &terminal.pads) {
                if pad.is_on_layer(layer) {
                    pad_seeds(pad, layer, error, &mut seeds);
                }
            }
            let mesh = triangulate(&copper, &seeds, &setup.mesh)
                .map_err(|reason| XrayError::Mesh { net: net_name(net), layer: layer.name(), reason })?;
            let mut by_x: Vec<u32> = (0..mesh.points.len() as u32).collect();
            by_x.sort_by(|&a, &b| mesh.points[a as usize].0.total_cmp(&mesh.points[b as usize].0).then(a.cmp(&b)));
            let count = mesh.points.len() as u32;
            patches.push(Patch { net, layer, mesh, first: vertices, by_x });
            vertices += count;
        }
        barrels.extend(found.into_iter().map(|barrel| (net, barrel)));
    }

    let pin_base = vertices;
    let barrel_base = pin_base + terminals.len() as u32;
    let layer_count = stack.layers.len() as u32;
    let raw = barrel_base + barrels.len() as u32 * layer_count;
    let mut joined = Joined::new(raw as usize);
    let order: Vec<PcbLayerId> = board.enabled_layers.cu_stack();
    let mut wall = vec![false; raw as usize];
    let tolerance = f64::from(error + PAD_TOLERANCE_IU);
    for (number, (net, barrel)) in barrels.iter().enumerate() {
        let reach = f64::from(barrel.radius) + tolerance;
        let (low, high) = (f64::from(barrel.ends.0.x.min(barrel.ends.1.x)) - reach, f64::from(barrel.ends.0.x.max(barrel.ends.1.x)) + reach);
        for patch in patches.iter().filter(|patch| patch.net == *net && barrel.layers.contains(&patch.layer)) {
            let Some(depth) = order.iter().position(|&layer| layer == patch.layer) else { continue };
            let node = barrel_base + number as u32 * layer_count + depth as u32;
            for index in patch.between(low, high) {
                let (x, y) = patch.mesh.points[index as usize];
                if barrel.wall_distance(x, y) <= tolerance {
                    joined.join(node, patch.first + index);
                    wall[node as usize] = true;
                }
            }
        }
    }
    let mut touched = vec![false; terminals.len()];
    for (number, terminal) in terminals.iter().enumerate() {
        let node = pin_base + number as u32;
        for pad in &terminal.pads {
            for patch in patches.iter().filter(|patch| patch.net == terminal.net && pad.is_on_layer(patch.layer)) {
                let polygon = pad_outline(pad, patch.layer, error);
                let bounds = polygon.bbox(0);
                let (low, high) = (f64::from(bounds.left()), f64::from(bounds.right()));
                for index in patch.between(low - tolerance, high + tolerance) {
                    let (x, y) = patch.mesh.points[index as usize];
                    let at = V2::new(x.round() as i32, y.round() as i32);
                    if polygon.contains(at, -1, PAD_TOLERANCE_IU, false) {
                        joined.join(node, patch.first + index);
                        touched[number] = true;
                    }
                }
            }
            for (index, (net, barrel)) in barrels.iter().enumerate() {
                if *net == terminal.net && barrel.at == pad.pos && pad.attribute == PadAttrib::Pth && pad.padstack.drill.size.x > 0 {
                    for depth in 0..layer_count {
                        let hole = barrel_base + index as u32 * layer_count + depth;
                        if wall[hole as usize] {
                            joined.join(node, hole);
                            touched[number] = true;
                        }
                    }
                }
            }
        }
        if !touched[number] {
            return Err(XrayError::NotOnCopper(terminal.pin.clone()));
        }
    }

    let mut dof_of = vec![u32::MAX; raw as usize];
    let mut count = 0u32;
    let mut used = vec![false; raw as usize];
    for patch in &patches {
        used[patch.first as usize..patch.first as usize + patch.mesh.points.len()].fill(true);
    }
    for node in pin_base..raw {
        used[node as usize] = node < barrel_base || wall[node as usize];
    }
    for node in 0..raw {
        if used[node as usize] {
            let root = joined.find(node);
            if dof_of[root as usize] == u32::MAX {
                dof_of[root as usize] = count;
                count += 1;
            }
            dof_of[node as usize] = dof_of[root as usize];
        }
    }
    let barrels = barrels
        .iter()
        .enumerate()
        .map(|(number, (net, barrel))| {
            let mut nodes = Vec::new();
            let mut layers = Vec::new();
            for (depth, layer) in order.iter().enumerate() {
                let node = barrel_base + number as u32 * layer_count + depth as u32;
                if wall[node as usize] {
                    nodes.push((dof_of[node as usize], stack.layers[layer].1));
                    layers.push(*layer);
                }
            }
            Barrelled { net: *net, at: barrel.at, perimeter_mm: barrel.perimeter_mm, nodes, layers }
        })
        .collect();
    let names = nets.iter().map(|&net| (net, net_name(net))).collect();
    Ok(Network { setup, stack, notes, terminals, supplies, loads, links, patches, names, dof_of, pin_base, count, barrels })
    }

    pub fn solve(&self, celsius: &dyn Fn(PcbLayerId, f64, f64) -> f64) -> Result<DcResult, XrayError> {
        self.solve_loaded(celsius, &self.loads)
    }

    /// Solves the same board with other currents at some terminals.
    pub(crate) fn solve_loaded(
        &self,
        celsius: &dyn Fn(PcbLayerId, f64, f64) -> f64,
        loads: &[(usize, f64)],
    ) -> Result<DcResult, XrayError> {
    let Network { setup, stack, terminals, supplies, links, patches, names, dof_of, barrels, .. } = self;
    let mut notes = self.notes.clone();
    let count = self.count;
    let pin_base = self.pin_base;
    let dof = |node: u32| dof_of[node as usize];
    let pin_dof = |terminal: usize| dof(pin_base + terminal as u32);
    let net_name = |net: i32| names[&net].clone();
    let sheet_at = |patch: &Patch, corners: [u32; 3]| {
        let [x, y] = [0, 1].map(|axis| {
            corners.iter().map(|&index| if axis == 0 { patch.mesh.points[index as usize].0 } else { patch.mesh.points[index as usize].1 }).sum::<f64>() / 3.0
        });
        stack.layers[&patch.layer].0 * 1e-3 / setup.copper.resistivity(celsius(patch.layer, x, y))
    };

    let mut stamps: Vec<Stamp> = Vec::new();
    let mut triangles = 0;
    for patch in patches {
        for &corners in &patch.mesh.triangles {
            let (b, c, twice_area) = element(&patch.mesh.points, corners);
            if twice_area <= 0.0 {
                continue;
            }
            triangles += 1;
            let sheet = sheet_at(patch, corners);
            let nodes = corners.map(|index| dof(patch.first + index));
            for i in 0..3 {
                for j in 0..3 {
                    if nodes[i] >= nodes[j] {
                        stamps.push((nodes[i], nodes[j], sheet * (b[i] * b[j] + c[i] * c[j]) / (2.0 * twice_area)));
                    }
                }
            }
        }
    }

    let mut segments = Vec::new();
    for barrel in barrels {
        for (pair, layers) in barrel.nodes.windows(2).zip(barrel.layers.windows(2)) {
            let [(above, top), (below, bottom)] = [pair[0], pair[1]];
            let (x, y) = (f64::from(barrel.at.x), f64::from(barrel.at.y));
            let resistivity = setup.copper.resistivity((celsius(layers[0], x, y) + celsius(layers[1], x, y)) / 2.0);
            let area = barrel.perimeter_mm * setup.copper.via_plating_mm * 1e-6;
            let conductance = area / (resistivity * (bottom - top) * 1e-3);
            resistor(&mut stamps, above, below, conductance);
            segments.push(Segment { net: barrel.net, at: barrel.at, a: above, b: below, conductance });
        }
    }
    let mut link_segments = Vec::new();
    for (link, a, b) in links {
        let (Some(&a), Some(&b)) = (a.first(), b.first()) else { continue };
        let conductance = 1.0 / link.ohms;
        resistor(&mut stamps, pin_dof(a), pin_dof(b), conductance);
        link_segments.push((link.part.clone(), pin_dof(a), pin_dof(b), conductance));
    }
    for (_, a, b) in links {
        for group in [a, b] {
            for &other in group.iter().skip(1) {
                resistor(&mut stamps, pin_dof(group[0]), pin_dof(other), 1e4);
            }
        }
    }

    let count = count as usize;
    let mut connected = Joined::new(count);
    for &(i, j, _) in &stamps {
        if i != j {
            connected.join(i, j);
        }
    }
    let component: Vec<u32> = (0..count as u32).map(|node| connected.find(node)).collect();
    let mut volts = vec![f64::NAN; count];
    let mut reference: BTreeMap<u32, (f64, f64)> = BTreeMap::new();
    let mut injected = vec![0.0; count];
    for &(terminal, amps) in loads {
        injected[pin_dof(terminal) as usize] -= amps;
    }
    let mut members: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for node in 0..count as u32 {
        members.entry(component[node as usize]).or_default().push(node);
    }
    let mut parts: BTreeMap<u32, Vec<Stamp>> = BTreeMap::new();
    for &stamp in &stamps {
        parts.entry(component[stamp.0 as usize]).or_default().push(stamp);
    }
    let supplied: BTreeMap<u32, Vec<&SupplyNodes>> = supplies.iter().fold(BTreeMap::new(), |mut map, entry| {
        if let Some(&first) = entry.pins.first() {
            map.entry(component[pin_dof(first) as usize]).or_default().push(entry);
        }
        map
    });

    let mut waiting: Vec<u32> = supplied.keys().copied().collect();
    while !waiting.is_empty() {
        let ready = |root: &u32| {
            supplied[root].iter().flat_map(|entry| &entry.returns).all(|&back| {
                let other = component[pin_dof(back) as usize];
                !waiting.contains(&other)
            })
        };
        let root = match waiting.iter().position(|root| ready(root)) {
            Some(index) => waiting.remove(index),
            None => waiting.remove(0),
        };
        let mut fixed: BTreeMap<u32, f64> = BTreeMap::new();
        for entry in &supplied[&root] {
            let back: Vec<f64> = entry.returns.iter().map(|&pin| volts[pin_dof(pin) as usize]).filter(|volts| volts.is_finite()).collect();
            if !entry.returns.is_empty() && back.is_empty() {
                notes.push(format!("The ground of the supply at {} is not solved, so it is taken as 0 V.", entry.supply.pins[0]));
            }
            let offset = if back.is_empty() { 0.0 } else { back.iter().sum::<f64>() / back.len() as f64 };
            for &pin in &entry.pins {
                fixed.insert(pin_dof(pin), entry.supply.volts + offset);
            }
        }
        let nodes = &members[&root];
        let part = parts.get(&root).map_or(&[][..], Vec::as_slice);
        solve_component(nodes, part, &fixed, &injected, &mut volts)?;
        if let [entry] = supplied[&root].as_slice()
            && let Some(sense) = entry.sense
        {
            let seen = volts[pin_dof(sense) as usize];
            let shift = entry.supply.volts - seen;
            for &node in nodes {
                volts[node as usize] += shift;
            }
        }
        let low = fixed.values().copied().fold(f64::INFINITY, f64::min);
        let high = fixed.values().copied().fold(f64::NEG_INFINITY, f64::max);
        reference.insert(root, (low, high));
    }

    let mut flow = vec![0.0; count];
    for &(i, j, value) in &stamps {
        let (vi, vj) = (volts[i as usize], volts[j as usize]);
        if vi.is_finite() && vj.is_finite() {
            flow[i as usize] += value * vj;
            if i != j {
                flow[j as usize] += value * vi;
            }
        }
    }

    let mut pins = Vec::new();
    let mut listed = BTreeSet::new();
    let mut report = |terminal: usize, role: PinRole, amps: f64, pins: &mut Vec<PinResult>| {
        if !listed.insert((terminal, role as u8)) {
            return;
        }
        let entry = &terminals[terminal];
        let node = pin_dof(terminal);
        let value = Some(volts[node as usize]).filter(|volts| volts.is_finite());
        let drop = value.zip(reference.get(&component[node as usize])).map(|(value, &(low, high))| if amps < 0.0 { low - value } else { high - value });
        pins.push(PinResult { pin: entry.pin.clone(), net: net_name(entry.net), role, at: [entry.at.x, entry.at.y], volts: value, amps, drop });
    };
    for &(terminal, amps) in loads {
        report(terminal, PinRole::Load, amps, &mut pins);
    }
    for entry in supplies {
        for &pin in &entry.pins {
            report(pin, PinRole::Supply, -flow[pin_dof(pin) as usize] + injected[pin_dof(pin) as usize], &mut pins);
        }
        for &back in &entry.returns {
            report(back, PinRole::Reference, 0.0, &mut pins);
        }
    }
    for (_, a, b) in links {
        for &pin in a.iter().chain(b) {
            report(pin, PinRole::Link, 0.0, &mut pins);
        }
    }
    for pin in &pins {
        if pin.volts.is_none() && pin.role == PinRole::Load {
            notes.push(format!("{} has no copper path to a supply.", pin.pin));
        }
    }

    let mut layers = Vec::new();
    for patch in patches {
        let values: Vec<f64> = (0..patch.mesh.points.len() as u32).map(|index| volts[dof(patch.first + index) as usize]).collect();
        let mut density = Vec::with_capacity(patch.mesh.triangles.len());
        let mut watts = Vec::with_capacity(patch.mesh.triangles.len());
        for &corners in &patch.mesh.triangles {
            let (b, c, twice_area) = element(&patch.mesh.points, corners);
            let at = corners.map(|index| values[index as usize]);
            let slope = |w: [f64; 3]| (w[0] * at[0] + w[1] * at[1] + w[2] * at[2]) / twice_area;
            let gradient = slope(b).hypot(slope(c));
            let solved = gradient.is_finite();
            let sheet = sheet_at(patch, corners);
            density.push(if solved { sheet / (stack.layers[&patch.layer].0 * 1e-3) * gradient * 1e3 } else { 0.0 });
            watts.push(if solved { sheet * gradient * gradient * twice_area / 2.0 } else { 0.0 });
        }
        layers.push(LayerField {
            net: net_name(patch.net),
            layer: patch.layer.name(),
            layer_id: patch.layer,
            points: patch.mesh.points.iter().map(|&(x, y)| [x.round() as i32, y.round() as i32]).collect(),
            triangles: patch.mesh.triangles.clone(),
            volts: values,
            amps_per_mm2: density,
            watts,
        });
    }

    let mut vias: Vec<ViaResult> = Vec::new();
    for segment in &segments {
        let across = volts[segment.a as usize] - volts[segment.b as usize];
        if !across.is_finite() {
            continue;
        }
        let (amps, watts) = ((across * segment.conductance).abs(), across * across * segment.conductance);
        let at = [segment.at.x, segment.at.y];
        let net = net_name(segment.net);
        match vias.last_mut().filter(|via| via.at == at && via.net == net) {
            Some(via) => {
                via.amps = via.amps.max(amps);
                via.watts += watts;
            }
            None => vias.push(ViaResult { net, at, amps, watts }),
        }
    }
    let link_watts = link_segments
        .into_iter()
        .map(|(part, a, b, conductance)| {
            let across = volts[a as usize] - volts[b as usize];
            (part, if across.is_finite() { across * across * conductance } else { 0.0 })
        })
        .collect();
    Ok(DcResult { layers, vias, pins, link_watts, notes, unknowns: count as usize, triangles })
    }

    pub(crate) fn terminal_of(&self, pin: &PinRef) -> Option<usize> {
        self.terminals.iter().position(|terminal| &terminal.pin == pin)
    }

    /// Where each link's pins are, in board units, for placing its heat.
    pub fn link_places(&self) -> Vec<(String, Vec<V2>)> {
        self.links
            .iter()
            .map(|(link, a, b)| (link.part.clone(), a.iter().chain(b).map(|&pin| self.terminals[pin].at).collect()))
            .collect()
    }
}

fn solve_component(
    nodes: &[u32],
    stamps: &[Stamp],
    fixed: &BTreeMap<u32, f64>,
    injected: &[f64],
    volts: &mut [f64],
) -> Result<(), XrayError> {
    let mut local = BTreeMap::new();
    for &node in nodes {
        if let Some(&value) = fixed.get(&node) {
            volts[node as usize] = value;
        } else {
            local.insert(node, local.len());
        }
    }
    if local.is_empty() {
        return Ok(());
    }
    let mut right: Vec<f64> = local.keys().map(|&node| injected[node as usize]).collect();
    let mut entries = Vec::with_capacity(stamps.len());
    for &(i, j, value) in stamps {
        match (local.get(&i), local.get(&j)) {
            (Some(&row), Some(&column)) => entries.push(Triplet::new(row.max(column), row.min(column), value)),
            (Some(&row), None) => right[row] -= value * volts[j as usize],
            (None, Some(&column)) => right[column] -= value * volts[i as usize],
            (None, None) => {}
        }
    }
    let size = local.len();
    let matrix = SparseColMat::<usize, f64>::try_new_from_triplets(size, size, &entries).map_err(|error| XrayError::Solve(format!("{error:?}")))?;
    let factor = matrix.sp_cholesky(faer::Side::Lower).map_err(|error| XrayError::Solve(format!("{error:?}")))?;
    let mut solution = faer::Mat::from_fn(size, 1, |row, _| right[row]);
    factor.solve_in_place(&mut solution);
    for (&node, &row) in &local {
        volts[node as usize] = solution[(row, 0)];
    }
    Ok(())
}

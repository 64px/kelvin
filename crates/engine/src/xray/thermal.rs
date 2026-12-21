use faer::linalg::solvers::Solve;
use faer::sparse::{SparseColMat, Triplet};
use serde::{Deserialize, Serialize};

use crate::pcb::board::Board;
use crate::pcb::board_outline::board_polygon_outlines;
use crate::pcb::layer::PcbLayerId;
use crate::pcb::pad::PadAttrib;
use crate::pcb::track::BoardTrack;

use super::copper::all_copper;
use super::grid::Grid;
use super::network::{DcResult, Network};
use super::setup::Setup;
use super::XrayError;

const COPPER_W_PER_MK: f64 = 390.0;
const FR4_W_PER_MK: f64 = 0.49;
const EMISSIVITY: f64 = 0.9;
const STEFAN_BOLTZMANN: f64 = 5.67e-8;
const KELVIN_AT_ZERO: f64 = 273.15;
const NATURAL_CONVECTION: f64 = 1.42;
const SETTLED_KELVIN: f64 = 0.01;
const ROUNDS: usize = 25;
const MOST_CELLS: usize = 60_000;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ThermalOptions {
    pub cell_mm: f64,
    pub ambient_c: f64,
    pub board_w_per_mk: f64,
}

impl Default for ThermalOptions {
    fn default() -> ThermalOptions {
        ThermalOptions { cell_mm: 0.5, ambient_c: 25.0, board_w_per_mk: FR4_W_PER_MK }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ThermalLayer {
    pub layer: String,
    /// Row by row; `None` outside the board.
    pub celsius: Vec<Option<f32>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct HotSpot {
    pub celsius: f64,
    pub layer: String,
    pub at: [i32; 2],
}

#[derive(Debug, Clone, Serialize)]
pub struct ThermalResult {
    pub origin: [i32; 2],
    pub cell_mm: f64,
    pub columns: usize,
    pub rows: usize,
    pub layers: Vec<ThermalLayer>,
    pub peak: HotSpot,
    pub heat_watts: f64,
    pub cooled_watts: f64,
    pub rounds: usize,
    pub dc: DcResult,
}

struct Plate {
    grid: Grid,
    layers: Vec<PcbLayerId>,
    active: Vec<bool>,
    /// In-plane heat conductance of one square of each cell, W/K.
    sheet: Vec<Vec<f64>>,
    /// Conductance from each cell to the one below it, W/K.
    down: Vec<Vec<f64>>,
    span_m: f64,
}

fn plate(board: &Board, setup: &Setup, options: &ThermalOptions) -> Plate {
    let error = 20_000;
    let layers = board.enabled_layers.cu_stack();
    let copper: Vec<_> = layers.iter().map(|&layer| all_copper(board, layer, error)).collect();
    let (_, outline) = board_polygon_outlines(board, true);
    let bounds = if outline.outline_count() > 0 {
        outline.bbox(0)
    } else {
        let mut all = crate::geom::shape_poly_set::ShapePolySet::new();
        copper.iter().for_each(|layer| all.append_set(layer));
        all.bbox(0)
    };
    let (width, height) = (bounds.width() as f64, bounds.height() as f64);
    let cell = (options.cell_mm * 1e6).max((width * height / MOST_CELLS as f64).sqrt());
    let grid = Grid {
        left: f64::from(bounds.left()),
        top: f64::from(bounds.top()),
        cell,
        columns: (width / cell).ceil().max(1.0) as usize,
        rows: (height / cell).ceil().max(1.0) as usize,
    };
    let active = if outline.outline_count() > 0 {
        grid.coverage(&outline).into_iter().map(|share| share >= 0.5).collect()
    } else {
        vec![true; grid.cells()]
    };

    let stackup = crate::pcb::board_stackup::board_stackup(board);
    let thickness = |item: &crate::pcb::setup::StackupItem| item.sublayers.iter().map(|part| f64::from(part.thickness) * 1e-9).sum::<f64>();
    let mut copper_m = Vec::new();
    let mut gaps = Vec::new();
    let mut pending = 0.0;
    for item in &stackup.items {
        match item.item_type {
            crate::pcb::setup::StackupItemType::Copper => {
                if !copper_m.is_empty() {
                    gaps.push(f64::max(pending, 1e-6));
                }
                pending = 0.0;
                copper_m.push(if thickness(item) > 0.0 { thickness(item) } else { 35e-6 });
            }
            crate::pcb::setup::StackupItemType::Dielectric => pending += thickness(item),
            _ => {}
        }
    }
    copper_m.resize(layers.len(), 35e-6);
    gaps.resize(layers.len().saturating_sub(1), 1.5e-3 / layers.len().max(1) as f64);

    let sheet = (0..layers.len())
        .map(|layer| {
            let share = grid.coverage(&copper[layer]);
            let above = layer.checked_sub(1).map_or(0.0, |index| gaps[index] / 2.0);
            let below = gaps.get(layer).map_or(0.0, |gap| gap / 2.0);
            let board_part = options.board_w_per_mk * (above + below);
            share.into_iter().map(|share| COPPER_W_PER_MK * copper_m[layer] * share + board_part).collect()
        })
        .collect();

    let area = (cell * 1e-9) * (cell * 1e-9);
    let mut down: Vec<Vec<f64>> = gaps.iter().map(|gap| vec![options.board_w_per_mk * area / gap; grid.cells()]).collect();
    let plating = setup.copper.via_plating_mm * 1e-3;
    let depth = |layer| layers.iter().position(|&other| other == layer);
    let mut barrel = |at: (i32, i32), drill: i32, first: usize, last: usize| {
        let index = grid.cell_at(f64::from(at.0), f64::from(at.1));
        let section = std::f64::consts::PI * plating * (f64::from(drill) * 1e-9 + plating);
        for pair in first..last {
            down[pair][index] += COPPER_W_PER_MK * section / gaps[pair];
        }
    };
    for item in board.tracks.iter() {
        let BoardTrack::Via(via) = item else { continue };
        if let (Some(a), Some(b)) = (depth(via.padstack.drill.start), depth(via.padstack.drill.end)) {
            barrel((via.pos.x, via.pos.y), via.padstack.drill.size.x, a.min(b), a.max(b));
        }
    }
    for pad in board.footprints.iter().flat_map(|footprint| footprint.pads.iter()) {
        if pad.attribute == PadAttrib::Pth && pad.padstack.drill.size.x > 0 {
            barrel((pad.pos.x, pad.pos.y), pad.padstack.drill.size.x, 0, layers.len() - 1);
        }
    }
    Plate { grid, layers, active, sheet, down, span_m: width.min(height) * 1e-9 }
}

impl Plate {
    fn node(&self, layer: usize, cell: usize) -> usize {
        layer * self.grid.cells() + cell
    }

    fn deposit(&self, network: &Network, dc: &DcResult) -> Vec<f64> {
        let mut heat = vec![0.0; self.layers.len() * self.grid.cells()];
        let depth = |layer: PcbLayerId| self.layers.iter().position(|&other| other == layer).unwrap_or(0);
        for field in &dc.layers {
            let layer = depth(field.layer_id);
            for (corners, &watts) in field.triangles.iter().zip(&field.watts) {
                let at = corners.map(|index| {
                    let [x, y] = field.points[index as usize];
                    (f64::from(x), f64::from(y))
                });
                self.spread(&mut heat[layer * self.grid.cells()..][..self.grid.cells()], at, watts);
            }
        }
        for via in &dc.vias {
            let cell = self.grid.cell_at(f64::from(via.at[0]), f64::from(via.at[1]));
            for layer in 0..self.layers.len() {
                heat[self.node(layer, cell)] += via.watts / self.layers.len() as f64;
            }
        }
        for ((_, places), (_, watts)) in network.link_places().iter().zip(&dc.link_watts) {
            for place in places {
                let cell = self.grid.cell_at(f64::from(place.x), f64::from(place.y));
                heat[cell] += watts / places.len() as f64;
            }
        }
        heat
    }

    fn spread(&self, heat: &mut [f64], at: [(f64, f64); 3], watts: f64) {
        let [a, b, c] = at;
        let longest = [(a, b), (b, c), (c, a)].iter().map(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1)).fold(0.0, f64::max);
        if longest <= self.grid.cell {
            heat[self.grid.cell_at((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0)] += watts;
            return;
        }
        let middle = |p: (f64, f64), q: (f64, f64)| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
        let (ab, bc, ca) = (middle(a, b), middle(b, c), middle(c, a));
        for part in [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]] {
            self.spread(heat, part, watts / 4.0);
        }
    }

    fn surface(&self, rise: f64, ambient_c: f64) -> f64 {
        let hot = ambient_c + rise + KELVIN_AT_ZERO;
        let cold = ambient_c + KELVIN_AT_ZERO;
        let radiation = EMISSIVITY * STEFAN_BOLTZMANN * (hot * hot + cold * cold) * (hot + cold);
        NATURAL_CONVECTION * (rise.max(0.1) / self.span_m).powf(0.25) + radiation
    }

    /// Temperature rise over ambient for each node, and the watts leaving to the air.
    fn settle(&self, heat: &[f64], rise: &[f64], ambient_c: f64) -> Result<(Vec<f64>, f64), XrayError> {
        let cells = self.grid.cells();
        let count = self.layers.len() * cells;
        let area = (self.grid.cell * 1e-9) * (self.grid.cell * 1e-9);
        let heated = |cell: usize| (0..self.layers.len()).any(|layer| heat[self.node(layer, cell)] > 0.0);
        let active: Vec<bool> = (0..cells).map(|cell| self.active[cell] || heated(cell)).collect();
        let mut local = vec![usize::MAX; count];
        let mut size = 0;
        for (node, slot) in local.iter_mut().enumerate() {
            if active[node % cells] {
                *slot = size;
                size += 1;
            }
        }
        let mut entries = Vec::new();
        let mut right = vec![0.0; size];
        let mut air = vec![0.0; count];
        let join = |entries: &mut Vec<Triplet<usize, usize, f64>>, a: usize, b: usize, conductance: f64| {
            entries.push(Triplet::new(a, a, conductance));
            entries.push(Triplet::new(b, b, conductance));
            entries.push(Triplet::new(a.max(b), a.min(b), -conductance));
        };
        let faces = [0, self.layers.len() - 1];
        for layer in 0..self.layers.len() {
            for cell in 0..cells {
                let node = self.node(layer, cell);
                let here = local[node];
                if here == usize::MAX {
                    continue;
                }
                right[here] = heat[node];
                let column = cell % self.grid.columns;
                let right_of = (column + 1 < self.grid.columns).then(|| cell + 1);
                let under = (cell + self.grid.columns < cells).then(|| cell + self.grid.columns);
                for other in [right_of, under].into_iter().flatten() {
                    let there = local[self.node(layer, other)];
                    if there != usize::MAX {
                        let (a, b) = (self.sheet[layer][cell], self.sheet[layer][other]);
                        join(&mut entries, here, there, 2.0 * a * b / (a + b));
                    }
                }
                if layer + 1 < self.layers.len() {
                    join(&mut entries, here, local[self.node(layer + 1, cell)], self.down[layer][cell]);
                }
                for &face in &faces {
                    if face == layer {
                        air[node] += self.surface(rise[node], ambient_c) * area;
                    }
                }
                entries.push(Triplet::new(here, here, air[node]));
            }
        }
        let matrix = SparseColMat::<usize, f64>::try_new_from_triplets(size, size, &entries).map_err(|error| XrayError::Solve(format!("{error:?}")))?;
        let factor = matrix.sp_cholesky(faer::Side::Lower).map_err(|error| XrayError::Solve(format!("{error:?}")))?;
        let mut solution = faer::Mat::from_fn(size, 1, |row, _| right[row]);
        factor.solve_in_place(&mut solution);
        let mut out = vec![0.0; count];
        let mut cooled = 0.0;
        for node in 0..count {
            if local[node] != usize::MAX {
                out[node] = solution[(local[node], 0)];
                cooled += air[node] * out[node];
            }
        }
        Ok((out, cooled))
    }
}

pub fn solve_thermal(board: &Board, setup: &Setup, options: &ThermalOptions) -> Result<ThermalResult, XrayError> {
    let network = Network::build(board, setup)?;
    let plate = plate(board, setup, options);
    let cells = plate.grid.cells();
    let mut rise = vec![0.0; plate.layers.len() * cells];
    let mut rounds = 0;
    loop {
        rounds += 1;
        let dc = network.solve(&|layer, x, y| {
            let depth = plate.layers.iter().position(|&other| other == layer).unwrap_or(0);
            options.ambient_c + rise[plate.node(depth, plate.grid.cell_at(x, y))]
        })?;
        let heat = plate.deposit(&network, &dc);
        let (next, cooled) = plate.settle(&heat, &rise, options.ambient_c)?;
        let moved = next.iter().zip(&rise).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
        rise = next;
        if moved >= SETTLED_KELVIN && rounds < ROUNDS {
            continue;
        }
        let mut peak = (0, 0.0);
        for (node, &value) in rise.iter().enumerate() {
            if value > peak.1 {
                peak = (node, value);
            }
        }
        let (x, y) = plate.grid.centre(peak.0 % cells);
        let layers = plate
            .layers
            .iter()
            .enumerate()
            .map(|(depth, layer)| ThermalLayer {
                layer: layer.name(),
                celsius: (0..cells).map(|cell| plate.active[cell].then(|| (options.ambient_c + rise[plate.node(depth, cell)]) as f32)).collect(),
            })
            .collect();
        return Ok(ThermalResult {
            origin: [plate.grid.left as i32, plate.grid.top as i32],
            cell_mm: plate.grid.cell * 1e-6,
            columns: plate.grid.columns,
            rows: plate.grid.rows,
            layers,
            peak: HotSpot { celsius: options.ambient_c + peak.1, layer: plate.layers[peak.0 / cells].name(), at: [x as i32, y as i32] },
            heat_watts: heat.iter().sum(),
            cooled_watts: cooled,
            rounds,
            dc,
        });
    }
}

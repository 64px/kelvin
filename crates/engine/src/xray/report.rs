use std::fmt::Write as _;

use serde::Serialize;

use crate::pcb::board::Board;

use super::XrayError;
use super::network::{DcResult, Network, PinResult, PinRole, ViaResult};
use super::setup::Setup;
use super::thermal::{HotSpot, ThermalOptions, solve_thermal};

const GUESS_ERROR: f64 = 0.5;
const SHOWN: usize = 5;

#[derive(Debug, Clone, Serialize)]
pub struct Guess {
    pub what: String,
    pub reason: String,
    /// How far the worst voltage drop moves if the guess is half as large again, in millivolts.
    pub moves_mv: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Densest {
    pub net: String,
    pub layer: String,
    pub at: [i32; 2],
    pub amps_per_mm2: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub worst: Option<PinResult>,
    pub hottest: Option<HotSpot>,
    pub densest: Option<Densest>,
    pub busiest_via: Option<ViaResult>,
    pub guesses: Vec<Guess>,
    pub pins: Vec<PinResult>,
    pub vias: Vec<ViaResult>,
    pub notes: Vec<String>,
    pub triangles: usize,
    pub unknowns: usize,
    #[serde(skip)]
    pub dc: DcResult,
}

fn worst_of(dc: &DcResult) -> Option<&PinResult> {
    dc.pins
        .iter()
        .filter(|pin| pin.role == PinRole::Load && pin.amps != 0.0)
        .filter_map(|pin| Some((pin, pin.drop?.abs())))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(pin, _)| pin)
}

/// A crowded spot, ignoring slivers whose area is too small to mean anything.
fn densest_of(dc: &DcResult) -> Option<Densest> {
    let mut best: Option<Densest> = None;
    for field in &dc.layers {
        for (corners, &density) in field.triangles.iter().zip(&field.amps_per_mm2) {
            if best.as_ref().is_some_and(|best| density <= best.amps_per_mm2) {
                continue;
            }
            let [a, b, c] = corners.map(|index| field.points[index as usize].map(f64::from));
            let twice_area = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() * 1e-12;
            if twice_area < 0.005 {
                continue;
            }
            let at = [((a[0] + b[0] + c[0]) / 3.0) as i32, ((a[1] + b[1] + c[1]) / 3.0) as i32];
            best = Some(Densest { net: field.net.clone(), layer: field.layer.clone(), at, amps_per_mm2: density });
        }
    }
    best
}

fn rank_guesses(network: &Network, setup: &Setup, dc: &DcResult) -> Result<Vec<Guess>, XrayError> {
    if setup.loads.iter().all(|load| load.guessed.is_none()) && setup.links.iter().all(|link| link.guessed.is_none()) {
        return Ok(Vec::new());
    }
    let Some(worst) = worst_of(dc) else { return Ok(Vec::new()) };
    let Some(at) = network.terminal_of(&worst.pin) else { return Ok(Vec::new()) };
    let celsius = setup.copper.temperature_c;
    let mut probe: Vec<(usize, f64)> = setup.loads.iter().filter_map(|load| network.terminal_of(&load.pin)).map(|terminal| (terminal, 0.0)).collect();
    for entry in &mut probe {
        if entry.0 == at {
            entry.1 = 1.0;
        }
    }
    let unit = network.solve_loaded(&|_, _, _| celsius, &probe)?;
    let mut guesses = Vec::new();
    for load in &setup.loads {
        let Some(reason) = &load.guessed else { continue };
        if load.amps <= 0.0 {
            continue;
        }
        let ohms = unit.pins.iter().find(|pin| pin.pin == load.pin && pin.net == worst.net).and_then(|pin| pin.drop);
        let moves = ohms.map_or(0.0, |ohms| (ohms * load.amps * GUESS_ERROR).abs() * 1e3);
        guesses.push(Guess { what: format!("{} draws {:.4} A", load.pin, load.amps), reason: reason.clone(), moves_mv: moves });
    }
    for link in &setup.links {
        let Some(reason) = &link.guessed else { continue };
        let amps = dc.link_watts.iter().find(|(part, _)| part == &link.part).map_or(0.0, |(_, watts)| (watts / link.ohms).sqrt());
        let shared = unit.link_watts.iter().find(|(part, _)| part == &link.part).map_or(0.0, |(_, watts)| (watts / link.ohms).sqrt().min(1.0));
        let moves = shared * amps * link.ohms * GUESS_ERROR * 1e3;
        guesses.push(Guess { what: format!("{} is {} ohm", link.part, link.ohms), reason: reason.clone(), moves_mv: moves });
    }
    guesses.sort_by(|a, b| b.moves_mv.total_cmp(&a.moves_mv).then_with(|| a.what.cmp(&b.what)));
    Ok(guesses)
}

/// Solves voltage and, when asked, heat, and collects what a person wants to know first.
pub fn analyze(board: &Board, setup: &Setup, heat: Option<&ThermalOptions>) -> Result<Report, XrayError> {
    let network = Network::build(board, setup)?;
    let celsius = setup.copper.temperature_c;
    let (dc, hottest) = match heat {
        Some(options) => {
            let thermal = solve_thermal(board, setup, options)?;
            (thermal.dc, Some(thermal.peak))
        }
        None => (network.solve(&|_, _, _| celsius)?, None),
    };
    let guesses = rank_guesses(&network, setup, &dc)?;
    Ok(Report {
        worst: worst_of(&dc).cloned(),
        hottest,
        densest: densest_of(&dc),
        busiest_via: dc.vias.iter().max_by(|a, b| a.amps.total_cmp(&b.amps)).cloned(),
        guesses,
        pins: dc.pins.clone(),
        vias: dc.vias.clone(),
        notes: dc.notes.clone(),
        triangles: dc.triangles,
        unknowns: dc.unknowns,
        dc,
    })
}

fn millimetres(at: [i32; 2]) -> String {
    format!("{:.1}, {:.1} mm", f64::from(at[0]) * 1e-6, f64::from(at[1]) * 1e-6)
}

impl Report {
    pub fn text(&self) -> String {
        let mut out = String::new();
        match &self.worst {
            Some(pin) => {
                let drop = pin.drop.unwrap_or(0.0).abs() * 1e3;
                let volts = pin.volts.unwrap_or(f64::NAN);
                let _ = writeln!(out, "Worst voltage drop: {drop:.1} mV at pin {} on {} ({volts:.3} V, drawing {:.3} A).", pin.pin, pin.net, pin.amps);
            }
            None => out.push_str("No part draws current, so there is no voltage drop to report.\n"),
        }
        if let Some(spot) = &self.hottest {
            let _ = writeln!(out, "Hottest spot: {:.1} °C on {} at {} (copper and series parts only).", spot.celsius, spot.layer, millimetres(spot.at));
        }
        if let Some(spot) = &self.densest {
            let _ = writeln!(out, "Most crowded copper: {:.0} A per mm² on {} ({}) at {}.", spot.amps_per_mm2, spot.net, spot.layer, millimetres(spot.at));
        }
        if let Some(via) = &self.busiest_via {
            let _ = writeln!(out, "Busiest via: {:.3} A on {} at {}.", via.amps, via.net, millimetres(via.at));
        }
        if !self.guesses.is_empty() {
            let _ = writeln!(out, "\nGuessed values, the ones that matter most first ({} in all):", self.guesses.len());
            for guess in self.guesses.iter().take(SHOWN).filter(|guess| guess.moves_mv >= 0.05) {
                let _ = writeln!(out, "  {} (guess: {}). Half as large again moves the worst drop by {:.1} mV.", guess.what, guess.reason, guess.moves_mv);
            }
        }
        for note in &self.notes {
            let _ = writeln!(out, "Note: {note}");
        }
        out
    }
}

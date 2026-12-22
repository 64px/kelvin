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
    pub moves_mv: f64,
}

#[derive(Debug, Clone, Serialize)]
pub struct Through {
    pub part: String,
    pub mv: f64,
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
    pub worst_through: Vec<Through>,
    pub worst_guess: Option<String>,
    pub hot_part: Option<String>,
    pub heat_watts: Option<f64>,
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

fn one_amp_to(network: &Network, setup: &Setup, worst: &PinResult) -> Result<Option<DcResult>, XrayError> {
    let Some(at) = network.terminal_of(&worst.pin) else { return Ok(None) };
    let celsius = setup.copper.temperature_c;
    let mut probe: Vec<(usize, f64)> = setup.loads.iter().filter_map(|load| network.terminal_of(&load.pin)).map(|terminal| (terminal, 0.0)).collect();
    if let Some(entry) = probe.iter_mut().find(|entry| entry.0 == at) {
        entry.1 = 1.0;
    }
    network.solve_loaded(&|_, _, _| celsius, &probe).map(Some)
}

fn link_amps(solved: &DcResult, part: &str, ohms: f64) -> f64 {
    solved.link_watts.iter().find(|(name, _)| name == part).map_or(0.0, |(_, watts)| (watts / ohms).sqrt())
}

fn through(setup: &Setup, dc: &DcResult, unit: &DcResult) -> Vec<Through> {
    let mut parts: Vec<Through> = setup
        .links
        .iter()
        .map(|link| Through { part: link.part.clone(), mv: link_amps(unit, &link.part, link.ohms).min(1.0) * link_amps(dc, &link.part, link.ohms) * link.ohms * 1e3 })
        .filter(|part| part.mv >= 0.05)
        .collect();
    parts.sort_by(|a, b| b.mv.total_cmp(&a.mv).then_with(|| a.part.cmp(&b.part)));
    parts
}

fn rank_guesses(setup: &Setup, dc: &DcResult, unit: &DcResult, worst: &PinResult) -> Vec<Guess> {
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
        let amps = link_amps(dc, &link.part, link.ohms);
        let shared = link_amps(unit, &link.part, link.ohms).min(1.0);
        let moves = shared * amps * link.ohms * GUESS_ERROR * 1e3;
        guesses.push(Guess { what: format!("{} is {} ohm", link.part, link.ohms), reason: reason.clone(), moves_mv: moves });
    }
    guesses.sort_by(|a, b| b.moves_mv.total_cmp(&a.moves_mv).then_with(|| a.what.cmp(&b.what)));
    guesses
}

const NEAR_IU: f64 = 3e6;

fn distance(a: [i32; 2], b: [i32; 2]) -> f64 {
    (f64::from(a[0]) - f64::from(b[0])).hypot(f64::from(a[1]) - f64::from(b[1]))
}

pub fn analyze(board: &Board, setup: &Setup, heat: Option<&ThermalOptions>) -> Result<Report, XrayError> {
    let network = Network::build(board, setup)?;
    let celsius = setup.copper.temperature_c;
    let (dc, thermal) = match heat {
        Some(options) => {
            let mut thermal = solve_thermal(board, setup, options)?;
            let dc = std::mem::take(&mut thermal.dc);
            (dc, Some(thermal))
        }
        None => (network.solve(&|_, _, _| celsius)?, None),
    };
    let worst = worst_of(&dc).cloned();
    let (mut guesses, mut worst_through) = (Vec::new(), Vec::new());
    let anything_guessed = setup.loads.iter().any(|load| load.guessed.is_some()) || setup.links.iter().any(|link| link.guessed.is_some());
    if let Some(worst) = &worst
        && (anything_guessed || !setup.links.is_empty())
        && let Some(unit) = one_amp_to(&network, setup, worst)?
    {
        guesses = rank_guesses(setup, &dc, &unit, worst);
        worst_through = through(setup, &dc, &unit);
    }
    let hot_part = thermal.as_ref().and_then(|thermal| {
        network
            .link_places()
            .into_iter()
            .zip(&dc.link_watts)
            .filter(|((_, places), _)| places.iter().any(|at| distance([at.x, at.y], thermal.peak.at) <= NEAR_IU))
            .max_by(|a, b| a.1.1.total_cmp(&b.1.1))
            .map(|((part, _), _)| part)
    });
    let worst_guess = worst.as_ref().and_then(|worst| setup.loads.iter().find(|load| load.pin == worst.pin).and_then(|load| load.guessed.clone()));
    Ok(Report {
        worst,
        worst_guess,
        heat_watts: thermal.as_ref().map(|thermal| thermal.heat_watts),
        hottest: thermal.map(|thermal| thermal.peak),
        hot_part,
        densest: densest_of(&dc),
        busiest_via: dc.vias.iter().max_by(|a, b| a.amps.total_cmp(&b.amps)).cloned(),
        guesses,
        worst_through,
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
                match self.worst_through.first() {
                    Some(part) => {
                        let _ = writeln!(out, "  Why: the current to it goes through {}, which alone loses {:.1} mV; copper and vias lose the rest.", part.part, part.mv);
                    }
                    None => out.push_str("  Why: it is lost in the copper and vias between the supply and this pin.\n"),
                }
            }
            None => out.push_str("No part draws current, so there is no voltage drop to report.\n"),
        }
        if let Some(reason) = &self.worst_guess {
            let _ = writeln!(out, "  Careful: the current drawn there is a guess ({reason}).");
        }
        if let Some(spot) = &self.hottest {
            let _ = writeln!(out, "Hottest spot: {:.1} °C on {} at {} (copper and series parts only).", spot.celsius, spot.layer, millimetres(spot.at));
            let milliwatts = self.heat_watts.unwrap_or(0.0) * 1e3;
            match (&self.hot_part, &self.densest) {
                (Some(part), _) => {
                    let _ = writeln!(out, "  Why: {part} next to it turns current into heat; the board makes {milliwatts:.0} mW of heat in all.");
                }
                (None, Some(dense)) if distance(dense.at, spot.at) <= NEAR_IU => {
                    let _ = writeln!(out, "  Why: the most crowded copper is right there; the board makes {milliwatts:.0} mW of heat in all.");
                }
                _ => {
                    let _ = writeln!(out, "  Why: no single part or trace explains it; the {milliwatts:.0} mW of heat spreads over the board.");
                }
            }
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

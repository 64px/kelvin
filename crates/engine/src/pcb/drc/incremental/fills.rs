use std::collections::{HashMap, HashSet};

use crate::geom::box2::Box2I;
use crate::kiid::Kiid;
use crate::progress_reporter::ProgressReporter;

use super::super::super::board::Board;
use super::super::super::board_bbox::zone_bbox;
use super::super::super::footprint::Footprint;
use super::super::super::layer::Lset;
use super::super::super::shared::Shared;
use super::super::super::track::BoardTrack;
use super::super::super::zone::{TeardropType, Zone};
use super::super::super::zone_fill::fill_board_zones_subset_with_progress;
use super::{Changes, Source};

pub(super) fn has_teardrops(board: &Board) -> bool {
    board.zones.iter().any(|zone| zone.teardrop_type != TeardropType::None)
}

pub(super) fn carry(board: &mut Board, checked: &Board, old_live: &Board, new_live: &Board) {
    let old_zones: HashMap<Kiid, &Zone> = old_live.zones.iter().map(|zone| (zone.uuid, zone)).collect();
    let checked_zones: HashMap<Kiid, &Zone> = checked.zones.iter().map(|zone| (zone.uuid, zone)).collect();
    let zones: Vec<Zone> = new_live
        .zones
        .iter()
        .zip(board.zones.iter())
        .map(|(live, prepared)| match (old_zones.get(&live.uuid), checked_zones.get(&live.uuid)) {
            (Some(&was), Some(&filled)) if was == live => filled.clone(),
            _ => prepared.clone(),
        })
        .collect();
    board.zones = Shared::new(zones);
    let old_footprints: HashMap<Kiid, &Shared<Footprint>> = old_live.footprints.iter().map(|footprint| (footprint.uuid, footprint)).collect();
    let checked_footprints: HashMap<Kiid, &Shared<Footprint>> = checked.footprints.iter().map(|footprint| (footprint.uuid, footprint)).collect();
    for (slot, live) in board.footprints.iter_mut().zip(new_live.footprints.iter()) {
        if let (Some(&was), Some(&filled)) = (old_footprints.get(&live.uuid), checked_footprints.get(&live.uuid))
            && (std::ptr::eq(&**was, &**live) || **was == **live)
        {
            *slot = filled.clone();
        }
    }
    let old_tracks: HashMap<Kiid, &BoardTrack> = old_live.tracks.iter().map(|track| (track.uuid(), track)).collect();
    let checked_tracks: HashMap<Kiid, &BoardTrack> = checked.tracks.iter().map(|track| (track.uuid(), track)).collect();
    let tracks: Vec<BoardTrack> = new_live
        .tracks
        .iter()
        .zip(board.tracks.iter())
        .map(|(live, prepared)| match (old_tracks.get(&live.uuid()), checked_tracks.get(&live.uuid())) {
            (Some(&was), Some(&filled)) if was == live => filled.clone(),
            _ => prepared.clone(),
        })
        .collect();
    board.tracks = Shared::new(tracks);
}

fn fill_changed(board: &Board, checked: &Board, zones: &[u32]) -> Vec<(Box2I, Lset)> {
    let before: HashMap<Kiid, &Zone> = checked.zones.iter().map(|zone| (zone.uuid, zone)).collect();
    zones
        .iter()
        .map(|&index| &board.zones[index as usize])
        .filter(|zone| before.get(&zone.uuid).is_none_or(|was| was.fills != zone.fills || was.is_filled != zone.is_filled))
        .map(|zone| (zone_bbox(zone), zone.layers))
        .collect()
}

fn reached(board: &Board, boxes: &[(Box2I, Lset)], reach: i32) -> HashSet<u32> {
    let near: Vec<(Box2I, Lset)> = boxes.iter().map(|(bbox, layers)| (bbox.inflated_by(reach), *layers)).collect();
    board
        .zones
        .iter()
        .enumerate()
        .filter(|(_, zone)| !zone.is_rule_area && near.iter().any(|(bbox, layers)| layers.and(zone.layers).any() && bbox.intersects(&zone_bbox(zone))))
        .map(|(index, _)| index as u32)
        .collect()
}

pub(super) fn refill(board: &mut Board, checked: &Board, source: &Source, edit: &Changes, reach: i32) -> Option<usize> {
    let mut wanted: HashSet<u32> = reached(board, &edit.copper, reach);
    wanted.extend(board.zones.iter().enumerate().filter(|(_, zone)| !zone.is_rule_area && edit.zones.contains(&zone.uuid)).map(|(index, _)| index as u32));
    if wanted.is_empty() {
        return Some(0);
    }
    crate::pcb::zone_fill::set_fill_memo_enabled(true);
    let assembled = board.clone();
    loop {
        let mut zones: Vec<u32> = wanted.iter().copied().collect();
        zones.sort_unstable();
        *board = assembled.clone();
        let progress = ProgressReporter::new(0);
        let report = fill_board_zones_subset_with_progress(board, source.path, source.project, &zones, &progress, source.rules, source.rules_file);
        if report.rules_error.is_some() || !report.refill_converged {
            return None;
        }
        let spread = reached(board, &fill_changed(board, checked, &zones), reach);
        let before = wanted.len();
        wanted.extend(spread);
        if wanted.len() == before {
            return Some(zones.len());
        }
    }
}

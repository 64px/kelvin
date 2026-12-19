// Port of KiCad 10.0.8 pcbnew/teardrop/teardrop.cpp (TEARDROP_MANAGER::RemoveTeardrops and the dirty lists of UpdateTeardrops).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::geom::box2::Box2I;
use crate::geom::rtree::RTree;
use crate::geom::seg::Seg;
use crate::geom::V2;
use crate::kiid::Kiid;

use super::super::board::Board;
use super::super::board_connected_item::ItemRef;
use super::super::connectivity::ConnectivityData;
use super::super::drc::cache::max_clearance_value;
use super::super::drc::engine::{DrcEngine, RulesError};
use super::super::drc::geometry::zone_outline_poly_set;
use super::super::layer::{PcbLayerId, B_CU, F_CU, F_MASK};
use super::super::units::mm_to_iu;
use super::super::design_settings::BoardDesignSettings;
use super::super::item_bbox::pad_bbox;
use super::super::padstack::Teardrop;
use super::super::track::BoardTrack;
use super::super::zone::Zone;
use super::super::zone_fill::{expr_board, validate_rules, FillRules};
use super::{mask_uuid_for, rebuild};

#[derive(Debug, Clone, Default)]
pub struct ZoneAnchors {
    pub pads: BTreeSet<Kiid>,
    pub vias: BTreeSet<Kiid>,
    pub tracks: BTreeSet<Kiid>,
}

#[derive(Debug, Clone)]
pub struct DirtyCopper {
    pub bbox: Box2I,
    pub net: i32,
    pub layers: Vec<PcbLayerId>,
}

#[derive(Debug, Clone, Default)]
pub struct TeardropEdit {
    pub pads_and_vias: BTreeSet<Kiid>,
    pub tracks: BTreeSet<Kiid>,
    pub copper: Vec<DirtyCopper>,
    pub obstacles: Vec<Box2I>,
    pub junctions: Vec<(V2, PcbLayerId)>,
}

impl TeardropEdit {
    pub fn is_empty(&self) -> bool {
        self.pads_and_vias.is_empty() && self.tracks.is_empty() && self.copper.is_empty() && self.obstacles.is_empty()
    }
}

fn track_uuid(board: &Board, index: u32) -> Kiid {
    match &board.tracks[index as usize] {
        BoardTrack::Track(track) => track.uuid,
        BoardTrack::Via(via) => via.uuid,
    }
}

pub fn teardrop_anchors(board: &Board, connectivity: &ConnectivityData) -> BTreeMap<Kiid, ZoneAnchors> {
    let mut anchors = BTreeMap::new();
    for (index, zone) in board.zones.iter().enumerate() {
        if !zone.is_teardrop_area() || !zone.is_on_copper_layer() {
            continue;
        }
        let item = ItemRef::Zone(index as u32);
        let (pads, vias) = connectivity.connected_pads_and_vias(item);
        let mut found = ZoneAnchors::default();
        for pad in pads {
            if let ItemRef::Pad { footprint, pad } = pad {
                found.pads.insert(board.footprints[footprint as usize].pads[pad as usize].uuid);
            }
        }
        for via in vias {
            if let ItemRef::Track(via) = via {
                found.vias.insert(track_uuid(board, via));
            }
        }
        for track in connectivity.connected_tracks(item) {
            if let ItemRef::Track(track) = track {
                found.tracks.insert(track_uuid(board, track));
            }
        }
        anchors.insert(zone.uuid, found);
    }
    anchors
}

pub fn track_links(board: &Board, connectivity: &ConnectivityData) -> BTreeMap<Kiid, BTreeSet<Kiid>> {
    let mut links = BTreeMap::new();
    let wanted = board.footprints.iter().flat_map(|footprint| &footprint.pads).any(|pad| pad.teardrop.enabled)
        || board.tracks.iter().any(|track| matches!(track, BoardTrack::Via(via) if via.teardrop.enabled));
    if !wanted {
        return links;
    }
    for (index, track) in board.tracks.iter().enumerate() {
        let BoardTrack::Track(track) = track else { continue };
        let (pads, vias) = connectivity.connected_pads_and_vias(ItemRef::Track(index as u32));
        let mut found = BTreeSet::new();
        for pad in pads {
            if let ItemRef::Pad { footprint, pad } = pad {
                found.insert(board.footprints[footprint as usize].pads[pad as usize].uuid);
            }
        }
        for via in vias {
            if let ItemRef::Track(via) = via {
                found.insert(track_uuid(board, via));
            }
        }
        links.insert(track.uuid, found);
    }
    links
}

pub fn update_teardrops_after_edit(board: &mut Board, rules: &FillRules, anchors: &BTreeMap<Kiid, ZoneAnchors>, mut edit: TeardropEdit) -> Result<(), RulesError> {
    if board.legacy_teardrops {
        return Ok(());
    }
    validate_rules(board, rules)?;
    remove_teardrops(board, rules, anchors, &mut edit);
    if edit.pads_and_vias.is_empty() && edit.tracks.is_empty() {
        return Ok(());
    }
    rebuild(board, rules, Some(&edit));
    Ok(())
}

fn max_clearance(board: &mut Board, rules: &FillRules) -> i32 {
    let connectivity = ConnectivityData::build(board);
    let expr = expr_board(board, rules, &connectivity);
    let engine = DrcEngine::with_rules_text(&expr, rules.rules_text, rules.rules_name).0;
    max_clearance_value(&engine, &expr)
}

fn parameter_reach(params: &Teardrop, base: f64) -> f64 {
    let mut length = base * params.best_length_ratio;
    let mut width = base * params.best_width_ratio;
    if params.max_len > 0 {
        length = length.min(f64::from(params.max_len));
    }
    if params.max_width > 0 {
        width = width.min(f64::from(params.max_width));
    }
    length.max(width)
}

pub(super) fn teardrop_reach(board: &Board, design: &BoardDesignSettings) -> Option<i32> {
    let max_error = design.max_error;
    let widest_track = board.tracks.iter().filter_map(|track| match track {
        BoardTrack::Track(track) => Some(f64::from(track.width)),
        BoardTrack::Via(_) => None,
    });
    let widest_track = widest_track.fold(0.0, f64::max);
    let pads = board.footprints.iter().flat_map(|footprint| &footprint.pads).map(|pad| {
        let bbox = pad_bbox(pad, max_error);
        parameter_reach(&pad.teardrop, f64::from(bbox.size_max()))
    });
    let vias = board.tracks.iter().filter_map(|track| match track {
        BoardTrack::Via(via) => {
            let bbox = via.bounding_box();
            Some(parameter_reach(&via.teardrop, f64::from(bbox.size_max())))
        }
        BoardTrack::Track(_) => None,
    });
    let tracks = [parameter_reach(&design.teardrop_track, widest_track), parameter_reach(&design.teardrop_t_junction, widest_track)];
    let reach = pads.chain(vias).chain(tracks).fold(0.0, f64::max);
    (reach.is_finite() && reach < f64::from(i32::MAX / 4)).then(|| reach.ceil() as i32)
}

pub(super) struct TrackIndex {
    tree: RTree<u32, i32>,
}

impl TrackIndex {
    pub(super) fn build(board: &Board) -> TrackIndex {
        let mut tree = RTree::new();
        for (index, track) in board.tracks.iter().enumerate() {
            if let BoardTrack::Track(track) = track {
                let bbox = track.bounding_box(board);
                tree.insert([bbox.x(), bbox.y()], [bbox.right(), bbox.bottom()], index as u32);
            }
        }
        TrackIndex { tree }
    }

    fn near(&self, area: &Box2I, mut visit: impl FnMut(u32)) {
        self.tree.search([area.x(), area.y()], [area.right(), area.bottom()], |index| {
            visit(index);
            true
        });
    }
}

pub(super) fn invalidate_near_obstacles(board: &Board, index: &TrackIndex, design: &BoardDesignSettings, edit: &mut TeardropEdit, clearance: i32) {
    let reach = teardrop_reach(board, design).map(|reach| reach.saturating_add(clearance));
    for obstacle in &edit.obstacles {
        let Some(reach) = reach else {
            edit.tracks.extend(board.tracks.iter().filter_map(|track| match track {
                BoardTrack::Track(track) => Some(track.uuid),
                BoardTrack::Via(_) => None,
            }));
            return;
        };
        let around = obstacle.inflated_by(reach);
        index.near(&around, |found| {
            if let BoardTrack::Track(track) = &board.tracks[found as usize] {
                edit.tracks.insert(track.uuid);
            }
        });
    }
}

pub(super) fn invalidate_incident_tracks(board: &Board, index: &TrackIndex, edit: &mut TeardropEdit) {
    let tolerance = mm_to_iu(0.01);
    for &(point, layer) in &edit.junctions {
        let mut around = Box2I::by_corners(point, point);
        around.inflate_by(tolerance);
        let mut incident = Vec::new();
        index.near(&around, |found| {
            let BoardTrack::Track(track) = &board.tracks[found as usize] else { return };
            let touches = track.layer == layer
                && (track.mid.is_some() || Seg::new(track.start, track.end).distance(point) <= track.width / 2 + tolerance);
            if touches {
                incident.push(track.uuid);
            }
        });
        edit.tracks.extend(incident);
    }
}

fn remove_teardrops(board: &mut Board, rules: &FillRules, anchors: &BTreeMap<Kiid, ZoneAnchors>, edit: &mut TeardropEdit) {
    let reach = if edit.copper.is_empty() && edit.obstacles.is_empty() { 0 } else { max_clearance(board, rules) };
    if !edit.obstacles.is_empty() || (rules.design.teardrop_t_junction.enabled && !edit.junctions.is_empty()) {
        let index = TrackIndex::build(board);
        invalidate_near_obstacles(board, &index, rules.design, edit, reach);
        if rules.design.teardrop_t_junction.enabled {
            invalidate_incident_tracks(board, &index, edit);
        }
    }
    let mut masks = Vec::new();
    let mut copper_teardrops = Vec::new();
    for (index, zone) in board.zones.iter().enumerate() {
        if !zone.is_teardrop_area() {
            continue;
        }
        if zone.is_on_copper_layer() { copper_teardrops.push(index) } else { masks.push(index) }
    }
    let mut dirty_by_layer: BTreeMap<PcbLayerId, Vec<(Box2I, i32)>> = BTreeMap::new();
    for item in &edit.copper {
        for layer in &item.layers {
            dirty_by_layer.entry(*layer).or_default().push((item.bbox, item.net));
        }
    }
    let foreign_neighbour_moved = |zone: &Zone| {
        let Some(items) = dirty_by_layer.get(&zone.first_layer()) else { return false };
        let mut around = zone_outline_poly_set(zone).bbox(0);
        around.inflate_by(reach);
        items.iter().any(|(bbox, net)| !(zone.net > 0 && *net == zone.net) && around.intersects(bbox))
    };
    for &index in &copper_teardrops {
        let zone = &board.zones[index];
        if !foreign_neighbour_moved(zone) {
            continue;
        }
        if let Some(found) = anchors.get(&zone.uuid) {
            edit.pads_and_vias.extend(found.pads.iter().chain(&found.vias));
            edit.tracks.extend(found.tracks.iter());
        }
    }
    let mut deleted: BTreeSet<usize> = BTreeSet::new();
    let mut surviving: BTreeMap<PcbLayerId, Vec<usize>> = BTreeMap::new();
    let mut mask_survives: HashMap<Kiid, bool> = HashMap::new();
    for &index in &copper_teardrops {
        let zone = &board.zones[index];
        let stale = anchors.get(&zone.uuid).is_some_and(|found| {
            found.pads.iter().chain(&found.vias).any(|id| edit.pads_and_vias.contains(id)) || found.tracks.iter().any(|id| edit.tracks.contains(id))
        });
        mask_survives.insert(mask_uuid_for(zone.uuid), !stale);
        if stale {
            deleted.insert(index);
        } else {
            surviving.entry(zone.first_layer()).or_default().push(index);
        }
    }
    for &index in &masks {
        let mask = &board.zones[index];
        let covers = match mask_survives.get(&mask.uuid) {
            Some(&survives) => survives,
            None => {
                let copper_layer = if mask.first_layer() == F_MASK { F_CU } else { B_CU };
                let mask_box = zone_outline_poly_set(mask).bbox(0);
                surviving.get(&copper_layer).is_some_and(|zones| {
                    zones.iter().any(|&copper| {
                        let copper_box = zone_outline_poly_set(&board.zones[copper]).bbox(0);
                        mask_box.contains(copper_box.center()) && copper_box.contains(mask_box.center())
                    })
                })
            }
        };
        if !covers {
            deleted.insert(index);
        }
    }
    let mut index = 0;
    board.zones.retain(|_| {
        index += 1;
        !deleted.contains(&(index - 1))
    });
}

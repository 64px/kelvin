// Port of KiCad 10.0.8 pcbnew/teardrop/teardrop.cpp (TEARDROP_MANAGER::RemoveTeardrops and the dirty lists of UpdateTeardrops).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::geom::box2::Box2I;
use crate::geom::rtree::RTree;
use crate::kiid::Kiid;

use super::super::board::Board;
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
use super::super::zone_fill::{expr_board, validate_rules, FillRules};
use super::{mask_uuid_for, rebuild};

#[derive(Debug, Clone, Default)]
pub struct TeardropEdit {
    pub regions: Vec<Box2I>,
}

impl TeardropEdit {
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }
}

#[derive(Debug, Default)]
pub(super) struct Dirty {
    pub tracks: BTreeSet<Kiid>,
    pub pads_and_vias: BTreeSet<Kiid>,
}

struct Generator {
    bbox: Box2I,
    id: Kiid,
    is_track: bool,
}

fn generators(board: &Board) -> Vec<Generator> {
    let max_error = board.design.max_error;
    let mut found: Vec<Generator> = board
        .tracks
        .iter()
        .map(|track| match track {
            BoardTrack::Track(track) => Generator { bbox: track.bounding_box(board), id: track.uuid, is_track: true },
            BoardTrack::Via(via) => Generator { bbox: via.bounding_box(), id: via.uuid, is_track: false },
        })
        .collect();
    for pad in board.footprints.iter().flat_map(|footprint| &footprint.pads) {
        found.push(Generator { bbox: pad_bbox(pad, max_error), id: pad.uuid, is_track: false });
    }
    found
}

fn tree_of(boxes: impl IntoIterator<Item = Box2I>) -> RTree<u32, i32> {
    let mut tree = RTree::new();
    for (slot, bbox) in boxes.into_iter().enumerate() {
        tree.insert([bbox.x(), bbox.y()], [bbox.right(), bbox.bottom()], slot as u32);
    }
    tree
}

fn meets(tree: &RTree<u32, i32>, bbox: &Box2I) -> bool {
    let mut found = false;
    tree.search([bbox.x(), bbox.y()], [bbox.right(), bbox.bottom()], |_| {
        found = true;
        false
    });
    found
}

fn mark(dirty: &mut Dirty, generator: &Generator) {
    if generator.is_track { dirty.tracks.insert(generator.id) } else { dirty.pads_and_vias.insert(generator.id) };
}

pub fn update_teardrops_after_edit(board: &mut Board, rules: &FillRules, edit: TeardropEdit) -> Result<(), RulesError> {
    validate_rules(board, rules)?;
    if board.legacy_teardrops {
        return Ok(());
    }
    if !edit.regions.is_empty() {
        let reach = teardrop_reach(board, rules.design);
        match reach {
            Some(reach) => rebuild_regions(board, rules, &edit, reach),
            None => {
                board.zones.retain(|zone| !zone.is_teardrop_area());
                rebuild(board, rules, None);
            }
        }
    }
    Ok(())
}

fn rebuild_regions(board: &mut Board, rules: &FillRules, edit: &TeardropEdit, reach: i32) {
    let slack = max_clearance_of(board, rules).saturating_add(mm_to_iu(0.01));
    let removal = tree_of(edit.regions.iter().map(|region| region.inflated_by(slack)));
    let regeneration = tree_of(edit.regions.iter().map(|region| region.inflated_by(slack.saturating_add(reach))));
    let all = generators(board);
    let mut dirty = Dirty::default();
    for generator in &all {
        if meets(&regeneration, &generator.bbox) {
            mark(&mut dirty, generator);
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
    let boxes: HashMap<usize, Box2I> = copper_teardrops.iter().map(|&index| (index, zone_outline_poly_set(&board.zones[index]).bbox(0))).collect();
    let mut stale: BTreeSet<usize> = copper_teardrops.iter().copied().filter(|index| meets(&removal, &boxes[index])).collect();
    let loaded: Vec<usize> = copper_teardrops.iter().copied().filter(|&index| board.zones[index].teardrop_key == Kiid::NIL).collect();
    if !loaded.is_empty() {
        let touch = mm_to_iu(0.01);
        let tree = tree_of(all.iter().map(|generator| generator.bbox));
        loop {
            let mut grew = false;
            for &index in &loaded {
                let around = boxes[&index].inflated_by(touch);
                let mut touching = Vec::new();
                tree.search([around.x(), around.y()], [around.right(), around.bottom()], |slot| {
                    touching.push(slot as usize);
                    true
                });
                let is_stale = stale.contains(&index);
                let touches_dirty = touching.iter().any(|&slot| {
                    let generator = &all[slot];
                    (generator.is_track && dirty.tracks.contains(&generator.id)) || (!generator.is_track && dirty.pads_and_vias.contains(&generator.id))
                });
                if is_stale || touches_dirty {
                    grew |= stale.insert(index);
                    for slot in touching {
                        let before = (dirty.tracks.len(), dirty.pads_and_vias.len());
                        mark(&mut dirty, &all[slot]);
                        grew |= before != (dirty.tracks.len(), dirty.pads_and_vias.len());
                    }
                }
            }
            if !grew {
                break;
            }
        }
    }
    let mut deleted: BTreeSet<usize> = BTreeSet::new();
    let mut surviving: BTreeMap<PcbLayerId, Vec<usize>> = BTreeMap::new();
    let mut mask_survives: HashMap<Kiid, bool> = HashMap::new();
    for &index in &copper_teardrops {
        let zone = &board.zones[index];
        let gone = stale.contains(&index);
        mask_survives.insert(mask_uuid_for(zone.uuid), !gone);
        if gone {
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
    if !dirty.tracks.is_empty() || !dirty.pads_and_vias.is_empty() {
        rebuild(board, rules, Some(&dirty));
    }
}

fn max_clearance_of(board: &mut Board, rules: &FillRules) -> i32 {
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


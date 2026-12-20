use std::collections::HashSet;
use std::sync::Arc;

use crate::ax::region::RuleReach;
use crate::geom::box2::Box2I;
use crate::kiid::Kiid;

use super::super::super::component_class::ComponentClassSettings;
use super::super::super::design_settings::BoardDesignSettings;
use super::super::super::expr::ExprBoard;
use super::super::super::expr::item::ItemId;
use super::super::code::DrcCode;
use super::super::engine::{DrcEngine, ERROR_LIMIT, EXTENDED_ERROR_LIMIT};
use super::super::registry::PROVIDERS;
use super::super::report::Violation;
use super::{Changes, Checked, EXACT_REACH, Noted, Renet, Source};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scope {
    Whole,
    Items,
    Tracks,
    Nets,
    Near,
}

const TRACK_CODES: [DrcCode; 4] = [DrcCode::DanglingTrack, DrcCode::DanglingVia, DrcCode::TrackOnPostMachinedLayer, DrcCode::TrackNotCenteredOnVia];

pub(super) fn scope(provider: u8) -> Scope {
    let Some(entry) = PROVIDERS.get(usize::from(provider)) else { return Scope::Whole };
    match entry.name {
        "annular_width" | "hole_size" | "via_diameter" | "track_width" | "track_segment_length" | "text_dims" | "text_mirroring" => Scope::Items,
        "connectivity" => Scope::Tracks,
        "connection_width" | "zone_connections" => Scope::Nets,
        "copper_clearance" | "edge_clearance" | "disallow" => Scope::Near,
        _ => Scope::Whole,
    }
}

fn narrowed(provider: u8, code: DrcCode) -> bool {
    match scope(provider) {
        Scope::Whole => false,
        Scope::Tracks => TRACK_CODES.contains(&code),
        Scope::Items | Scope::Nets | Scope::Near => true,
    }
}

pub(super) fn rules_are_local(source: &Source) -> bool {
    let mut reach = RuleReach::of(source.rules);
    reach.read(&ComponentClassSettings::load(source.project).custom_conditions());
    reach.local
}

pub(super) struct Plan {
    changed: HashSet<Kiid>,
    dirty: Vec<Box2I>,
    near_items: HashSet<Kiid>,
    near: Vec<Box2I>,
    tracks: HashSet<Kiid>,
    nets: HashSet<i32>,
}

fn meets(boxes: &[Box2I], bbox: &Box2I) -> bool {
    boxes.iter().any(|rect| rect.intersects(bbox))
}

impl Plan {
    pub(super) fn of(edit: &Changes, base: &Checked, expr: &ExprBoard, renetted: &[Renet], reach: i32) -> Plan {
        let reach = reach.max(base.reach);
        let renets = base.renetted.iter().chain(renetted);
        let mut changed = edit.items.clone();
        let mut boxes = edit.boxes.clone();
        let mut nets = edit.nets.clone();
        for renet in renets {
            changed.insert(renet.uuid);
            boxes.push(renet.bbox);
            nets.insert(renet.was);
            nets.insert(renet.now);
        }
        let dirty: Vec<Box2I> = boxes.iter().map(|bbox| bbox.inflated_by(EXACT_REACH)).collect();
        let near_items: HashSet<Kiid> = base.noted.iter().filter(|noted| scope(noted.violation.provider) == Scope::Near).flat_map(|noted| noted.violation.items.iter().copied()).collect();
        let mut near: Vec<Box2I> = dirty.iter().map(|bbox| bbox.inflated_by(reach)).collect();
        near.extend(near_items.iter().filter_map(|uuid| expr.item_by_uuid(uuid)).map(|item| expr.bounding_box(item).inflated_by(reach)));
        let board = expr.board;
        let mut tracks: HashSet<Kiid> = (0..board.tracks.len() as u32).map(ItemId::Track).filter(|&track| meets(&near, &expr.bounding_box(track))).map(|track| track.uuid(board)).collect();
        tracks.extend(changed.iter().copied());
        Plan { changed, dirty, near_items, near, tracks, nets }
    }

    pub(super) fn examined(&self) -> usize {
        self.tracks.len()
    }

    pub(super) fn apply(&self, checker: &mut DrcEngine) {
        checker.examine_items(Arc::new(self.changed.clone()));
        checker.examine_only(Arc::new(self.tracks.clone()));
        checker.examine_only_nets(Arc::new(self.nets.clone()));
        checker.examine_near(Arc::new(self.near.clone()));
    }

    fn affected(&self, violation: &Violation) -> bool {
        violation.items.iter().any(|uuid| self.changed.contains(uuid) || self.near_items.contains(uuid)) || self.dirty.iter().any(|bbox| bbox.contains(violation.position))
    }

    fn replaces(&self, noted: &Noted) -> bool {
        let violation = &noted.violation;
        let first = violation.items.first();
        match scope(violation.provider) {
            Scope::Whole => true,
            Scope::Items => first.is_some_and(|uuid| self.changed.contains(uuid)),
            Scope::Tracks => !TRACK_CODES.contains(&violation.code) || first.is_some_and(|uuid| self.tracks.contains(uuid)),
            Scope::Nets => noted.nets.iter().any(|net| self.nets.contains(net)) || violation.items.iter().any(|uuid| self.changed.contains(uuid)),
            Scope::Near => self.affected(violation),
        }
    }

    fn takes(&self, noted: &Noted) -> bool {
        scope(noted.violation.provider) != Scope::Near || self.affected(&noted.violation)
    }

    pub(super) fn merge(&self, old: &[Noted], fresh: Vec<Noted>) -> Vec<Noted> {
        let mut merged: Vec<Noted> = old.iter().filter(|noted| !self.replaces(noted)).map(Noted::clone).collect();
        merged.extend(fresh.into_iter().filter(|noted| self.takes(noted)));
        merged.sort_by_key(|noted| noted.violation.provider);
        merged
    }
}

fn limit(code: DrcCode) -> usize {
    if matches!(code, DrcCode::Clearance | DrcCode::UnconnectedItems) { EXTENDED_ERROR_LIMIT as usize } else { ERROR_LIMIT as usize }
}

pub(super) fn within_limits(merged: &[Noted], fresh_capped: &[DrcCode], design: &BoardDesignSettings, base: &Checked) -> bool {
    let declared = PROVIDERS.iter().enumerate().flat_map(|(index, entry)| entry.codes.iter().map(move |&code| (index as u8, code)));
    let seen = merged.iter().chain(&base.noted).map(|noted| (noted.violation.provider, noted.violation.code));
    let narrowed_codes: HashSet<DrcCode> = declared.chain(seen).filter(|&(provider, code)| narrowed(provider, code)).map(|(_, code)| code).collect();
    narrowed_codes.into_iter().filter(|&code| !design.ignore(code)).all(|code| {
        let count = merged.iter().filter(|noted| noted.violation.code == code).count();
        count < limit(code) && !fresh_capped.contains(&code) && !base.capped.contains(&code)
    })
}

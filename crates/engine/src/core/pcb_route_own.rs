use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::geom::V2;
use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::pcb::track::BoardTrack;
use crate::router::pns_kicad_iface::BoardChange;

use super::pcb_route_field::Own;
use super::pcb_route_limits::{apart, replaced, written};

pub(super) struct OwnEnds {
    gap: i32,
    ends: [V2; 2],
    near: f64,
}

impl OwnEnds {
    pub(super) fn of(board: &Board, kept: &[BoardChange], net: i32, ends: [V2; 2], gap: i32, width: i32, floor: i64) -> Option<OwnEnds> {
        let gone: HashSet<Kiid> = kept.iter().filter_map(replaced).collect();
        let widest = board
            .tracks
            .iter()
            .filter(|track| !gone.contains(&track.uuid()))
            .chain(kept.iter().filter_map(written))
            .filter(|track| track.net() == net)
            .map(|track| match track {
                BoardTrack::Track(track) => track.width,
                BoardTrack::Via(via) => via.width(via.top_layer()),
            })
            .max()?;
        let near = floor.max(i64::from(gap + width / 2 + widest / 2)) as f64;
        Some(OwnEnds { gap, ends, near })
    }

    pub(super) fn free(&self, at: V2) -> bool {
        self.ends.iter().any(|&end| apart(at, end) <= self.near)
    }

    pub(super) fn probe<'r>(&self, free: &'r dyn Fn(V2) -> bool) -> Own<'r> {
        let mut hasher = DefaultHasher::new();
        self.ends.hash(&mut hasher);
        Own { gap: self.gap, free, ends: hasher.finish() }
    }
}

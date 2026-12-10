use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::geom::V2;
use crate::geom::seg::Seg;
use crate::geom::shape_arc::ShapeArc;
use crate::kiid::Kiid;
use crate::pcb::board::Board;
use crate::pcb::layer::PcbLayerId;
use crate::pcb::track::BoardTrack;
use crate::router::pns_kicad_iface::BoardChange;

use super::pcb_route_auto::Connection;
use super::pcb_route_connect::END_TRIM;
use super::pcb_route_limits::{apart, replaced, written};
use super::pcb_route_field::Own;

pub(super) fn variant_crosses_own(changes: &[BoardChange], board: &Board, kept: &[BoardChange], connection: &Connection, gap: i32) -> bool {
    let width = changes.iter().filter_map(written).filter_map(|track| match track {
        BoardTrack::Track(track) => Some(track.width),
        BoardTrack::Via(_) => None,
    });
    let own = OwnEnds::of(board, kept, connection.net, [connection.from, connection.to], gap, width.max().unwrap_or(0), END_TRIM);
    own.is_some_and(|own| crosses_own(changes, board, kept, connection.net, &|at| own.free(at)))
}

const ARC_ERROR: i32 = 5_000;
pub(super) const CROSSES_OWN: &str = "the route would cross its own net";

pub(super) struct OwnEnds {
    gap: i32,
    ends: [V2; 2],
    near: f64,
}

impl OwnEnds {
    pub(super) fn of(board: &Board, kept: &[BoardChange], net: i32, ends: [V2; 2], gap: i32, width: i32, floor: i64) -> Option<OwnEnds> {
        let widest = existing(board, kept)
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

fn existing<'a>(board: &'a Board, kept: &'a [BoardChange]) -> impl Iterator<Item = &'a BoardTrack> {
    let gone: HashSet<Kiid> = kept.iter().filter_map(replaced).collect();
    board.tracks.iter().filter(move |track| !gone.contains(&track.uuid())).chain(kept.iter().filter_map(written))
}

fn legs(track: &BoardTrack) -> Vec<(PcbLayerId, Seg)> {
    match track {
        BoardTrack::Track(track) => match track.mid {
            None => vec![(track.layer, Seg::new(track.start, track.end))],
            Some(mid) => {
                let line = ShapeArc::new(track.start, mid, track.end, track.width).convert_to_polyline(ARC_ERROR, None);
                (0..line.segment_count()).map(|index| (track.layer, Seg::new(line.cpoint(index), line.cpoint(index + 1)))).collect()
            }
        },
        BoardTrack::Via(_) => Vec::new(),
    }
}

pub(super) fn crosses_own(changes: &[BoardChange], board: &Board, kept: &[BoardChange], net: i32, free: &dyn Fn(V2) -> bool) -> bool {
    let laid: Vec<(PcbLayerId, Seg)> = changes.iter().filter_map(written).filter(|track| track.net() == net).flat_map(legs).collect();
    let others: Vec<&BoardTrack> = existing(board, kept).filter(|track| track.net() == net).collect();
    let met: Vec<(PcbLayerId, Seg)> = others.iter().flat_map(|track| legs(track)).collect();
    laid.iter().enumerate().any(|(index, &(layer, leg))| {
        let crosses = |&(other_layer, other): &(PcbLayerId, Seg)| {
            let through = leg.side(other.a) * leg.side(other.b) < 0 && other.side(leg.a) * other.side(leg.b) < 0;
            other_layer == layer && through && leg.intersect(&other, false, false).is_some_and(|at| !free(at))
        };
        met.iter().any(crosses)
            || laid[index + 1..].iter().any(crosses)
            || others.iter().any(|track| match track {
                BoardTrack::Via(via) => leg.a != via.pos && leg.b != via.pos && leg.squared_distance(via.pos) < i64::from(via.width(via.top_layer()) / 2).pow(2) && !free(via.pos),
                BoardTrack::Track(_) => false,
            })
    })
}

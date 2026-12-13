use std::collections::{BTreeSet, HashSet};

use super::CommandError;
use super::args::Args;
use super::pcb_route_auto::{Plan, RoutedNet};
use crate::geom::{V2, box2::Box2I};
use crate::pcb::{board::Board, item_bbox::track_bbox, track::BoardTrack, units::mm_to_iu};
use crate::router::pns_kicad_iface::BoardChange;

#[derive(Clone, Default)]
pub(super) struct Protect {
    keep_nets: BTreeSet<i32>,
    keep: Vec<Box2I>,
    unlock_nets: BTreeSet<i32>,
    unlock: Vec<Box2I>,
    shove: bool,
}

fn regions(args: &Args, key: &str) -> Result<Vec<Box2I>, CommandError> {
    let Some(value) = args.opt_json(key) else { return Ok(Vec::new()) };
    let invalid = || CommandError::argument(key, "expected a list of [x1, y1, x2, y2] boxes in millimetres within board coordinates".into());
    value.as_array().ok_or_else(invalid)?.iter().map(|row|region(row,key)).collect()
}

pub(super) fn region(row:&serde_json::Value,key:&str)->Result<Box2I,CommandError>{
    let invalid=||CommandError::argument(key,"expected [x1,y1,x2,y2] in millimetres within board coordinates".into());
        let [x1,y1,x2,y2] = row.as_array().ok_or_else(invalid)?.as_slice() else { return Err(invalid()) };
        let coord = |v: &serde_json::Value| v.as_f64().filter(|n| (n * 1e6).abs() <= i32::MAX as f64).map(mm_to_iu).ok_or_else(invalid);
        let mut bbox = Box2I::default();
        bbox.set_origin(V2::new(coord(x1)?, coord(y1)?));
        bbox.set_end(V2::new(coord(x2)?, coord(y2)?));
        bbox.normalize();
        Ok(bbox)

}

pub(super) fn nets(board: &Board, args: &Args, key: &str) -> Result<BTreeSet<i32>, CommandError> {
    args.opt_texts(key).unwrap_or_default().iter().map(|name| {
        board.find_net_by_name(name).ok_or_else(|| CommandError::argument(key, format!("the board has no net {name:?}")))
    }).collect()
}

impl Protect {
    pub(super) fn read(board: &Board, args: &Args) -> Result<Self, CommandError> {
        let mut mask = Self::default();
        if args.declares("keep_nets") {
            mask.keep_nets = nets(board, args, "keep_nets")?;
            mask.keep = regions(args, "keep_regions_mm")?;
        }
        if args.declares("unlock_nets") {
            mask.unlock_nets = nets(board, args, "unlock_nets")?;
            mask.unlock = regions(args, "unlock_regions_mm")?;
        }
        mask.shove = args.declares("shove") && args.bool("shove");
        Ok(mask)
    }

    pub(super) fn shove_mode(&self) -> bool {
        self.shove || !self.unlock_nets.is_empty() || !self.unlock.is_empty()
    }

    pub(super) fn selects(&self, board: &Board, entry: &RoutedNet) -> bool {
        if self.keep_nets.contains(&entry.net) {
            return true;
        }
        if self.keep.is_empty() {
            return false;
        }
        self.keep.iter().any(|region| entry.inside(board, region))
    }

    pub(super) fn kept(&self, board: &Board, item: &BoardTrack) -> bool {
        let locked = match item {
            BoardTrack::Track(track) => track.locked,
            BoardTrack::Via(via) => via.locked,
        };
        locked || self.keep_nets.contains(&item.net()) || Self::meets(board,item,&self.keep)
    }

    fn meets(board: &Board, item: &BoardTrack, regions: &[Box2I]) -> bool {
        if regions.is_empty() { return false; }
        let bbox = track_bbox(board,item);
        regions.iter().any(|region| region.intersects(&bbox))
    }

    fn movable(&self, board: &Board, item: &BoardTrack) -> bool {
        !self.kept(board,item) && (self.shove || self.unlock_nets.contains(&item.net()) || Self::meets(board,item,&self.unlock))
    }
}

impl Plan {
    pub(super) fn movable(&self, board: &Board, item: &BoardTrack) -> bool {
        self.protect.movable(board, item) && self.repair.as_ref().is_none_or(|scope| scope.region.contains_box(&track_bbox(board,item))) && !self.net_intent(item.net()).is_some_and(|intent| intent.protect || intent.skip)
    }

    pub(super) fn world_board(&self, base: &Board) -> Board {
        let mut board = base.clone();
        for item in board.tracks.iter_mut() {
            if !self.movable(base, item) {
                match item {
                    BoardTrack::Track(track) => track.locked = true,
                    BoardTrack::Via(via) => via.locked = true,
                }
            }
        }
        board
    }
}

impl RoutedNet {
    pub fn inside(&self, board: &Board, region: &Box2I) -> bool {
        let mut seen = HashSet::new();
        let mut bounds = Box2I::default();
        let mut any = false;
        for change in self.changes.iter().rev() {
            match change {
                BoardChange::Remove(id) => {
                    seen.insert(*id);
                }
                BoardChange::Add { item, .. } | BoardChange::Modify(item) => {
                    if seen.insert(item.uuid()) {
                        bounds.merge(&track_bbox(board, item));
                        any = true;
                    }
                }
                BoardChange::MoveFootprint { .. } => return false,
            }
        }
        any && {
            region.left() <= bounds.left() && region.top() <= bounds.top() && region.right() >= bounds.right() && region.bottom() >= bounds.bottom()
        }
    }
}

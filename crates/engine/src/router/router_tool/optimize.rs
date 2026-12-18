// Port of Backplane_KiCad pcbnew/router/optimize_tracks_board.cpp (OptimizeTracksOnBoard, PR 50) on the router world of pcbnew/router/pns_router.cpp, with the loop removal of PNS::LINE_PLACER::removeLoops.

use std::collections::{BTreeSet, HashMap};

use crate::geom::V2;
use crate::kiid::Kiid;
use crate::router::pns_item::{ItemId, ItemRef, NetHandle, ANY_T, ARC_T, SEGMENT_T};
use crate::router::pns_line::Line;
use crate::router::pns_link_holder::LinkHolder;
use crate::router::pns_node::World;
use crate::router::pns_optimizer::{Optimizer, FANOUT_CLEANUP, MERGE_COLINEAR, MERGE_OBTUSE, MERGE_SEGMENTS, SMART_PADS};
use crate::router::pns_router::commit_routing;
use crate::geom::direction45::CornerMode;

use super::RouterTool;

const FULL_PASSES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptimizeEffort {
    Low,
    Medium,
    Full,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OptimizeOptions {
    pub effort: OptimizeEffort,
    pub remove_loops: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptimizeReport {
    pub considered: usize,
    pub optimized: usize,
    pub skipped_diff_pair: usize,
    pub skipped_arcs: usize,
    pub skipped_locked: usize,
    pub loops_removed: usize,
}

fn flags(effort: OptimizeEffort, corner_mode: CornerMode) -> i32 {
    let mut flags = MERGE_SEGMENTS | MERGE_COLINEAR;
    if effort != OptimizeEffort::Low {
        flags |= MERGE_OBTUSE | FANOUT_CLEANUP;
        if matches!(corner_mode, CornerMode::Mitered45 | CornerMode::Rounded45) {
            flags |= SMART_PADS;
        }
    }
    flags
}

fn parent_uuid(world: &World<'_>, id: ItemId) -> Option<Kiid> {
    world.try_item(id).and_then(|item| item.parent()).map(|parent| parent.uuid)
}

fn loop_lines(world: &World<'_>, line: &Line) -> Vec<Vec<ItemId>> {
    let (a, b) = world.find_line_ends(World::ROOT, line);
    if a.tag == b.tag {
        return Vec::new();
    }
    let mut lines = Vec::new();
    world.find_lines_between_joints(World::ROOT, &a, &b, &mut lines);
    lines
        .into_iter()
        .filter(|other| !other.links.iter().any(|link| line.links.contains(link)) && other.segment_count() > 0 && !other.has_locked_segments(world))
        .map(|other| other.links)
        .collect()
}

impl RouterTool {
    pub fn optimize_tracks(&mut self, tracks: &[Kiid], options: OptimizeOptions) -> OptimizeReport {
        self.with(|_, router, _| {
            let corner_mode = router.settings().get_corner_mode();
            let flags = flags(options.effort, corner_mode);
            let passes = if options.effort == OptimizeEffort::Full { FULL_PASSES } else { 1 };
            let resolver = router.get_rule_resolver();
            let world = router.get_world_mut();
            let wanted: BTreeSet<Kiid> = tracks.iter().copied().collect();
            let by_uuid: HashMap<Kiid, ItemId> = world
                .index_items(World::ROOT)
                .filter(|id| world.item(*id).of_kind(SEGMENT_T | ARC_T))
                .filter_map(|id| parent_uuid(world, id).filter(|uuid| wanted.contains(uuid)).map(|uuid| (uuid, id)))
                .collect();
            let mut seen: BTreeSet<Kiid> = BTreeSet::new();
            let mut report = OptimizeReport::default();

            for uuid in tracks {
                let Some(&id) = by_uuid.get(uuid) else { continue };
                if seen.contains(uuid) || parent_uuid(world, id) != Some(*uuid) {
                    continue;
                }
                let line = world.assemble_line(World::ROOT, id);
                seen.extend(line.links.iter().filter_map(|link| parent_uuid(world, *link)));
                seen.insert(*uuid);
                report.considered += 1;

                let net: NetHandle = world.item(id).net();
                if resolver.is_some_and(|resolver| resolver.dp_coupled_net(net) != NetHandle::NULL) {
                    report.skipped_diff_pair += 1;
                    continue;
                }
                if line.has_locked_segments(world) {
                    report.skipped_locked += 1;
                    continue;
                }
                if line.arc_count() > 0 {
                    report.skipped_arcs += 1;
                    continue;
                }

                let loops = if options.remove_loops { loop_lines(world, &line) } else { Vec::new() };
                let node = world.branch(World::ROOT);
                let mut original = line.clone();
                world.remove_line(node, &mut original);

                let mut best = line.clone();
                best.clear_links();
                let mut improved = false;
                for _ in 0..passes {
                    let mut next = best.clone();
                    if !Optimizer::optimize_line(&mut next, flags, world, node, corner_mode, V2::ZERO) || next.compare_geometry(&best) {
                        break;
                    }
                    best = next;
                    improved = true;
                }
                if improved && world.check_colliding(node, ItemRef::from(&best), ANY_T).is_some() {
                    improved = false;
                }
                let node = if improved {
                    world.add_line(node, &mut best, false);
                    report.optimized += 1;
                    node
                } else if loops.is_empty() {
                    world.delete_node(node);
                    continue;
                } else {
                    world.delete_node(node);
                    world.branch(World::ROOT)
                };
                for links in &loops {
                    links.iter().for_each(|link| world.remove(node, *link));
                }
                report.loops_removed += loops.len();
                commit_routing(world, node);
            }
            report
        })
    }
}

// Port of Backplane_KiCad pcbnew/teardrop/teardrop_tjunction.cpp (pull request 47, bp.13.7; not in KiCad 10.0.8).

use std::collections::BTreeSet;

use crate::geom::seg::Seg;
use crate::geom::util::ki_round;
use crate::geom::{V2, V2D};
use crate::kiid::Kiid;

use super::super::board::Board;
use super::super::expr::item::ItemId;
use super::super::padstack::Teardrop;
use super::super::units::mm_to_iu;
use super::super::zone::TeardropType;
use super::{teardrop_uuid, track_at, TeardropManager};
use crate::pcb::track::BoardTrack;

const MIN_SIN_ANGLE: f64 = 0.42;
const IN_LINE_COS: f64 = -0.9;
const MIN_FILLET_SCALE: f64 = 0.25;
const BISECTIONS: i32 = 5;

fn unit(vector: V2D) -> V2D {
    let length = vector.euclidean_norm();
    if length > 0.0 { vector / length } else { V2D::new(0.0, 0.0) }
}

fn to_int(point: V2D) -> V2 {
    V2::new(ki_round(point.x), ki_round(point.y))
}

#[derive(Clone, Copy)]
struct Arm {
    track: u32,
    dir: V2D,
    reach: i32,
}

#[derive(Clone, Copy)]
pub(super) struct Corner {
    pub junction: V2,
    pub stem_dir: V2D,
    pub cross_dir: V2D,
    pub stem_half_width: i32,
    pub cross_half_width: i32,
    pub stem_reach: i32,
    pub cross_reach: i32,
}

pub(super) fn compute_t_junction_fillet(params: &Teardrop, corner: &Corner, scale: f64, max_error: i32) -> Option<Vec<V2>> {
    let s = unit(corner.stem_dir);
    let c = unit(corner.cross_dir);
    let sin_angle = s.cross(c).abs();
    if sin_angle < MIN_SIN_ANGLE || corner.stem_half_width <= 0 || corner.cross_half_width <= 0 {
        return None;
    }
    let ns = unit(c - s * c.dot(s));
    let nc = unit(s - c * s.dot(c));
    let hs = f64::from(corner.stem_half_width);
    let hc = f64::from(corner.cross_half_width);
    let p = V2D::from(corner.junction);
    let rhs = nc * hc - ns * hs;
    let neg_c = c * -1.0;
    let det = s.cross(neg_c);
    if det.abs() < 1e-9 {
        return None;
    }
    let t = rhs.cross(neg_c) / det;
    let u = s.cross(rhs) / det;
    if t <= 0.0 || u <= 0.0 {
        return None;
    }
    let q = p + ns * hs + s * t;
    let w = 2.0 * hc;
    let mut length = w * params.best_length_ratio;
    let mut span = w * params.best_width_ratio;
    if params.max_len > 0 {
        length = length.min(f64::from(params.max_len));
    }
    if params.max_width > 0 {
        span = span.min(f64::from(params.max_width));
    }
    let mut along_stem = length * scale;
    let mut along_cross = (span / 2.0 - u) * scale;
    along_stem = along_stem.min(f64::from(corner.stem_reach) - t - hs);
    along_cross = along_cross.min(f64::from(corner.cross_reach) - u - hc);
    let smallest = (0.1 * hs).max(f64::from(mm_to_iu(0.01)));
    if along_stem < smallest || along_cross < smallest {
        return None;
    }
    let a = q + s * along_stem;
    let b = q + c * along_cross;
    let mut points = vec![to_int(p), to_int(p + s * (t + along_stem)), to_int(a)];
    if params.curved_edges {
        let chord = (b - a).euclidean_norm();
        let segments = ((chord / f64::from(max_error.max(1))).sqrt().ceil() as i32).clamp(4, 32);
        for ii in 1..segments {
            let k = f64::from(ii) / f64::from(segments);
            points.push(to_int(a * ((1.0 - k) * (1.0 - k)) + q * (2.0 * k * (1.0 - k)) + b * (k * k)));
        }
    }
    points.push(to_int(b));
    points.push(to_int(p + c * (u + along_cross)));
    Some(points)
}

impl TeardropManager<'_> {
    pub(super) fn add_teardrops_on_t_junctions(&mut self, board: &mut Board, dirty_tracks: Option<&BTreeSet<Kiid>>) {
        let params = self.rules.design.teardrop_t_junction;
        if !params.enabled {
            return;
        }
        let changed = |track: &crate::pcb::track::Track| dirty_tracks.is_none_or(|dirty| dirty.contains(&track.uuid));
        let groups: Vec<Vec<u32>> = self.track_lookup_list.values().cloned().collect();
        for group in groups {
            if group.len() < 2 {
                continue;
            }
            let mut straight: Vec<u32> = group
                .into_iter()
                .filter(|&index| matches!(&board.tracks[index as usize], BoardTrack::Track(track) if track.mid.is_none() && track.start != track.end))
                .collect();
            straight.sort_by_key(|&index| track_at(board, index).uuid);
            for &stem_index in &straight {
                let stem = track_at(board, stem_index).clone();
                for (end, far_end) in [(stem.start, stem.end), (stem.end, stem.start)] {
                    if self.pad_or_via_at(board, stem_index, end) {
                        continue;
                    }
                    let stem_axis = Seg::new(far_end, end);
                    let mut arms: Vec<Arm> = Vec::new();
                    let mut junction = end;
                    let mut through = false;
                    for &other_index in &straight {
                        if other_index == stem_index {
                            continue;
                        }
                        let other = track_at(board, other_index);
                        let axis = Seg::new(other.start, other.end);
                        let length = ki_round(other.start.distance(other.end));
                        if (other.start - end).euclidean_norm() <= self.tolerance {
                            arms.push(Arm { track: other_index, dir: unit(V2D::from(other.end - other.start)), reach: length });
                        } else if (other.end - end).euclidean_norm() <= self.tolerance {
                            arms.push(Arm { track: other_index, dir: unit(V2D::from(other.start - other.end)), reach: length });
                        } else if axis.distance(end) <= other.width / 2 {
                            let Some(meet) = stem_axis.intersect_lines(&axis) else { continue };
                            if axis.distance(meet) > self.tolerance || (meet - end).euclidean_norm() > other.width / 2 + self.tolerance {
                                continue;
                            }
                            let to_start = ki_round(meet.distance(other.start));
                            let to_end = ki_round(meet.distance(other.end));
                            if to_start.min(to_end) <= other.width / 2 {
                                continue;
                            }
                            arms.push(Arm { track: other_index, dir: unit(V2D::from(other.start - meet)), reach: to_start });
                            arms.push(Arm { track: other_index, dir: unit(V2D::from(other.end - meet)), reach: to_end });
                            junction = meet;
                            through = true;
                            break;
                        }
                    }
                    if arms.len() < 2 {
                        continue;
                    }
                    let (mut best_a, mut best_b, mut best_cos) = (0, 0, 1.0);
                    for ii in 0..arms.len() {
                        for jj in ii + 1..arms.len() {
                            let cos_ab = arms[ii].dir.dot(arms[jj].dir);
                            if cos_ab < best_cos {
                                best_cos = cos_ab;
                                best_a = ii;
                                best_b = jj;
                            }
                        }
                    }
                    if best_cos > IN_LINE_COS {
                        continue;
                    }
                    let stem_dir = unit(V2D::from(far_end - junction));
                    if stem_dir.cross(arms[best_a].dir).abs() < MIN_SIN_ANGLE || stem_dir.cross(arms[best_b].dir).abs() < MIN_SIN_ANGLE {
                        continue;
                    }
                    if !changed(&stem) && !changed(track_at(board, arms[best_a].track)) && !changed(track_at(board, arms[best_b].track)) {
                        continue;
                    }
                    for side in [best_a, best_b] {
                        let arm = arms[side];
                        let cross_track = track_at(board, arm.track).clone();
                        if f64::from(stem.width) > f64::from(cross_track.width) * params.filter_ratio.max(0.1) {
                            continue;
                        }
                        let corner = Corner {
                            junction,
                            stem_dir,
                            cross_dir: arm.dir,
                            stem_half_width: stem.width / 2,
                            cross_half_width: cross_track.width / 2,
                            stem_reach: ki_round(far_end.distance(junction)),
                            cross_reach: arm.reach,
                        };
                        let slot = if through && side == best_a { 2 } else if through { 3 } else { 2 };
                        let uuid = teardrop_uuid(&stem, cross_track.uuid, slot);
                        let exempt = [ItemId::Track(stem_index), ItemId::Track(arms[best_a].track), ItemId::Track(arms[best_b].track)];
                        if let Some(points) = self.fit_t_junction_fillet(board, &params, &corner, stem_index, &exempt) {
                            self.create_and_add_teardrop_with_mask(board, TeardropType::TrackEnd, &points, stem_index, uuid);
                        }
                    }
                }
            }
        }
    }

    fn fit_t_junction_fillet(&mut self, board: &Board, params: &Teardrop, corner: &Corner, stem: u32, exempt: &[ItemId]) -> Option<Vec<V2>> {
        let max_error = self.max_error;
        let expr = self.expr(board);
        let mut fits = |manager: &mut Self, scale: f64| -> Option<Vec<V2>> {
            let points = compute_t_junction_fillet(params, corner, scale, max_error)?;
            let anchors = || exempt.iter().map(|&item| expr.effective_shape(item, track_at(board, stem).layer)).collect();
            (!manager.collides_exempt(&expr, &points, stem, exempt, anchors)).then_some(points)
        };
        let fitted = if let Some(full) = fits(self, 1.0) {
            Some(full)
        } else if let Some(smallest) = fits(self, MIN_FILLET_SCALE) {
            let (mut lo, mut hi) = (MIN_FILLET_SCALE, 1.0);
            let mut fitted = smallest;
            for _ in 0..BISECTIONS {
                let mid = (lo + hi) / 2.0;
                match fits(self, mid) {
                    Some(points) => {
                        lo = mid;
                        fitted = points;
                    }
                    None => hi = mid,
                }
            }
            Some(fitted)
        } else {
            None
        };
        self.put_back(expr);
        fitted.filter(|points| points.len() >= 3)
    }
}

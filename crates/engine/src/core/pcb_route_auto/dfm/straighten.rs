use crate::core::pcb_route_limits::apart;
use crate::geom::{V2, seg::Seg};
use crate::pcb::board::Board;
use crate::pcb::footprint_courtyard::courtyard;
use crate::pcb::layer::{B_CRTYD, F_CRTYD};

fn length(points: &[V2]) -> f64 {
    points.windows(2).map(|p| apart(p[0], p[1])).sum()
}

fn bend_count(points: &[V2]) -> usize {
    points
        .windows(3)
        .filter(|p| {
            let a = p[0] - p[1];
            let b = p[2] - p[1];
            let angle = (a.cross(b) as f64).atan2(a.dot(b) as f64).abs().to_degrees();
            angle > 0.5 && angle < 179.5
        })
        .count()
}

fn crossing(board: &Board, net: i32, points: &[V2]) -> f64 {
    let mut total = 0.0;
    for pair in points.windows(2) {
        let seg = Seg::new(pair[0], pair[1]);
        let delta = seg.b - seg.a;
        let angle = f64::from(delta.y).atan2(f64::from(delta.x)).to_degrees();
        if board.footprints.iter().any(|f| {
            let off = (angle - f.orient.degrees()).rem_euclid(45.0);
            (!f.pads.iter().any(|p| p.net == net) || (off > 0.5 && off < 44.5))
                && [F_CRTYD, B_CRTYD].into_iter().any(|layer| courtyard(f, layer).collide_seg(&seg, 0, None, None))
        }) {
            total += apart(seg.a, seg.b);
        }
    }
    total
}

fn miter(points: &[V2]) -> Vec<V2> {
    let mut result = vec![points[0]];
    for triple in points.windows(3) {
        let a = triple[0] - triple[1];
        let b = triple[2] - triple[1];
        let radius = 1_500_000.min(a.euclidean_norm().min(b.euclidean_norm()) / 2);
        let offset = |v: V2| V2::new(v.x.signum() * radius, v.y.signum() * radius);
        result.extend([triple[1] + offset(a), triple[1] + offset(b)]);
    }
    result.push(*points.last().unwrap());
    result.dedup();
    result
}

pub(super) fn candidates(board: &Board, net: i32, path: &[V2]) -> Vec<Vec<V2>> {
    let a = path[0];
    let b = *path.last().unwrap();
    if a == b || path.len() < 3 {
        return Vec::new();
    }
    let mut bends = Vec::new();
    if a.x == b.x || a.y == b.y {
        bends.push(vec![a, b]);
    } else {
        bends.push(miter(&[a, V2::new(b.x, a.y), b]));
        bends.push(miter(&[a, V2::new(a.x, b.y), b]));
        if path.windows(2).any(|p| p[0].x != p[1].x && p[0].y != p[1].y && apart(p[0], p[1]) > 5e6) {
            let mid = a.x + (b.x - a.x) / 2;
            bends.push(miter(&[a, V2::new(mid, a.y), V2::new(mid, b.y), b]));
        }
    }
    let max = length(path) * 1.05;
    let original = bend_count(path);
    let mut before = None;
    bends.retain(|p| {
        let count = bend_count(p);
        p != path
            && count <= original + 1
            && length(p) <= max
            && (count < original || *before.get_or_insert_with(|| crossing(board, net, path)) > crossing(board, net, p))
    });
    bends
}

use crate::geom::V2;

fn acute(u: V2, v: V2) -> bool {
    (u.dot(v) as f64) > 89_f64.to_radians().cos() * f64::from(u.euclidean_norm()) * f64::from(v.euclidean_norm())
}

pub(super) fn bevel(path: &[V2]) -> Option<Vec<V2>> {
    let mut points = vec![path[0]];
    for triple in path.windows(3) {
        let corner = triple[1];
        let u = triple[0] - corner;
        let v = triple[2] - corner;
        if acute(u, v) {
            let radius = 500_000.min(u.euclidean_norm().min(v.euclidean_norm()) / 2);
            points.extend([corner + u.resize(radius), corner + v.resize(radius)]);
        } else {
            points.push(corner);
        }
    }
    points.push(*path.last()?);
    points.dedup();
    (points != path && points.windows(3).all(|p| !acute(p[0] - p[1], p[2] - p[1]))).then_some(points)
}

pub(super) fn centre_entry(board: &crate::pcb::board::Board, track: &crate::pcb::track::Track, path: &[V2]) -> Option<Vec<V2>> {
    use crate::pcb::padstack::PadShape;
    use crate::pcb::trigo::rotate_point;

    let mut result = path.to_vec();
    for _ in 0..2 {
        let at = result[0];
        if let Some(pad) = board.footprints.iter().flat_map(|f| &f.pads).find(|pad| {
            pad.net == track.net && pad.pos == at && pad.is_on_layer(track.layer) && matches!(pad.shape(track.layer), PadShape::Rectangle | PadShape::Oval)
        }) {
            let size = pad.size(track.layer);
            let leg = result[1] - at;
            let forward = rotate_point(leg, -pad.padstack.orientation);
            let (along, across) = if size.x > size.y { (forward.x, forward.y) } else { (forward.y, forward.x) };
            let reach = size.x.max(size.y) / 2 + track.width / 2;
            if size.x != size.y && along.abs() > reach && across != 0 && along.abs() >= across.abs() {
                let step = if size.x > size.y { V2::new(reach, 0) } else { V2::new(0, reach) };
                let point = at + rotate_point(step * along.signum(), pad.padstack.orientation);
                if !acute(at - point, result[1] - point) {
                    result.insert(1, point);
                }
            }
        }
        result.reverse();
    }
    let length = |p: &[V2]| p.windows(2).map(|pair| crate::core::pcb_route_limits::apart(pair[0], pair[1])).sum::<f64>();
    (result != path && length(&result) <= 1.05 * length(path)).then_some(result)
}

pub(super) fn branches(tracks: &[&crate::pcb::track::Track]) -> Vec<super::Edit> {
    let mut nodes = std::collections::BTreeMap::new();
    for &t in tracks {
        for (at, other) in [(t.start, t.end), (t.end, t.start)] {
            nodes.entry((t.layer, at.x, at.y)).or_insert_with(Vec::new).push((t, other - at));
        }
    }
    let mut edits = Vec::new();
    for ((layer, x, y), legs) in nodes {
        if legs.len() != 3 {
            continue;
        }
        let at = V2::new(x, y);
        for i in 0..3 {
            let (leg, dir) = legs[i];
            let a = legs[(i + 1) % 3].1;
            let b = legs[(i + 2) % 3].1;
            if a.cross(b) != 0 || a.dot(b) >= 0 || !acute(a, dir) && !acute(b, dir) {
                continue;
            }
            let normal = V2::new(-a.y, a.x);
            let offset = normal.resize((dir.euclidean_norm() / 2).min(500_000) * normal.dot(dir).signum() as i32);
            if offset == V2::ZERO || offset.dot(dir - offset) <= 0 {
                continue;
            }
            edits.push(super::edit("acute", &[leg], &[at, at + offset, at + dir], layer));
        }
    }
    edits
}

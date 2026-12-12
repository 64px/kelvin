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

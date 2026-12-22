use spade::{AngleLimit, ConstrainedDelaunayTriangulation, Point2, RefinementParameters, Triangulation};

use crate::geom::shape_poly_set::ShapePolySet;
use crate::geom::vector2d::V2;

use super::setup::MeshOptions;

const MM: f64 = 1e-6;
const MERGE_IU: i64 = 500;

/// Points are in board internal units (nanometres).
#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub points: Vec<(f64, f64)>,
    pub triangles: Vec<[u32; 3]>,
}

fn thinned(chain: &[V2]) -> Vec<V2> {
    let close = |a: V2, b: V2| (i64::from(a.x) - i64::from(b.x)).abs() <= MERGE_IU && (i64::from(a.y) - i64::from(b.y)).abs() <= MERGE_IU;
    let mut kept: Vec<V2> = Vec::with_capacity(chain.len());
    for &point in chain {
        if !kept.last().is_some_and(|&last| close(last, point)) {
            kept.push(point);
        }
    }
    while kept.len() > 1 && close(kept[0], kept[kept.len() - 1]) {
        kept.pop();
    }
    kept
}

fn point(at: V2) -> Point2<f64> {
    Point2::new(f64::from(at.x) * MM, f64::from(at.y) * MM)
}

pub fn triangulate(copper: &ShapePolySet, seeds: &[V2], options: &MeshOptions) -> Result<Mesh, String> {
    let mut cdt = ConstrainedDelaunayTriangulation::<Point2<f64>>::new();
    for outline in 0..copper.outline_count() {
        let holes = (0..copper.hole_count(outline)).map(|hole| copper.chole(outline, hole));
        for chain in std::iter::once(copper.coutline(outline)).chain(holes) {
            let points = thinned(chain.cpoints());
            if points.len() < 3 {
                continue;
            }
            let mut handles = Vec::with_capacity(points.len());
            for &at in &points {
                handles.push(cdt.insert(point(at)).map_err(|error| error.to_string())?);
            }
            for index in 0..handles.len() {
                let (from, to) = (handles[index], handles[(index + 1) % handles.len()]);
                if from != to {
                    cdt.add_constraint_and_split(from, to, |at| at);
                }
            }
        }
    }
    for &seed in seeds {
        if copper.contains(seed, -1, 0, false) {
            cdt.insert(point(seed)).map_err(|error| error.to_string())?;
        }
    }
    if cdt.num_vertices() < 3 {
        return Ok(Mesh::default());
    }
    let max_area = options.max_edge_mm * options.max_edge_mm * 3f64.sqrt() / 4.0;
    let parameters = RefinementParameters::<f64>::new()
        .exclude_outer_faces(true)
        .with_angle_limit(AngleLimit::from_deg(options.min_angle_deg))
        .with_max_allowed_area(max_area)
        .with_min_required_area(1e-3)
        .with_max_additional_vertices(cdt.num_vertices() * 40 + 200_000);
    let result = cdt.refine(parameters);
    let mut outside = vec![false; cdt.num_all_faces()];
    for face in result.excluded_faces {
        outside[face.index()] = true;
    }
    let mut mesh = Mesh::default();
    let mut index = vec![u32::MAX; cdt.num_vertices()];
    for face in cdt.inner_faces() {
        if outside[face.fix().index()] {
            continue;
        }
        let corners = face.vertices().map(|vertex| {
            let slot = &mut index[vertex.fix().index()];
            if *slot == u32::MAX {
                *slot = mesh.points.len() as u32;
                let at = vertex.position();
                mesh.points.push((at.x / MM, at.y / MM));
            }
            *slot
        });
        mesh.triangles.push(corners);
    }
    Ok(mesh)
}

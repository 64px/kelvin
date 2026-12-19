use std::collections::HashMap;

use super::model::{Body, Material, Solid};
use super::step_writer::{write_step, StepNames};
use crate::geom::convert_basic_shapes_to_polygon::transform_circle_to_polygon;
use crate::geom::shape::ErrorLoc;
use crate::geom::shape_line_chain::ShapeLineChain;
use crate::geom::shape_poly_set::ShapePolySet;
use crate::geom::V2;

const MATERIAL: Material = Material { name: "board", color: [0.2, 0.5, 0.2, 1.0], metallic: 0.0, roughness: 0.5 };

fn slab(polygons: ShapePolySet) -> String {
    let body = Body { name: "b".into(), product: "b".into(), label: "Body", material: MATERIAL, solids: vec![Solid { polygons, z: 0.0, thickness: 1.6, cuts: Vec::new(), covered_above: None, covered_below: None }], parts: Vec::new(), instance: None };
    let bytes = write_step(&[body], V2::new(0, 0), &StepNames { file_name: "b.step", product_name: "b" }, "test");
    String::from_utf8(bytes).expect("a STEP file is text")
}

fn rectangle_with_holes(holes: &[(V2, i32)]) -> ShapePolySet {
    let outline = ShapeLineChain::from_points(&[V2::new(0, 0), V2::new(10_000_000, 0), V2::new(10_000_000, 10_000_000), V2::new(0, 10_000_000)], true);
    let mut polygons = ShapePolySet::from_outline(&outline);
    let mut cut = ShapePolySet::new();
    for &(center, radius) in holes {
        transform_circle_to_polygon(&mut cut, center, radius, 5_000, ErrorLoc::Inside);
    }
    polygons.boolean_subtract(&cut);
    polygons
}

fn entities<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let prefix = format!("={name}(");
    text.lines().filter(|line| line.contains(&prefix)).collect()
}

fn each_edge_is_met_once_each_way(text: &str) -> Result<(), String> {
    let curve_of_oriented: Vec<(usize, bool)> = entities(text, "ORIENTED_EDGE")
        .iter()
        .map(|line| {
            let fields: Vec<&str> = line.split(',').collect();
            let edge = fields[3].trim_start_matches('#').parse().expect("an edge number");
            (edge, fields[4].starts_with(".T."))
        })
        .collect();
    let mut seen: HashMap<usize, Vec<bool>> = HashMap::new();
    for (edge, forward) in curve_of_oriented {
        seen.entry(edge).or_default().push(forward);
    }
    for (edge, directions) in seen {
        let (forward, backward) = (directions.iter().filter(|d| **d).count(), directions.iter().filter(|d| !**d).count());
        if forward != 1 || backward != 1 {
            return Err(format!("edge #{edge} is met {forward} times forward and {backward} times backward"));
        }
    }
    Ok(())
}

#[test]
fn a_round_hole_in_a_slab_is_one_exact_cylinder_between_two_circles() {
    let text = slab(rectangle_with_holes(&[(V2::new(5_000_000, 5_000_000), 1_000_000)]));
    let counts = |name: &str| entities(&text, name).len();
    assert_eq!((counts("CYLINDRICAL_SURFACE"), counts("CIRCLE"), counts("ADVANCED_FACE"), counts("LINE")), (1, 2, 7, 13), "{:?}", entities(&text, "CIRCLE"));
    let radius: f64 = entities(&text, "CYLINDRICAL_SURFACE")[0].rsplit(',').next().expect("a radius").trim_end_matches(");").parse().expect("a number");
    assert!((radius - 1.0).abs() < 1e-5, "{radius}");
    each_edge_is_met_once_each_way(&text).expect("every edge of the shell is shared by two faces");
}

#[test]
fn an_outline_with_rounded_corners_has_one_cylinder_per_corner() {
    let (size, radius, steps) = (20_000_000.0_f64, 2_000_000.0_f64, 12);
    let mut points = Vec::new();
    for (corner, (cx, cy)) in [(size - radius, size - radius), (radius, size - radius), (radius, radius), (size - radius, radius)].into_iter().enumerate() {
        for step in 0..=steps {
            let angle = (corner as f64 * 90.0 + 90.0 * step as f64 / steps as f64).to_radians();
            points.push(V2::new((cx + radius * angle.cos()).round() as i32, (cy + radius * angle.sin()).round() as i32));
        }
    }
    let text = slab(ShapePolySet::from_outline(&ShapeLineChain::from_points(&points, true)));
    let counts = |name: &str| entities(&text, name).len();
    assert_eq!((counts("CYLINDRICAL_SURFACE"), counts("CIRCLE"), counts("ADVANCED_FACE")), (4, 8, 10));
    each_edge_is_met_once_each_way(&text).expect("every edge of the shell is shared by two faces");
}

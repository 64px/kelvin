use crate::geom::direction45::{AngleType, CornerMode, Direction45};
use crate::geom::eda_angle::EdaAngle;
use crate::geom::shape::Shape;
use crate::geom::shape_line_chain::ShapeLineChain;
use crate::geom::shape_rect::ShapeRect;
use crate::geom::shape_simple::ShapeSimple;
use crate::geom::trigo::rotate_point;
use crate::geom::{V2, V2D};
use crate::router::pns_item::{Item, ItemId, NetHandle, ANY_T, SOLID_T};
use crate::router::pns_layerset::PnsLayerRange;
use crate::router::pns_line::Line;
use crate::router::pns_node::World;
use crate::router::pns_pad_entry::{distance_to_pad_edge, is_clean_exit, pad_axes, ExitRequest, PadEntryResult};
use crate::router::pns_router::Router;
use crate::router::pns_routing_settings::PnsMode;
use crate::router::pns_solid::Solid;
use crate::settings::layer_ids::F_CU;

use super::fixtures::{self, points, NET};
use super::mocks::{MockIface, MockRuleResolver};
use super::placers::{assert_drc_clean, line_placer, new_router, router_sizes, routing_settings, WIDTH};

const PAD_SIZE: V2 = V2::new(1600000, 800000);
const OTHER: NetHandle = NetHandle(2);

fn rotated_pad(center: V2, size: V2, degrees: f64, net: NetHandle) -> Solid {
    let angle = EdaAngle::degrees(degrees);
    let mut solid = Solid::default();
    solid.set_pos(center);
    if degrees.rem_euclid(90.0) == 0.0 {
        let size = if degrees.rem_euclid(180.0) == 0.0 { size } else { V2::new(size.y, size.x) };
        solid.set_shape(Shape::Rect(ShapeRect::new(center.x - size.x / 2, center.y - size.y / 2, size.x, size.y)));
    } else {
        let mut polygon = ShapeSimple::new();
        for corner in [(-size.x / 2, -size.y / 2), (size.x / 2, -size.y / 2), (size.x / 2, size.y / 2), (-size.x / 2, size.y / 2)] {
            let mut c = V2::new(corner.0, corner.1);
            rotate_point(&mut c, angle);
            polygon.append(center + c);
        }
        solid.set_shape(Shape::Simple(polygon));
    }
    solid.orientation = angle;
    solid.base.layers = PnsLayerRange::single(F_CU);
    solid.base.net = net;
    solid
}

fn pad_in(world: &World<'_>, at: V2) -> ItemId {
    world.index_items(World::ROOT).find(|id| world.item(*id).of_kind(SOLID_T) && world.item(*id).as_solid().is_some_and(|solid| solid.pos == at)).expect("a pad at that place")
}

fn line_of(points: &[(i32, i32)]) -> Line {
    fixtures::line(points, WIDTH)
}

fn unit(a: V2, b: V2) -> V2D {
    let d = V2D::new((b.x - a.x) as f64, (b.y - a.y) as f64);
    let n = d.euclidean_norm();
    V2D::new(d.x / n, d.y / n)
}

fn is_axis_of(dir: V2D, axes: &[V2D; 4]) -> bool {
    axes.iter().any(|axis| dir.x * axis.x + dir.y * axis.y > 0.9999)
}

fn request<'a, 'w>(world: &'a World<'w>, node: Option<crate::router::pns_node::NodeId>, corner_mode: CornerMode) -> ExitRequest<'a, 'w> {
    ExitRequest { world, node, allow_colliding: false, corner_mode }
}

#[test]
fn pad_entry_axes_follow_the_pad_rotation() {
    for degrees in [0.0, 90.0, 180.0, 270.0, 30.0, 45.0, -20.0] {
        let resolver = MockRuleResolver::default();
        let mut world = fixtures::world(&resolver);
        let center = V2::new(0, 0);
        world.add_raw(World::ROOT, Item::Solid(rotated_pad(center, PAD_SIZE, degrees, NET)));
        let pad = world.item(pad_in(&world, center));
        let axes = pad_axes(pad);

        for i in 0..4 {
            assert!((axes[i].euclidean_norm() - 1.0).abs() < 1e-6, "rotation {degrees}");
            let next = axes[(i + 1) % 4];
            assert!((axes[i].x * next.x + axes[i].y * next.y).abs() < 1e-9, "rotation {degrees}");
        }

        let along_long = distance_to_pad_edge(pad, F_CU, center, axes[0]);
        let along_short = distance_to_pad_edge(pad, F_CU, center, axes[1]);
        assert!((along_long - 800000).abs() <= 3, "rotation {degrees}: {along_long}");
        assert!((along_short - 400000).abs() <= 3, "rotation {degrees}: {along_short}");
    }
}

#[test]
fn pad_entry_a_diagonal_exit_is_rebuilt_as_a_stub_along_a_pad_axis() {
    for degrees in [0.0, 90.0, 30.0, 45.0, 135.0, -60.0] {
        let resolver = MockRuleResolver::default();
        let mut world = fixtures::world(&resolver);
        let center = V2::new(10000000, 10000000);
        world.add_raw(World::ROOT, Item::Solid(rotated_pad(center, PAD_SIZE, degrees, NET)));
        let id = pad_in(&world, center);
        let target = center + V2::new(4000000, -2600000);
        let proto = line_of(&[(center.x, center.y), (target.x, target.y)]);

        assert!(!is_clean_exit(&proto.line, world.item(id), F_CU, WIDTH), "rotation {degrees}");

        let mut fixed = proto.line.clone();
        let result = request(&world, None, CornerMode::Mitered45).fix_exit(&mut fixed, id, &proto, 3);

        assert_eq!(result, PadEntryResult::Fixed, "rotation {degrees}");
        assert!(is_clean_exit(&fixed, world.item(id), F_CU, WIDTH), "rotation {degrees}: {:?}", points(&fixed));
        assert_eq!((fixed.cpoint(0), fixed.clast_point()), (center, target), "rotation {degrees}");

        let first = fixed.csegment(0);
        let dir = unit(first.a, first.b);
        assert!(is_axis_of(dir, &pad_axes(world.item(id))), "rotation {degrees}");
        let edge = distance_to_pad_edge(world.item(id), F_CU, center, dir);
        assert!(first.length() + 2 >= edge + WIDTH, "rotation {degrees}: stub {} edge {edge}", first.length());

        let mut again = fixed.clone();
        assert_eq!(request(&world, None, CornerMode::Mitered45).fix_exit(&mut again, id, &proto, 3), PadEntryResult::AlreadyClean);
        assert_eq!(points(&again), points(&fixed));
    }
}

#[test]
fn pad_entry_the_first_bend_follows_the_corner_mode() {
    let resolver = MockRuleResolver::default();
    let mut world = fixtures::world(&resolver);
    let center = V2::new(0, 0);
    world.add_raw(World::ROOT, Item::Solid(rotated_pad(center, PAD_SIZE, 0.0, NET)));
    let id = pad_in(&world, center);
    let proto = line_of(&[(0, 0), (5000000, -3000000)]);

    let mut mitered45 = proto.line.clone();
    assert_eq!(request(&world, None, CornerMode::Mitered45).fix_exit(&mut mitered45, id, &proto, 3), PadEntryResult::Fixed);
    assert_eq!(points(&mitered45).first(), Some(&(0, 0)));
    assert_eq!(mitered45.csegment(0).b.y, 0);
    assert!(mitered45.csegment(0).b.x >= 1000000 - 2);
    for i in 0..mitered45.segment_count() - 1 {
        let (a, b) = (Direction45::from_seg(&mitered45.csegment(i), false), Direction45::from_seg(&mitered45.csegment(i + 1), false));
        assert_eq!(a.angle(&b), AngleType::Obtuse, "{:?}", points(&mitered45));
    }

    let mut mitered90 = proto.line.clone();
    assert_eq!(request(&world, None, CornerMode::Mitered90).fix_exit(&mut mitered90, id, &proto, 3), PadEntryResult::Fixed);
    for i in 0..mitered90.segment_count() {
        let s = mitered90.csegment(i);
        assert!(s.a.x == s.b.x || s.a.y == s.b.y, "{:?}", points(&mitered90));
    }
}

#[test]
fn pad_entry_enforce_fixes_the_exit_and_the_entry_of_one_line() {
    let resolver = MockRuleResolver::default();
    let mut world = fixtures::world(&resolver);
    let (start, end) = (V2::new(0, 0), V2::new(6000000, -4500000));
    world.add_raw(World::ROOT, Item::Solid(rotated_pad(start, PAD_SIZE, 0.0, NET)));
    world.add_raw(World::ROOT, Item::Solid(rotated_pad(end, PAD_SIZE, 30.0, NET)));
    let (start_id, end_id) = (pad_in(&world, start), pad_in(&world, end));
    let mut line = line_of(&[(0, 0), (6000000, -4500000)]);

    assert!(request(&world, None, CornerMode::Mitered45).enforce(&mut line, Some(start_id), Some(end_id)));

    assert_eq!((line.cpoint(0), line.clast_point()), (start, end));
    assert!(is_clean_exit(&line.line, world.item(start_id), F_CU, WIDTH));
    assert!(is_clean_exit(&line.line.reverse(), world.item(end_id), F_CU, WIDTH));
}

fn wall(center: V2, size: V2) -> Item {
    Item::Solid(rotated_pad(center, size, 0.0, OTHER))
}

#[test]
fn pad_entry_an_exit_that_would_collide_is_not_taken() {
    let resolver = MockRuleResolver::default();
    let mut world = fixtures::world(&resolver);
    let center = V2::new(50000000, 50000000);
    world.add_raw(World::ROOT, Item::Solid(rotated_pad(center, PAD_SIZE, 0.0, NET)));
    world.add_raw(World::ROOT, wall(center + V2::new(1300000, 0), V2::new(300000, 3000000)));
    let id = pad_in(&world, center);
    let target = center + V2::new(4000000, -4000000);
    let proto = line_of(&[(center.x, center.y), (target.x, target.y)]);

    let mut free = proto.line.clone();
    assert_eq!(request(&world, Some(World::ROOT), CornerMode::Mitered45).fix_exit(&mut free, id, &proto, 3), PadEntryResult::Fixed);
    let first = free.csegment(0);
    let dir = unit(first.a, first.b);
    assert!(dir.x.abs() < 1e-6 && dir.y < -0.999, "left along {dir:?}: {:?}", points(&free));
    assert!(world.check_colliding(World::ROOT, crate::router::pns_item::ItemRef::from(&Line::from_base(&proto, free.clone())), ANY_T).is_none());

    let straight_out = line_of(&[(center.x, center.y), (center.x + 800000 + WIDTH, center.y)]);
    assert!(world.check_colliding(World::ROOT, crate::router::pns_item::ItemRef::from(&straight_out), ANY_T).is_some());

    world.add_raw(World::ROOT, wall(center + V2::new(-1300000, 0), V2::new(300000, 3000000)));
    world.add_raw(World::ROOT, wall(center + V2::new(0, 900000), V2::new(3000000, 300000)));
    world.add_raw(World::ROOT, wall(center + V2::new(0, -900000), V2::new(3000000, 300000)));
    let mut boxed = proto.line.clone();
    assert_eq!(request(&world, Some(World::ROOT), CornerMode::Mitered45).fix_exit(&mut boxed, id, &proto, 3), PadEntryResult::NotPossible);
    assert_eq!(points(&boxed), points(&proto.line));
}

fn pad_world<'r>(resolver: &'r MockRuleResolver, pads: &[(V2, f64)]) -> MockIface<'r> {
    let mut iface = MockIface::new(resolver);
    for (center, degrees) in pads {
        iface.sync_items.push(Item::Solid(rotated_pad(*center, PAD_SIZE, *degrees, NET)));
    }
    iface
}

fn routed(router: &mut Router<'_>, from: V2, to: V2, end: Option<ItemId>) -> Line {
    let start = pad_in(router.get_world(), from);
    assert!(router.start_routing(from, Some(start), F_CU));
    for step in 1..=4 {
        let p = V2::new(from.x + (to.x - from.x) * step / 4, from.y + (to.y - from.y) * step / 4);
        assert!(router.move_to(p, if step == 4 { end } else { None }));
    }
    line_placer(router).trace()
}

#[test]
fn pad_entry_the_router_leaves_a_rotated_pad_along_its_axis_in_every_mode() {
    for degrees in [0.0, 90.0, 30.0, 45.0, 200.0] {
        for mode in [PnsMode::Walkaround, PnsMode::Shove, PnsMode::MarkObstacles] {
            let resolver = MockRuleResolver::default();
            let center = V2::new(50000000 + degrees as i32 * 200000, 50000000);
            let iface = pad_world(&resolver, &[(center, degrees)]);
            let mut router = new_router(&iface, mode);

            let target = center + V2::new(5000000, -3300000);
            let line = routed(&mut router, center, target, None);

            let pad = router.get_world().item(pad_in(router.get_world(), center));
            assert_eq!(line.cpoint(0), center, "rotation {degrees} {mode:?}");
            assert_eq!(line.clast_point(), target, "rotation {degrees} {mode:?}");
            assert!(is_clean_exit(&line.line, pad, F_CU, WIDTH), "rotation {degrees} {mode:?}: {:?}", points(&line.line));
            let node = line_placer(&router).current_node(false).expect("a node");
            assert_drc_clean(router.get_world(), node, &[&line]);
            router.stop_routing();
        }
    }
}

#[test]
fn pad_entry_off_keeps_the_straight_diagonal_out_of_the_pad_centre() {
    let center = V2::new(50000000, 50000000);
    let target = center + V2::new(4000000, -4000000);
    let route = |on: bool| {
        let resolver = MockRuleResolver::default();
        let iface = pad_world(&resolver, &[(center, 0.0)]);
        let mut router = Router::new(&iface);
        let mut settings = routing_settings(PnsMode::Walkaround);
        settings.orthogonal_pad_entry = on;
        router.load_settings(settings);
        router.update_sizes(&router_sizes());
        router.sync_world();
        let line = routed(&mut router, center, target, None);
        let clean = is_clean_exit(&line.line, router.get_world().item(pad_in(router.get_world(), center)), F_CU, WIDTH);
        (points(&line.line), clean)
    };

    let (off, off_clean) = route(false);
    let (on, on_clean) = route(true);

    assert_eq!(off, [(center.x, center.y), (target.x, target.y)]);
    assert!(!off_clean);
    assert!(on_clean, "{on:?}");
    assert_eq!(on.last(), Some(&(target.x, target.y)));
}

#[test]
fn pad_entry_the_router_enters_the_end_pad_along_its_axis() {
    let (from, to) = (V2::new(50000000, 50000000), V2::new(56000000, 45500000));
    for mode in [PnsMode::Walkaround, PnsMode::Shove, PnsMode::MarkObstacles] {
        let resolver = MockRuleResolver::default();
        let iface = pad_world(&resolver, &[(from, 0.0), (to, 30.0)]);
        let mut router = new_router(&iface, mode);
        let end = pad_in(router.get_world(), to);

        let line = routed(&mut router, from, to, Some(end));

        let world = router.get_world();
        assert_eq!(line.clast_point(), to, "{mode:?}");
        assert!(is_clean_exit(&line.line, world.item(pad_in(world, from)), F_CU, WIDTH), "{mode:?}: {:?}", points(&line.line));
        assert!(is_clean_exit(&line.line.reverse(), world.item(end), F_CU, WIDTH), "{mode:?}: {:?}", points(&line.line));
        router.stop_routing();
    }
}

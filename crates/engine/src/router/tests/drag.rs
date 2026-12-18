use crate::geom::V2;
use crate::router::pns_dragger::Dragger;
use crate::router::pns_layerset::PnsLayerRange;
use crate::router::pns_multi_dragger::MultiDragger;
use crate::router::pns_via::{Via, ViaType};
use crate::settings::layer_ids::{B_CU, F_CU};
use crate::router::pns_item::{Item, ItemId, NetHandle, SEGMENT_T};
use crate::router::pns_itemset::ItemSet;
use crate::router::pns_node::{NodeId, World};
use crate::router::pns_routing_settings::{PnsMode, RoutingSettings};
use crate::router::pns_router::DM_CORNER;

use super::fixtures::{self, NET};
use super::mocks::{MockIface, MockRuleResolver};
use super::placers::{net_lines, new_world, routing_settings, run, starting_at, track, OBSTACLE_NET, WIDTH};

fn start(world: &mut World<'_>, settings: &RoutingSettings, mode: i32, at: V2, item: ItemId) -> Dragger {
    let mut dragger = Dragger::new(World::ROOT);
    dragger.set_world(World::ROOT);
    dragger.set_mode(mode);
    let mut items = ItemSet::new();
    items.add(item);
    assert!(run(world, settings, |ctx| dragger.start(ctx, at, &items)));
    dragger
}

fn dragged_end(world: &World<'_>, node: NodeId, first: (i32, i32)) -> (i32, i32) {
    let lines = net_lines(world, node, NET);
    assert_eq!(lines.len(), 1);
    *starting_at(lines[0].clone(), first).last().expect("a point")
}

#[test]
fn walkaround_drag_stops_at_the_nearest_valid_point_instead_of_snapping_back() {
    let resolver = MockRuleResolver::default();
    let iface = MockIface::new(&resolver);
    let mut world = new_world(&resolver, &iface);
    let dragged = track(&mut world, (0, 0), (5000000, 0), NET);
    track(&mut world, (8000000, 0), (8000000, 1000), OBSTACLE_NET);
    let limit = 8000000 - WIDTH / 2 - WIDTH / 2 - 200000;

    let settings = routing_settings(PnsMode::Walkaround);
    let mut dragger = start(&mut world, &settings, DM_CORNER, V2::new(5000000, 0), dragged);

    let reachable = V2::new(limit - 300000, 0);
    assert!(run(&mut world, &settings, |ctx| dragger.drag(ctx, reachable)));
    assert_eq!(dragged_end(&world, dragger.current_node(), (0, 0)), (reachable.x, 0));

    for overshoot in [100000, 400000, 800000] {
        assert!(!run(&mut world, &settings, |ctx| dragger.drag(ctx, V2::new(limit + overshoot, 0))));
        let mut status = false;
        assert!(!dragger.get_force_mark_obstacles_mode(&mut status));
        assert!(status, "overshoot {overshoot}: the committed drag is not the shown one");
        let end = dragged_end(&world, dragger.current_node(), (0, 0));
        assert_eq!(end.1, 0);
        assert!(end.0 <= limit && end.0 >= limit - 10000, "overshoot {overshoot}: end at {end:?}, limit {limit}");
    }

    assert!(run(&mut world, &settings, |ctx| dragger.drag(ctx, reachable)));
    assert_eq!(dragged_end(&world, dragger.current_node(), (0, 0)), (reachable.x, 0));
}

const NET1: NetHandle = NetHandle(1);
const NET2: NetHandle = NetHandle(2);
const VIA_NET: NetHandle = NetHandle(3);

fn two_rails(world: &mut World<'_>, pitch: i32) -> ItemSet {
    let mut items = ItemSet::new();
    for (x, net) in [(0, NET1), (pitch, NET2)] {
        let pts = [(x - 3000000, -13000000), (x, -10000000), (x, 10000000), (x - 3000000, 13000000)];
        let mut middle = None;
        for i in 0..3 {
            let id = track(world, pts[i], pts[i + 1], net);
            if i == 1 {
                middle = Some(id);
            }
        }
        items.add(middle.expect("the middle segment"));
    }
    items
}

fn side_of_via(world: &World<'_>, node: NodeId, net: NetHandle, via_x: i32) -> i32 {
    let mut side = 0;
    let mut crossings = 0;
    for id in world.all_items_in_net(node, net, SEGMENT_T) {
        let seg = *world.item(id).as_segment().expect("a segment").seg();
        if seg.a.y.min(seg.b.y) > 0 || seg.a.y.max(seg.b.y) < 0 {
            continue;
        }
        for pt in [seg.a, seg.b] {
            crossings += 1;
            side += if pt.x < via_x { -1 } else { 1 };
        }
    }
    if crossings == 0 || side.abs() != crossings { 0 } else { side.signum() }
}

#[test]
fn walkaround_multidrag_keeps_a_diff_pair_on_one_side_of_a_via() {
    let resolver = MockRuleResolver::diff_pair(NET1, NET2);
    resolver.default_clearance.set(100000);
    let iface = MockIface::new(&resolver);
    let mut world = new_world(&resolver, &iface);
    let via_x = 2000000;
    world.add_raw(
        World::ROOT,
        Item::Via(Via::new(V2::new(via_x, 0), PnsLayerRange::new(F_CU, B_CU), 600000, 300000, VIA_NET, ViaType::Through)),
    );
    let items = two_rails(&mut world, 500000);
    let settings = routing_settings(PnsMode::Walkaround);
    let grab = V2::new(0, 5000000);

    for x in (500000..=3500000).step_by(50000) {
        let mut dragger = MultiDragger::new(World::ROOT);
        assert!(run(&mut world, &settings, |ctx| dragger.start(ctx, grab, &items)));
        assert!(run(&mut world, &settings, |ctx| dragger.drag(ctx, grab + V2::new(x, 0))), "cursor at x = {x}");
        let node = dragger.current_node();
        let first = side_of_via(&world, node, NET1, via_x);
        assert_ne!(first, 0, "cursor at x = {x}");
        assert_eq!(first, side_of_via(&world, node, NET2, via_x), "cursor at x = {x}");
        world.delete_node(node);
    }
}

#[test]
fn walkaround_multidrag_reports_each_track_s_leader_segment_in_the_order_of_the_tracks() {
    let resolver = MockRuleResolver::default();
    let iface = MockIface::new(&resolver);
    let mut world = new_world(&resolver, &iface);
    let items = two_rails(&mut world, 1500000);
    let settings = routing_settings(PnsMode::Walkaround);
    let grab = V2::new(0, 5000000);

    let mut dragger = MultiDragger::new(World::ROOT);
    assert!(run(&mut world, &settings, |ctx| dragger.start(ctx, grab, &items)));
    assert!(run(&mut world, &settings, |ctx| dragger.drag(ctx, grab + V2::new(500000, 0))));

    let nets: Vec<NetHandle> =
        dragger.get_last_committed_leader_segments().into_iter().map(|id| world.item(id).net()).collect();
    assert_eq!(nets, [NET1, NET2]);
}

#[test]
fn multidrag_takes_a_loose_track_end_along_and_keeps_the_pad_end_attached() {
    let pad_end = V2::new(0, 10000000);
    let loose_end = V2::new(500000, 1000000);
    let drag_by = -400000;

    for (mode_name, mode) in [("mark obstacles", PnsMode::MarkObstacles), ("walkaround", PnsMode::Walkaround), ("shove", PnsMode::Shove)] {
        let resolver = MockRuleResolver::default();
        resolver.default_clearance.set(100000);
        let iface = MockIface::new(&resolver);
        let mut world = new_world(&resolver, &iface);

        let mut pad = fixtures::round_pad((pad_end.x, pad_end.y + 300000), 500000, NET1);
        pad.base.layers = PnsLayerRange::single(F_CU);
        world.add_raw(World::ROOT, Item::Solid(pad));

        track(&mut world, (5000000, -5000000), (0, 0), NET1);
        let to_pad = track(&mut world, (0, 0), (pad_end.x, pad_end.y), NET1);
        track(&mut world, (5500000, -5000000), (500000, 0), NET2);
        let stub = track(&mut world, (500000, 0), (loose_end.x, loose_end.y), NET2);

        let mut items = ItemSet::new();
        items.add(to_pad);
        items.add(stub);

        let settings = routing_settings(mode);
        let grab = V2::new(0, 5000000);
        let mut dragger = MultiDragger::new(World::ROOT);
        assert!(run(&mut world, &settings, |ctx| dragger.start(ctx, grab, &items)));
        assert!(run(&mut world, &settings, |ctx| dragger.drag(ctx, grab + V2::new(drag_by / 2, 0))), "{mode_name}");
        assert!(run(&mut world, &settings, |ctx| dragger.drag(ctx, grab + V2::new(drag_by, 0))), "{mode_name}");

        let node = dragger.current_node();
        assert!(world.find_joint(node, loose_end, F_CU, NET2).is_none_or(|j| j.link_list().is_empty()), "{mode_name}: the loose end stayed behind");

        let moved = world.find_joint(node, loose_end + V2::new(drag_by, 0), F_CU, NET2).expect("the moved end");
        assert!(moved.is_trivial_endpoint(&world));
        let line = world.assemble_line(node, moved.link_list()[0]);
        assert_eq!(line.segment_count(), 2, "{mode_name}: the loose end got a jog back");

        let at_pad = world.find_joint(node, pad_end, F_CU, NET1).expect("the pad end");
        assert_eq!(at_pad.link_count(&world, SEGMENT_T), 1, "{mode_name}");
    }
}

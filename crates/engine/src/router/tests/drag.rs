use crate::geom::V2;
use crate::router::pns_dragger::Dragger;
use crate::router::pns_item::{Item, ItemId};
use crate::router::pns_itemset::ItemSet;
use crate::router::pns_node::{NodeId, World};
use crate::router::pns_routing_settings::{PnsMode, RoutingSettings};
use crate::router::pns_router::{DM_ANY, DM_CORNER};

use super::fixtures::NET;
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

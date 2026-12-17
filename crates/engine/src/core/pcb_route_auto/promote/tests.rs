use super::*;
use crate::core::design::DocId;
use crate::core::pcb_tests::board;
use crate::geom::V2;
use crate::pcb::board_connected_item::ItemRef;

fn connection(net: i32, length: i64) -> Connection {
    Connection { net, source: ItemRef::Track(0), target: ItemRef::Track(1), from: V2::new(0, 0), to: V2::new(0, 0), length }
}

#[test]
fn promoted_nets_move_ahead_and_every_other_connection_keeps_its_place() {
    let engine = board("route-promote", "");
    let spec = Spec::read(engine.design().pcb(), engine.design().file(DocId::Board), None, None, &BTreeSet::new(), None);
    let connections: Vec<Connection> = [(1, 10), (2, 20), (3, 30), (2, 40), (4, 50)].map(|(net, length)| connection(net, length)).to_vec();
    let order = vec![0, 1, 2, 3, 4];
    let promoted = |nets: &[i32]| promote(&nets.iter().copied().collect(), &spec, None, &connections, order.clone());
    assert_eq!(promoted(&[]), order, "nothing refused, nothing moves");
    assert_eq!(promoted(&[3]), [2, 0, 1, 3, 4]);
    assert_eq!(promoted(&[2, 4]), [1, 3, 4, 0, 2], "all connections of a refused net go first, in their old order");
    assert_eq!(promoted(&[9]), order, "a net that has no connection here changes nothing");
    assert_eq!(promote(&BTreeSet::from([4]), &spec, None, &connections, vec![4, 3, 2, 1, 0]), [4, 3, 2, 1, 0], "an order that already starts with the net is kept");
}

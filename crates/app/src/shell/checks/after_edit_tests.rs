use kelvin_engine::core::Call;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::pcb::drc::marker_list::DrcPage;
use kelvin_engine::pcb::track::BoardTrack;
use serde_json::json;

use super::super::super::keymap::Action;
use super::super::super::open;
use super::super::super::{BOARD, State, tools};
use crate::test_ref::reference;

fn unconnected(s: &State) -> usize {
    s.checks.drc.as_ref().map_or(0, |finished| finished.markers.markers.iter().filter(|marker| marker.page == DrcPage::Unconnected).count())
}

fn delete(track: Kiid) -> Call {
    Call { command: "item.delete".into(), args: json!({ "ids": [track.to_string()] }) }
}

#[test]
fn a_finished_edit_updates_the_design_checks_and_a_drag_or_draft_stops_and_holds_them() {
    let mut s = State::blank();
    s.install(open::open(&reference("kicad/demos/pic_programmer/pic_programmer.kicad_pro"), s.look(), None).unwrap());
    s.canvases[BOARD].set_viewport([1440.0, 900.0]);
    s.run(Action::RunDrc);
    s.wait_for_check();
    assert!(s.checks.drc.is_some(), "the explicit run gives a result");
    let before = unconnected(&s);
    let engine = s.engine.as_mut().unwrap();
    let tracks: Vec<Kiid> = engine.design().board.as_ref().unwrap().1.tracks.iter().filter(|track| matches!(track, BoardTrack::Track(_))).map(BoardTrack::uuid).take(2).collect();
    engine.apply_batch(&[delete(tracks[0])]).unwrap();
    s.poll_after_edit();
    tools::bench_drag_scene(&mut s);
    s.poll_after_edit();
    assert!(!s.wait_for_check_after_edit(), "the drag stops the check that was running");
    assert!(s.checks_out_of_date());
    s.poll_after_edit();
    assert!(!s.wait_for_check_after_edit(), "no check starts during the drag");
    s.tools.active = None;
    let engine = s.engine.as_mut().unwrap();
    let mut draft = engine.begin_draft().unwrap();
    engine.extend_draft(&mut draft, &[delete(tracks[1])]).unwrap();
    s.poll_after_edit();
    assert!(!s.wait_for_check_after_edit(), "no check starts while a draft is open");
    s.engine.as_mut().unwrap().abort_draft(draft);
    s.poll_after_edit();
    assert!(s.wait_for_check_after_edit(), "the end of the edit in progress starts the check");
    assert!(!s.checks_out_of_date(), "the checks are of the edited board");
    assert!(unconnected(&s) > before, "the deleted track leaves items unconnected: {} then {}", before, unconnected(&s));
}

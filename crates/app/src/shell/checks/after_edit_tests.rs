use kelvin_engine::core::Call;
use kelvin_engine::pcb::drc::marker_list::DrcPage;
use kelvin_engine::pcb::track::BoardTrack;
use serde_json::json;

use super::super::super::keymap::Action;
use super::super::super::open;
use super::super::super::State;
use crate::test_ref::reference;

fn unconnected(s: &State) -> usize {
    s.checks.drc.as_ref().map_or(0, |finished| finished.markers.markers.iter().filter(|marker| marker.page == DrcPage::Unconnected).count())
}

#[test]
fn a_finished_edit_updates_the_design_checks_and_an_edit_in_progress_waits() {
    let mut s = State::blank();
    s.install(open::open(&reference("kicad/demos/pic_programmer/pic_programmer.kicad_pro"), s.look(), None).unwrap());
    s.run(Action::RunDrc);
    s.wait_for_check();
    assert!(s.checks.drc.is_some(), "the explicit run gives a result");
    let before = unconnected(&s);
    let engine = s.engine.as_mut().unwrap();
    let track = engine.design().board.as_ref().unwrap().1.tracks.iter().find_map(|track| matches!(track, BoardTrack::Track(_)).then(|| track.uuid())).unwrap();
    let call = Call { command: "item.delete".into(), args: json!({ "ids": [track.to_string()] }) };
    let mut draft = engine.begin_draft().unwrap();
    engine.extend_draft(&mut draft, std::slice::from_ref(&call)).unwrap();
    assert!(s.checks_out_of_date(), "the edit in progress changed the board");
    s.poll_after_edit();
    assert!(!s.wait_for_check_after_edit(), "no check starts while an edit is in progress");
    let engine = s.engine.as_mut().unwrap();
    engine.abort_draft(draft);
    engine.apply_batch(&[call]).unwrap();
    assert!(s.checks_out_of_date());
    s.poll_after_edit();
    assert!(s.wait_for_check_after_edit(), "the finished edit starts a check");
    assert!(!s.checks_out_of_date(), "the checks are of the edited board");
    assert!(unconnected(&s) > before, "the deleted track leaves items unconnected: {} then {}", before, unconnected(&s));
}

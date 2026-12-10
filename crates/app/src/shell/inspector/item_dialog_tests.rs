
use crate::shell::View;

fn select_u1(s: &mut crate::shell::State) {
    s.set_view(View::Board);
    let id = {
        let (_, board) = s.engine.as_ref().unwrap().design().board.as_ref().unwrap();
        board.footprints.iter().find(|footprint| footprint.reference() == "U1").unwrap().uuid
    };
    s.set_selection([id].into_iter().collect());
}

fn footprint_properties() -> crate::shell::State {
    let mut s = crate::test_ref::installed_pic();
    select_u1(&mut s);
    crate::dialogs::open(&mut s, &crate::dialogs::pcb::BOARD_FOOTPRINT_PROPERTIES);
    s
}

#[test]
fn editing_is_set_for_one_selected_object_and_cleared_on_close() {
    let mut s = crate::test_ref::installed_pic();
    select_u1(&mut s);
    assert!(s.editing_object().is_none(), "no dialog, no lock");
    assert!(!s.editable().is_empty(), "the inspector edits before the dialog opens");
    crate::dialogs::open(&mut s, &crate::dialogs::pcb::BOARD_FOOTPRINT_PROPERTIES);
    assert_eq!(s.editing_object(), Some("Footprint Properties"), "the open dialog names the object it edits");
    assert!(s.editable().is_empty(), "the inspector takes no edits while the dialog edits the footprint");
    crate::shell::plugin_runner::lock_board_for_test(&mut s);
    s.palette.form.as_mut().unwrap().toggle("locked", true);
    crate::shell::palette::form::apply(&mut s);
    assert!(s.palette.form.is_some(), "a failed apply keeps the dialog open");
    assert_eq!(s.editing_object(), Some("Footprint Properties"), "a failed apply keeps the lock");
    crate::shell::palette::form::close(&mut s);
    assert!(s.editing_object().is_none(), "Cancel clears the lock");
    assert!(!s.editable().is_empty(), "the inspector edits again after Cancel");
    s = footprint_properties();
    assert_eq!(s.editing_object(), Some("Footprint Properties"));
    s.palette.form.as_mut().unwrap().toggle("locked", true);
    let depth = s.engine.as_ref().unwrap().undo_depth();
    crate::shell::palette::form::apply(&mut s);
    assert!(s.palette.form.is_none(), "OK applied and closed the dialog");
    assert_eq!(s.engine.as_ref().unwrap().undo_depth(), depth + 1, "the change reached the engine");
    assert!(s.editing_object().is_none(), "OK clears the lock");
    assert!(!s.editable().is_empty(), "the inspector edits again after OK");
}

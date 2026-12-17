use rune::{Key, KeyEvent, Mods, Tx};

use super::keymap::{Action, Area};
use super::workspace::split;
use super::{BOARD, State, View};

fn project() -> State {
    let mut s = crate::test_ref::installed_pic();
    s.manager.shown = false;
    s.ui.window_size = [1440.0, 900.0];
    s.reduced_motion.set(true);
    s.ui.eeschema.base.params.cross_probing_on_selection = true;
    s.ui.pcbnew.base.params.cross_probing_on_selection = true;
    s.ui.pcbnew.base.params.cross_probing_center_on_items = true;
    s.ui.pcbnew.base.params.cross_probing_flash_selection = true;
    s
}

fn move_focus(s: &mut State, key: Key) {
    let mods = Mods { alt: true, ..super::test_keys::primary() };
    assert!(super::on_key(s, &KeyEvent { key, mods }, &mut Tx::default()));
}

fn assert_board_centered(s: &State) {
    let (lo, hi) = s.selection_bounds_in(View::Board).unwrap();
    let canvas = &s.canvases[BOARD];
    let [w, h] = canvas.viewport();
    let at = canvas.world_at([w / 2.0, (h - 46.0) / 2.0]);
    for (axis, middle) in [(0, (lo.x + hi.x) as f64 / 2.0), (1, (lo.y + hi.y) as f64 / 2.0)] {
        let offset = (at[axis] - middle).abs() * canvas.points_per_nm;
        assert!(offset <= 1.0, "axis {axis}: footprint centre is {offset} pt from the visible centre");
    }
}

#[test]
fn a_selection_in_one_half_selects_and_centres_the_other_without_moving_focus() {
    let mut s = project();
    let part = s.doc.components.iter().find(|c| c.reference == "U3").unwrap();
    let (symbol, footprint) = (part.symbols[0].id, part.footprint_id.unwrap());
    for source in [View::Schematic, View::Board3d] {
        s.set_view(View::Board);
        split::split_with(&mut s, source);
        split::focus(&mut s, source);
        s.canvases[BOARD].center = [0.0, 0.0];
        s.ui.eeschema.base.params.cross_probing_on_selection = source == View::Schematic;
        s.set_selection([if source == View::Schematic { symbol } else { footprint }].into());
        s.probe_other = true;
        assert!(split::follow(&mut s));
        assert_eq!(s.ui.view, source);
        assert!(s.selected.contains(&symbol) && s.selected.contains(&footprint));
        assert_board_centered(&s);
        assert!(s.cross_flash_running());
        assert!(s.tick_cross_flash(s.ui.now + 0.5));
        assert!(s.board_emphasis().selected.is_empty());
        assert!(s.selected.contains(&symbol) && s.selected.contains(&footprint));
        assert!(s.tick_cross_flash(s.ui.now + 1.0));
        assert!(s.board_emphasis().selected.contains(&footprint));
    }
}

#[test]
fn a_pick_in_the_3d_half_probes_the_other_half() {
    let mut s = project();
    split::toggle_model(&mut s);
    move_focus(&mut s, Key::Right);
    assert_eq!(s.area(), Area::Viewer3d);
    let start = std::time::Instant::now();
    while s.viewer3d.building() {
        assert!(start.elapsed().as_secs() < 180, "3D build timed out");
        s.take_3d_build(f64::MAX);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    s.viewer3d.camera.set_cur_window_size([1024, 768]);
    s.viewer3d.scene_aim = Some((true, "U3"));
    assert!(s.take_3d_scene_aim());
    let id = s.doc.components.iter().find(|c| c.reference == "U3").unwrap().footprint_id.unwrap();
    assert!(s.selected.contains(&id), "the ray must hit U3");
    assert_eq!(s.doc.selection.as_ref().unwrap().reference, "U3");
    assert!(split::follow(&mut s));
    assert_board_centered(&s);
    assert_eq!(s.ui.view, View::Board3d);
    split::close_split(&mut s);
    s.viewer3d.scene_aim = Some((true, "U3"));
    assert!(s.take_3d_scene_aim());
    assert!(!s.probe_other);
}

#[test]
fn moving_focus_does_not_repeat_the_probe_or_lose_the_selection() {
    let mut s = project();
    s.set_view(View::Schematic);
    split::toggle(&mut s);
    let id = s.doc.components.iter().find(|c| c.reference == "U3").unwrap().symbols[0].id;
    s.set_selection([id].into());
    s.probe_other = true;
    assert!(split::follow(&mut s));
    let selected = s.selected.clone();
    s.canvases[BOARD].center = [123.0, 456.0];
    let zoom = s.canvases[BOARD].points_per_nm;
    for (key, view) in [(Key::Right, View::Board), (Key::Left, View::Schematic)] {
        move_focus(&mut s, key);
        assert_eq!(s.ui.view, view);
        assert_eq!(s.selected, selected);
        assert_eq!((s.canvases[BOARD].center, s.canvases[BOARD].points_per_nm), ([123.0, 456.0], zoom));
    }
}

#[test]
fn a_chord_for_a_half_that_does_not_exist_does_nothing_quietly() {
    let mut s = project();
    s.set_view(View::Schematic);
    let before = (s.ui.view, *s.split, s.ui.toasts.len());
    move_focus(&mut s, Key::Right);
    assert_eq!((s.ui.view, *s.split, s.ui.toasts.len()), before);
    s.run(Action::SplitView);
    s.run(Action::SwapSplitSides);
    assert_eq!((s.split.left, s.split.right), (View::Board, View::Schematic));
}

#[test]
fn an_unlinked_split_leaves_the_other_half_where_it_was_until_it_is_linked_again() {
    let mut s = project();
    s.set_view(View::Schematic);
    split::toggle(&mut s);
    split::toggle_link(&mut s);
    assert!(!s.split.linked);
    let id = s.doc.components.iter().find(|c| c.reference == "U3").unwrap().symbols[0].id;
    s.set_selection([id].into());
    s.probe_other = true;
    s.canvases[BOARD].center = [123.0, 456.0];
    let zoom = s.canvases[BOARD].points_per_nm;
    assert!(!split::follow(&mut s));
    assert!(!s.probe_other, "the request is spent, not saved for later");
    assert_eq!((s.canvases[BOARD].center, s.canvases[BOARD].points_per_nm), ([123.0, 456.0], zoom));
    assert!(!s.cross_flash_running());
    split::toggle_link(&mut s);
    assert!(s.split.linked);
    assert_ne!(s.canvases[BOARD].center, [123.0, 456.0], "linking again brings the board to the selection");
}

#[test]
fn a_symbol_without_a_footprint_leaves_the_board_in_place_and_names_the_gap() {
    let mut s = project();
    s.set_view(View::Schematic);
    split::toggle(&mut s);
    let part = s.doc.components.iter_mut().find(|c| c.reference == "U3").unwrap();
    part.footprint_id = None;
    let symbol = part.symbols[0].id;
    s.set_selection([symbol].into());
    s.probe_other = true;
    s.canvases[BOARD].center = [123.0, 456.0];
    assert!(split::follow(&mut s));
    assert_eq!(s.canvases[BOARD].center, [123.0, 456.0]);
    assert_eq!(s.split.missing, Some((View::Board, symbol)));
    s.set_selection(Default::default());
    s.probe_other = true;
    assert!(split::follow(&mut s));
    assert_eq!(s.split.missing, None, "a selection with no part in it names no gap");
}

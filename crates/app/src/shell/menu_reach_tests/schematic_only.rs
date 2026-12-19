use crate::shell::{State, View, layout_tests, open};

fn project() -> std::path::PathBuf {
    let dir = crate::test_ref::scratch("schematic-only-app");
    let from = crate::test_ref::reference("kicad/demos/pic_programmer");
    for name in ["pic_programmer.kicad_pro", "pic_programmer.kicad_sch", "pic_sockets.kicad_sch", "sym-lib-table"] {
        std::fs::copy(from.join(name), dir.join(name)).unwrap();
    }
    dir.join("pic_programmer.kicad_pro")
}

#[test]
fn board_in_a_project_without_a_board_file_shows_the_projects_empty_board_issue_17() {
    let file = project();
    let mut rt = layout_tests::runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        s.install(open::open(&file, s.look(), None).unwrap());
        s.manager.shown = false;
    });
    rt.frame(1.0 / 60.0);
    rt.update(|s: &mut State, _| assert_eq!(s.ui.view, View::Schematic, "a project with no board file opens on its schematic"));
    rt.update(|s: &mut State, _| s.set_view(View::Board));
    for _ in 0..6 {
        rt.frame(1.0 / 60.0);
    }
    rt.update(|s: &mut State, _| {
        assert!(s.board_drawn(), "Board shows the empty board");
        let board = &s.engine.as_ref().unwrap().design().board.as_ref().unwrap().0;
        assert_eq!(board.file_name().unwrap(), "pic_programmer.kicad_pcb");
    });
    assert!(!file.with_extension("kicad_pcb").exists(), "no file is written until a save");
}

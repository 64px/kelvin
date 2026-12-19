use crate::shell::{State, View, layout_tests, open};

fn project() -> std::path::PathBuf {
    let dir = crate::test_ref::scratch("schematic-only-app");
    let from = crate::test_ref::reference("kicad/demos/pic_programmer");
    for name in ["pic_programmer.kicad_pro", "pic_programmer.kicad_sch", "pic_sockets.kicad_sch", "sym-lib-table", "pic_programmer.kicad_sym"] {
        std::fs::copy(from.join(name), dir.join(name)).unwrap();
    }
    crate::test_ref::copy_dir(&from.join("libs"), &dir.join("libs"));
    dir.join("pic_programmer.kicad_pro")
}

#[test]
fn probe_board_in_a_schematic_only_project_issue_17() {
    let file = project();
    let mut rt = layout_tests::runtime(1440.0, 900.0);
    rt.update(|s: &mut State, _| {
        s.install(open::open(&file, s.look(), None).unwrap());
        s.manager.shown = false;
    });
    rt.frame(1.0 / 60.0);
    rt.update(|s: &mut State, _| eprintln!("PROBE view after open {:?}", s.ui.view));
    rt.update(|s: &mut State, _| s.set_view(View::Board));
    for _ in 0..30 {
        rt.frame(1.0 / 60.0);
    }
    rt.update(|s: &mut State, _| eprintln!("PROBE board_drawn {} board {}", s.board_drawn(), s.engine.as_ref().unwrap().design().board.is_some()));
}

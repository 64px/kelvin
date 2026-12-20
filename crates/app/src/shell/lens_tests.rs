use std::collections::BTreeSet;
use std::path::Path;

use super::keymap::Action;
use super::lens::Lens;
use super::{BOARD, State, View, open};

fn opened(project: &str) -> State {
    let mut s = State::blank();
    s.install(open::open(Path::new(crate::test_ref::demo(project)), s.look(), None).unwrap());
    s.set_view(View::Board);
    let started = std::time::Instant::now();
    while s.connecting.is_some() {
        assert!(started.elapsed().as_secs() < 120, "the connectivity was not built in time");
        s.take_connected();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    s
}

fn settle(s: &mut State) {
    let started = std::time::Instant::now();
    while s.lens_chip().is_some_and(|chip| chip.ends_with("checking")) {
        assert!(started.elapsed().as_secs() < 300, "the lens was not computed in time");
        s.poll_lens();
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

fn lit_nets(s: &State) -> BTreeSet<String> {
    let board = s.engine.as_ref().unwrap().design().pcb();
    s.lens.lit().map(|set| set.nets.iter().map(|&net| board.nets[net as usize].clone()).collect()).unwrap_or_default()
}

#[test]
fn probe() {
    for project in ["pic_programmer/pic_programmer.kicad_pro", "stickhub/StickHub.kicad_pro"] {
        let mut s = opened(project);
        for lens in [Lens::PowerRails, Lens::HighSpeedPairs, Lens::UnroutedNets, Lens::Missing3dModels] {
            let started = std::time::Instant::now();
            s.set_lens(lens);
            settle(&mut s);
            let board = s.engine.as_ref().unwrap().design().pcb();
            let parts: Vec<String> = s.lens.lit().map(|set| set.footprints.iter().map(|id| board.footprints.iter().find(|f| f.uuid == *id).unwrap().reference().to_owned()).collect()).unwrap_or_default();
            eprintln!("PROBE {project} {lens:?} {:?} nets={:?} parts={:?} highlighted={} dim={}", started.elapsed(), lit_nets(&s), parts, s.pcb.as_ref().unwrap().highlighted_count(), s.canvases[BOARD].scene.dim_normal);
            s.clear_lens();
        }
    }
    let _ = Action::ClearSelection;
}

use super::*;

const NECK_TRACK: &str = "  (segment (start 112.5474 77.5716) (end 106.1212 77.5716) (width 0.25) (layer \"F.Cu\") (net 1)";
const BESIDE: &str = "ffffffff-0000-4000-8000-000000000199";

fn with_minimum_connection(path: PathBuf, millimetres: f64) -> PathBuf {
    let pro = path.with_extension("kicad_pro");
    let mut project: Value = serde_json::from_str(&std::fs::read_to_string(&pro).unwrap()).unwrap();
    project["board"]["design_settings"]["rules"]["min_connection"] = json!(millimetres);
    std::fs::write(&pro, serde_json::to_string_pretty(&project).unwrap()).unwrap();
    path
}

fn board_with_a_net_2_track_at(name: &str, y: &str) -> PathBuf {
    let path = qa("connection_width_rules");
    std::fs::remove_file(path.with_extension("kicad_dru")).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    let track = format!("  (segment (start 112.5474 {y}) (end 106.1212 {y}) (width 0.25) (layer \"F.Cu\") (net 2) (tstamp {BESIDE}))\n");
    let at = text.find(NECK_TRACK).expect("the corpus board has the neck track");
    let end = at + text[at..].find('\n').unwrap() + 1;
    let named = path.with_file_name(format!("{name}.kicad_pcb"));
    std::fs::write(&named, format!("{}{track}{}", &text[..end], &text[end..])).unwrap();
    std::fs::rename(path.with_extension("kicad_pro"), named.with_extension("kicad_pro")).unwrap();
    with_minimum_connection(named, 0.2)
}

fn neck_findings_listing_the_net_2_track(path: &PathBuf) -> usize {
    let engine = Engine::open(path).unwrap();
    let beside = Kiid::parse(BESIDE).unwrap();
    compared(&Scene::of(engine.ax().scene_input().unwrap(), None)).iter().filter(|found| found.0.0 == "connection_width" && found.0.3.first() != Some(&beside) && found.0.3.contains(&beside)).count()
}

fn follows(about: &str, path: &PathBuf, edit: Value) {
    let dirty = edits_agree(about, path, &[edit]);
    assert!(dirty.iter().all(|boxes| boxes.is_some_and(|boxes| boxes > 0)), "{about} must take the update path: {dirty:?}");
}

#[test]
fn a_narrow_connection_finding_loses_a_deleted_track_of_another_net_in_the_scene() {
    let path = board_with_a_net_2_track_at("scene-neck-delete", "77.8316");
    assert!(neck_findings_listing_the_net_2_track(&path) > 0, "a neck finding of net 1 must list the net 2 track beside it, or the test proves nothing");
    follows("beside track deleted", &path, deleted(Kiid::parse(BESIDE).unwrap()));
}

#[test]
fn a_narrow_connection_finding_loses_a_track_of_another_net_that_moves_away_in_the_scene() {
    let path = board_with_a_net_2_track_at("scene-neck-away", "77.8316");
    assert!(neck_findings_listing_the_net_2_track(&path) > 0, "a neck finding of net 1 must list the net 2 track beside it, or the test proves nothing");
    follows("beside track moved away", &path, moves(BESIDE, "0mm", "5mm"));
}

#[test]
fn a_narrow_connection_finding_gains_a_track_of_another_net_that_moves_beside_it_in_the_scene() {
    let path = board_with_a_net_2_track_at("scene-neck-arrive", "80.8316");
    assert_eq!(neck_findings_listing_the_net_2_track(&path), 0, "the net 2 track starts out of reach of the neck, or the test proves nothing");
    follows("track moved beside the neck", &path, moves(BESIDE, "0mm", "-3mm"));
}

use std::collections::BTreeSet;

use kelvin_engine::action::find_action;
use rune::TextEdit;

use super::menubar::{self, Item};
use super::menu::target_of;
use super::{Target, listed};
use crate::shell::keymap::Action;
use crate::shell::{State, View};

const VIEWS: [View; 6] = [View::Board, View::Schematic, View::Symbol, View::Footprint, View::Gerber, View::Board3d];

fn entries(s: &State, path: &str, items: &[Item], out: &mut Vec<(String, &'static str, &'static str)>) {
    for item in items {
        match item {
            Item::S(title, sub) => entries(s, &format!("{path}{}{}", s.tr(title), menubar::STEP), sub, out),
            Item::A(name) => {
                if let Some(action) = find_action(name) {
                    out.push((format!("{path}{}", action.get_menu_label()), name, action.get_menu_label()));
                }
            }
            Item::L(name, label) => out.push((format!("{path}{label}"), name, label)),
            _ => {}
        }
    }
}

fn menu_entries(s: &State) -> Vec<(String, &'static str, &'static str)> {
    let mut out = Vec::new();
    for menu in menubar::bar(s) {
        entries(s, &format!("{}{}", s.tr(menu.0), menubar::STEP), menu.1, &mut out);
    }
    out
}

#[test]
#[ignore = "measure: cargo test -p kelvin-app --bin kelvin-app measure_the_palette_and_the_menus_before_the_merge -- --ignored --nocapture"]
fn measure_the_palette_and_the_menus_before_the_merge() {
    let mut s = State::blank();
    s.ui.advanced.extra_zone_display_modes = true;
    s.ui.advanced.enable_pcb_design_blocks = true;
    for view in VIEWS {
        s.set_view(view);
        let targets = listed(&s);
        let menu_hits: Vec<_> = menubar::groups(&s, "").into_iter().flat_map(|g| g.hits).collect();
        let menu_targets: Vec<&Target> = menu_hits.iter().map(|h| &h.target).collect();
        let both: Vec<&Target> = targets.iter().filter(|t| menu_targets.contains(t)).collect();
        let mut label_pairs = BTreeSet::new();
        for target in &both {
            let menu_label = menu_hits.iter().find(|h| h.target == **target).map(|h| h.label.clone()).unwrap_or_default();
            label_pairs.insert(format!("{target:?} menu={menu_label:?}"));
        }
        let mut counts: Vec<(&Target, usize)> = Vec::new();
        for target in targets.iter().chain(menu_hits.iter().map(|h| &h.target)) {
            match counts.iter_mut().find(|(held, _)| held == &target) {
                Some((_, n)) => *n += 1,
                None => counts.push((target, 1)),
            }
        }
        let duplicated: Vec<_> = counts.iter().filter(|(_, n)| *n > 1).collect();
        let mut stubs = BTreeSet::new();
        let mut out_of_palette = Vec::new();
        for (path, id, label) in menu_entries(&s) {
            match target_of(&s, id) {
                Some(Target::Menu(_)) | None => {
                    stubs.insert(format!("{id} ({path}) -> {:?}", target_of(&s, id)));
                }
                Some(target) => {
                    if !targets.contains(&target) {
                        out_of_palette.push(format!("{id} label={label} path={path} target={target:?}"));
                    }
                }
            }
        }
        eprintln!("MEASURE {view:?} runnables={} menu_hits={} both={} duplicated_targets={} stubs={} resolved_not_in_runnables={}", targets.len(), menu_hits.len(), both.len(), duplicated.len(), stubs.len(), out_of_palette.len());
        for line in &label_pairs {
            eprintln!("MEASURE both {view:?} {line}");
        }
        for line in &stubs {
            eprintln!("MEASURE stub {view:?} {line}");
        }
        for line in &out_of_palette {
            eprintln!("MEASURE out {view:?} {line}");
        }
        for query in ["export", "netlist", "footprints"] {
            s.ui.query = TextEdit::new(query);
            let hits = super::hits(&s);
            let mut seen: Vec<(&Target, usize)> = Vec::new();
            for hit in &hits {
                match seen.iter_mut().find(|(held, _)| *held == &hit.target) {
                    Some((_, n)) => *n += 1,
                    None => seen.push((&hit.target, 1)),
                }
            }
            let dups: Vec<String> = seen.iter().filter(|(_, n)| *n > 1).map(|(target, n)| format!("{target:?}x{n}")).collect();
            eprintln!("MEASURE query {view:?} {query:?} hits={} dup_targets={dups:?}", hits.len());
        }
        s.ui.query = TextEdit::new("");
    }
}

const KNOWN_STUBS: [(&str, &str); 1] = [("pcbnew.EditorControl.rescueAutosave", "KiCad binds the action to no handler; Kelvin offers to recover a newer autosave when the project opens")];

#[test]
fn every_menu_entry_resolves_and_is_listed_once_in_its_palette() {
    let mut s = State::blank();
    s.ui.advanced.extra_zone_display_modes = true;
    s.ui.advanced.enable_pcb_design_blocks = true;
    let mut failures = Vec::new();
    for view in VIEWS {
        s.set_view(view);
        for (path, id, label) in menu_entries(&s) {
            let target = target_of(&s, id);
            if KNOWN_STUBS.iter().any(|(stub, _)| *stub == id) {
                if !matches!(target, None | Some(Target::Menu(_))) {
                    failures.push(format!("{view:?} {path} {id}: stub now resolves to {target:?}, remove it from KNOWN_STUBS"));
                }
                continue;
            }
            let Some(target) = target else {
                failures.push(format!("{view:?} {path} {id}: does not resolve"));
                continue;
            };
            if matches!(target, Target::Menu(_)) {
                failures.push(format!("{view:?} {path} {id}: resolves to the inert Menu target"));
                continue;
            }
            let shown = crate::shell::chrome::ellipsis(s.tr(label));
            s.ui.query = TextEdit::new(&format!(">{shown}"));
            let hits = super::hits(&s);
            let found: Vec<_> = hits.iter().filter(|hit| hit.target == target).collect();
            if found.len() != 1 {
                failures.push(format!("{view:?} {path} {id} label={label:?}: palette lists {target:?} {} times; hits: {:?}", found.len(), hits.iter().map(|hit| (hit.target.clone(), hit.label.clone())).collect::<Vec<_>>()));
                continue;
            }
            let shown = crate::shell::chrome::ellipsis(s.tr(label));
            if !found[0].label.ends_with(&shown) {
                failures.push(format!("{view:?} {path} {id}: palette label {:?} does not end with the menu label {shown:?}", found[0].label));
            }
        }
    }
    s.ui.query = TextEdit::new("");
    assert!(failures.is_empty(), "menu entries the palette does not list once under their menu label:\n{}", failures.join("\n"));
}

fn board(s: &mut State, query: &str) -> Vec<super::Hit> {
    s.set_view(View::Board);
    s.ui.query = TextEdit::new(query);
    super::hits(s)
}

#[test]
fn a_title_of_the_engine_still_finds_the_menu_entry() {
    let mut s = State::blank();
    let hits = board(&mut s, ">Export footprints to a library");
    let found: Vec<_> = hits.iter().filter(|hit| hit.target == Target::Engine("board.export_footprints")).collect();
    assert_eq!(found.len(), 1, "{:?}", hits.iter().map(|hit| (hit.target.clone(), hit.label.clone())).collect::<Vec<_>>());
    assert!(found[0].label.starts_with(&format!("File{}", menubar::STEP)), "{:?}", found[0].label);
    assert!(found[0].label.ends_with("Footprints\u{2026}"), "{:?}", found[0].label);
}

#[test]
fn the_menu_label_wins_when_two_names_exist() {
    let mut s = State::blank();
    s.set_view(View::Schematic);
    s.ui.query = TextEdit::new("Netlist");
    let hits = super::hits(&s);
    let found: Vec<_> = hits.iter().filter(|hit| hit.target == Target::Command(Action::ExportNetlist)).collect();
    assert_eq!(found.len(), 1, "{:?}", hits.iter().map(|hit| (hit.target.clone(), hit.label.clone())).collect::<Vec<_>>());
    assert_eq!(found[0].label, format!("File{}Export{}Netlist\u{2026}", menubar::STEP, menubar::STEP));
}

const NAME_EXCEPTIONS: [(View, Action, &str); 0] = [];

#[test]
fn every_action_is_found_by_its_kicad_names() {
    let mut s = State::blank();
    let mut failures = Vec::new();
    let mut checked = 0usize;
    for view in VIEWS {
        s.set_view(view);
        let area = s.area();
        let mut names: Vec<(Action, &'static str)> = Vec::new();
        for bind in &s.keymap.binds {
            if bind.scope.applies(area) && !names.iter().any(|(action, _)| *action == bind.action) {
                if let Some(action) = find_action(bind.id) {
                    let friendly = action.get_friendly_name();
                    if !friendly.is_empty() {
                        names.push((bind.action, friendly));
                    }
                }
            }
        }
        for (action, friendly) in names {
            if NAME_EXCEPTIONS.iter().any(|(excepted_view, excepted_action, _)| *excepted_view == view && *excepted_action == action) {
                continue;
            }
            checked += 1;
            s.ui.query = TextEdit::new(&format!(">{friendly}"));
            let hits = super::hits(&s);
            let at = hits.iter().position(|hit| hit.target == Target::Command(action));
            if !at.is_some_and(|at| at < 5) {
                failures.push(format!("{view:?} {friendly:?} ({action:?}): at {at:?} in {:?}", hits.iter().map(|hit| (hit.target.clone(), hit.label.clone())).collect::<Vec<_>>()));
            }
        }
    }
    s.ui.query = TextEdit::new("");
    assert!(checked > 500, "only {checked} actions were checked");
    assert!(failures.is_empty(), "actions their KiCad friendly name does not find in the first five hits:\n{}", failures.join("\n"));
}

const WORDS: [(View, &str, Target, &str); 48] = [
    (View::Board, "gerber", Target::Command(Action::Plot), "Plot"),
    (View::Board, "gerbers", Target::Command(Action::Plot), "Plot"),
    (View::Board, "drill", Target::Command(Action::GenerateDrill), "Drill Files"),
    (View::Board, "excellon", Target::Command(Action::GenerateDrill), "Drill Files"),
    (View::Board, "pick and place", Target::Command(Action::GeneratePosition), "Component Placement"),
    (View::Board, "centroid", Target::Command(Action::GeneratePosition), "Component Placement"),
    (View::Board, "cpl", Target::Command(Action::GeneratePosition), "Component Placement"),
    (View::Board, "position file", Target::Command(Action::GeneratePosition), "Component Placement"),
    (View::Schematic, "bom", Target::Command(Action::GenerateBom), "Bill of Materials"),
    (View::Schematic, "bill of materials", Target::Command(Action::GenerateBom), "Bill of Materials"),
    (View::Board, "fill zones", Target::Command(Action::Command("pcbnew.ZoneFiller.zoneFillAll")), "Fill All Zones"),
    (View::Board, "fill all", Target::Command(Action::Command("pcbnew.ZoneFiller.zoneFillAll")), "Fill All Zones"),
    (View::Board, "unfill zones", Target::Command(Action::Command("pcbnew.ZoneFiller.zoneUnfillAll")), "Unfill All Zones"),
    (View::Board, "clear fills", Target::Command(Action::Command("pcbnew.ZoneFiller.zoneUnfillAll")), "Unfill All Zones"),
    (View::Board, "add via", Target::Command(Action::DrawVia), "Place Vias"),
    (View::Board, "place via", Target::Command(Action::DrawVia), "Place Vias"),
    (View::Board, "copper pour", Target::Command(Action::DrawZone), "Draw Filled Zones"),
    (View::Board, "add zone", Target::Command(Action::DrawZone), "Draw Filled Zones"),
    (View::Board, "add track", Target::Command(Action::RouteSingleTrack), "Route Single Track"),
    (View::Board, "trace", Target::Command(Action::RouteSingleTrack), "Route Single Track"),
    (View::Board, "diff pair", Target::Command(Action::RouteDiffPair), "Route Differential Pair"),
    (View::Schematic, "assign footprints", Target::Command(Action::AssignFootprints), "Assign Footprints"),
    (View::Schematic, "cvpcb", Target::Command(Action::AssignFootprints), "Assign Footprints"),
    (View::Schematic, "footprint assignment", Target::Command(Action::AssignFootprints), "Assign Footprints"),
    (View::Schematic, "annotate", Target::Command(Action::Annotate), "Annotate Schematic"),
    (View::Schematic, "annotation", Target::Command(Action::Annotate), "Annotate Schematic"),
    (View::Board, "forward annotate", Target::Command(Action::UpdatePcbFromSchematic), "Update PCB from Schematic"),
    (View::Board, "import netlist", Target::Command(Action::UpdatePcbFromSchematic), "Update PCB from Schematic"),
    (View::Board, "back annotate", Target::Command(Action::UpdateSchematicFromPcb), "Update Schematic from PCB"),
    (View::Schematic, "pcb editor", Target::Command(Action::ViewBoard), "PCB Editor"),
    (View::Schematic, "pcbnew", Target::Command(Action::ViewBoard), "PCB Editor"),
    (View::Schematic, "layout", Target::Command(Action::ViewBoard), "PCB Editor"),
    (View::Board, "schematic editor", Target::Command(Action::ViewSchematic), "Schematic Editor"),
    (View::Board, "eeschema", Target::Command(Action::ViewSchematic), "Schematic Editor"),
    (View::Board, "gerber viewer", Target::Command(Action::ViewGerber), "Gerber Viewer"),
    (View::Board, "gerbview", Target::Command(Action::ViewGerber), "Gerber Viewer"),
    (View::Schematic, "library manager", Target::Command(Action::ManageSymbolLibraries), "Manage Symbol Libraries"),
    (View::Schematic, "library tables", Target::Command(Action::ManageSymbolLibraries), "Manage Symbol Libraries"),
    (View::Board, "shortcuts", Target::Command(Action::Hotkeys), "Hotkeys"),
    (View::Board, "keyboard shortcuts", Target::Command(Action::Hotkeys), "Hotkeys"),
    (View::Board, "settings", Target::Command(Action::OpenPreferences), "Preferences"),
    (View::Board, "options", Target::Command(Action::OpenPreferences), "Preferences"),
    (View::Board, "layers", Target::Command(Action::ToggleLayers), "Appearance"),
    (View::Board, "layer manager", Target::Command(Action::ToggleLayers), "Appearance"),
    (View::Board, "run drc", Target::Command(Action::RunDrc), "Design Rules Checker"),
    (View::Board, "drc dialog", Target::Command(Action::RunDrc), "Design Rules Checker"),
    (View::Schematic, "run erc", Target::Command(Action::RunErc), "Electrical Rules Checker"),
    (View::Schematic, "erc dialog", Target::Command(Action::RunErc), "Electrical Rules Checker"),
];

const WORDS_MORE: [(View, &str, Target, &str); 12] = [
    (View::Schematic, "find and replace", Target::Command(Action::FindAndReplace), "Find and Replace"),
    (View::Board, "zoom fit", Target::Command(Action::ZoomFit), "Zoom to Fit"),
    (View::Board, "fit", Target::Command(Action::ZoomFit), "Zoom to Fit"),
    (View::Board, "ruler", Target::Command(Action::Measure), "Measure Tool"),
    (View::Board, "distance", Target::Command(Action::Measure), "Measure Tool"),
    (View::Board, "net highlight", Target::Command(Action::HighlightNet), "Highlight Net"),
    (View::Board, "pcb calculator", Target::Command(Action::ShowCalculator), "Calculator Tools"),
    (View::Board, "stackup", Target::Command(Action::BoardSetup), "Board Setup"),
    (View::Board, "net classes", Target::Command(Action::BoardSetup), "Board Setup"),
    (View::Board, "design rules", Target::Command(Action::BoardSetup), "Board Setup"),
    (View::Board, "3d", Target::Command(Action::View3d), "3D Viewer"),
    (View::Board, "model", Target::Command(Action::View3d), "3D Viewer"),
];

#[test]
fn the_words_of_a_kicad_user_find_their_command() {
    let mut s = State::blank();
    let mut failures = Vec::new();
    for (view, query, wanted, label) in WORDS.iter().chain(WORDS_MORE.iter()) {
        s.set_view(*view);
        s.ui.query = TextEdit::new(*query);
        let hits = super::hits(&s);
        let at = hits.iter().position(|hit| &hit.target == wanted && hit.label.contains(label));
        if !at.is_some_and(|at| at < 3) {
            failures.push(format!("{view:?} {query:?} (want {wanted:?} {label:?}): at {at:?} in {:?}", hits.iter().map(|hit| (hit.target.clone(), hit.label.clone())).collect::<Vec<_>>()));
        }
    }
    s.ui.query = TextEdit::new("");
    assert!(failures.is_empty(), "words that do not find their command in the first three hits:\n{}", failures.join("\n"));
}

#[test]
fn get_and_move_footprint_is_found_by_its_legacy_name() {
    let mut s = State::blank();
    let hits = board(&mut s, "get and move footprint");
    let at = hits.iter().position(|hit| hit.target == Target::Command(Action::GetAndMoveFootprint));
    assert!(at.is_some_and(|at| at < 3), "{:?}", hits.iter().map(|hit| (hit.target.clone(), hit.label.clone())).collect::<Vec<_>>());
}

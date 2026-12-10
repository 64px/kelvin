use std::collections::{BTreeMap, BTreeSet};

use kelvin_engine::action::find_action;
use rune::TextEdit;

use super::menubar::{self, Item};
use super::menu::target_of;
use super::{Target, listed};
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
        let menu_targets: BTreeSet<&Target> = menu_hits.iter().map(|h| &h.target).collect();
        let both: Vec<&Target> = targets.iter().filter(|t| menu_targets.contains(t)).collect();
        let mut label_pairs = BTreeSet::new();
        for target in &both {
            let menu_label = menu_hits.iter().find(|h| h.target == *target).map(|h| h.label.clone()).unwrap_or_default();
            label_pairs.insert(format!("{target:?} menu={menu_label:?}"));
        }
        let mut counts: BTreeMap<&Target, usize> = BTreeMap::new();
        for target in targets.iter().chain(menu_hits.iter().map(|h| &h.target)) {
            *counts.entry(target).or_default() += 1;
        }
        let duplicated: Vec<_> = counts.iter().filter(|(_, n)| **n > 1).collect();
        let mut stubs = BTreeSet::new();
        let mut out_of_palette = Vec::new();
        for (path, id, label) in menu_entries(&s) {
            match target_of(&s, id) {
                Some(target @ Target::Menu(_)) | None => {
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
            let seen: BTreeMap<&Target, usize> = hits.iter().fold(BTreeMap::new(), |mut seen, hit| {
                *seen.entry(&hit.target).or_default() += 1;
                seen
            });
            let dups: Vec<String> = seen.iter().filter(|(_, n)| **n > 1).map(|(target, n)| format!("{target:?}x{n}")).collect();
            eprintln!("MEASURE query {view:?} {query:?} hits={} dup_targets={dups:?}", hits.len());
        }
        s.ui.query = TextEdit::new("");
    }
}

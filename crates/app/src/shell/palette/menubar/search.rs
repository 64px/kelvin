use kelvin_engine::i18n::DEFAULT_LABEL;

use super::super::aliases;
use super::super::fuzzy;
use super::*;

pub(super) fn walk(s: &State, q: &str, path: &str, items: &'static [Item], hits: &mut Vec<Hit>) {
    for item in items {
        if let S(title, sub) = item {
            walk(s, q, &format!("{path}{}{STEP}", s.tr(title)), sub, hits);
            continue;
        }
        if matches!(item, Language) {
            language_hits(s, q, path, hits);
            continue;
        }
        if matches!(item, Plugins) {
            plugin_hits(s, q, path, hits);
            continue;
        }
        let Some((name, menu_label)) = label_of(item) else { continue };
        if !shown(s, name) { continue; }
        if EXTRA_ZONE_DISPLAY_MODES.contains(&name) && !s.ui.advanced.extra_zone_display_modes {
            continue;
        }
        if name == PCB_DESIGN_BLOCK_PANEL && !s.ui.advanced.enable_pcb_design_blocks {
            continue;
        }
        let target = if matches!(item, ViewAsPng) { Target::Command(Action::FootprintExportView) } else if name.is_empty() { Target::Menu(menu_label) } else { target_of(s, name).unwrap_or(Target::Menu(name)) };
        let label = format!("{path}{}", crate::shell::chrome::ellipsis(s.tr(menu_label)));
        let via_label = fuzzy(q, &label);
        let Some((score, matched)) = via_label.or_else(|| aliases::best_for_id(s, &target, name, q).map(|score| (score, Vec::new()))) else { continue };
        let disabled = disabled(s, &target);
        let meta = match (&target, disabled) {
            (_, Some(reason)) => reason.to_owned(),
            (Target::Command(action), None) if CHECKS.contains(&name) => checked(s, *action).map_or_else(String::new, |on| if on { "On" } else { "Off" }.to_owned()),
            (_, None) => String::new(),
        };
        hits.push(Hit { target, label, matched, meta, score, disabled });
    }
}

fn plugin_hits(s: &State, q: &str, path: &str, hits: &mut Vec<Hit>) {
    let rows = crate::shell::plugin_runner::ordered(&s.plugins.entries, &s.ui.pcbnew.action_plugins);
    for (entry, _) in &rows {
        let label = format!("{path}{}", entry.name);
        let Some((score, matched)) = fuzzy(q, &label) else { continue };
        hits.push(Hit { target: Target::Plugin(entry.index), label, matched, meta: entry.description.clone(), score, disabled: None });
    }
}

fn language_hits(s: &State, q: &str, path: &str, hits: &mut Vec<Hit>) {
    let title = s.tr("Set Language");
    for (index, language) in language::languages() {
        let shown = if language == DEFAULT_LABEL { s.tr(language) } else { language };
        let label = format!("{path}{title}{STEP}{shown}");
        let Some((score, matched)) = fuzzy(q, &label) else { continue };
        let meta = if s.is_selected_language(language) { "On" } else { "Off" }.to_owned();
        hits.push(Hit { target: Target::Language(index), label, matched, meta, score, disabled: None });
    }
}

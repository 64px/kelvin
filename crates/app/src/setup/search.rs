use rune::{El, Key, Tx, col, text};
use rune_kit::{TextInput, glyphs};

use super::{Body, Dialog, Page, dialog};
use crate::shell::{State, chrome};
use crate::theme::{space, text as ty};

impl Page {
    pub(super) fn matches(&self, query: &str) -> bool {
        let matches = |label: &str| label.to_lowercase().contains(query);
        query.is_empty() || matches(self.title) || matches(self.group) || self.body.labels().into_iter().any(matches)
    }
}

impl Body {
    fn labels(&self) -> Vec<&str> {
        match self {
            Self::Layers(d) => d.labels(),
            Self::Stackup(_) => vec![
                "Copper layers", "Impedance controlled", "Add dielectric layer", "Remove dielectric layer", "Layer", "Type",
                "Material", "Thickness", "Lock the thickness", "Color", "Epsilon R", "Loss tangent", "Board thickness from stackup", "Adjust dielectric thickness",
            ],
            Self::Finish(_) => vec!["Copper finish", "Edge card connectors", "Plated board edge"],
            Self::MaskPaste(d) => d.labels(),
            Self::Hatch(_) => vec!["Zone hatched fill offsets", "Layer", "X offset", "Y offset"],
            Self::Defaults(d) => d.labels(),
            Self::Formatting(d) => d.labels(),
            Self::TextVariables(_) => vec!["Variable name", "Text substitution"],
            Self::Constraints(d) => d.labels(),
            Self::Sizes(d) => d.labels(),
            Self::Teardrops(d) => d.labels(),
            Self::Tuning(d) => d.labels(),
            Self::Profiles(_) => vec![
                "Name", "Type", "Target impedance", "Enable time domain tuning", "Global unit delay", "Track propagation", "Via propagation",
                "Via delay overrides", "Signal layer from", "Signal layer to", "Top reference", "Bottom reference", "Track width",
                "Diff pair gap", "Unit delay", "Via layer from", "Via layer to",
            ],
            Self::NetClasses(d) => d.labels(),
            Self::ComponentClasses(d) => d.labels(),
            Self::Rules(_) => vec!["Rule editor", "Check rule syntax", "Syntax help", "Add rule"],
            Self::Severities(d) => {
                let mut labels = vec!["Error", "Warning", "Ignore"];
                for rule in &d.rules {
                    labels.extend(rule.heading.as_deref());
                    labels.push(&rule.title);
                    if rule.pin_map {
                        labels.push("From Pin Conflicts Map");
                    }
                }
                labels
            }
            Self::Embedded(_) => vec!["Embed fonts", "Add file", "Remove file", "Extract file"],
            Self::SchFormatting(d) => d.labels(),
            Self::SchAnnotation(d) => d.labels(),
            Self::FieldNames(_) => vec!["Project field name templates", "Name", "Visible", "URL"],
            Self::PinMap(d) => d.labels(),
            Self::Buses(_) => vec!["Bus definitions", "Alias", "Members", "Net or nested bus name"],
            Self::BomPresets(_) => vec!["Bill of materials presets", "Bill of materials formatting presets", "Name"],
        }
    }
}

pub(super) fn field(d: &Dialog) -> El {
    let search = TextInput::new(&d.search)
        .width(None)
        .label("Search settings")
        .placeholder("Search settings")
        .height(space::ROW_H)
        .leading_icon(&glyphs::SEARCH)
        .on_edit(|s: &mut State| &mut dialog(s).search)
        .on_change(|_: &mut State, tx| tx.scroll_to_instant("setup-tree", 0.0, 0.0))
        .on_key(|s: &mut State, event, tx| {
            let d = dialog(s);
            if event.key != Key::Escape || d.search.text.is_empty() || d.search.preedit().is_some() {
                return false;
            }
            d.search.clear();
            tx.scroll_into_view(format!("setup-page-{}", d.current));
            true
        })
        .on_submit(|s: &mut State, tx| {
            let d = dialog(s);
            let query = d.search.text.trim().to_lowercase();
            if let Some(index) = d.pages.iter().position(|page| page.matches(&query)) {
                d.select(index);
                tx.focus_when_shown(format!("setup-page-{index}"), true);
            }
        });
    let search = if d.search.text.is_empty() { search } else { search.clear_button().on_action(clear) };
    let search = search.build(if d.search.text.is_empty() { &d.hint } else { &d.kit }).key("setup-search");
    col().h(space::HEADER_H).px(space::ROW_PAD).justify_center().child(search)
}

pub(super) fn no_results(s: &State) -> El {
    let c = &s.theme.c;
    col().gap(space::ROW_PAD).px(space::ROW_PAD)
        .child(text("No matching settings").font(ty::LABEL).color(c.ink_muted))
        .child(chrome::button(&s.theme.kit, "setup-clear", "Clear search", chrome::Weight::Secondary)
            .on_press_tx(clear))
}

fn clear(s: &mut State, tx: &mut Tx) {
    let d = dialog(s);
    d.search.clear();
    tx.scroll_into_view(format!("setup-page-{}", d.current));
    tx.focus_when_shown("setup-search", true);
}

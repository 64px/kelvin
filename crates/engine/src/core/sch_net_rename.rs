use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::font::strings::{EscapeContext, escape_string};
use crate::geom::V2;
use crate::kiid::Kiid;
use crate::sch::common::unescape_string;
use crate::sch::connectivity::connection::is_bus_label;
use crate::sch::connectivity::design::Design as Resolver;
use crate::sch::connectivity::graph::{ConnectionGraph, SgId};
use crate::sch::connectivity::items::ItemType;
use crate::sch::field::FieldId;
use crate::sch::label::LabelKind;
use crate::sch::lib_symbol::PowerKind;
use crate::sch::screen::SchItem;

use super::args::{ArgDef, ArgKind, Args};
use super::commands::CommandDef;
use super::commit::Commit;
use super::design::{DocId, Item};
use super::sch_connection::recalculate;
use super::CommandError;

pub(super) const NET_RENAME: CommandDef = CommandDef {
    name: "net.rename",
    effects: &[],
    title: "Rename a net everywhere",
    description: "Renames the net named by `from` (as find prints it, without escapes) to `to` on every sheet in one undo \
                  step: every label, power symbol and sheet pin that carries the name is set, a sheet pin and its \
                  hierarchical label together. A carrier with another name on the same net is left and listed in \
                  `warnings`; a power flag, whose name is the library's, is listed in `left_undone`. The board is not \
                  touched; when the design has a board the reply's `next` is board.update_from_schematic. Refuses when \
                  `to` already names another net, unless `merge` is true, which joins the nets. With `preview` the \
                  reply lists what would change and nothing changes.",
    args: &[
        ArgDef::new("from", ArgKind::Text, "The net name, as find prints it.").required(),
        ArgDef::new("to", ArgKind::Text, "The new net name.").required(),
        ArgDef::new("merge", ArgKind::Bool, "Join the renamed net with the net that already has the new name.").default("false"),
        ArgDef::new("preview", ArgKind::Bool, "List the changes without applying them.").default("false"),
    ],
    kicad_actions: &[],
    run: net_rename,
};

enum Edit {
    Label { holder: Kiid, stored: String },
    SheetPin { holder: Kiid, pin: Kiid, stored: String },
    PowerSymbol { holder: Kiid, stored: String },
}

struct Carrier {
    doc: DocId,
    edit: Edit,
    sheet: String,
    kind: &'static str,
    at: V2,
    id: Kiid,
}

fn sheet_prefix(resolver: &Resolver, sheet: usize) -> String {
    resolver.path_human_readable(sheet, false, false)
}

fn sheet_text(resolver: &Resolver, sheet: usize) -> String {
    let prefix = sheet_prefix(resolver, sheet);
    let trimmed = prefix.trim_end_matches('/');
    if trimmed.is_empty() { "/".to_string() } else { trimmed.to_string() }
}

fn local_part(to: &str, prefix: &str) -> String {
    if let Some(rest) = to.strip_prefix(prefix) {
        return rest.to_string();
    }
    if to.starts_with('/') {
        return to.rsplit('/').next().unwrap_or(to).to_string();
    }
    to.to_string()
}

fn global_part(to: &str) -> String {
    if to.starts_with('/') { to.rsplit('/').next().unwrap_or(to).to_string() } else { to.to_string() }
}

fn pads(graph: &ConnectionGraph, sgs: &[SgId]) -> usize {
    let mut seen = std::collections::BTreeSet::new();
    let mut count = 0;
    for &sg in sgs {
        for &item in &graph.subgraphs[sg].items {
            if graph.item(item).ty == ItemType::Pin && seen.insert(item) {
                count += 1;
            }
        }
    }
    count
}

fn sg_is_global(graph: &ConnectionGraph, sg: SgId) -> bool {
    let Some(driver) = graph.subgraphs[sg].driver else { return false };
    match graph.item(driver).ty {
        ItemType::Label(LabelKind::Global) => true,
        ItemType::Pin => graph.item(driver).pin.as_ref().is_some_and(|pin| pin.is_global_power()),
        _ => false,
    }
}

fn row(carrier: &Carrier) -> Value {
    json!({
        "sheet": carrier.sheet,
        "kind": carrier.kind,
        "at": [f64::from(carrier.at.x) / 10_000.0, f64::from(carrier.at.y) / 10_000.0],
        "id": carrier.id.to_string(),
    })
}

fn net_rename(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    let from = args.text("from").to_string();
    let to = args.text("to").to_string();
    let merge = args.bool("merge");
    let preview = args.bool("preview");
    if from.is_empty() {
        return Err(CommandError::argument("from", "the name is empty".to_string()));
    }
    if to.is_empty() {
        return Err(CommandError::argument("to", "the name is empty".to_string()));
    }
    if from == to {
        return Err(CommandError::argument("to", format!("the net is already named {from:?}")));
    }
    if commit.design().schematic.is_none() {
        return Err(CommandError::Refused("the project has no schematic".to_string()));
    }
    let design = commit.design();
    let resolver = Resolver::new(design.schematic(), Vec::new(), design.text_vars.clone());
    let graph = recalculate(design, &resolver);

    let mut names: BTreeMap<String, Vec<SgId>> = BTreeMap::new();
    for (key, sgs) in &graph.net_name_to_subgraphs {
        names.entry(unescape_string(key)).or_default().extend(sgs.iter().copied());
    }
    let Some(matched_names) = names.get(&from).cloned() else {
        return Err(CommandError::argument("from", format!("no net named {from:?}")));
    };
    let matched: BTreeSet<SgId> = matched_names.iter().copied().collect();

    let mut candidates: BTreeSet<String> = BTreeSet::new();
    candidates.insert(to.clone());
    for &sg in &matched {
        let prefix = sheet_prefix(&resolver, graph.subgraphs[sg].sheet);
        if sg_is_global(&graph, sg) {
            candidates.insert(global_part(&to));
        } else {
            candidates.insert(format!("{}{}", prefix, local_part(&to, &prefix)));
        }
    }
    let mut hit: Option<(String, usize)> = None;
    for (name, sgs) in &names {
        if candidates.contains(name) && !sgs.iter().all(|sg| matched.contains(sg)) {
            hit = Some((name.clone(), pads(&graph, sgs)));
            break;
        }
    }
    let near: Vec<String> = names
        .keys()
        .filter(|name| name.as_str() != to.as_str() && !candidates.contains(*name) && name.to_lowercase() == to.to_lowercase())
        .cloned()
        .collect();
    let mut joined: Option<Value> = None;
    if let Some((hit_name, hit_pads)) = &hit {
        if merge {
            joined = Some(json!({ "with": hit_name, "pads": hit_pads }));
        } else {
            let mut message = format!("net {hit_name} exists with {hit_pads} pads; rename would join it with {from} ({} pads)", pads(&graph, &matched_names));
            if let Some(other) = near.first() {
                message.push_str(&format!("; {other} differs only by case and is a different net"));
            }
            message.push_str("; pass merge: true to join them, or pick another name");
            return Err(CommandError::Refused(message));
        }
    }

    let mut carriers: BTreeMap<String, Carrier> = BTreeMap::new();
    let mut warnings: Vec<Value> = Vec::new();
    let mut left_undone: Vec<Value> = Vec::new();
    let mut seen_power: BTreeSet<Kiid> = BTreeSet::new();
    let mut seen_warning: BTreeSet<Kiid> = BTreeSet::new();

    for &sg in &matched {
        let subgraph = &graph.subgraphs[sg];
        let sheet = subgraph.sheet;
        let sheet_name = sheet_text(&resolver, sheet);
        let prefix = sheet_prefix(&resolver, sheet);
        let Some(conn) = subgraph.driver_connection else { continue };
        let match_name = unescape_string(graph.conns.name(conn, true));
        if subgraph.is_bus_member {
            warnings.push(json!({ "sheet": sheet_name, "kind": "bus_member", "at": [0.0, 0.0], "id": serde_json::Value::Null, "text": from, "reason": "bus names are not renamed" }));
            continue;
        }
        for &item_id in &subgraph.items {
            let item = graph.item(item_id);
            let doc = DocId::Screen(item.screen);
            match item.ty {
                ItemType::Label(kind) if kind != LabelKind::Directive => {
                    let SchItem::Label(label) = &resolver.screen(item.screen).items[item.index] else { continue };
                    let shown = unescape_string(&label.text.text);
                    let at = [f64::from(label.text.pos.x) / 10_000.0, f64::from(label.text.pos.y) / 10_000.0];
                    let kind_name = match kind {
                        LabelKind::Local => "label",
                        LabelKind::Global => "global_label",
                        LabelKind::Hierarchical => "hierarchical_label",
                        _ => "label",
                    };
                    if is_bus_label(&label.text.text) {
                        if seen_warning.insert(label.uuid) {
                            warnings.push(json!({ "sheet": sheet_name, "kind": kind_name, "at": at, "id": label.uuid.to_string(), "text": shown, "reason": "bus label; bus names are not renamed" }));
                        }
                    } else if shown == match_name {
                        let local = if kind == LabelKind::Global { global_part(&to) } else { local_part(&to, &prefix) };
                        let stored = escape_string(&local, EscapeContext::NetName);
                        carriers.insert(
                            label.uuid.to_string(),
                            Carrier { doc, edit: Edit::Label { holder: label.uuid, stored }, sheet: sheet_name.clone(), kind: kind_name, at: label.text.pos, id: label.uuid },
                        );
                    } else if seen_warning.insert(label.uuid) {
                        warnings.push(json!({ "sheet": sheet_name, "kind": kind_name, "at": at, "id": label.uuid.to_string(), "text": shown, "reason": "another name on the same net" }));
                    }
                }
                ItemType::SheetPin => {
                    let SchItem::Sheet(sheet_item) = &resolver.screen(item.screen).items[item.index] else { continue };
                    let pin = &sheet_item.pins[item.sub];
                    let shown = unescape_string(&pin.text.text);
                    let at = [f64::from(pin.text.pos.x) / 10_000.0, f64::from(pin.text.pos.y) / 10_000.0];
                    if shown == match_name {
                        let child_prefix = resolver
                            .child_sheet(sheet, (item.screen, item.index))
                            .map_or_else(|| "/".to_string(), |child| sheet_prefix(&resolver, child));
                        let local = local_part(&to, &child_prefix);
                        let stored = escape_string(&local, EscapeContext::NetName);
                        carriers.insert(
                            pin.uuid.to_string(),
                            Carrier { doc, edit: Edit::SheetPin { holder: sheet_item.uuid, pin: pin.uuid, stored }, sheet: sheet_name.clone(), kind: "sheet_pin", at: pin.text.pos, id: pin.uuid },
                        );
                    } else if seen_warning.insert(pin.uuid) {
                        warnings.push(json!({ "sheet": sheet_name, "kind": "sheet_pin", "at": at, "id": pin.uuid.to_string(), "text": shown, "reason": "another name on the same net" }));
                    }
                }
                ItemType::Pin => {
                    let Some(pin_data) = item.pin.as_ref() else { continue };
                    if !pin_data.is_power() {
                        continue;
                    }
                    let symbol = resolver.symbol(item.screen, item.index);
                    let Some(lib) = resolver.lib_symbol(item.screen, symbol) else { continue };
                    if lib.power == PowerKind::Normal {
                        continue;
                    }
                    if !seen_power.insert(symbol.uuid) {
                        continue;
                    }
                    let at = [f64::from(item.start.x) / 10_000.0, f64::from(item.start.y) / 10_000.0];
                    if symbol.lib_id.item_name.eq_ignore_ascii_case("PWR_FLAG") {
                        left_undone.push(json!({ "sheet": sheet_name, "kind": "power_symbol", "at": at, "id": symbol.uuid.to_string(), "reason": "its name is the library's" }));
                        continue;
                    }
                    let value = symbol
                        .fields
                        .iter()
                        .find(|field| field.id == FieldId::Value)
                        .map_or_else(String::new, |field| unescape_string(&field.text.text));
                    if value == match_name {
                        let local = if lib.power == PowerKind::Global { global_part(&to) } else { local_part(&to, &prefix) };
                        carriers.insert(
                            symbol.uuid.to_string(),
                            Carrier { doc, edit: Edit::PowerSymbol { holder: symbol.uuid, stored: local }, sheet: sheet_name.clone(), kind: "power_symbol", at: item.start, id: symbol.uuid },
                        );
                    } else if seen_warning.insert(symbol.uuid) {
                        warnings.push(json!({ "sheet": sheet_name, "kind": "power_symbol", "at": at, "id": symbol.uuid.to_string(), "text": value, "reason": "another name on the same net" }));
                    }
                }
                _ => {}
            }
        }
    }

    if hit.is_none() {
        for other in &near {
            warnings.push(json!({ "text": other, "reason": "differs only by case; the names are different nets" }));
        }
    }

    if !preview {
        for carrier in carriers.values() {
            match &carrier.edit {
                Edit::Label { holder, stored } => {
                    let stored = stored.clone();
                    commit.modify(carrier.doc, *holder, |item| {
                        if let Item::Sch(SchItem::Label(label)) = item {
                            label.text.text = stored;
                        }
                    })?;
                }
                Edit::SheetPin { holder, pin, stored } => {
                    let (pin, stored) = (*pin, stored.clone());
                    commit.modify(carrier.doc, *holder, |item| {
                        if let Item::Sch(SchItem::Sheet(sheet)) = item
                            && let Some(found) = sheet.pins.iter_mut().find(|candidate| candidate.uuid == pin)
                        {
                            found.text.text = stored;
                        }
                    })?;
                }
                Edit::PowerSymbol { holder, stored } => {
                    let stored = stored.clone();
                    commit.modify(carrier.doc, *holder, |item| {
                        if let Item::Sch(SchItem::Symbol(symbol)) = item
                            && let Some(field) = symbol.fields.iter_mut().find(|field| field.id == FieldId::Value)
                        {
                            field.set_text(&stored);
                        }
                    })?;
                }
            }
        }
    }

    let mut ordered: Vec<&Carrier> = carriers.values().collect();
    ordered.sort_by(|a, b| (a.sheet.as_str(), a.kind, a.at.x, a.at.y, a.id).cmp(&(b.sheet.as_str(), b.kind, b.at.x, b.at.y, b.id)));
    let mut rows: Vec<Value> = ordered.into_iter().map(row).collect();
    let total = rows.len();
    rows.truncate(40);
    let mut reply = json!({
        "from": from,
        "to": to,
        "changed": rows,
        "warnings": warnings,
        "left_undone": left_undone,
    });
    if total > 40 {
        reply["more"] = json!(total - 40);
    }
    if let Some(joined) = joined {
        reply["joined"] = joined;
    }
    if commit.design().board.is_some() {
        reply["next"] = json!("board.update_from_schematic");
    }
    commit.output(reply);
    Ok(())
}

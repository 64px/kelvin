use crate::shell::feedback::Kind;
pub(in crate::shell) mod edit;
pub(crate) mod inspect;
mod panel;
mod run;

pub use edit::{CheckPick, pick};
pub use panel::{dock_body, dock_header, overlay};
pub use run::{Checker, Checks, Row, Section, erc_scene_finish, seed_erc_error};
use inspect::Block;

use rune::{Color, Cursor, Drag, El, Phase, ScrollSpec, col, el, row, spacer, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit};

use super::keymap::Action;
use super::model::Severity;
use super::State;
use crate::theme::{Colors, kit, motion, radius, space, text as ty};

pub fn row_key(id: u32) -> String {
    format!("violation{id}")
}

pub fn severity_mark(severity: Severity, c: &Colors) -> El {
    match severity {
        Severity::Error => el().size(8.0, 8.0).radius(radius::FULL).fill(c.error),
        Severity::Warning => el().size(7.0, 7.0).radius(radius::MARK).fill(c.warning).rotate(std::f32::consts::FRAC_PI_4),
        Severity::Exclusion => el().size(8.0, 8.0).radius(radius::FULL).border(1.25, c.ink_muted),
    }
}

pub(super) fn panel_kit(c: &Colors) -> Kit {
    let mut k = kit(c);
    k.ty.ui = ty::LABEL;
    k.ty.ui_medium = ty::LABEL_STRONG;
    k.ty.ui_compact = ty::LABEL;
    k
}

pub(crate) fn follow(s: &mut State, target: &str) {
    match target {
        "CUSTOM_RULES" => s.run(Action::DrcRuleEditor),
        "DRC" => s.run(Action::RunDrc),
        _ => s.say(Kind::Info, "Footprint libraries", "The library tables are the files fp-lib-table of the project and of the user settings. Open the library tables in the project manager to edit them."),
    }
}

pub(crate) fn report_block(block: &Block, k: &Kit, c: &Colors) -> El {
    match block {
        Block::Heading(title) => text(title.clone()).font(ty::LABEL_STRONG).color(c.ink).wrap(),
        Block::Item(item) => row().gap(6.0).pl(4.0).child(el().size(4.0, 4.0).mt(6.0).radius(radius::FULL).fill(c.ink_muted)).child(text(item.replace('_', "_\u{200b}")).font(ty::LABEL).color(c.ink_muted).wrap().shrink()),
        Block::Text(line) => text(line.clone()).font(ty::LABEL).color(c.ink).wrap(),
        Block::Link { before, label, target } => {
            let target = target.clone();
            let link = Button::new(label.clone()).variant(ButtonVariant::Ghost).control_size(ControlSize::Regular).on_press(move |s: &mut State| follow(s, &target)).build(k);
            col().child(text(before.clone()).font(ty::LABEL).color(c.ink).wrap()).child(row().child(link))
        }
        Block::Gap => el().h(4.0),
    }
}

fn report_chip(key: String, label: &str, on: bool, c: &Colors, pick: impl Fn(&mut State) + 'static) -> El {
    row().key(key)
        .h(24.0)
        .px(8.0)
        .items_center()
        .radius(radius::TIP)
        .fill(if on { c.active } else { Color::TRANSPARENT })
        .hover(c.hover).press(c.pressed)
        .cursor(Cursor::Pointer)
        .motion(motion::FAST)
        .role("tab")
        .checked(on)
        .label(label.to_owned())
        .focusable(true)
        .on_press_tx(move |s: &mut State, tx| {
            tx.instant();
            pick(s);
        })
        .child(text(label.to_owned()).font(ty::LABEL).color(if on { c.ink } else { c.ink_muted }))
}

fn visual_diff(report: &inspect::Inspection, c: &Colors) -> Option<El> {
    use inspect::Shown;
    let visual = report.visual.as_ref()?;
    let canvas = el()
        .key("checks-visual")
        .w(inspect::VISUAL_W)
        .h(inspect::VISUAL_H)
        .radius(radius::ROW)
        .fill(c.well)
        .clip_rounded(radius::ROW)
        .children(visual.drawn.then(|| rune::effect(kelvin_app::canvas::CANVAS_MARK + super::PREVIEW as u32).w_full().h_full()));
    let chips = [(Shown::Schematic, visual.first_label()), (Shown::Both, "Both"), (Shown::Library, "Library")].map(|(shown, label)| {
        report_chip(format!("checks-visual-{label}"), label, visual.is_shown(shown), c, move |s: &mut State| s.set_visual_shown(shown))
    });
    let slider = matches!(visual.subject, inspect::VisualSubject::Footprint { .. }).then(|| blend_slider(visual.blend, c));
    Some(col().gap(6.0).child(canvas).children(slider).child(row().gap(2.0).role("tablist").label("Show").children(chips)))
}

fn blend_slider(blend: u8, c: &Colors) -> El {
    const TRACK_H: f32 = 4.0;
    const KNOB: f32 = 10.0;
    let track = row()
        .key("checks-visual-blend")
        .items_center()
        .grow(1.0)
        .h(space::ROW_H)
        .cursor(Cursor::Grab)
        .help(format!("Blend the board footprint into the library footprint: {blend}%"))
        .on_drag(|s: &mut State, d: &mut Drag, _| {
            if d.phase == Phase::Up && d.cancelled() {
                return;
            }
            s.set_visual_blend(((d.x / d.w).clamp(0.0, 1.0) * 100.0).round() as u8);
        })
        .child(el().grow(f32::from(blend)).h(TRACK_H).radius(radius::MARK).fill(c.ink_muted))
        .child(el().size(KNOB, KNOB).radius(KNOB / 2.0).fill(c.ink))
        .child(el().grow(f32::from(100 - blend)).h(TRACK_H).radius(radius::MARK).fill(c.ink.alpha(0.1)));
    row().gap(6.0).items_center().child(text("Board").font(ty::LABEL).color(c.ink_muted)).child(track).child(text("Library").font(ty::LABEL).color(c.ink_muted))
}

pub(super) fn inspection(s: &State, k: &Kit, c: &Colors) -> Option<El> {
    let report = s.checks.inspection.as_ref()?;
    let page = report.shown()?;
    let close = Button::new("Close")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Regular)
        .on_press(|s: &mut State| s.checks.inspection = None)
        .build(k)
        .key("checks-inspection-close");
    let pages = (report.pages.len() > 1).then(|| {
        row().flex_wrap().gap(2.0).role("tablist").children(report.pages.iter().enumerate().map(|(i, page)| {
            report_chip(format!("checks-inspection-page-{i}"), &page.title, i == report.page, c, move |s: &mut State| {
                if let Some(report) = s.checks.inspection.as_mut() {
                    report.page = i;
                    report.layer = 0;
                }
            })
        }))
    });
    let layers = (!page.layers.is_empty()).then(|| {
        row().flex_wrap().gap(2.0).role("tablist").label("Layer").children(page.layers.iter().enumerate().map(|(i, (name, _))| {
            report_chip(format!("checks-inspection-layer-{i}"), name, i == report.layer, c, move |s: &mut State| {
                if let Some(report) = s.checks.inspection.as_mut() {
                    report.layer = i;
                }
            })
        }))
    });
    let answer = report.answer();
    let answer = (!answer.is_empty()).then(|| col().key("checks-inspection-answer").gap(2.0).children(answer.into_iter().map(|line| text(line).font(ty::LABEL_STRONG).color(c.ink).wrap())));
    let trace = col().key("checks-inspection-trace").gap(2.0).children(page.shown(report.layer).iter().map(|block| report_block(block, k, c)));
    let trace = col().shrink().max_h(260.0).scroll(ScrollSpec { stick_bottom: false }).child(trace);
    let visual = (page.title == "Visual").then(|| visual_diff(report, c)).flatten();
    let trace = if visual.is_some() { None } else { Some(trace) };
    Some(
        col().key("checks-inspection")
            .gap(8.0)
            .transition(motion::fade(motion::FAST, motion::FAST_EXIT))
            .child(row().items_center().child(text(report.title.clone()).font(ty::LABEL_STRONG).color(c.ink)).child(spacer()).child(close))
            .children(pages)
            .children(layers)
            .children(answer)
            .children(visual)
            .children(trace),
    )
}

pub fn scene(s: &mut State, name: &str) {
    match name {
        "not-run" => {
            s.show_checker(Checker::Design);
            s.ui.checks_open = true;
        }
        "sheet" => {
            s.set_view(super::View::Schematic);
            s.run(Action::RunErc);
        }
        "filtered" => {
            s.run(Action::RunErc);
            s.toggle_severity(kelvin_engine::jobs::RPT_SEVERITY_ERROR);
            s.toggle_severity(kelvin_engine::jobs::RPT_SEVERITY_WARNING);
        }
        "parity" => {
            s.set_view(super::View::Board);
            s.checks.test_footprints = true;
            s.run(Action::RunDrc);
            s.show_page(Section::Parity);
        }
        "ignored" => {
            s.run(Action::RunErc);
            s.show_page(Section::Ignored);
        }
        "detail" | "comment" | "excluded" | "menu" => marked(s, name),
        "power-flag-menu" => power_flag(s, false),
        "power-flag-added" => power_flag(s, true),
        name if name.starts_with("inspect-") => inspected(s, name),
        "drc-path" => {
            if let Ok(opened) = super::open::open(std::path::Path::new(hole_clearance_board_path()), s.look(), None) {
                s.install(opened);
            }
            s.set_view(super::View::Board);
            s.run(Action::RunDrc);
            s.wait_for_check();
            let paths = |s: &State, apart: bool| s.checks.drc.as_ref().and_then(|f| f.markers.markers.iter().position(|m| m.drawn() && m.path.is_some_and(|(a, b)| (a != b) == apart)));
            if let Some(index) = paths(s, true).or_else(|| paths(s, false)) {
                let Some(id) = s.checks.id_at(Checker::Design, index) else { return };
                s.travel_to_violation(id);
                let at = s.doc.violations.iter().find(|v| v.id == id).map(|v| v.at);
                if let Some(at) = at {
                    let reach = kelvin_engine::geom::V2::new(PATH_REACH_NM, PATH_REACH_NM);
                    s.probe_to(at - reach, at + reach, false);
                }
            }
        }
        "refill" => {
            s.set_view(super::View::Board);
            s.checks.refill_zones = true;
            s.run(Action::RunDrc);
            let fill_started = |s: &State| s.checks.running.as_ref().is_some_and(|running| running.progress.message().ends_with("zone fills..."));
            for _ in 0..1000 {
                if fill_started(s) {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        "drc" => {
            s.set_view(super::View::Board);
            s.run(Action::RunDrc);
            s.wait_for_check();
            s.ui.selected_violation = s.doc.violations.first().map(|v| v.id);
        }
        "stale" => {
            s.set_view(super::View::Board);
            s.run(Action::RunDrc);
            s.wait_for_check();
            s.engine_call(kelvin_engine::core::Call { command: "zone.unfill".into(), args: serde_json::json!({}) });
        }
        "problem" => {
            s.set_view(super::View::Board);
            s.run(Action::RunDrc);
            s.wait_for_check();
            s.checks.problem = Some(run::Problem {
                checker: Checker::Design,
                text: "DRC incomplete: the custom rules file could not be read (line 12: expected a layer name). The other tests ran.".to_owned(),
                rules: true,
            });
        }
        "drc-selected" => {
            s.set_view(super::View::Board);
            s.run(Action::RunDrc);
            s.wait_for_check();
            let footprint = s.engine.as_ref().and_then(|engine| engine.design().pcb().footprints.first().map(|fp| fp.uuid));
            if let Some(id) = footprint {
                s.set_selection(std::iter::once(id).collect());
            }
        }
        _ => {}
    }
}

fn hole_clearance_board_path() -> &'static str {
    crate::test_ref::corpus("kicad/qa/data/pcbnew/issue24355/issue24355.kicad_pro")
}
const PATH_REACH_NM: i32 = 400_000;

fn rival_tracks(s: &State) -> Option<(kelvin_engine::kiid::Kiid, kelvin_engine::kiid::Kiid)> {
    use kelvin_engine::pcb::track::BoardTrack;
    let engine = s.engine.as_ref()?;
    let tracks: Vec<_> = engine.design().pcb().tracks.iter().filter_map(|t| if let BoardTrack::Track(t) = t { Some((t.uuid, t.net, t.layer)) } else { None }).collect();
    tracks.iter().find_map(|(a, net, layer)| tracks.iter().find(|(_, other, same)| other != net && same == layer).map(|(b, _, _)| (*a, *b)))
}

fn inspected(s: &mut State, name: &str) {
    if name == "inspect-symbol" {
        s.set_view(super::View::Schematic);
        let first = s.doc.components.iter().find_map(|c| c.symbols.first().map(|r| r.id));
        std::sync::Arc::make_mut(&mut s.selected).extend(first);
        s.diff_selected_symbol();
        return;
    }
    s.set_view(super::View::Board);
    match name {
        "inspect-violation" => {
            s.run(Action::RunDrc);
            s.wait_for_check();
            let found = s.doc.violations.iter().map(|v| v.id).find(|id| {
                s.checks.subject(*id).and_then(|subject| inspect::kind_of(Checker::Design, subject.code)).is_some_and(|kind| kind.ends_with("Resolution"))
            });
            if let Some(id) = found {
                s.ui.selected_violation = Some(id);
                s.inspect_violation(id);
            }
        }
        "inspect-clearance" => {
            let rivals = rival_tracks(s);
            std::sync::Arc::make_mut(&mut s.selected).extend(rivals.into_iter().flat_map(|(a, b)| [a, b]));
            s.inspect_clearance();
        }
        "inspect-constraints" => {
            let rival = rival_tracks(s);
            std::sync::Arc::make_mut(&mut s.selected).extend(rival.map(|(a, _)| a));
            s.inspect_constraints();
        }
        "inspect-diff" => {
            let footprint = s.engine.as_ref().and_then(|engine| engine.design().pcb().footprints.first().map(|fp| fp.uuid));
            std::sync::Arc::make_mut(&mut s.selected).extend(footprint);
            s.diff_selected_footprint();
        }
        _ => s.inspect_clearance(),
    }
}

fn power_flag(s: &mut State, added: bool) {
    use kelvin_engine::core::Call;
    use kelvin_engine::sch::erc::item::ErcCode;
    use kelvin_engine::sch::screen::SchItem;
    s.set_view(super::View::Schematic);
    let Some(schematic) = s.engine.as_ref().and_then(|engine| engine.design().schematic.as_ref()) else { return };
    let flags: Vec<_> = schematic.screens.iter().flat_map(|loaded| loaded.screen.items.iter()).filter_map(|item| match item {
        SchItem::Symbol(symbol) if symbol.lib_id.item_name == "PWR_FLAG" => Some(symbol.uuid.to_string()),
        _ => None,
    }).collect();
    if !flags.is_empty()
        && let Err(error) = s.engine_apply(Call { command: "item.delete".into(), args: serde_json::json!({ "ids": flags }) })
    {
        return s.say(Kind::Refusal { near: None }, "Flags not removed", error);
    }
    s.run(Action::RunErc);
    s.wait_for_check();
    let Some(index) = s.checks.erc.as_ref().and_then(|found| found.markers.markers.iter().position(|marker| marker.code == ErcCode::PowerpinNotDriven)) else { return };
    let Some(id) = s.checks.id_at(Checker::Electrical, index) else { return };
    s.travel_to_violation(id);
    if let Some(found) = &s.checks.erc {
        let at = found.markers.markers[index].position;
        s.canvases[super::SHEET].jump_to(([f64::from(at.x), f64::from(at.y)], 0.002));
    }
    if added {
        edit::pick_now(s, CheckPick::AddPowerFlag(id));
    } else {
        edit::marker_menu(s, id, [1136.0, 199.0, 1424.0, 199.0 + space::ROW_H]);
    }
}

pub(super) fn flag_direction(s: &mut State, dx: i32, dy: i32) {
    use kelvin_engine::core::Call;
    use serde_json::json;
    s.set_view(super::View::Schematic);
    let Some(document) = super::palette::form::sheet_of(s).0 else { return };
    let center = 38_100_000;
    let at = [center + dx * 3_810_000, center + dy * 3_810_000];
    let angle = if dx == 0 { 0 } else { 90 };
    let calls = [
        Call { command: "symbol.place".into(), args: json!({ "document": document, "lib_id": "Device:R", "at": [center, center], "angle": angle, "annotate": true }) },
        Call { command: "symbol.add_power_flag".into(), args: json!({ "document": document, "at": at }) },
    ];
    if let Err(error) = s.engine_apply_all(&calls) {
        return s.say(Kind::Refusal { near: None }, "Flag not placed", error);
    }
    s.canvases[super::SHEET].jump_to(([f64::from(center) / 100.0; 2], 0.0024));
}

pub(super) fn silk_scene(s: &mut State, apply: bool) {
    use kelvin_engine::core::Call;
    use kelvin_engine::pcb::layer::F_SILKS;
    use kelvin_engine::pcb::text::FieldId;
    use serde_json::json;

    s.set_view(super::View::Board);
    let Some((_, board)) = s.engine.as_ref().and_then(|engine| engine.design().board.as_ref()) else { return };
    let Some(fp) = board.footprints.iter().find(|fp| {
        let text = &fp.field(FieldId::Reference).text;
        fp.pads.len() == 2 && text.base.visible && !text.locked && text.layer == F_SILKS
    }) else {
        return s.say(Kind::Refusal { near: None }, "No two-pad part", "Open a board with front silkscreen reference labels.");
    };
    let center = fp.pos;
    let reference = fp.reference().to_owned();
    let id = fp.field(FieldId::Reference).text.uuid.to_string();
    let pad = fp.pads[0].pos;
    let calls = [("Position X", pad.x), ("Position Y", pad.y)].map(|(property, value)| Call {
        command: "item.set".into(), args: json!({ "id": id, "property": property, "value": value }),
    });
    if let Err(error) = s.engine_apply_all(&calls) {
        return s.say(Kind::Refusal { near: None }, "Label not placed", error);
    }
    if apply {
        let call = Call { command: "board.tidy_silkscreen".into(), args: json!({ "refs": [reference], "apply": true }) };
        match s.engine_apply(call) {
            Err(error) => return s.say(Kind::Refusal { near: None }, "Label not moved", error),
            Ok(None) => return s.say(Kind::Refusal { near: None }, "Label not moved", "No free place beside this part."),
            Ok(Some(_)) => {}
        }
    }
    let canvas = &mut s.canvases[super::BOARD];
    canvas.jump_to(([f64::from(center.x), f64::from(center.y)], canvas.viewport()[0].max(1.0) / 30_000_000.0));
}

fn marked(s: &mut State, name: &str) {
    s.run(Action::RunErc);
    s.wait_for_check();
    let Some(id) = s.doc.violations.first().map(|v| v.id) else { return };
    s.ui.selected_violation = Some(id);
    match name {
        "comment" => edit::pick_now(s, CheckPick::Comment(id)),
        "excluded" => {
            s.toggle_severity(kelvin_engine::jobs::RPT_SEVERITY_EXCLUSION);
            edit::exclude(s, id, "Checked by hand on the bench");
        }
        "menu" => edit::marker_menu(s, id, [1136.0, 199.0, 1424.0, 199.0 + space::ROW_H]),
        _ => {}
    }
}

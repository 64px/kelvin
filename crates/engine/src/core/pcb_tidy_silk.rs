use serde_json::json;

use crate::geom::{V2, box2::Box2I};
use crate::kiid::Kiid;
use crate::pcb::board_outline::board_polygon_outlines;
use crate::pcb::design_settings::BoardDesignSettings;
use crate::pcb::item_bbox::{footprint_bbox_with_pads, pad_bbox, text_bbox};
use crate::pcb::layer::{B_CU, B_MASK, B_SILKS, F_CU, F_MASK, F_SILKS, PcbLayerId};
use crate::pcb::pad::PadAttrib;
use crate::pcb::text::FieldId;
use crate::pcb::text_vars::field_shown_text;
use crate::pcb::units::mm_to_iu;
use crate::sch::lib_symbol::str_num_cmp_ignore_case;

use super::CommandError;
use super::args::{ArgDef, ArgKind, Args};
use super::commands::{CommandDef, set_item_property};
use super::commit::Commit;

pub(super) const TIDY: CommandDef = CommandDef {
    name: "board.tidy_silkscreen",
    effects: &[],
    title: "Tidy silkscreen",
    description: "Moves the reference labels that sit on pads, on other labels or past the board edge to the nearest free place beside their part. Labels that do not collide, locked labels and hidden labels are never moved.",
    args: &[
        ArgDef::new("refs", ArgKind::Texts, "Only consider these references. Omit to check all parts."),
        ArgDef::new("apply", ArgKind::Bool, "Move the labels in one undo step. Leave off to preview the positions in nanometres.").default("false"),
    ],
    kicad_actions: &[],
    run: tidy,
};

struct Obstacles<'a> {
    gap: i32,
    outline: Option<Box2I>,
    pads: Vec<(PcbLayerId, Box2I, &'a str, &'a str)>,
    labels: Vec<(PcbLayerId, Box2I, &'a str, Kiid)>,
}

impl Obstacles<'_> {
    fn collision(&self, index: usize, bounds: Box2I) -> Option<String> {
        let (side, _, _, owner) = self.labels[index];
        let area = bounds.inflated_by(self.gap);
        for &(layer, pad, reference, number) in &self.pads {
            if layer == side && area.intersects(&pad) {
                return Some(format!("over pad {number} of {reference}"));
            }
        }
        for &(layer, label, reference, other) in &self.labels {
            if owner != other && layer == side && area.intersects(&label) {
                return Some(format!("over the label of {reference}"));
            }
        }
        self.outline.filter(|edge| !edge.contains_box(&area)).map(|_| "past the board edge".to_owned())
    }
}

fn candidates(body: Box2I, label: Box2I, gap: i32) -> impl Iterator<Item = V2> {
    let clearance = i64::from(gap) + i64::from(mm_to_iu(0.1));
    let x = i64::from(body.center().x) - i64::from(label.center().x);
    let y = i64::from(body.center().y) - i64::from(label.center().y);
    let left = i64::from(body.left()) - clearance - i64::from(label.right());
    let right = i64::from(body.right()) + clearance - i64::from(label.left());
    let above = i64::from(body.top()) - clearance - i64::from(label.bottom());
    let below = i64::from(body.bottom()) + clearance - i64::from(label.top());
    let mut shifts = [(x, above), (x, below), (left, y), (right, y), (left, above), (right, above), (left, below), (right, below)];
    shifts.sort_by_key(|&(dx, dy)| i128::from(dx).pow(2) + i128::from(dy).pow(2));
    shifts.into_iter().filter_map(move |(dx, dy)| {
        for (edge, delta) in [(label.left(), dx), (label.right(), dx), (label.top(), dy), (label.bottom(), dy)] {
            i32::try_from(i64::from(edge) + delta).ok()?;
        }
        Some(V2::new(i32::try_from(dx).ok()?, i32::try_from(dy).ok()?))
    })
}

fn tidy(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    let (_, board) = commit.design().board.as_ref().ok_or_else(|| CommandError::Refused("No board is open.".into()))?;
    let refs = args.opt_texts("refs");
    let settings = BoardDesignSettings::load(commit.project().map(|project| &project.file), board);
    let gap = settings.silk_clearance.max(mm_to_iu(0.15));
    let (closed, outline) = board_polygon_outlines(board, false);
    let mut obstacles = Obstacles {
        gap,
        outline: (closed && outline.outline_count() > 0).then(|| outline.bbox(0)),
        pads: Vec::new(),
        labels: Vec::new(),
    };
    let mut parts: Vec<_> = board.footprints.iter().collect();
    parts.sort_by(|a, b| str_num_cmp_ignore_case(a.reference(), b.reference()));
    let mut movable = Vec::new();
    for fp in parts {
        let reference = fp.reference();
        let mut pads = Vec::with_capacity(fp.pads.len());
        for pad in &fp.pads {
            let bounds = pad_bbox(pad, settings.max_error);
            pads.push(bounds);
            let layers = pad.padstack.layer_set;
            for (side, copper, mask) in [(F_SILKS, F_CU, F_MASK), (B_SILKS, B_CU, B_MASK)] {
                if matches!(pad.attribute, PadAttrib::Pth | PadAttrib::Npth) || layers.contains(copper) || layers.contains(mask) {
                    obstacles.pads.push((side, bounds, reference, &pad.number));
                }
            }
        }
        for field in &fp.fields {
            let text = &field.text;
            if !text.base.visible || !matches!(text.layer, F_SILKS | B_SILKS) || field_shown_text(board, fp, field, 0).is_empty() {
                continue;
            }
            let index = obstacles.labels.len();
            obstacles.labels.push((text.layer, text_bbox(board, Some(fp), text), reference, fp.uuid));
            if field.id == FieldId::Reference && !text.locked && refs.is_none_or(|list| list.iter().any(|r| r == reference)) {
                movable.push((index, text.uuid, text.base.pos, footprint_bbox_with_pads(board, fp, false, &pads)));
            }
        }
    }
    let mut moves = Vec::new();
    let mut stays = Vec::new();
    let mut edits = Vec::new();
    for (index, id, from, body) in movable {
        let (_, bounds, reference, _) = obstacles.labels[index];
        let Some(why) = obstacles.collision(index, bounds) else { continue };
        let next = body.and_then(|body| candidates(body, bounds, gap).find_map(|delta| {
            let at = V2::new(from.x.checked_add(delta.x)?, from.y.checked_add(delta.y)?);
            let shifted = bounds.with_offset(delta);
            obstacles.collision(index, shifted).is_none().then_some((at, shifted))
        }));
        let Some((to, shifted)) = next else {
            stays.push(json!({ "reference": reference, "why": "no free place" }));
            continue;
        };
        obstacles.labels[index].1 = shifted;
        moves.push(json!({ "reference": reference, "from": [from.x, from.y], "to": [to.x, to.y], "why": why }));
        edits.push((id, to));
    }
    if args.bool("apply") {
        for (id, to) in edits {
            set_item_property(commit, id, None, "Position X", &json!(to.x))?;
            set_item_property(commit, id, None, "Position Y", &json!(to.y))?;
        }
    }
    commit.output(json!({ "moves": moves, "stays": stays }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::Engine;
    use crate::core::pcb_tests::{board, board_with_project, call};
    use crate::pcb::{write_board, write_footprint};
    use serde_json::Value;

    fn part(n: u32, x: i32, y: &str, flags: &str) -> String {
        format!(r#"(footprint "Resistor" (layer "F.Cu") (uuid "bbbbbbbb-0000-4000-8000-{n:011}0") (at {x} 10)
            (property "Reference" "R{n}" (at -1 {y} 0) (layer "F.SilkS") {flags}
                (uuid "bbbbbbbb-0000-4000-8000-{n:011}1") (effects (font (size 1 1) (thickness 0.15))))
            (pad "1" smd rect (at -1 0) (size 1.8 1) (layers "F.Cu" "F.Mask") (uuid "bbbbbbbb-0000-4000-8000-{n:011}2"))
            (pad "2" smd rect (at 1 0) (size 1.8 1) (layers "F.Cu" "F.Mask") (uuid "bbbbbbbb-0000-4000-8000-{n:011}3")))"#)
    }

    fn run(engine: &mut Engine, args: Value) -> Value {
        engine.apply_batch(&[call("board.tidy_silkscreen", args)]).unwrap().output.remove(0)
    }

    #[test]
    fn a_label_that_does_not_collide_never_moves() {
        let mut engine = board("silk-clean", &[
            part(1, 10, "0", ""),
            part(2, 20, "-4", ""),
            part(3, 30, "0", "").replace("F.Cu", "B.Cu").replace("F.Mask", "B.Mask"),
        ].join("\n"));
        let unchanged = |engine: &Engine| engine.design().pcb().footprints.iter().filter(|fp| fp.reference() != "R1")
            .map(|fp| write_footprint(fp)).collect::<Vec<_>>();
        let before = unchanged(&engine);
        assert_eq!(before.len(), 2);
        let result = run(&mut engine, json!({"apply": true}));
        assert_eq!(result["moves"].as_array().unwrap().len(), 1);
        assert_eq!(result["moves"][0]["reference"], "R1");
        assert_eq!(unchanged(&engine), before);
    }

    #[test]
    fn a_locked_label_stays() {
        let mut engine = board("silk-locked", &[part(1, 10, "0", "(locked yes)"), part(2, 20, "0", "(hide yes)")].join("\n"));
        let before = write_board(engine.design().pcb());
        assert_eq!(run(&mut engine, json!({"apply": true})), json!({"moves": [], "stays": []}));
        assert_eq!(write_board(engine.design().pcb()), before);
    }

    #[test]
    fn the_nearest_free_place_is_taken() {
        let mut engine = board_with_project("silk-nearest", &part(1, 10, "-0.25", ""));
        engine.apply_batch(&[call("constraints.set", json!({"min_silk_clearance": 300_000}))]).unwrap();
        let board = engine.design().pcb();
        let fp = &board.footprints[0];
        let text = &fp.field(FieldId::Reference).text;
        let bounds = text_bbox(board, Some(fp), text);
        let clearance = 300_000 + 100_000;
        let x = 9_000_000 + (10_000_000 - bounds.center().x);
        let y = 9_750_000 + (9_500_000 - clearance - bounds.bottom());
        let result = run(&mut engine, json!({"apply": true}));
        assert_eq!(result["moves"], json!([{"reference":"R1", "from":[9_000_000,9_750_000], "to":[x,y], "why":"over pad 1 of R1"}]));
        assert_eq!(engine.design().pcb().footprints[0].field(FieldId::Reference).text.base.pos, V2::new(x, y));
    }

    #[test]
    fn a_second_label_does_not_land_on_the_first() {
        let mut engine = board("silk-order", &[part(10, 10, "-0.25", ""), part(2, 10, "-0.25", "")].join("\n"));
        let before = write_board(engine.design().pcb());
        let result = run(&mut engine, json!({"apply": true}));
        assert_eq!(result["moves"][0]["reference"], "R2");
        assert_eq!(result["moves"][1]["reference"], "R10");
        let board = engine.design().pcb();
        let label = |i: usize| {
            let fp = &board.footprints[i];
            text_bbox(board, Some(fp), &fp.field(FieldId::Reference).text)
        };
        assert!(!label(0).inflated_by(150_000).intersects(&label(1)));
        engine.undo().unwrap();
        assert_eq!(write_board(engine.design().pcb()), before);
    }

    #[test]
    fn no_free_place_leaves_the_label() {
        let wall = part(2, 10, "-15", "").replace("(size 1.8 1)", "(size 20 20)");
        let mut engine = board("silk-boxed", &[part(1, 10, "0", ""), wall].join("\n"));
        let before = write_board(engine.design().pcb());
        let result = run(&mut engine, json!({"refs": ["R1"], "apply": true}));
        assert_eq!(result, json!({"moves": [], "stays": [{"reference": "R1", "why": "no free place"}]}));
        assert_eq!(write_board(engine.design().pcb()), before);
    }

    #[test]
    fn preview_changes_nothing() {
        let edge = r#"(gr_rect (start 0 0) (end 30 20) (stroke (width 0.1) (type default)) (fill no) (layer "Edge.Cuts") (uuid "dddddddd-0000-4000-8000-000000000090"))"#;
        let mut engine = board("silk-preview", &[part(1, 10, "-11", ""), part(2, 20, "0", ""), edge.into()].join("\n"));
        let before = write_board(engine.design().pcb());
        let preview = run(&mut engine, json!({"refs": ["R1"]}));
        assert_eq!(preview["moves"].as_array().unwrap().len(), 1);
        assert_eq!(preview["moves"][0]["why"], "past the board edge");
        assert_eq!(write_board(engine.design().pcb()), before);
        assert_eq!(run(&mut engine, json!({"refs": ["R1"], "apply": true})), preview);
        assert_ne!(write_board(engine.design().pcb()), before);
    }
}

use std::path::PathBuf;

use serde_json::{Value, json};

use crate::core::Engine;
use crate::core::checks::DrcInput;
use crate::kiid::Kiid;
use crate::libeval::drc_rule::DrcConstraintType;
use crate::libeval::units::EdaUnits;
use crate::pcb::layer::F_CU;

use super::incremental::{Checked, Taken, Wanted};
use super::incremental_tests::{Run, apply, corpus, in_order, incremental, reference, without_neck};

const HEAD: &str = "(kicad_pcb (version 20241229) (generator \"pcbnew\") (generator_version \"9.0\")\n  (general (thickness 1.6))\n  (paper \"A4\")\n  (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user))\n  (setup (pad_to_mask_clearance 0))\n  (net 0 \"\")\n  (net 1 \"A\")\n  (net 2 \"B\")\n";

pub(super) fn wanted() -> Wanted {
    Wanted { units: EdaUnits::Mm, report_all_track_errors: false, refill: true }
}

pub(super) fn synthetic(name: &str, items: &str) -> PathBuf {
    let folder = crate::test_ref::scratch(&format!("formal-{name}"));
    let path = folder.join(format!("{name}.kicad_pcb"));
    std::fs::write(&path, format!("{HEAD}{items})\n")).unwrap();
    let project = corpus("demos/pic_programmer", "pic_programmer").with_extension("kicad_pro");
    std::fs::copy(project, path.with_extension("kicad_pro")).unwrap();
    path
}

fn clearance_between(path: &PathBuf, a: &str, b: &str) -> i32 {
    let engine = Engine::open(path).unwrap();
    let (a, b) = (Kiid::parse(a).unwrap(), Kiid::parse(b).unwrap());
    let outcome = DrcInput::new(&engine)
        .unwrap()
        .check_after_edit(None, wanted(), None, |context, checker, _| match (context.board.item_by_uuid(&a), context.board.item_by_uuid(&b)) {
            (Some(first), Some(second)) => checker.eval_rules(context.board, DrcConstraintType::Clearance, Some(first), Some(second), F_CU).value.min(),
            _ => -1,
        })
        .unwrap();
    outcome.result
}

fn with_rules(path: &PathBuf, rules: &str) {
    std::fs::write(path.with_extension("kicad_dru"), rules).unwrap();
}

pub(super) fn moves(uuid: &str, dx: &str, dy: &str) -> Value {
    json!({ "command": "item.move", "args": { "ids": [format!("id:{uuid}")], "dx": dx, "dy": dy } })
}

pub(super) fn deletes(uuid: &str) -> Value {
    json!({ "command": "item.delete", "args": { "ids": [format!("id:{uuid}")] } })
}

pub(super) fn sets(uuid: &str, property: &str, value: Value) -> Value {
    json!({ "command": "item.set", "args": { "id": format!("id:{uuid}"), "property": property, "value": value } })
}

pub(super) fn differs(got: &Run, full: &Run) -> Option<String> {
    if got.listed != full.listed {
        let only_got: Vec<&String> = got.listed.0.iter().filter(|row| !full.listed.0.contains(row)).collect();
        let only_full: Vec<&String> = full.listed.0.iter().filter(|row| !got.listed.0.contains(row)).collect();
        return Some(format!("only incremental {only_got:#?}; only full {only_full:#?}; summaries {} / {}", got.listed.1, full.listed.1));
    }
    let (merged, exact) = (in_order(&got.markers, &got.board), in_order(&full.markers, &full.board));
    (merged != exact).then(|| format!("misordered {merged:#?} / {exact:#?}"))
}

pub(super) struct Step {
    pub(super) taken: Taken,
    pub(super) difference: Option<String>,
    pub(super) markers: usize,
    pub(super) order: Vec<String>,
}

pub(super) fn walk_edits(path: &PathBuf, edits: &[Value], wanted: Wanted) -> Vec<Step> {
    let mut engine = Engine::open(path).unwrap();
    let (_, first, _) = incremental(&engine, wanted, None);
    let mut base: Checked = first;
    let mut steps = Vec::new();
    for (index, edit) in edits.iter().enumerate() {
        apply(&mut engine, edit.clone()).unwrap_or_else(|error| panic!("edit {index} {edit}: {error}"));
        let (got, checked, taken) = incremental(&engine, wanted, Some(&base));
        let full = reference(&engine, wanted);
        steps.push(Step { taken, difference: differs(&got, &full), markers: full.listed.0.len(), order: in_order(&full.markers, &full.board) });
        base = checked;
    }
    steps
}

fn agree(about: &str, path: &PathBuf, edits: &[Value]) -> Vec<Step> {
    let steps = walk_edits(path, edits, wanted());
    for (index, step) in steps.iter().enumerate() {
        assert!(step.difference.is_none(), "{about}, edit {index} {}: {:?}: {}", edits[index], step.taken, step.difference.as_deref().unwrap_or_default());
    }
    steps
}

const ZONE: &str = "  (zone (net 1) (net_name \"A\") (layer \"F.Cu\") (uuid \"cccccccc-0000-4000-8000-0000000000a1\") (hatch edge 0.5)\n    (connect_pads (clearance 0.5)) (min_thickness 0.25) (filled_areas_thickness no)\n    (fill yes (thermal_gap 0.5) (thermal_bridge_width 0.5))\n    (polygon (pts (xy 95 95) (xy 115 95) (xy 115 115) (xy 95 115))))\n";
const OUTLINE: &str = "  (gr_rect (start 90 90) (end 190 140) (stroke (width 0.1) (type default)) (fill no) (layer \"Edge.Cuts\") (uuid \"cccccccc-0000-4000-8000-0000000000a0\"))\n";
const PAD_FOOTPRINT: &str = "  (footprint \"X\" (layer \"F.Cu\") (uuid \"cccccccc-0000-4000-8000-0000000000f1\") (at 180 100)\n    (property \"Reference\" \"J1\" (at 0 -3 0) (layer \"F.SilkS\") (uuid \"cccccccc-0000-4000-8000-0000000000f2\") (effects (font (size 1 1) (thickness 0.15))))\n    (pad \"1\" smd rect (at 0 0) (size 2 2) (layers \"F.Cu\" \"F.Mask\") (net 1 \"A\") (uuid \"cccccccc-0000-4000-8000-0000000000f3\"))\n  )\n";
const CHAIN: [&str; 2] = [
    "  (segment (start 100 100) (end 140 100) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"cccccccc-0000-4000-8000-0000000000b1\"))\n",
    "  (segment (start 140 100) (end 180 100) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"cccccccc-0000-4000-8000-0000000000b2\"))\n",
];

#[test]
#[ignore = "release: locality of the zone fill, a zone kept alive only by a pad 65 mm away through a chain of tracks"]
fn a_zone_kept_by_a_far_pad_through_a_track_chain_loses_its_fill_when_the_pad_goes() {
    let items = format!("{OUTLINE}{ZONE}{}{}{PAD_FOOTPRINT}", CHAIN[0], CHAIN[1]);
    let path = synthetic("chain-anchor", &items);
    let edits = [deletes("cccccccc-0000-4000-8000-0000000000f1")];
    let steps = agree("pad deleted", &path, &edits);
    eprintln!("chain anchor: {:?}", steps.iter().map(|step| (step.taken, step.markers)).collect::<Vec<_>>());
    let path = synthetic("chain-middle", &items);
    let edits = [deletes("cccccccc-0000-4000-8000-0000000000b2")];
    agree("chain track deleted", &path, &edits);
}

fn free_pad_items(first: usize) -> String {
    let tracks = [
        "  (segment (start 90 100) (end 100.5 100) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"dddddddd-0000-4000-8000-000000000001\"))\n",
        "  (segment (start 130 100) (end 119.5 100) (width 0.25) (layer \"F.Cu\") (net 2) (uuid \"dddddddd-0000-4000-8000-000000000002\"))\n",
    ];
    let pad = "  (footprint \"X\" (layer \"F.Cu\") (uuid \"dddddddd-0000-4000-8000-0000000000f1\") (at 110 100)\n    (property \"Reference\" \"J1\" (at 0 -12 0) (layer \"F.SilkS\") (uuid \"dddddddd-0000-4000-8000-0000000000f2\") (effects (font (size 1 1) (thickness 0.15))))\n    (pad \"1\" thru_hole circle (at 0 0) (size 20 20) (drill 0.8) (layers \"*.Cu\" \"*.Mask\") (net 3 \"unconnected-(J1-Pad1)\") (pintype \"free\") (uuid \"dddddddd-0000-4000-8000-0000000000f3\"))\n  )\n";
    let order = if first == 0 { [tracks[0], tracks[1]] } else { [tracks[1], tracks[0]] };
    format!("  (net 3 \"unconnected-(J1-Pad1)\")\n{OUTLINE}{pad}{}{}", order[0], order[1])
}

#[test]
#[ignore = "release: locality of the free pad claim, two tracks 20 mm apart on one 20 mm free pad"]
fn the_second_track_on_a_big_free_pad_is_flagged_in_either_order_after_the_first_changes() {
    for first in 0..2 {
        let path = synthetic(&format!("free-pad-{first}"), &free_pad_items(first));
        let (a, b) = ("dddddddd-0000-4000-8000-000000000001", "dddddddd-0000-4000-8000-000000000002");
        let edits = [moves(a, "0mm", "0.05mm"), sets(a, "Net", json!("B")), sets(a, "Net", json!("A")), deletes(a), sets(b, "Net", json!("A")), moves(b, "0mm", "-0.05mm")];
        let steps = agree(&format!("free pad, first {first}"), &path, &edits);
        eprintln!("free pad {first}: {:?}", steps.iter().map(|step| (step.taken, step.markers)).collect::<Vec<_>>());
    }
}

const EPSILON: i32 = 500;
const WIDE_RULE: &str = "(version 1)\n(rule \"wide\" (constraint clearance (min 3mm)))\n";

fn two_tracks() -> String {
    let track = |n: u32, y: f64, net: u32| format!("  (segment (start 100 {y}) (end 130 {y}) (width 0.25) (layer \"F.Cu\") (net {net}) (uuid \"ffffffff-0000-4000-8000-00000000000{n}\"))\n");
    format!("{OUTLINE}{}{}", track(1, 100.0, 1), track(2, 125.0, 2))
}

#[test]
#[ignore = "release: the radius of the near scope is tight: a rule of 3 mm is the largest clearance, a violation needs a gap under 3 mm minus the 500 nm epsilon, the probe track goes to that gap plus and minus 1 nm"]
fn a_track_at_the_largest_clearance_gives_a_finding_only_below_it_and_the_update_sees_it() {
    let path = synthetic("wide-clearance", &two_tracks());
    with_rules(&path, WIDE_RULE);
    let probe = "ffffffff-0000-4000-8000-000000000002";
    let anchor = "ffffffff-0000-4000-8000-000000000001";
    assert_eq!(clearance_between(&path, anchor, probe), 3_000_000, "the rule sets the clearance of the pair");
    let width = 250_000;
    let mut at = 25_000_000 - 0;
    let mut edits = Vec::new();
    let mut expected = Vec::new();
    for gap in [3_000_001, 2_999_501, 2_999_500, 2_999_499, 2_999_501, 2_999_499, 2_999_500, 2_000_000] {
        let target = 100_000_000 + width + gap;
        let now = 125_000_000;
        let delta = target - if edits.is_empty() { now } else { at };
        at = target;
        edits.push(moves(probe, "0mm", &format!("{}mm", f64::from(delta) / 1e6)));
        expected.push(usize::from(gap < 3_000_000 - EPSILON));
    }
    let steps = agree("probe at the 3 mm clearance", &path, &edits);
    let seen: Vec<usize> = steps.iter().map(|step| step.markers - steps[0].markers).collect();
    assert_eq!(seen, expected, "one clearance finding exactly when the gap is below the 3 mm clearance minus the 500 nm epsilon: {:?}", steps.iter().map(|step| step.taken).collect::<Vec<_>>());
}

#[test]
#[ignore = "release: two unnetted tracks take the net of a pad 80 mm away; when the pad goes they lose it, and a track of that net beside their far end starts to clear them"]
fn tracks_that_lose_their_net_with_a_far_pad_start_to_violate_a_neighbour_of_that_net() {
    let chain = [
        "  (segment (start 100 100) (end 140 100) (width 0.25) (layer \"F.Cu\") (net 0) (uuid \"ffffffff-0000-4000-8000-0000000000c1\"))\n",
        "  (segment (start 140 100) (end 180 100) (width 0.25) (layer \"F.Cu\") (net 0) (uuid \"ffffffff-0000-4000-8000-0000000000c2\"))\n",
    ];
    let neighbour = "  (segment (start 100 100.35) (end 105 100.35) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"ffffffff-0000-4000-8000-0000000000c3\"))\n";
    let path = synthetic("renet-chain", &format!("{OUTLINE}{}{}{neighbour}{PAD_FOOTPRINT}", chain[0], chain[1]));
    with_rules(&path, WIDE_RULE);
    let edits = [deletes("cccccccc-0000-4000-8000-0000000000f1")];
    let steps = agree("pad deleted", &path, &edits);
    eprintln!("renet chain: {:?}", steps.iter().map(|step| (step.taken, step.markers)).collect::<Vec<_>>());
}

fn pad_footprint(n: u32, at: (u32, u32), net: (u32, &str)) -> String {
    let id = |part: u32| format!("eeeeeeee-0000-4000-8000-0000000{n:02}{part:03}");
    format!(
        "  (footprint \"X\" (layer \"F.Cu\") (uuid \"{}\") (at {} {})\n    (property \"Reference\" \"J{n}\" (at 0 -3 0) (layer \"F.SilkS\") (uuid \"{}\") (effects (font (size 1 1) (thickness 0.15))))\n    (pad \"1\" smd rect (at 0 0) (size 2 2) (layers \"F.Cu\" \"F.Mask\") (net {} \"{}\") (uuid \"{}\"))\n  )\n",
        id(1),
        at.0,
        at.1,
        id(2),
        net.0,
        net.1,
        id(3)
    )
}

#[test]
#[ignore = "release: the merge keeps a narrow-connection finding of an untouched net and puts it after the unconnected-items finding that the whole-board provider reports again"]
fn a_kept_narrow_connection_finding_is_listed_after_the_fresh_unconnected_items_finding() {
    let neck = "  (segment (start 100 100) (end 120 100) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"eeeeeeee-0000-4000-8000-000000000a01\"))\n";
    let lone = "  (segment (start 150 130) (end 160 130) (width 0.25) (layer \"F.Cu\") (net 3) (uuid \"eeeeeeee-0000-4000-8000-000000000a02\"))\n";
    let items = format!("  (net 3 \"C\")\n{OUTLINE}{}{}{}{}{neck}{lone}", pad_footprint(1, (100, 100), (1, "A")), pad_footprint(2, (120, 100), (1, "A")), pad_footprint(3, (100, 120), (2, "B")), pad_footprint(4, (120, 120), (2, "B")));
    let path = synthetic("kept-neck", &items);
    with_rules(&path, "(version 1)\n(rule \"neck\" (constraint connection_width (min 0.5mm)))\n");
    let edits = [moves("eeeeeeee-0000-4000-8000-000000000a02", "0mm", "0.05mm"), moves("eeeeeeee-0000-4000-8000-000000000a02", "0mm", "-0.05mm")];
    let steps = agree("a far lone track moves", &path, &edits);
    assert!(steps.iter().all(|step| matches!(step.taken, Taken::Updated { .. })), "{:?}", steps.iter().map(|step| step.taken).collect::<Vec<_>>());
    for step in &steps {
        let position = |code: &str| step.order.iter().position(|row| row.starts_with(code));
        let (unconnected, narrow) = (position("UnconnectedItems"), position("ConnectionWidth"));
        assert!(unconnected.is_some() && narrow.is_some() && unconnected < narrow, "{:#?}", step.order);
    }
}

#[test]
#[ignore = "release: a netless track takes net A when a track of A is moved onto it, and the new net-A rule against a net-B track at its far end must be found although the moved track is 20 mm away"]
fn a_track_that_takes_a_net_from_a_touching_track_is_examined_against_its_far_neighbour() {
    let neighbour = "  (segment (start 120 103) (end 140 103) (width 0.25) (layer \"F.Cu\") (net 2) (uuid \"ffffffff-0000-4000-8000-0000000000a1\"))\n";
    let mover = "  (segment (start 100 110) (end 100 105) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"ffffffff-0000-4000-8000-0000000000b3\"))\n";
    let chain = "  (segment (start 100 100) (end 140 100) (width 0.25) (layer \"F.Cu\") (net 0) (uuid \"ffffffff-0000-4000-8000-0000000000c2\"))\n";
    let path = synthetic("renet-far-neighbour", &format!("{OUTLINE}{neighbour}{mover}{chain}"));
    with_rules(&path, "(version 1)\n(rule \"ab\" (constraint clearance (min 3mm)) (condition \"A.NetName == 'A' && B.NetName == 'B'\"))\n(rule \"ba\" (constraint clearance (min 3mm)) (condition \"A.NetName == 'B' && B.NetName == 'A'\"))\n");
    let edits = [moves("ffffffff-0000-4000-8000-0000000000b3", "0mm", "-5mm")];
    let steps = agree("the mover touches the chain", &path, &edits);
    assert!(matches!(steps[0].taken, Taken::Updated { .. }), "{:?}", steps[0].taken);
    assert!(steps[0].order.iter().any(|row| row.starts_with("Clearance")), "{:#?}", steps[0].order);
}

#[test]
#[ignore = "release: a narrow-connection finding of net A lists a net B track beside the neck, so an edit of any net B track replaces it, and only net B is examined again"]
fn a_narrow_connection_finding_that_lists_another_nets_track_survives_an_edit_of_that_net() {
    let far = "5fd40a5e-8558-46fc-9321-fcda035db40b";
    for (about, edit) in [("far net B track deleted", deletes(far)), ("far net B track moved", moves(far, "0.05mm", "0mm")), ("far net B track widened", sets(far, "Width", json!(900_000)))] {
        let path = corpus("qa/data/pcbnew", "connection_width_rules");
        let text = without_neck(&std::fs::read_to_string(&path).unwrap(), "(net 4)");
        let neck = "  (segment (start 112.5474 77.5716) (end 106.1212 77.5716) (width 0.25) (layer \"F.Cu\") (net 1)";
        let beside = "  (segment (start 112.5474 77.8316) (end 106.1212 77.8316) (width 0.25) (layer \"F.Cu\") (net 2) (tstamp ffffffff-0000-4000-8000-000000000199))\n";
        let at = text.find(neck).expect("the corpus board has the neck track");
        let end = at + text[at..].find('\n').unwrap() + 1;
        std::fs::write(&path, format!("{}{beside}{}", &text[..end], &text[end..])).unwrap();
        let steps = agree(about, &path, &[edit]);
        assert!(matches!(steps[0].taken, Taken::Updated { .. }), "{:?}", steps[0].taken);
        assert!(steps[0].order.iter().any(|row| row.starts_with("ConnectionWidth")), "{:#?}", steps[0].order);
    }
}

#[test]
#[ignore = "release: a zone is refilled for a track of another net that comes within its clearance from outside its outline, where the track's own box does not meet the outline"]
fn a_zone_is_refilled_for_a_track_of_another_net_that_comes_within_its_clearance_from_outside() {
    let anchor = "  (segment (start 100 105) (end 110 105) (width 0.25) (layer \"F.Cu\") (net 1) (uuid \"cccccccc-0000-4000-8000-0000000000c1\"))\n";
    let outside = "  (segment (start 96 130) (end 114 130) (width 0.25) (layer \"F.Cu\") (net 2) (uuid \"cccccccc-0000-4000-8000-0000000000c2\"))\n";
    let path = synthetic("outside-track", &format!("{OUTLINE}{ZONE}{anchor}{outside}"));
    let steps = agree("track moved beside the outline", &path, &[moves("cccccccc-0000-4000-8000-0000000000c2", "0mm", "-35.225mm")]);
    assert!(matches!(steps[0].taken, Taken::Updated { refilled: 1, .. }), "{:?}", steps[0].taken);
}

#[test]
#[ignore = "release: a copper sliver finding goes with the copper polygon that holds it and stays when another polygon on its layer changes"]
fn a_copper_sliver_finding_goes_with_its_polygon_and_stays_with_the_others() {
    let (sliver, other) = ("ceafb5a5-949b-47d2-af13-6d5cb962e056", "53555c8c-8370-4dd2-82cd-fb5fcf7d0670");
    let base = reference(&Engine::open(&corpus("qa/data/pcbnew", "sliver")).unwrap(), wanted());
    assert!(base.listed.0.iter().any(|row| row.contains("CopperSliver")), "the corpus board has a sliver finding, or the test proves nothing");
    for (about, edit, remains) in [("sliver polygon deleted", deletes(sliver), false), ("other polygon moved", moves(other, "0.5mm", "0mm"), true), ("sliver polygon moved", moves(sliver, "0mm", "0.5mm"), true)] {
        let steps = agree(about, &corpus("qa/data/pcbnew", "sliver"), &[edit]);
        assert!(matches!(steps[0].taken, Taken::Updated { .. }), "{about}: {:?}", steps[0].taken);
        assert_eq!(steps[0].order.iter().any(|row| row.starts_with("CopperSliver")), remains, "{about}: {:#?}", steps[0].order);
    }
}

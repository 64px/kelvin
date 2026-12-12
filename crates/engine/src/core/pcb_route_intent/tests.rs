use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::core::pcb_tests::{board, call};

fn part(index: usize, reference: &str, x: usize, pins: &[(&str, &str)]) -> String {
    let mut text = format!(
        r#"(footprint "Package_Test:P" (layer "F.Cu") (uuid "11111111-1111-4111-8111-{index:012}") (at {x} 100)
        (property "Reference" "{reference}" (at 0 -1) (layer "F.SilkS")) "#
    );
    for (pin, (net, kind)) in pins.iter().enumerate() {
        let pad = pin + 1;
        let id = index * 100 + pad;
        text.push_str(&format!(
            r#"(pad "{pad}" smd rect (at {} 0) (size 1 1) (layers "F.Cu") (net "{net}") (pintype "{kind}") (uuid "22222222-2222-4222-8222-{id:012}")) "#,
            pin * 2
        ));
    }
    text + ") "
}

fn query(text: &str) -> Value {
    board("intent", text).query("board.autoroute_intent", &json!({"only_non_signal":false})).unwrap()
}

#[test]
fn a_name_only_guess_can_order_but_not_constrain() {
    let text = part(1, "J1", 100, &[("CLK_OUT", "passive"), ("VBUS", "passive")]);
    let result = query(&text);
    let nets = &result["nets"];
    assert_eq!(nets[0]["role"], "signal");
    assert_eq!(nets[0]["hard"], false);
    assert_eq!(nets[1]["role"], "power");
    assert_eq!(nets[1]["tier"], 1);
    assert_eq!(nets[1]["hard"], false);
}

#[test]
fn each_power_pin_gets_the_nearest_capacitor_across_it() {
    let ic = part(1, "U1", 100, &[("VDD", "power_in"), ("GND", "power_in"), ("VDD", "power_in")]);
    let regulator = part(2, "U2", 115, &[("VDD", "power_out"), ("GND", "power_in")]);
    let caps: String = [97, 105, 113].iter().enumerate().map(|(i, &x)| part(i + 3, &format!("C{}", i + 1), x, &[("VDD", "passive"), ("GND", "passive")])).collect();
    let found = query(&(ic + &regulator + &caps));
    let pairs = found["decoupling"].as_array().unwrap();
    assert_eq!(pairs.len(), 2);
    assert_eq!(pairs[0]["distance_mm"], 3.0);
    assert_eq!(pairs[1]["distance_mm"], 1.0);
    assert_ne!(pairs[0]["cap_pad"], pairs[1]["cap_pad"]);
}

#[test]
fn two_nets_with_pair_names_that_share_no_two_parts_are_not_a_hard_pair() {
    let text: String =
        ["USB_TX_P", "USB_TX_N", "USB_TX_P", "USB_TX_N"].iter().enumerate().map(|(i, net)| part(i, &format!("U{i}"), 100 + 5 * i, &[(net, "passive")])).collect();
    let found = query(&text);
    let rows = found["nets"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(row["role"], "signal");
        assert_eq!(row["pair_mate"], Value::Null);
        assert_eq!(row["hard"], false);
    }
}

#[test]
fn the_intent_reply_stays_inside_its_byte_cap_and_pages_by_cursor() {
    let text: String = (0..1800).map(|i| part(i + 1, &format!("J{i}"), 100 + i % 10, &[(&format!("GND_{i:04}"), "passive")])).collect();
    let engine = board("intent-caps", &text);
    for (full, cap) in [(false, 8192), (true, 32768)] {
        let mut args = json!({"full":full,"limit":1800});
        let mut names = BTreeSet::new();
        let mut revision = None;
        loop {
            let page = engine.query("board.autoroute_intent", &args).unwrap();
            assert!(page.to_string().len() <= cap);
            assert_eq!(*revision.get_or_insert(page["intent_rev"].clone()), page["intent_rev"]);
            for entry in page["nets"].as_array().unwrap() {
                assert!(names.insert(entry["net"].as_str().unwrap().to_owned()));
            }
            if page["next_cursor"].is_null() {
                break;
            }
            args["cursor"] = page["next_cursor"].clone();
        }
        assert_eq!(names.len(), 1800);
    }
}

#[test]
fn an_override_beats_a_rule_and_a_rule_beats_inference() {
    let text = part(1, "U1", 100, &[("VBUS", "power_out")]) + &part(2, "U2", 110, &[("VBUS", "power_in")]);
    let mut engine = board("intent-precedence", &text);
    engine
        .apply_batch(&[call(
            "drc_rules.set",
            json!({"text":"(version 1)\n(rule \"supply\" (constraint track_width (opt 0.4mm)) (condition \"A.NetName == 'VBUS'\"))\n"}),
        )])
        .unwrap();
    let original = engine.query("board.autoroute_intent", &json!({})).unwrap();
    assert_eq!(original["nets"][0]["role"], "power");
    let mut plan = |args| engine.apply_batch(&[call("board.autoroute", args)]).unwrap().output.remove(0);
    let class = plan(json!({"plan_only":true}));
    assert_eq!(class["nets"][0]["width_nm"], 400000);
    let raised = plan(json!({"plan_only":true,"intent_overrides":[{"net":"VBUS","min_width_mm":0.6}]}));
    assert_eq!(raised["nets"][0]["width_nm"], 600000);
    let skipped = plan(json!({"plan_only":true,"intent_overrides":[{"net":"VBUS","skip":true}]}));
    assert_eq!(skipped["connections"], 0);
    assert_eq!(skipped["skipped"][0]["reason"], "skipped by you");
    assert!(
        engine.apply_batch(&[call("board.autoroute", json!({"intent_rev":original["intent_rev"], "intent_overrides":[{"net":"VBUS","role":"signal"}]}))]).is_err()
    );
}

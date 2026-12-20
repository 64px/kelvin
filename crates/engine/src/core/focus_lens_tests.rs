use std::collections::BTreeSet;

use serde_json::json;

use crate::core::pcb_tests::{board, call};
use crate::kiid::Kiid;

use super::focus_lens::{high_speed_pairs, power_rails};

fn part(index: usize, reference: &str, x: usize, pins: &[(&str, &str)]) -> String {
    let mut text = format!(
        r#"(footprint "Package_Test:P" (layer "F.Cu") (uuid "11111111-1111-4111-8111-{index:012}") (at {x} 100)
        (property "Reference" "{reference}" (at 0 -1) (layer "F.SilkS")) "#
    );
    for (pin, (net, kind)) in pins.iter().enumerate() {
        let id = index * 100 + pin + 1;
        text.push_str(&format!(
            r#"(pad "{}" smd rect (at {} 0) (size 1 1) (layers "F.Cu") (net "{net}") (pintype "{kind}") (uuid "22222222-2222-4222-8222-{id:012}")) "#,
            pin + 1,
            pin * 2
        ));
    }
    text + ") "
}

fn uuid(index: usize) -> Kiid {
    Kiid::parse(&format!("11111111-1111-4111-8111-{index:012}")).unwrap()
}

fn names(engine: &crate::core::Engine, nets: &BTreeSet<i32>) -> BTreeSet<String> {
    nets.iter().map(|&net| engine.design().pcb().nets[net as usize].clone()).collect()
}

fn set(items: &[&str]) -> BTreeSet<String> {
    items.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn power_rails_light_the_supply_net_and_only_the_capacitors_that_decouple_a_pin_of_it() {
    let ic = part(1, "U1", 100, &[("VDD", "power_in"), ("GND", "power_in"), ("VDD", "power_in")]);
    let regulator = part(2, "U2", 115, &[("VDD", "power_out"), ("GND", "power_in")]);
    let caps: String = [97, 105, 113].iter().enumerate().map(|(i, &x)| part(i + 3, &format!("C{}", i + 1), x, &[("VDD", "passive"), ("GND", "passive")])).collect();
    let signal = part(6, "R1", 130, &[("SIG", "passive"), ("SIG2", "passive")]);
    let engine = board("lens-power", &(ic + &regulator + &caps + &signal));
    let lens = power_rails(engine.design(), engine.design().pcb());
    assert_eq!(names(&engine, &lens.nets), set(&["VDD"]));
    assert_eq!(lens.footprints, vec![uuid(3), uuid(4)]);
}

#[test]
fn high_speed_pairs_light_a_polarity_pair_and_a_length_ruled_net_but_not_a_pair_name_without_its_mate() {
    let pair = part(1, "J1", 100, &[("USB_D+", "passive"), ("USB_D-", "passive")]);
    let orphan = part(2, "J2", 110, &[("LONE_P", "passive"), ("SIG", "passive")]);
    let ruled = part(3, "J3", 120, &[("CLK1", "passive"), ("CLK2", "passive")]);
    let mut engine = board("lens-speed", &(pair + &orphan + &ruled));
    let before = high_speed_pairs(engine.design(), engine.project.as_ref(), engine.design().pcb());
    assert_eq!(names(&engine, &before.nets), set(&["USB_D+", "USB_D-"]));
    engine.apply_batch(&[call("drc_rules.set", json!({"text": "(version 1)\n(rule \"len\" (constraint length (max 50mm)) (condition \"A.NetName == 'CLK1' || A.NetName == 'CLK2'\"))\n"}))]).unwrap();
    let after = high_speed_pairs(engine.design(), engine.project.as_ref(), engine.design().pcb());
    assert_eq!(names(&engine, &after.nets), set(&["USB_D+", "USB_D-", "CLK1", "CLK2"]));
}

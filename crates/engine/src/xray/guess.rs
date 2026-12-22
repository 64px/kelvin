use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::pcb::board::Board;
use crate::pcb::footprint::Footprint;

use super::setup::{Link, Load, PinRef, Setup, Supply};

const MOST_SERIES_OHMS: f64 = 200.0;
const PASSIVE_OHMS: f64 = 0.1;
const SWITCH_OHMS: f64 = 0.1;
const UNKNOWN_VOLTS: f64 = 3.3;
const FILTER_OHMS: f64 = 5.0;
const FILTER_DROP_VOLTS: f64 = 0.1;
const CURRENT_FIELDS: [&str; 4] = ["Current", "Icc", "Supply Current", "Imax"];

#[derive(Debug, Clone)]
struct Pin {
    part: usize,
    number: String,
    net: i32,
    kind: String,
}

struct Part<'a> {
    footprint: &'a Footprint,
    reference: String,
    pins: Vec<Pin>,
}

impl Part<'_> {
    fn letters(&self) -> String {
        self.reference.chars().take_while(|letter| letter.is_ascii_alphabetic()).collect()
    }

    fn connector(&self) -> bool {
        matches!(self.letters().as_str(), "J" | "P" | "CN" | "USB")
    }

    fn pin_ref(&self, number: &str) -> PinRef {
        PinRef::new(&self.reference, number)
    }

    fn numbers(&self, wanted: impl Fn(&Pin) -> bool) -> Vec<PinRef> {
        let found: BTreeSet<&str> = self.pins.iter().filter(|pin| wanted(pin)).map(|pin| pin.number.as_str()).collect();
        found.into_iter().map(|number| self.pin_ref(number)).collect()
    }
}

fn is_ground(name: &str) -> bool {
    let short = name.rsplit('/').next().unwrap_or(name).to_ascii_uppercase();
    short.contains("GND") || short == "VSS" || short == "0V"
}

pub(crate) fn volts_in_name(name: &str) -> Option<f64> {
    let short = name.rsplit('/').next().unwrap_or(name).to_ascii_uppercase();
    let letters: Vec<char> = short.chars().collect();
    for (at, &letter) in letters.iter().enumerate() {
        if letter != 'V' || at == 0 || !letters[at - 1].is_ascii_digit() {
            continue;
        }
        let mut start = at;
        while start > 0 && (letters[start - 1].is_ascii_digit() || letters[start - 1] == '.') {
            start -= 1;
        }
        let whole: String = letters[start..at].iter().collect();
        let after: String = letters[at + 1..].iter().take_while(|letter| letter.is_ascii_digit()).collect();
        let text = if after.is_empty() { whole } else { format!("{whole}.{after}") };
        if let Ok(volts) = text.parse::<f64>()
            && volts > 0.0
            && volts <= 60.0
        {
            return Some(volts);
        }
    }
    short.contains("VBUS").then_some(5.0)
}

pub(crate) fn ohms_in_value(value: &str) -> Option<f64> {
    let first = value.split([' ', '/', ',', '_']).next()?.trim_end_matches(['Ω']).trim_end_matches("ohm");
    let scale = |letter: char| match letter {
        'R' | 'r' => Some(1.0),
        'm' => Some(1e-3),
        'k' | 'K' => Some(1e3),
        'M' => Some(1e6),
        _ => None,
    };
    if let Some((at, letter)) = first.char_indices().find(|&(_, letter)| scale(letter).is_some()) {
        let (whole, part) = (&first[..at], &first[at + letter.len_utf8()..]);
        let number = if part.is_empty() { whole.to_string() } else { format!("{whole}.{part}") };
        return number.parse::<f64>().ok().map(|number| number * scale(letter).unwrap_or(1.0));
    }
    first.parse().ok()
}

fn amps_in_field(text: &str) -> Option<f64> {
    let text = text.trim().trim_end_matches(['A', 'a']);
    let (number, scale) = match text.chars().last()? {
        'm' => (&text[..text.len() - 1], 1e-3),
        'u' => (&text[..text.len() - 1], 1e-6),
        'µ' => (&text[..text.len() - 'µ'.len_utf8()], 1e-6),
        _ => (text, 1.0),
    };
    number.trim().parse::<f64>().ok().map(|number| number * scale)
}

struct Bridge {
    part: usize,
    nets: [i32; 2],
    ohms: f64,
    switch: bool,
    guessed: Option<String>,
}

fn bridges(parts: &[Part], names: &[String], ground: &BTreeSet<i32>) -> Vec<Bridge> {
    let mut found = Vec::new();
    for (index, part) in parts.iter().enumerate() {
        let letters = part.letters();
        let nets: BTreeSet<i32> = part.pins.iter().map(|pin| pin.net).filter(|net| *net > 0 && !ground.contains(net)).collect();
        let nets: Vec<i32> = nets.into_iter().collect();
        if nets.len() == 2 {
            let pair = [nets[0], nets[1]];
            match letters.as_str() {
                "R" => {
                    if let Some(ohms) = ohms_in_value(part.footprint.value())
                        && ohms > 0.0
                        && ohms <= MOST_SERIES_OHMS
                    {
                        found.push(Bridge { part: index, nets: pair, ohms, switch: false, guessed: None });
                    }
                }
                "FB" | "L" | "F" => {
                    let reason = "a bead, coil or fuse with no DC resistance stated is taken as 0.1 ohm".to_string();
                    found.push(Bridge { part: index, nets: pair, ohms: PASSIVE_OHMS, switch: false, guessed: Some(reason) });
                }
                _ => {}
            }
        }
        let regulates = part.pins.iter().any(|pin| pin.kind.starts_with("power_out"));
        if (letters == "U" || letters == "Q") && !regulates {
            let inputs: BTreeSet<i32> =
                part.pins.iter().filter(|pin| pin.kind.starts_with("power_in") && !ground.contains(&pin.net)).map(|pin| pin.net).collect();
            let outputs: BTreeSet<i32> = part
                .pins
                .iter()
                .filter(|pin| !pin.kind.starts_with("power_") && pin.net > 0 && !ground.contains(&pin.net))
                .filter(|pin| !inputs.contains(&pin.net) && volts_in_name(&names[pin.net as usize]).is_some())
                .map(|pin| pin.net)
                .collect();
            if let (1, Some(&input), 1, Some(&output)) = (inputs.len(), inputs.first(), outputs.len(), outputs.first()) {
                let reason = "a switch or protection chip between two supplies is taken as 0.1 ohm".to_string();
                found.push(Bridge { part: index, nets: [input, output], ohms: SWITCH_OHMS, switch: true, guessed: Some(reason) });
            }
        }
    }
    found
}

fn spread(from: &BTreeSet<i32>, bridges: &[Bridge], reached: &mut BTreeMap<i32, Option<usize>>) {
    let mut queue: VecDeque<i32> = from.iter().copied().collect();
    for &net in from {
        reached.entry(net).or_insert(None);
    }
    while let Some(net) = queue.pop_front() {
        for (index, bridge) in bridges.iter().enumerate() {
            let other = match bridge.nets {
                [a, b] if a == net => b,
                [a, b] if b == net => a,
                _ => continue,
            };
            if let std::collections::btree_map::Entry::Vacant(slot) = reached.entry(other) {
                slot.insert(Some(index));
                queue.push_back(other);
            }
        }
    }
}

fn load_guess(part: &Part) -> (f64, Option<String>) {
    for name in CURRENT_FIELDS {
        if let Some(amps) = part.footprint.field_text(name).and_then(amps_in_field) {
            return (amps, None);
        }
    }
    let pads = part.pins.len();
    let (amps, kind) = match part.letters().as_str() {
        "D" => (0.005, "a diode or LED".to_string()),
        _ if pads >= 32 => (0.05, format!("a chip with {pads} pads")),
        _ if pads >= 8 => (0.01, format!("a chip with {pads} pads")),
        _ => (0.002, "a small chip".to_string()),
    };
    (amps, Some(format!("no current is stated; {kind} is taken as {} mA on each supply", amps * 1e3)))
}

pub fn guess_setup(board: &Board) -> Setup {
    let parts: Vec<Part> = board
        .footprints
        .iter()
        .enumerate()
        .map(|(index, footprint)| {
            let pins = footprint
                .pads
                .iter()
                .filter(|pad| !pad.number.is_empty())
                .map(|pad| Pin { part: index, number: pad.number.clone(), net: pad.net, kind: pad.pin_type.clone() })
                .collect();
            Part { footprint, reference: footprint.reference().to_string(), pins }
        })
        .collect();
    let ground: BTreeSet<i32> = (0..board.nets.len() as i32).filter(|&net| is_ground(&board.nets[net as usize])).collect();
    let pins = || parts.iter().flat_map(|part| part.pins.iter());
    let earth = ground.iter().copied().max_by_key(|&net| (pins().filter(|pin| pin.net == net).count(), -net));
    let on_earth = |pin: &Pin| Some(pin.net) == earth;
    let on_nets = |kind: &str| -> BTreeSet<i32> {
        pins().filter(|pin| pin.kind.starts_with(kind) && pin.net > 0 && !ground.contains(&pin.net)).map(|pin| pin.net).collect()
    };
    let outputs = on_nets("power_out");
    let wanted = on_nets("power_in");
    let bridges = bridges(&parts, &board.nets, &ground);

    let mut reached = BTreeMap::new();
    spread(&outputs, &bridges, &mut reached);
    let mut sockets = BTreeSet::new();
    let usb_first = |part: &&Part| !(part.footprint.value().to_ascii_uppercase().contains("USB"));
    let mut connectors: Vec<&Part> = parts.iter().filter(|part| part.connector()).collect();
    connectors.sort_by_key(usb_first);
    for &net in &wanted {
        if reached.contains_key(&net) {
            continue;
        }
        let mut upstream = BTreeMap::new();
        spread(&BTreeSet::from([net]), &bridges, &mut upstream);
        let source = connectors.iter().find_map(|part| part.pins.iter().find(|pin| upstream.contains_key(&pin.net)).map(|pin| pin.net));
        if let Some(source) = source {
            sockets.insert(source);
            spread(&BTreeSet::from([source]), &bridges, &mut reached);
        }
    }

    let mut used = BTreeSet::new();
    for &net in wanted.iter().filter(|net| reached.contains_key(net)) {
        let mut at = net;
        while let Some(&Some(index)) = reached.get(&at) {
            used.insert(index);
            let [a, b] = bridges[index].nets;
            at = if a == at { b } else { a };
        }
    }

    let group = {
        let mut group: BTreeMap<i32, i32> = reached.keys().map(|&net| (net, net)).collect();
        for &index in &used {
            let [a, b] = bridges[index].nets;
            let (from, to) = (group[&a].max(group[&b]), group[&a].min(group[&b]));
            group.values_mut().filter(|value| **value == from).for_each(|value| *value = to);
        }
        group
    };
    let group_volts = |net: i32| {
        group.iter().filter(|(_, head)| **head == group[&net]).find_map(|(&other, _)| volts_in_name(&board.nets[other as usize]))
    };

    let mut setup = Setup::default();
    let regulators: BTreeSet<usize> = pins().filter(|pin| pin.kind.starts_with("power_out") && outputs.contains(&pin.net)).map(|pin| pin.part).collect();
    let mut draws: BTreeMap<(usize, i32), (f64, Option<String>)> = BTreeMap::new();
    for (index, part) in parts.iter().enumerate() {
        if regulators.contains(&index) || part.connector() {
            continue;
        }
        let nets: BTreeSet<i32> =
            part.pins.iter().filter(|pin| pin.kind.starts_with("power_in") && group.contains_key(&pin.net)).map(|pin| pin.net).collect();
        let switched: BTreeSet<i32> = used.iter().filter(|&&bridge| bridges[bridge].part == index).map(|&bridge| bridges[bridge].nets[0]).collect();
        for net in nets.difference(&switched) {
            let (mut amps, mut reason) = load_guess(part);
            let filter = reached.get(net).copied().flatten().map(|bridge| bridges[bridge].ohms).filter(|&ohms| ohms > FILTER_OHMS);
            if let Some(ohms) = filter
                && reason.is_some()
                && amps > FILTER_DROP_VOLTS / ohms
            {
                amps = FILTER_DROP_VOLTS / ohms;
                reason = Some(format!("no current is stated; a supply fed through {ohms} ohm is taken to lose 0.1 V in it"));
            }
            draws.insert((index, *net), (amps, reason));
        }
    }
    for _ in 0..regulators.len().max(1) {
        for &index in &regulators {
            let part = &parts[index];
            let out: BTreeSet<i32> = part.pins.iter().filter(|pin| pin.kind.starts_with("power_out") && group.contains_key(&pin.net)).map(|pin| group[&pin.net]).collect();
            let feeding = |head: i32| {
                regulators.iter().filter(|&&other| parts[other].pins.iter().any(|pin| pin.kind.starts_with("power_out") && group.get(&pin.net) == Some(&head))).count()
            };
            let assumed = out.iter().any(|&head| draws.iter().any(|((other, net), (_, reason))| *other != index && group[net] == head && reason.is_some()));
            let total: f64 = out
                .iter()
                .map(|&head| draws.iter().filter(|((_, net), _)| group[net] == head).map(|(_, (amps, _))| amps).sum::<f64>() / feeding(head).max(1) as f64)
                .sum();
            let inputs: BTreeSet<i32> =
                part.pins.iter().filter(|pin| pin.kind.starts_with("power_in") && group.contains_key(&pin.net)).map(|pin| pin.net).collect();
            let count = inputs.len().max(1) as f64;
            for net in inputs {
                let reason = assumed.then(|| "a regulator is taken to pass its output current straight on from its input".to_string());
                draws.insert((index, net), (total / count, reason));
            }
        }
    }

    let mut returns: BTreeMap<PinRef, f64> = BTreeMap::new();
    let mut return_reason = BTreeMap::new();
    for (&(index, net), (amps, reason)) in &draws {
        let part = &parts[index];
        let into = part.numbers(|pin| pin.net == net && pin.kind.starts_with("power_in"));
        for pin in &into {
            setup.loads.push(Load { pin: pin.clone(), amps: amps / into.len() as f64, guessed: reason.clone(), source: String::new() });
        }
        let back = part.numbers(on_earth);
        if !regulators.contains(&index) {
            for pin in &back {
                *returns.entry(pin.clone()).or_default() -= amps / back.len() as f64;
                if reason.is_some() {
                    return_reason.insert(pin.clone(), "the current that came in goes back out through ground".to_string());
                }
            }
        }
    }

    let mut anchors = BTreeSet::new();
    for &net in &sockets {
        let mut held = Vec::new();
        for part in connectors.iter().filter(|part| part.pins.iter().any(|pin| pin.net == net)) {
            held.extend(part.numbers(|pin| pin.net == net));
            anchors.extend(part.numbers(on_earth));
        }
        let named = group_volts(net);
        let volts = named.unwrap_or(UNKNOWN_VOLTS);
        let reason = format!(
            "a connector is taken to feed this supply{}",
            if named.is_some() { "" } else { ", at 3.3 V because no name states the voltage" }
        );
        setup.supplies.push(Supply { pins: held, volts, return_pins: Vec::new(), sense: None, guessed: Some(reason), source: String::new() });
    }
    for &index in &regulators {
        let part = &parts[index];
        let nets: BTreeSet<i32> = part.pins.iter().filter(|pin| pin.kind.starts_with("power_out") && group.contains_key(&pin.net)).map(|pin| pin.net).collect();
        for net in nets {
            let named = group_volts(net);
            setup.supplies.push(Supply {
                pins: part.numbers(|pin| pin.net == net && pin.kind.starts_with("power_out")),
                volts: named.unwrap_or(UNKNOWN_VOLTS),
                return_pins: part.numbers(on_earth),
                sense: None,
                guessed: named.is_none().then(|| "no name states this voltage, so 3.3 V is assumed".to_string()),
                source: String::new(),
            });
        }
    }
    if anchors.is_empty() {
        anchors.extend(regulators.iter().flat_map(|&index| parts[index].numbers(on_earth)));
    }
    if !anchors.is_empty() {
        let anchors: Vec<PinRef> = anchors.into_iter().collect();
        returns.retain(|pin, _| !anchors.contains(pin));
        setup.supplies.push(Supply { pins: anchors, volts: 0.0, return_pins: Vec::new(), sense: None, guessed: None, source: String::new() });
    }
    for (pin, amps) in returns {
        let guessed = return_reason.remove(&pin);
        setup.loads.push(Load { pin, amps, guessed, source: String::new() });
    }
    for &index in &used {
        let bridge = &bridges[index];
        let part = &parts[bridge.part];
        setup.links.push(Link {
            part: part.reference.clone(),
            a: part.numbers(|pin| pin.net == bridge.nets[0] && (!bridge.switch || pin.kind.starts_with("power_in"))),
            b: part.numbers(|pin| pin.net == bridge.nets[1] && (!bridge.switch || !(pin.kind.starts_with("power_in") || pin.kind.starts_with("input")))),
            ohms: bridge.ohms,
            guessed: bridge.guessed.clone(),
            source: String::new(),
        });
    }
    setup
}

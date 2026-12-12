use super::*;
use NetRole::*;

const HARD_AT: &[(NetRole, f32)] =
    &[(Ground, 0.85), (Power, 0.85), (DiffPair, 0.90), (Clock, 0.85), (HighSpeedBus, 0.92), (HighVoltage, 0.90), (SwitchNode, 0.90), (RfProtected, 0.88)];

impl NetIntent {
    pub(super) fn classify(&mut self, role: NetRole, confidence: f32, soft: bool) {
        self.confidence = confidence;
        self.role = if confidence < 0.60 { Signal } else { role };
        self.hard = !soft && HARD_AT.iter().any(|&(candidate, floor)| candidate == self.role && confidence >= floor);
        self.forbid_plane_split = self.hard && matches!(self.role, Clock | DiffPair);
        self.tier = match self.role {
            Ground | Power | SwitchNode | HighVoltage | AnalogSensitive => 1,
            Clock | DiffPair => 2,
            HighSpeedBus if confidence >= 0.75 => 3,
            ResetStrap => 5,
            _ => 4,
        };
        if self.role != DiffPair {
            self.pair_mate = None;
            self.max_skew_nm = None;
        }
        if !matches!(self.role, Ground | Power | HighVoltage) {
            self.voltage = None;
        }
    }
}

fn family(net: &str) -> Option<&str> {
    let prefix = net.trim_end_matches(|c: char| c.is_ascii_digit());
    let leaf = prefix.rsplit('/').next()?;
    (net != prefix && !leaf.is_empty() && leaf.bytes().all(|b| b.is_ascii_alphabetic() || b == b'_')).then_some(prefix)
}

fn buses(design: &Design) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for alias in design.schematic.iter().flat_map(|s| &s.screens).flat_map(|s| &s.screen.bus_aliases) {
        for member in &alias.members {
            for_each_bus_member(member, &mut |name| {
                names.insert(name.to_owned());
            });
        }
    }
    names
}

pub(super) fn infer(design: &Design, inputs: &RouterInputs, board: &Board, rails: &Rails, parts: &Parts) -> BTreeMap<i32, NetIntent> {
    let mut endpoints = vec![BTreeSet::new(); board.nets.len()];
    let mut pins = vec![Pins::default(); board.nets.len()];
    let mut crystals = BTreeSet::new();
    let mut oscillator_pins = BTreeSet::new();
    for (f, footprint) in board.footprints.iter().enumerate() {
        let crystal = (parts.is(f, Class::Other) || parts.is(f, Class::Active))
            && (2..=4).contains(&footprint.pads.len())
            && (is_crystal(footprint, rails) || footprint.reference().starts_with(['X', 'Y']));
        let oscillator = footprint.fpid.format().to_ascii_lowercase().contains("oscillator");
        for pad in footprint.pads.iter().filter(|p| p.net > 0) {
            endpoints[pad.net as usize].insert(f);
            pins[pad.net as usize].read(parts.class[f], &pad.pin_function, footprint.fpid.format().as_str());
            if crystal {
                crystals.insert(pad.net);
            } else if oscillator {
                oscillator_pins.insert(pad.net);
            }
        }
    }
    let zones: BTreeSet<_> = board.zones.iter().filter(|z| z.is_filled && !z.is_rule_area).map(|z| z.net).collect();
    let classes = NetSettings::load(inputs.project_file(), &board.legacy);
    let mut families: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let names: BTreeMap<_, _> = board
        .nets
        .iter()
        .enumerate()
        .filter(|(_, name)| !name.is_empty())
        .map(|(id, name)| {
            if let Some(prefix) = family(name) {
                families.entry(prefix).or_default().push(id);
            }
            (name.as_str(), id)
        })
        .collect();
    let buses = buses(design);
    let mut nets = BTreeMap::new();
    for (&name, &index) in &names {
        let net = index as i32;
        let leaf = name.rsplit('/').next().unwrap_or(name);
        let upper = leaf.to_ascii_uppercase();
        let class = classes.effective_net_class(name).name();
        let symbol = rails.symbols.contains_key(&unescape_string(name)) || rails.symbols.contains_key(name);
        let zone = zones.contains(&net);
        let common = |other: usize| endpoints[index].intersection(&endpoints[other]).take(2).count() == 2;
        let (polarity, complement, _) = match_dp_suffix(name);
        let mate = names.get(complement.as_str()).copied().filter(|&id| polarity != 0 && common(id));
        let mut row = NetIntent {
            net,
            name: name.into(),
            role: Signal,
            confidence: 0.0,
            evidence: Vec::new(),
            tier: 4,
            protect: false,
            skip: false,
            pair_mate: None,
            max_skew_nm: None,
            forbid_plane_split: false,
            voltage: None,
            hard: false,
            width_nm: None,
            min_width_nm: None,
            sizing: Default::default(),
            demoted: false,
        };
        let rail = rails.rail(net);
        let (role, weight, source, detail) = if matches!(rail, Rail::Power(Some(v)) if v.abs() >= 60.0) {
            row.voltage = volts_of(leaf);
            (HighVoltage, 0.92, if symbol { "sch_power_symbol" } else { "pin_type" }, leaf.into())
        } else if upper.starts_with("HV") || upper.contains("MAINS") || upper.contains("VBUS_HV") || volts_of(leaf).is_some_and(|v| v.abs() >= 60.0) {
            row.voltage = volts_of(leaf);
            (HighVoltage, 0.65, "net_name", leaf.into())
        } else if rail != Rail::Signal || ground_named(name) || volts_of(leaf).is_some() || matches!(upper.as_str(), "VDD" | "VBUS" | "VCC" | "VIN" | "AVDD") {
            let role = if rail == Rail::Ground || ground_named(name) { Ground } else { Power };
            row.voltage = match rail {
                Rail::Power(v) => v,
                _ if role == Ground => Some(0.0),
                _ => volts_of(leaf),
            };
            let (weight, source) = if symbol {
                (if role == Ground { 0.98 } else { 0.95 }, "sch_power_symbol")
            } else if rail != Rail::Signal {
                (0.88, "pin_type")
            } else {
                (0.60, "net_name")
            };
            (role, weight, source, leaf.to_owned())
        } else if let Some(role) = pins[index].role(&upper) {
            role
        } else if let Some(mate) = mate {
            row.pair_mate = Some(mate as i32);
            row.max_skew_nm = limit_of(interface_of(name)).map(|(limit, _)| (limit * 1e6).round() as i64);
            let strong = row.max_skew_nm.is_some() || class.to_ascii_lowercase().contains("diff");
            (DiffPair, if strong { 0.92 } else { 0.75 }, "pair_name", complement)
        } else if crystals.contains(&net) {
            (Clock, 0.90, "crystal", leaf.into())
        } else if ["CLK", "CLOCK", "SCK", "XTAL"].iter().any(|word| upper.contains(word)) {
            if oscillator_pins.contains(&net) { (Clock, 0.72, "footprint", leaf.into()) } else { (Clock, 0.55, "net_name", leaf.into()) }
        } else if buses.contains(leaf) || buses.contains(name) {
            (HighSpeedBus, 0.80, "sch_bus", leaf.into())
        } else if family(name).and_then(|prefix| families.get(prefix)).is_some_and(|family| family.iter().filter(|&&other| common(other)).take(3).count() == 3) {
            (HighSpeedBus, 0.60, "net_name", leaf.into())
        } else if ["RST", "RESET", "BOOT0", "NRST"].iter().any(|word| upper.contains(word)) {
            (ResetStrap, 0.60, "net_name", leaf.into())
        } else {
            (Signal, 0.0, "net_name", leaf.into())
        };
        if weight > 0.0 {
            row.evidence.push(Evidence { source, detail, weight });
        }
        let boost = if zone && matches!(role, Ground | Power) {
            row.evidence.push(Evidence { source: "footprint", detail: "filled copper zone".into(), weight: 0.05 });
            0.05
        } else {
            0.0
        };
        if class != "Default" {
            row.evidence.push(Evidence { source: "netclass", detail: class, weight: 1.0 });
        }
        row.classify(role, (weight + boost).min(1.0), source == "net_name");
        row.protect = row.role == RfProtected;
        nets.insert(net, row);
    }
    nets
}

#[derive(Default, Clone)]
struct Pins {
    inductor: bool,
    rectifier: bool,
    rf: bool,
    analog: Option<String>,
    switch: Option<String>,
}

impl Pins {
    fn read(&mut self, class: Class, pin: &str, footprint: &str) {
        let upper = pin.to_ascii_uppercase();
        match class {
            Class::Inductor => self.inductor = true,
            Class::Diode | Class::Transistor => self.rectifier = true,
            Class::Antenna | Class::RfConnector if !matches!(upper.as_str(), "GND" | "SHIELD" | "CASE" | "SHELL" | "NC") => self.rf = true,
            Class::Active | Class::Other => {
                let function = upper.trim_end_matches(|c: char| c.is_ascii_digit());
                if matches!(function, "SW" | "LX" | "PH" | "SWITCH" | "PHASE") {
                    self.switch = Some(pin.into());
                }
                if ["AIN", "ADC", "VIN+", "VIN-", "INP", "INN", "IN+", "IN-", "VREF", "SENSE", "AUDIO"].iter().any(|key| upper.starts_with(key))
                    || footprint.to_ascii_lowercase().contains("opamp") && matches!(function, "+" | "-" | "IN")
                {
                    self.analog = Some(pin.into());
                }
            }
            _ => {}
        }
    }

    fn role(&self, name: &str) -> Option<(NetRole, f32, &'static str, String)> {
        if self.inductor
            && let Some(pin) = &self.switch
        {
            return Some((SwitchNode, if self.rectifier { 0.90 } else { 0.75 }, "pin_type", format!("inductor and {pin}")));
        }
        if self.rf {
            return Some((RfProtected, 0.88, "footprint", "antenna or RF connector".into()));
        }
        if let Some(pin) = &self.analog {
            return Some((AnalogSensitive, 0.85, "pin_type", pin.clone()));
        }
        if name.starts_with("ANT") || name.starts_with("RF_") {
            return Some((RfProtected, 0.88, "net_name", name.into()));
        }
        ["AIN", "ADC", "MIC"].iter().any(|prefix| name.starts_with(prefix)).then(|| (AnalogSensitive, 0.60, "net_name", name.into()))
    }
}

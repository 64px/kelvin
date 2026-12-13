pub(crate) struct Row {
    pub name: &'static str,
    pub set: &'static str,
    pub scope: Scope,
    pub board: &'static str,
    pub args: &'static str,
    pub timeout_s: u64,
}

#[derive(Clone, Copy)]
pub(crate) enum Scope {
    Whole,
    Partial(&'static [&'static str]),
    Synthetic,
    Cancel { after_ms: u64 },
    ReroutePart { footprint: &'static str, rotate: bool },
    Repair { footprint: &'static str, dx: i64, rotate: bool },
    Nudge { footprint: &'static str },
}

const ECC83: &str = "ecc83/ecc83-pp.kicad_pcb";
const SONDE: &str = "sonde xilinx/sonde xilinx.kicad_pcb";
const PIC: &str = "pic_programmer/pic_programmer.kicad_pcb";
const MIXER: &str = "multichannel/multichannel_mixer.kicad_pcb";
const INTERF: &str = "interf_u/interf_u.kicad_pcb";
const STICKHUB: &str = "stickhub/StickHub.kicad_pcb";
const CM5: &str = "cm5_minima/CM5_MINIMA_3.kicad_pcb";
const ONAIR: &str = "openair-max/One-Air-Max.kicad_pcb";
const TINYTAPEOUT: &str = "tiny_tapeout/tinytapeout-demo.kicad_pcb";
const KIT_DEV: &str = "kit-dev-coldfire-xilinx_5213/kit-dev-coldfire-xilinx_5213.kicad_pcb";
const VIDEO: &str = "video/video.kicad_pcb";
const ROYALBLUE: &str = "royalblue54L_feather/RoyalBlue54L-Feather.kicad_pcb";
const THOR: &str = "jetson-agx-thor-baseboard/jetson-agx-thor-baseboard.kicad_pcb";
const VME: &str = "vme-wren/vme-wren.kicad_pcb";

const PAIRS: &str = r#"{"pairs": true}"#;

const DDR4_LOW: [&str; 22] = [
    "/DDR4-PS.DM0", "/DDR4-PS.DM1", "/DDR4-PS.DQ0", "/DDR4-PS.DQ1", "/DDR4-PS.DQ10", "/DDR4-PS.DQ11", "/DDR4-PS.DQ12", "/DDR4-PS.DQ13",
    "/DDR4-PS.DQ14", "/DDR4-PS.DQ15", "/DDR4-PS.DQ2", "/DDR4-PS.DQ3", "/DDR4-PS.DQ4", "/DDR4-PS.DQ5", "/DDR4-PS.DQ6", "/DDR4-PS.DQ7",
    "/DDR4-PS.DQ8", "/DDR4-PS.DQ9", "/DDR4-PS.DQS_N0", "/DDR4-PS.DQS_N1", "/DDR4-PS.DQS_P0", "/DDR4-PS.DQS_P1",
];

const THOR_BGA32: [&str; 32] = [
    "/CSI/CAM0.CSI2_CLK+", "/CSI/CAM0.CSI2_CLK-", "/CSI/CAM0.CSI2_D0+", "/CSI/CAM0.CSI2_D0-", "/CSI/CAM0.CSI2_D1+", "/CSI/CAM0.CSI2_D1-",
    "/CSI/CAM0.CSI3_D0+", "/CSI/CAM0.CSI3_D0-", "/CSI/CAM0.CSI3_D1+", "/CSI/CAM0.CSI3_D1-", "/CSI/CAM1.CSI0_CLK+", "/CSI/CAM1.CSI0_CLK-",
    "/CSI/CAM1.CSI0_D0+", "/CSI/CAM1.CSI0_D0-", "/CSI/CAM1.CSI0_D1+", "/CSI/CAM1.CSI0_D1-", "/CSI/CAM1.CSI1_D0+", "/CSI/CAM1.CSI1_D0-",
    "/CSI/CAM1.CSI1_D1+", "/CSI/CAM1.CSI1_D1-", "/CSI/CAM2.CSI4_CLK+", "/CSI/CAM2.CSI4_CLK-", "/CSI/CAM2.CSI4_D0+", "/CSI/CAM2.CSI4_D0-",
    "/CSI/CAM2.CSI4_D1+", "/CSI/CAM2.CSI4_D1-", "/CSI/CAM2.CSI5_D0+", "/CSI/CAM2.CSI5_D0-", "/CSI/CAM2.CSI5_D1+", "/CSI/CAM2.CSI5_D1-",
    "/CSI/CAM3.CSI6_CLK+", "/CSI/CAM3.CSI6_CLK-",
];

const fn row(name: &'static str, set: &'static str, scope: Scope, board: &'static str) -> Row {
    Row { name, set, scope, board, args: "{}", timeout_s: 900 }
}

const fn xl(name: &'static str, scope: Scope, board: &'static str) -> Row {
    Row { name, set: "xl", scope, board, args: "{}", timeout_s: 3600 }
}

const fn pairs(name: &'static str, set: &'static str, scope: Scope, board: &'static str) -> Row {
    Row { name, set, scope, board, args: PAIRS, timeout_s: 900 }
}

pub(crate) const ROWS: &[Row] = &[
    row("ecc83", "small", Scope::Whole, ECC83),
    row("sonde", "small", Scope::Whole, SONDE),
    row("pic", "small", Scope::Whole, PIC),
    row("mixer", "medium", Scope::Whole, MIXER),
    row("interf", "medium", Scope::Whole, INTERF),
    pairs("stickhub", "medium", Scope::Whole, STICKHUB),
    row("cm5", "medium", Scope::Whole, CM5),
    row("onair", "large", Scope::Whole, ONAIR),
    row("tinytapeout", "large", Scope::Whole, TINYTAPEOUT),
    row("kit_dev", "large", Scope::Whole, KIT_DEV),
    row("video", "large", Scope::Whole, VIDEO),
    row("royalblue", "large", Scope::Whole, ROYALBLUE),
    xl("thor", Scope::Whole, THOR),
    xl("vme", Scope::Whole, VME),
    row("stickhub.power", "power", Scope::Partial(&["GND", "+5V", "+3.3V", "+1V8"]), STICKHUB),
    row("onair.power", "power", Scope::Partial(&["GND", "+5V", "+3V3"]), ONAIR),
    row("vme.byte0", "partial", Scope::Partial(&crate::route_bench::DDR4_NETS), VME),
    row("vme.ddr4_24", "partial", Scope::Partial(&DDR4_LOW), VME),
    Row {
        name: "jetson8",
        set: "x1",
        board: THOR,
        scope: Scope::Partial(&[
            "Net-(D35-A)", "/CSI/CAM0.CSI2_D0-", "/CSI/CAM0.CSI2_D0+", "/CSI/CAM0.CSI2_D1+", "/CSI/CAM0.CSI2_D1-",
            "Net-(D26-A)", "/Expansion connector/CAN3.DOUT", "Net-(Q25-G)",
        ]),
        args: r#"{"vias":true,"shove":false,"pairs":false,"explain":false,"field":true,"variants":true,"via_cost":30000000}"#,
        timeout_s: 900,
    },
    row("thor.bga32", "partial", Scope::Partial(&THOR_BGA32), THOR),
    row("synth.hv", "synthetic", Scope::Synthetic, "synth_hv_creepage.kicad_pcb"),
    row("synth.mixed", "synthetic", Scope::Synthetic, "synth_mixed_analog.kicad_pcb"),
    row("synth.flipped", "synthetic", Scope::Synthetic, "synth_flipped_ic.kicad_pcb"),
    row("synth.planar", "synthetic", Scope::Synthetic, "synth_1l_planar.kicad_pcb"),
    row("synth.so8", "synthetic", Scope::Synthetic, "synth_so8_powerpad.kicad_pcb"),
    row("synth.bga16", "synthetic", Scope::Synthetic, "synth_bga16.kicad_pcb"),
    row("onair.cancel500", "stop", Scope::Cancel { after_ms: 500 }, ONAIR),
    row("onair.cancel2000", "stop", Scope::Cancel { after_ms: 2000 }, ONAIR),
    row("onair.cancel5000", "stop", Scope::Cancel { after_ms: 5000 }, ONAIR),
    row("cm5.cancel500", "stop", Scope::Cancel { after_ms: 500 }, CM5),
    row("cm5.cancel2000", "stop", Scope::Cancel { after_ms: 2000 }, CM5),
    row("cm5.cancel5000", "stop", Scope::Cancel { after_ms: 5000 }, CM5),
    row("sonde.nudge", "nudge", Scope::Nudge { footprint: "U1" }, SONDE),
    row("pic.nudge", "nudge", Scope::Nudge { footprint: "U5" }, PIC),
    pairs("stickhub.nudge", "nudge", Scope::Nudge { footprint: "J1" }, STICKHUB),
    row("pic.repair-move", "repair", Scope::Repair { footprint: "U5", dx: 500_000, rotate: false }, PIC),
    row("pic.repair-far", "repair", Scope::Repair { footprint: "U5", dx: 2_000_000, rotate: false }, PIC),
    row("pic.repair-rotate", "repair", Scope::Repair { footprint: "U5", dx: 0, rotate: true }, PIC),
    row("pic.repair-paired", "repair-paired", Scope::Repair { footprint: "U5", dx: 500_000, rotate: true }, PIC),
    row("sonde.repair-move", "repair", Scope::Repair { footprint: "U1", dx: 500_000, rotate: false }, SONDE),
    row("sonde.repair-far", "repair", Scope::Repair { footprint: "U1", dx: 2_000_000, rotate: false }, SONDE),
    row("sonde.repair-rotate", "repair", Scope::Repair { footprint: "U1", dx: 0, rotate: true }, SONDE),
    row("sonde.repair-paired", "repair-paired", Scope::Repair { footprint: "U1", dx: 500_000, rotate: true }, SONDE),
    pairs("stickhub.repair-move", "repair", Scope::Repair { footprint: "J1", dx: 500_000, rotate: false }, STICKHUB),
    pairs("stickhub.repair-far", "repair", Scope::Repair { footprint: "J1", dx: 2_000_000, rotate: false }, STICKHUB),
    pairs("stickhub.repair-rotate", "repair", Scope::Repair { footprint: "J1", dx: 0, rotate: true }, STICKHUB),
    pairs("stickhub.repair-paired", "repair-paired", Scope::Repair { footprint: "J1", dx: 500_000, rotate: true }, STICKHUB),
    row("onair.repair-move", "repair", Scope::Repair { footprint: "U1", dx: 500_000, rotate: false }, ONAIR),
    row("onair.repair-far", "repair", Scope::Repair { footprint: "U1", dx: 2_000_000, rotate: false }, ONAIR),
    row("onair.repair-rotate", "repair", Scope::Repair { footprint: "U1", dx: 0, rotate: true }, ONAIR),
    row("pic.netmove", "reroute-part", Scope::ReroutePart { footprint: "U5", rotate: false }, PIC),
    row("pic.netrotate", "reroute-part", Scope::ReroutePart { footprint: "U5", rotate: true }, PIC),
    row("sonde.netmove", "reroute-part", Scope::ReroutePart { footprint: "U1", rotate: false }, SONDE),
    row("sonde.netrotate", "reroute-part", Scope::ReroutePart { footprint: "U1", rotate: true }, SONDE),
    pairs("stickhub.netmove", "reroute-part", Scope::ReroutePart { footprint: "J1", rotate: false }, STICKHUB),
    pairs("stickhub.netrotate", "reroute-part", Scope::ReroutePart { footprint: "J1", rotate: true }, STICKHUB),
];

pub(crate) fn named(name: &str) -> Option<&'static Row> {
    ROWS.iter().find(|row| row.name == name)
}

use serde_json::json;

use super::{Replay, scratch};
use crate::session::Session;

const BUILD: &str = r##"const spec = {
 parts:[
 {ref:"U1",symbol:"Driver_Motor:DRV8871DDA"},
 {ref:"J1",symbol:"Connector:Screw_Terminal_01x02",footprint:"TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-2-5.08_1x02_P5.08mm_Horizontal",value:"SUPPLY_12V"},
 {ref:"J2",symbol:"Connector:Screw_Terminal_01x02",footprint:"TerminalBlock_Phoenix:TerminalBlock_Phoenix_MKDS-1,5-2-5.08_1x02_P5.08mm_Horizontal",value:"MOTOR"},
 {ref:"J3",symbol:"Connector_Generic:Conn_01x03",footprint:"Connector_PinHeader_2.54mm:PinHeader_1x03_P2.54mm_Vertical",value:"LOGIC"},
 {ref:"D1",symbol:"Device:D_TVS",footprint:"Diode_SMD:D_SMB",value:"SMBJ15CA"},
 {ref:"C1",symbol:"Device:C_Polarized",footprint:"Capacitor_THT:CP_Radial_D8.0mm_P3.50mm",value:"100uF 25V"},
 {ref:"C2",pick:"cap 100nF 0805"},
 {ref:"R1",pick:"res 36k 0805"},{ref:"R2",pick:"res 100k 0805"},{ref:"R3",pick:"res 100k 0805"}],
 nets:{VM:["J1.1","D1.1","C1.1","C2.1","U1.VM"],
  GND:["J1.2","D1.2","C1.2","C2.2","U1.1","U1.7","U1.9","R1.2","R2.2","R3.2","J3.3"],
  ILIM:["U1.ILIM","R1.1"],IN1:["J3.1","U1.IN1","R2.1"],IN2:["J3.2","U1.IN2","R3.1"],
  OUT1:["U1.OUT1","J2.1"],OUT2:["U1.OUT2","J2.2"]},
 board:{place:"auto",size_mm:[50,40],holes:2}};
return kelvin.build({...spec,finish:{pour:{net:"GND",layers:["F.Cu","B.Cu"]}}});"##;

const LAYOUT: &str = "class Power w=0.5 clr=0.2 nets=/VM,/OUT1,/OUT2\nreroute all\npour GND layers=F.Cu,B.Cu thermal=auto\nconverge\ncheck";

const STATE: &str = "const d = kelvin.inspect({refill: true, checks: ['drc', 'erc']}); const widths = [...new Set([...kelvin.find({kind: 'track', fields: ['net', 'width'], limit: 1000})].filter(t => ['/VM', '/OUT1', '/OUT2'].includes(t.net)).map(t => t.width))]; const pours = [...kelvin.find({kind: 'zone', fields: ['net', 'layers'], limit: 10})].map(z => z.net + '@' + z.layers).sort(); return `drc=${d.drc.errors} erc=${d.erc.errors} opens=${kelvin.board.opens({limit: 0}).total} power_widths=${widths.join('/')} pours=${pours.join(',')}`";

const POWER_FLAG: &str = "const [spot] = kelvin.inspect({checks: ['erc']}).erc.rules.filter(r => r.rule === 'power_pin_not_driven').map(r => r.at_mm); kelvin.apply('symbol.add_power_flag', {at: [mm(spot[0]), mm(spot[1])]}); return 'flag at ' + spot.join(',')";

fn depth(replay: &Replay) -> usize {
    replay.session.engine.as_ref().expect("a design is open").undo_depth()
}

#[test]
fn the_fourteen_layout_calls_of_the_motor_driver_run_are_a_dsl_call_and_a_power_flag_with_no_error_left() {
    let dir = scratch("motor-layout");
    let mut replay = Replay { session: Session::new(None), tools: crate::surface::tools(), rows: Vec::new(), opened: String::new(), dir: dir.clone() };
    replay.call("do", json!({"path": dir.join("motor.kicad_pro"), "create": true, "code": "return 1"}));
    let built = replay.call("do", json!({"code": BUILD, "verify": "none", "wait": 300}));
    assert!(built.contains("applied: true"), "{built}");
    let before = replay.call("do", json!({"code": STATE, "verify": "none"}));
    assert!(before.contains("power_widths=0.2") || before.contains("power_widths=0.2/"), "the build routes the power nets at the default width: {before}");
    let (calls, steps) = (replay.rows.len(), depth(&replay));
    let layout = replay.call("do", json!({"dsl": LAYOUT, "wait": 300}));
    assert!(layout.starts_with("applied: true"), "{layout}");
    assert_eq!((replay.rows.len() - calls, depth(&replay) - steps), (1, 1), "one call is one undo step: {layout}");
    let flagged = replay.call("do", json!({"code": POWER_FLAG, "verify": "none"}));
    assert!(flagged.contains("flag at"), "{flagged}");
    let after = replay.call("do", json!({"code": STATE, "verify": "none"}));
    assert!(after.contains("drc=0 erc=0 opens=0 power_widths=0.5 pours=GND@F.Cu,GND@B.Cu") || after.contains("drc=0 erc=0 opens=0 power_widths=0.5 pours=GND@B.Cu,GND@F.Cu"), "{after}");
    assert_eq!(replay.rows.len() - calls, 3, "the layout call, the flag call and one read");
    let listed = replay.call("open", json!({"path": dir.join("motor.kicad_pro"), "format": "dsl"}));
    for line in ["board 50.05x40.05mm 2L (F.Cu,B.Cu) opens=0", "U1(DRV8871DDA", "Power(w=0.5,clr=0.2:VM,OUT1,OUT2)"] {
        assert!(listed.contains(line), "open with format dsl lacks {line}: {listed}");
    }
    assert!(listed.contains("zones: GND[F.Cu,B.Cu]") || listed.contains("zones: GND[B.Cu,F.Cu]"), "{listed}");
}

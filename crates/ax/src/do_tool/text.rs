pub(super) const START_LOCAL: &str = "do {path:\".\",code} opens this project. Create here with path:\"name.kicad_pro\",create:true. Settings: do {path,setup,save:true}.";
pub(super) const START_ATTACHED: &str = "Use do {code} on the open design. Add save:true for edits.";
pub(super) const BODY: &str = r#"Batch JS reads and edits. Return objects. Throws roll back design edits. Only persisted:true means saved. Fix refusals in place. Never discard to retry. Add look:"R1" to see a read or edit.
Parts: return kelvin.find({ref:"R*"}). Move: kelvin.apply("item.move",{ids:["R1"],dx:mm(1)}). Board commands use nm, find and measure use mm.
Design: return kelvin.build({parts,nets,board:{place:"auto",size_mm:[w,h]},finish:true}). Route what is left with kelvin.apply("board.autoroute",{max_seconds:60,retry:true}), pairs with board.route_diff_pair. Never write a router or import pcbnew.
Review with parts and pad nets: return kelvin.inspect({refill:true,layout:true}). New symbol + footprint: return kelvin.lib.create({library:"Local",register:true,brief:true,name,pins:[{number,type,at_mm,size_mm}]}).
SPICE file in shell: kelvin sim netlist circuit.cir --signal 'V(out)' --json"#;

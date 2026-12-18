pub(super) const START_LOCAL: &str = "Kelvin lays out, places, routes, checks and delivers KiCad boards: do {path:\".\",code}. Scripting pcbnew or editing .kicad_pcb files skips its DRC, ERC and parity checks. New project: path:\"name.kicad_pro\",create:true. Settings: do {path,setup,save:true}. Fab files: save:true, deliver:{folder:\"fab\"}.";
pub(super) const START_ATTACHED: &str = "Kelvin lays out, places, routes and checks the open design: do {code}, with save:true for edits. Scripting pcbnew or editing .kicad_pcb files skips its DRC, ERC and parity checks.";
pub(super) const BODY: &str = r#"Batch JS reads and edits. Return objects. Throws roll back design edits. Only persisted:true means saved. Fix refusals in place. Never discard to retry. Add look:"R1" to see a read or edit.
Parts: return kelvin.find({ref:"R*"}). Move: kelvin.apply("item.move",{ids:["R1"],dx:mm(1)}). Board commands use nm, find and measure use mm.
Lay out: new board, return kelvin.build({parts,nets,board:{place:"auto",size_mm:[w,h]},finish:true}). Existing board: Kelvin places and routes for you, so do not type tracks and vias by hand. Place the critical parts with board.place_footprints, the rest with board.autoplace_offboard (parts parked off the outline) or board.autoplace_selected, then kelvin.apply("board.autoroute",{max_seconds:60,retry:true}) for every open connection (pairs: board.route_diff_pair), kelvin.board.pour({net:"GND",layers:["F.Cu","B.Cu"]}) and board.stitch_vias, and fix only what is left. Check with return kelvin.inspect({refill:true,layout:true}). Stop when the checks pass.
New part: return kelvin.lib.create({library:"Local",register:true,brief:true,name,pins:[{number,type,at_mm,size_mm}]}). SPICE: search "simulate"."#;

#[cfg(test)]
mod tests {
    use crate::do_tool::instructions;

    #[test]
    fn the_instructions_send_a_cold_agent_to_kelvin_for_layout_and_away_from_pcbnew() {
        for attached in [false, true] {
            let text = instructions(attached);
            for word in ["lays out, places, routes", "kelvin.build", "board.autoplace_offboard", "board.autoroute", "board.stitch_vias", "kelvin.board.pour", "do not type tracks", "kelvin.inspect", "pcbnew", ".kicad_pcb", "skips"] {
                assert!(text.contains(word), "the instructions (attached: {attached}) never say {word:?}: {text}");
            }
        }
        assert!(instructions(false).contains("deliver:{folder:\"fab\"}"));
    }

    #[test]
    fn the_instructions_fit_what_claude_code_passes_on() {
        for attached in [false, true] {
            let length = instructions(attached).chars().count();
            assert!(length <= 2_500, "the instructions are at most 2,500 characters: {length}");
        }
    }
}

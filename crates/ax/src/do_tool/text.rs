pub(super) const START_LOCAL: &str = "Kelvin places, routes, checks and delivers KiCad boards: call do {path:\".\",code}. Never script pcbnew or type tracks (that skips DRC and ERC): kelvin.apply(\"board.autoplace_offboard\",{}) and (\"board.autoroute\",{retry:true}) do the layout. New project: path:\"name.kicad_pro\",create:true. Settings: do {path,setup,save:true}. Fab files: save:true, deliver:{folder:\"fab\"}.";
pub(super) const START_ATTACHED: &str = "Kelvin places, routes and checks the open design: call do {code}. Never script pcbnew or type tracks (that skips DRC and ERC): kelvin.apply(\"board.autoplace_offboard\",{}) and (\"board.autoroute\",{retry:true}) do the layout. Add save:true for edits.";
pub(super) const BODY: &str = r#"Batch JS reads and edits. Return objects. Throws roll back design edits. Only persisted:true means saved. Fix refusals in place. Never discard to retry. Add look:"R1" to see a read or edit.
Parts: return kelvin.find({ref:"R*"}). Move: kelvin.apply("item.move",{ids:["R1"],dx:mm(1)}). Board commands use nm, find and measure use mm.
Lay out: new board, return kelvin.build({parts,nets,board:{place:"auto",size_mm:[w,h]},finish:true}). Existing board: place the critical parts with board.place_footprints, then board.autoroute (max_seconds:60), kelvin.board.pour({net:"GND",layers:["F.Cu","B.Cu"]}) and board.stitch_vias; board.autoplace_selected takes ids; pairs use board.route_diff_pair. Fix only what is left. Check with return kelvin.inspect({refill:true,layout:true}). Stop when the checks pass.
New part: return kelvin.lib.create({library:"Local",register:true,brief:true,name,pins:[{number,type,at_mm,size_mm}]}). SPICE: search "simulate"."#;

#[cfg(test)]
mod tests {
    use crate::do_tool::instructions;

    const CODEX_SHOWS: usize = 247;

    #[test]
    fn the_instructions_send_a_cold_agent_to_kelvin_for_layout_and_away_from_pcbnew() {
        for attached in [false, true] {
            let text = instructions(attached);
            let seen_by_codex: String = text.chars().take(CODEX_SHOWS).collect::<String>().to_lowercase();
            for word in ["places, routes", "never script pcbnew", "type tracks", "board.autoplace_offboard", "board.autoroute"] {
                assert!(seen_by_codex.contains(word), "Codex shows only the first {CODEX_SHOWS} characters of the instructions before a tool is loaded; they never say {word:?} (attached: {attached}): {seen_by_codex}");
            }
            for word in ["kelvin.build", "board.stitch_vias", "kelvin.board.pour", "kelvin.inspect"] {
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

use std::path::{Path, PathBuf};

pub const TOKEN_VAR: &str = "KELVIN_ATTACH_TOKEN";
pub const BRIEF: &str = "You work inside Kelvin on the design in front of the person. Name parts U1, pads U1.3, nets +3V3, layers F.Cu. In scripts write lengths with mm(). Kelvin places and routes: use board.autoplace_offboard, board.autoroute, board.stitch_vias and kelvin.inspect, and do not type tracks or vias by hand. Never script pcbnew or edit board files. The person reviews each change or the whole run. A proposal waits for their decision. Answer in two or three plain sentences.";
pub const MAX_LINE_BYTES: usize = 4 * 1024 * 1024;
pub const DEFAULT_PORT: u16 = 47913;

pub fn token_file(folder: &Path, port: u16) -> PathBuf {
    folder.join(format!("attach-{port}.token"))
}

pub fn tool_name(name: &str) -> String {
    name.replace('.', "_")
}

use std::process::{Command, ExitCode};

use kelvin_engine::kicad11::{SEXPR_BOARD_FILE_VERSION_11, SEXPR_SCHEMATIC_FILE_VERSION_11, SEXPR_SYMBOL_LIB_FILE_VERSION_11};

const MASTER: &str = "https://gitlab.com/kicad/code/kicad/-/raw/master/";

struct Format {
    name: &'static str,
    file: &'static str,
    define: &'static str,
    known: i64,
}

fn formats() -> [Format; 6] {
    let format = |name, file, define, known| Format { name, file, define, known };
    [
        format("board and footprint", "pcbnew/pcb_io/kicad_sexpr/pcb_io_kicad_sexpr.h", "#define SEXPR_BOARD_FILE_VERSION", i64::from(SEXPR_BOARD_FILE_VERSION_11)),
        format("schematic", "eeschema/sch_file_versions.h", "#define SEXPR_SCHEMATIC_FILE_VERSION", i64::from(SEXPR_SCHEMATIC_FILE_VERSION_11)),
        format("symbol library", "eeschema/sch_file_versions.h", "#define SEXPR_SYMBOL_LIB_FILE_VERSION", i64::from(SEXPR_SYMBOL_LIB_FILE_VERSION_11)),
        format("worksheet", "include/drawing_sheet/ds_file_versions.h", "#define SEXPR_WORKSHEET_FILE_VERSION", 20231118),
        format("design rules", "pcbnew/drc/drc_rule_parser.h", "#define DRC_RULE_FILE_VERSION", 20200610),
        format("project", "common/project/project_file.cpp", "const int projectFileSchemaVersion =", 4),
    ]
}

fn version_in(source: &str, define: &str) -> Option<i64> {
    source.lines().find_map(|line| {
        let rest = line.strip_prefix(define)?;
        if !rest.starts_with(|c: char| c.is_whitespace()) {
            return None;
        }
        rest.split_whitespace().next()?.trim_end_matches(';').parse().ok()
    })
}

fn download(file: &str) -> Result<String, String> {
    let output = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--location", "--max-time", "60"])
        .arg(format!("{MASTER}{file}"))
        .output()
        .map_err(|error| format!("curl did not start: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    String::from_utf8(output.stdout).map_err(|error| error.to_string())
}

pub fn run() -> ExitCode {
    let mut changed = false;
    for format in formats() {
        match download(format.file).and_then(|source| version_in(&source, format.define).ok_or_else(|| format!("no `{}` line in {}", format.define, format.file))) {
            Ok(master) if master == format.known => println!("{}: {master}, unchanged", format.name),
            Ok(master) => {
                println!("{}: KiCad master has {master}, Kelvin reads {}", format.name, format.known);
                changed = true;
            }
            Err(reason) => {
                println!("{}: could not read KiCad master: {reason}", format.name);
                changed = true;
            }
        }
    }
    if changed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

#[cfg(test)]
mod tests {
    use super::version_in;

    #[test]
    fn a_commented_out_older_version_is_not_the_current_one() {
        let header = "//#define SEXPR_BOARD_FILE_VERSION    20260206  // old\n#define SEXPR_BOARD_FILE_VERSION_HINT 1\n#define SEXPR_BOARD_FILE_VERSION      20261217  // new\n";
        assert_eq!(version_in(header, "#define SEXPR_BOARD_FILE_VERSION"), Some(20261217));
    }
}

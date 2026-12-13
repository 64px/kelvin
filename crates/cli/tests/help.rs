use std::path::Path;
use std::process::Command;

use serde_json::Value;

fn run(dir: &Path, args: &str, code: i32) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_kelvin")).current_dir(dir).args(args.split_whitespace()).output().unwrap();
    assert_eq!(output.status.code(), Some(code), "{args}: {output:?}");
    let (reply, other) = if code == 0 { (output.stdout, output.stderr) } else { (output.stderr, output.stdout) };
    assert!(other.is_empty(), "{args}: {other:?}");
    String::from_utf8(reply).unwrap()
}

#[test]
fn help_works_without_a_project_or_server() {
    let dir = std::env::temp_dir().join(format!("kelvin-help-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    assert!(run(&dir, "--help", 0).starts_with("Usage: kelvin [--version] [--help]"));
    for command in ["plugin", "mcp", "api", "render", "ax", "ax summary", "ax inspect", "ax find", "ax check", "ax review", "ax render", "ax diff", "ax setup"] {
        let text = run(&dir, &format!("{command} --help"), 0);
        assert!(text.contains(&format!("kelvin {command}")), "{text}");
    }
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn json_find_accepts_both_positions_and_distinguishes_bad_flags_from_missing_parts() {
    let dir = std::env::temp_dir().join(format!("kelvin-find-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let source = std::path::PathBuf::from(std::env::var_os("KELVIN_REF").unwrap()).join("kicad/demos/stickhub");
    for ext in ["kicad_pro", "kicad_pcb", "kicad_sch"] {
        let file = format!("StickHub.{ext}");
        std::fs::copy(source.join(&file), dir.join(file)).unwrap();
    }
    let json = |args, code| serde_json::from_str::<Value>(&run(&dir, args, code)).unwrap();
    let part = json("ax --json find --kind part --ref U1", 0);
    assert_eq!(part["parts"][0]["ref"], "U1");
    assert_eq!(part, json("ax find --kind part --ref U1 --json", 0));
    let flag = json("ax find --refr U1 --json", 2);
    assert_eq!(flag["error"], "bad_argument");
    assert!(flag["hint"].as_str().unwrap().starts_with("use --ref instead of --refr"));
    let missing = json("ax inspect U999 --json", 1);
    assert_eq!(missing["error"], "not_found");
    assert_eq!(missing["target"], "U999");
    std::fs::remove_dir_all(dir).unwrap();
}

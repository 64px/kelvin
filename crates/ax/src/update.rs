use std::path::Path;

use kelvin_engine::core::{Call, DocId, Engine};
use serde_json::{Map, Value};

use crate::cli::Outcome;

const USAGE: &str = "usage: kelvin pcb update BOARD [--dry-run] [--relink-footprints] [--no-replace-footprints] \
                     [--delete-extra-footprints] [--override-locks] [--no-update-fields] [--remove-extra-fields] \
                     [--transfer-groups]";

const FLAGS: [(&str, &str, bool); 8] = [
    ("--dry-run", "dry_run", true),
    ("--relink-footprints", "relink_footprints", true),
    ("--no-replace-footprints", "replace_footprints", false),
    ("--delete-extra-footprints", "delete_extra_footprints", true),
    ("--override-locks", "override_locks", true),
    ("--no-update-fields", "update_fields", false),
    ("--remove-extra-fields", "remove_extra_fields", true),
    ("--transfer-groups", "transfer_groups", true),
];

fn failure(code: i32, message: String) -> Outcome {
    Outcome { code, stderr: format!("{message}\n"), ..Outcome::default() }
}

pub fn run(args: &[String]) -> Outcome {
    let mut board = None;
    let mut options = Map::new();
    for arg in args {
        match FLAGS.iter().find(|(flag, _, _)| flag == arg) {
            Some(&(_, option, value)) => {
                options.insert(option.to_string(), Value::Bool(value));
            }
            None if arg.starts_with('-') || board.is_some() => return failure(1, format!("unknown argument {arg}\n{USAGE}")),
            None => board = Some(arg),
        }
    }
    let Some(board) = board else { return failure(1, USAGE.to_string()) };
    let dry_run = options.contains_key("dry_run");
    let _claim = match (!dry_run).then(|| crate::claim::take(Path::new(board))).transpose() {
        Ok(claim) => claim,
        Err(message) => return failure(1, message),
    };
    let mut engine = match Engine::open(Path::new(board)) {
        Ok(engine) => engine,
        Err(error) => return failure(3, format!("{board}: {error}")),
    };
    let call = Call { command: "board.update_from_schematic".to_string(), args: Value::Object(options) };
    let applied = match engine.apply_batch(&[call]) {
        Ok(applied) => applied,
        Err(error) => return failure(1, error.error.to_string()),
    };
    let mut stdout = String::new();
    let mut errors = false;
    for row in applied.output[0]["report"].as_array().into_iter().flatten() {
        let severity = row["severity"].as_str().unwrap_or_default();
        errors |= severity == "error";
        match row["message"].as_str().unwrap_or_default() {
            "" => stdout.push('\n'),
            message => stdout.push_str(&format!("{severity}: {message}\n")),
        }
    }
    if !dry_run && engine.modified().contains(&DocId::Board) {
        match engine.save() {
            Ok(written) => written.iter().for_each(|path| stdout.push_str(&format!("Saved {}\n", path.display()))),
            Err(error) => return Outcome { code: 1, stdout, stderr: format!("{error}\n"), ..Outcome::default() },
        }
    }
    Outcome { code: i32::from(errors), stdout, ..Outcome::default() }
}

#[cfg(test)]
mod tests {
    #[test]
    fn update_given_a_project_file_writes_the_board_and_leaves_the_project_file() {
        let project = crate::ax::tests::copied("pic_programmer", "update-project", |board| board.replacen("(property \"Value\" \"", "(property \"Value\" \"999-", 1));
        let before = std::fs::read(&project).unwrap();
        let outcome = super::run(&[project.to_str().unwrap().to_string()]);
        let board = project.with_extension("kicad_pcb");
        assert!(outcome.stdout.contains(&format!("Saved {}", board.display())), "{}{}", outcome.stdout, outcome.stderr);
        assert!(!std::fs::read_to_string(&board).unwrap().contains("\"999-"), "the board took the value of the schematic");
        assert!(std::fs::read(&project).unwrap() == before, "the project file is not touched");
        std::fs::remove_dir_all(project.parent().unwrap()).unwrap();
    }
}

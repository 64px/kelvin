use std::io::Write;
use std::path::Path;

use kelvin_engine::core::Engine;
use kelvin_plugins::Failure;
use serde_json::{Value, json};

pub const NAME: &str = "board.export_specctra_dsn";

pub fn names_file(command: &str, args: &Value) -> bool {
    command == NAME && args["path"].is_string()
}

pub fn write(engine: &Engine, args: &Value, answer: &Value) -> Result<Value, Failure> {
    let path = args["path"].as_str().unwrap_or_default();
    let refused = |cause: String, hint: &str| Failure::new("export refused", NAME, cause, hint);
    if !Path::new(path).extension().is_some_and(|extension| extension.eq_ignore_ascii_case("dsn")) {
        return Err(refused(format!("{path} does not end in .dsn"), "name a .dsn file inside the project folder"));
    }
    let full = kelvin_plugins::inside(engine, NAME, path)?;
    let failed = |error: std::io::Error| refused(format!("{} was not written: {error}", full.display()), "an existing file is never replaced; name a new one");
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    let mut file = std::fs::File::create_new(&full).map_err(failed)?;
    if let Err(error) = file.write_all(answer["text"].as_str().unwrap_or_default().as_bytes()) {
        drop(file);
        std::fs::remove_file(&full).map_err(failed)?;
        return Err(failed(error));
    }
    Ok(json!({ "path": full, "errors": answer["errors"] }))
}

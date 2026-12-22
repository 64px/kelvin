use std::path::{Path, PathBuf};

use kelvin_engine::xray::{Setup, ThermalOptions, analyze, guess_setup};

use crate::cli::Outcome;

pub const USAGE: &str = "usage: kelvin pcb xray BOARD.kicad_pcb [options]

Shows voltage lost in the copper, crowded copper and how warm the board gets.

  --setup FILE.json    supplies, loads, series parts and copper values; without it they are guessed from the board
  --save-setup FILE    write the values used to FILE, to edit and pass back with --setup
  --no-heat            leave out how warm the copper gets (faster)
  --json               the full result as JSON
  --mesh               with --json, include the triangles, voltages and current per layer";

#[derive(Debug, Default)]
struct Request {
    board: Option<PathBuf>,
    setup: Option<PathBuf>,
    save: Option<PathBuf>,
    no_heat: bool,
    json: bool,
    mesh: bool,
}

fn parse(args: &[String]) -> Result<Option<Request>, String> {
    let mut request = Request::default();
    let mut words = args.iter();
    while let Some(word) = words.next() {
        let mut value = || words.next().map(PathBuf::from).ok_or_else(|| format!("{word} needs a file\n{USAGE}"));
        match word.as_str() {
            "-h" | "--help" => return Ok(None),
            "--setup" => request.setup = Some(value()?),
            "--save-setup" => request.save = Some(value()?),
            "--no-heat" => request.no_heat = true,
            "--json" => request.json = true,
            "--mesh" => request.mesh = true,
            flag if flag.starts_with('-') => return Err(format!("unknown option {flag}\n{USAGE}")),
            board if request.board.is_none() => request.board = Some(PathBuf::from(board)),
            extra => return Err(format!("one board at a time, not also {extra}\n{USAGE}")),
        }
    }
    if request.board.is_none() {
        return Err(USAGE.to_string());
    }
    Ok(Some(request))
}

fn execute(request: &Request) -> Result<Outcome, String> {
    let path = request.board.as_ref().expect("parse checked the board");
    let read = |path: &Path| std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()));
    let board = kelvin_engine::pcb::parse_board(&read(path)?).map_err(|error| format!("{}: {error}", path.display()))?;
    let setup: Setup = match &request.setup {
        Some(file) => serde_json::from_str(&read(file)?).map_err(|error| format!("{}: {error}", file.display()))?,
        None => guess_setup(&board),
    };
    if let Some(file) = &request.save {
        let text = serde_json::to_string_pretty(&setup).map_err(|error| error.to_string())?;
        std::fs::write(file, format!("{text}\n")).map_err(|error| format!("{}: {error}", file.display()))?;
    }
    let heat = (!request.no_heat).then(ThermalOptions::default);
    let report = analyze(&board, &setup, heat.as_ref()).map_err(|error| error.to_string())?;
    let stdout = if request.json {
        let mut value = serde_json::to_value(&report).map_err(|error| error.to_string())?;
        value["setup"] = serde_json::to_value(&setup).map_err(|error| error.to_string())?;
        if request.mesh {
            value["layers"] = serde_json::to_value(&report.dc.layers).map_err(|error| error.to_string())?;
        }
        format!("{value:#}\n")
    } else {
        report.text()
    };
    Ok(Outcome { stdout, ..Outcome::default() })
}

pub(crate) fn answer(board: PathBuf, setup: Option<PathBuf>, heat: bool, json: bool) -> Result<String, String> {
    execute(&Request { board: Some(board), setup, save: None, no_heat: !heat, json, mesh: false }).map(|outcome| outcome.stdout)
}

pub fn run(args: &[String]) -> Outcome {
    let failed = |message: String| Outcome { code: 2, stderr: format!("{message}\n"), ..Outcome::default() };
    match parse(args) {
        Ok(None) => Outcome { stdout: format!("{USAGE}\n"), ..Outcome::default() },
        Ok(Some(request)) => execute(&request).unwrap_or_else(failed),
        Err(message) => failed(message),
    }
}

use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

use kelvin_engine::fab::bundle;

use kelvin_engine::core::{DocId, Engine};
use kelvin_engine::fab::canvas::Canvas;
use kelvin_engine::gerber::{Bounds, ExcellonDefaults, FileFunction, GerberImage, Hole, HoleShape, JobFile, Shape, Viewport, IU_PER_MM, OUTDATED_JOB_FILE, is_excellon, is_rs274, read_excellon, read_gerber, read_job_file};
use kelvin_engine::pcb::board::Board;
use kelvin_engine::pcb::layer::{B_SILKS, F_SILKS, Lset, PcbLayerId};
use kelvin_engine::pcb::pad::PadAttrib;
use kelvin_engine::pcb::track::BoardTrack;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::Failure;
use crate::outputs::{self, Outputs, Reach};

const OP: &str = "kelvin.fab.check";
const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
const SHOWN_PICTURES: usize = 4;
const OUTLINE_TOLERANCE_MM: f64 = 0.01;
const GERBER_EXTENSIONS: [&str; 11] = ["gbr", "gtl", "gbl", "gts", "gbs", "gto", "gbo", "gtp", "gbp", "gm1", "gko"];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct FabCheckArgs {
    #[serde(default)]
    folder: String,
    #[serde(default)]
    pub(crate) picture: bool,
    #[serde(default)]
    files: Vec<String>,
}

struct ReadFile {
    name: String,
    kind: &'static str,
    bytes: u64,
    skipped: bool,
    image: Option<GerberImage>,
    messages: Vec<String>,
    job_files: Option<usize>,
}

fn extension(name: &str) -> String {
    name.rsplit_once('.').map_or_else(String::new, |(_, ext)| ext.to_ascii_lowercase())
}

fn classify_by_extension(name: &str) -> &'static str {
    let ext = extension(name);
    if ext == "gbrjob" {
        "job"
    } else if ["drl", "exc", "xln"].contains(&ext.as_str()) {
        "excellon"
    } else if GERBER_EXTENSIONS.contains(&ext.as_str()) {
        "gerber"
    } else {
        "other"
    }
}

fn classify(name: &str, bytes: &[u8]) -> &'static str {
    let by_extension = classify_by_extension(name);
    if by_extension != "other" {
        return by_extension;
    }
    if is_excellon(bytes) {
        "excellon"
    } else if bytes[..bytes.len().min(8192)].windows(3).any(|window| window == b"%FS") || is_rs274(bytes) {
        "gerber"
    } else {
        "other"
    }
}

fn round5(value: f64) -> f64 {
    (value * 100_000.0).round() / 100_000.0
}

fn drawn_extent(image: &GerberImage) -> Bounds {
    let mut bounds = Bounds::empty();
    for geo in image.items.iter().filter_map(|item| image.prepare(item)) {
        bounds.include(&geo.extent());
    }
    bounds
}

fn bbox_mm(image: &GerberImage) -> Option<[f64; 4]> {
    let bounds = drawn_extent(image);
    (!bounds.is_empty()).then(|| [round5(bounds.min_x / IU_PER_MM), round5(bounds.min_y / IU_PER_MM), round5(bounds.max_x / IU_PER_MM), round5(bounds.max_y / IU_PER_MM)])
}

fn file_function<'a>(image: &'a GerberImage, kind: &str) -> Option<&'a FileFunction> {
    if kind == "excellon" {
        image.drill_comment_function.as_ref().or(image.file_function.as_ref())
    } else {
        image.file_function.as_ref()
    }
}

fn hole_diameter(hole: &Hole) -> i32 {
    match hole.shape {
        HoleShape::Round { diameter, .. } => diameter,
        HoleShape::Slot { width, .. } | HoleShape::Arc { width, .. } => width,
    }
}

fn file_entry(read: &ReadFile) -> Value {
    let mut entry = json!({
        "file": read.name, "kind": read.kind, "bytes": read.bytes,
        "function": null, "units": null, "bbox_mm": null,
        "flashes": 0, "draws": 0, "regions": 0, "apertures": 0,
        "problems": read.messages.iter().take(3).collect::<Vec<_>>(),
    });
    if read.skipped {
        entry["skipped"] = json!(true);
        return entry;
    }
    if let Some(image) = &read.image {
        let (mut flashes, mut draws, mut regions) = (0, 0, 0);
        for item in &image.items {
            match item.shape {
                Shape::Flash { .. } => flashes += 1,
                Shape::Line { .. } | Shape::Arc { .. } => draws += 1,
                Shape::Region { .. } => regions += 1,
            }
        }
        entry["function"] = file_function(image, read.kind).map_or(Value::Null, |function| json!(function.identity()));
        entry["units"] = json!(if image.metric { "mm" } else { "inch" });
        entry["bbox_mm"] = json!(bbox_mm(image));
        entry["flashes"] = json!(flashes);
        entry["draws"] = json!(draws);
        entry["regions"] = json!(regions);
        entry["apertures"] = json!(image.apertures.values().filter(|aperture| aperture.defined || aperture.in_use).count());
        if read.kind == "excellon" {
            let holes = image.holes();
            let mut grouped: BTreeMap<(i32, Option<bool>), usize> = BTreeMap::new();
            for hole in &holes {
                *grouped.entry((hole_diameter(hole), hole.plated)).or_default() += 1;
            }
            entry["holes"] = json!(grouped
                .iter()
                .map(|(&(diameter, plated), count)| json!({ "diameter_mm": round5(diameter as f64 / IU_PER_MM), "count": count, "plated": plated }))
                .collect::<Vec<_>>());
            entry["total"] = json!(holes.len());
        }
    }
    if let Some(count) = read.job_files {
        entry["job_files"] = json!(count);
    }
    entry
}

fn problem(check: &str, detail: String, fix: String) -> Value {
    json!({ "check": check, "detail": detail, "fix": fix })
}

fn copper_stack(board: &Board) -> Vec<PcbLayerId> {
    board.enabled_layers.and(Lset::all_cu()).cu_stack()
}

fn copper_layer_of(board: &Board, function: &FileFunction) -> Option<PcbLayerId> {
    if !function.is_copper() {
        return None;
    }
    copper_stack(board).into_iter().enumerate().find_map(|(index, layer)| {
        let wanted = format!("L{}", index + 1);
        (function.layer_id().eq_ignore_ascii_case(&wanted) || function.layer_id() == layer.standard_name() || function.layer_id().eq_ignore_ascii_case(&layer.name())).then_some(layer)
    })
}

fn silk_layer_of(function: &FileFunction) -> Option<PcbLayerId> {
    if !function.file_type().eq_ignore_ascii_case("Legend") {
        return None;
    }
    let side = function.brd_layer_side();
    if side.eq_ignore_ascii_case("Top") || side.starts_with("F.") {
        Some(F_SILKS)
    } else if side.eq_ignore_ascii_case("Bot") || side.eq_ignore_ascii_case("Bottom") || side.starts_with("B.") {
        Some(B_SILKS)
    } else {
        None
    }
}

fn board_has_items(board: &Board, layer: PcbLayerId) -> bool {
    board.tracks.iter().any(|track| match track {
        BoardTrack::Track(segment) => segment.layer == layer,
        BoardTrack::Via(via) => via.is_on_layer(layer, board),
    }) || board.zones.iter().any(|zone| zone.layers.contains(layer)) || board.footprints.iter().any(|footprint| {
        footprint.pads.iter().any(|pad| pad.is_on_layer(layer))
            || footprint.drawings.iter().any(|drawing| drawing.layer() == layer)
            || footprint.fields.iter().any(|field| field.text.layer == layer)
    }) || (!layer.is_copper() && board.drawings.iter().any(|drawing| drawing.layer() == layer))
}

fn board_drills(board: &Board) -> (usize, usize) {
    let (mut plated, mut nonplated) = (0, 0);
    for footprint in &board.footprints {
        for pad in &footprint.pads {
            if pad.padstack.drill.size.x > 0 {
                if pad.attribute == PadAttrib::Npth {
                    nonplated += 1;
                } else {
                    plated += 1;
                }
            }
        }
    }
    for track in board.tracks.iter() {
        if let BoardTrack::Via(via) = track
            && via.padstack.drill.size.x > 0
        {
            plated += 1;
        }
    }
    (plated, nonplated)
}

fn is_npth(read: &ReadFile) -> bool {
    if read.name.to_ascii_uppercase().contains("NPTH") {
        return true;
    }
    read.image.as_ref().and_then(|image| image.drill_plating()) == Some(false)
}

fn outline_file(reads: &[ReadFile]) -> Option<&ReadFile> {
    let profile = |read: &&ReadFile| read.image.as_ref().and_then(|image| file_function(image, read.kind)).is_some_and(|function| function.file_type().eq_ignore_ascii_case("Profile"));
    reads.iter().find(profile).or_else(|| reads.iter().find(|read| read.kind == "gerber" && read.name.contains("Edge_Cuts")))
}

fn outline_differs(file_box: [f64; 4], board_box: [f64; 4]) -> bool {
    file_box.iter().zip(&board_box).any(|(file, board)| (file - board).abs() > OUTLINE_TOLERANCE_MM)
}

fn render_gray(image: &GerberImage) -> Option<(u32, u32, Vec<u8>)> {
    let bounds = drawn_extent(image);
    if bounds.is_empty() {
        return None;
    }
    let span = (bounds.max_x - bounds.min_x).max(bounds.max_y - bounds.min_y);
    let pitch = (span / 998.0).max(1.0);
    Some(image.scene_no_thinner_than(1.5 * pitch).render(&Viewport::covering(&bounds, pitch)).to_gray(1))
}

fn file_png(width: u32, height: u32, gray: &[u8]) -> Option<Vec<u8>> {
    let mut canvas = Canvas::new(width, height, [255, 255, 255]);
    canvas.paint(0, 0, width, gray, [0, 0, 0], 1.0);
    canvas.png().ok()
}

fn stacked_pictures(bands: &[(String, u32, u32, Vec<u8>)]) -> Option<Vec<u8>> {
    if bands.is_empty() {
        return None;
    }
    let (heading, gap) = (36_i64, 12_i64);
    let width = bands.iter().map(|(_, w, _, _)| *w).max()?;
    let height = bands.iter().map(|(_, _, h, _)| i64::from(*h) + heading + gap).sum::<i64>() - gap;
    let mut canvas = Canvas::new(width, height.max(1) as u32, [255, 255, 255]);
    let mut top = 0_i64;
    for (name, w, h, gray) in bands {
        canvas.text(16.0, (top + heading / 2) as f64, 20.0, [0, 0, 0], name);
        canvas.paint(0, top + heading, *w, gray, [0, 0, 0], 1.0);
        top += heading + i64::from(*h) + gap;
    }
    canvas.png().ok()
}

pub(crate) fn fab_check(engine: &Engine, reach: &Reach, written: &mut Outputs, args: FabCheckArgs) -> Result<Value, Failure> {
    let folder_arg = if args.folder.is_empty() { "fab".to_string() } else { args.folder.clone() };
    let refuse = |cause: String| Failure::new("the fab package cannot be read", OP, cause, "pass a folder inside the project, such as \"fab\"");
    let folder = outputs::inside(engine, OP, &folder_arg)?;
    let Some((board_path, shared)) = engine.design().board.as_ref() else {
        return Err(Failure::new("no board", OP, "the open design has no board to compare the package with", "open a .kicad_pcb"));
    };
    let board: &Board = shared;
    let listed = |dir: &Path, prefix: &str| -> Result<Vec<String>, Failure> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(dir).map_err(|error| refuse(format!("{}: {error}", dir.display())))? {
            let entry = entry.map_err(|error| refuse(error.to_string()))?;
            if !entry.path().is_dir() {
                names.push(format!("{prefix}{}", entry.file_name().to_string_lossy()));
            }
        }
        Ok(names)
    };
    let mut names = listed(&folder, "")?;
    let house = folder.join("gerbers");
    let archives: Vec<_> = names.iter().filter(|name| extension(name) == "zip").cloned().collect();
    let reports: Vec<_> = names.iter().filter(|name| name.ends_with("-report.json")).cloned().collect();
    let packaged = house.is_dir() || !archives.is_empty() || !reports.is_empty();
    if house.is_dir() {
        outputs::confined(engine, OP, &house)?;
        names.extend(listed(&house, "gerbers/")?);
    }
    names.sort();
    let mut hashes = serde_json::Map::new();
    let mut report = Value::Null;
    let mut reads: Vec<ReadFile> = Vec::new();
    for name in &names {
        let path = folder.join(name);
        outputs::confined(engine, OP, &path)?;
        if extension(name) == "zip" {
            continue;
        }
        if reports.contains(name) {
            if reports.len() == 1 {
                let mut bytes = Vec::new();
                if std::fs::File::open(&path).and_then(|file| file.take(4 * 1024 * 1024 + 1).read_to_end(&mut bytes)).is_ok() && bytes.len() <= 4 * 1024 * 1024 {
                    report = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
                }
            }
            continue;
        }
        let bytes_len = std::fs::metadata(&path).map_or(0, |data| data.len());
        if bytes_len > MAX_FILE_BYTES {
            reads.push(ReadFile { name: name.clone(), kind: classify_by_extension(name), bytes: bytes_len, skipped: true, image: None, messages: Vec::new(), job_files: None });
            continue;
        }
        let mut bytes = Vec::new();
        std::fs::File::open(&path).and_then(|file| file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes)).map_err(|error| refuse(format!("{}: {error}", path.display())))?;
        if bytes.len() as u64 > MAX_FILE_BYTES {
            return Err(refuse(format!("{name} grew beyond the file limit")));
        }
        if let Some(member) = name.strip_prefix("gerbers/") {
            hashes.insert(member.to_string(), json!(bundle::digest(&bytes)));
        }
        let kind = classify(name, &bytes);
        let (image, messages, job_files) = match kind {
            "gerber" => {
                let image = read_gerber(&bytes);
                let messages = image.messages.clone();
                (Some(image), messages, None)
            }
            "excellon" => {
                let image = read_excellon(&bytes, ExcellonDefaults::default());
                let messages = image.messages.clone();
                (Some(image), messages, None)
            }
            "job" => match read_job_file(&String::from_utf8_lossy(&bytes)) {
                JobFile::Files(paths) => (None, Vec::new(), Some(paths.len())),
                JobFile::Outdated => (None, vec![OUTDATED_JOB_FILE.to_string()], None),
                JobFile::Unreadable => (None, vec!["the job file cannot be read".to_string()], None),
            },
            _ => (None, Vec::new(), None),
        };
        reads.push(ReadFile { name: name.clone(), kind, bytes: bytes_len, skipped: false, image, messages, job_files });
    }
    let fix_fab = format!("run kelvin.fab({{folder: {folder_arg:?}}}) again");
    let mut problems: Vec<Value> = Vec::new();
    let any_gerber = reads.iter().any(|read| read.kind == "gerber");
    if !any_gerber {
        problems.push(problem("no_fab_files", format!("{folder_arg} holds no Gerber file"), fix_fab.clone()));
    }
    if engine.modified().contains(&DocId::Board) {
        problems.push(problem("unsaved_design", "the open board has unsaved changes; the package was compared with the design in memory".to_string(), "save the design, then run the fab export again".to_string()));
    }
    if any_gerber {
        for layer in copper_stack(board) {
            let found = reads.iter().filter(|read| read.kind == "gerber").filter(|read| {
                read.image.as_ref().and_then(|image| image.file_function.as_ref()).is_some_and(|function| copper_layer_of(board, function) == Some(layer))
            }).count();
            if found > 1 {
                problems.push(problem("copper_layer_duplicate", format!("{found} Gerbers hold copper layer {}", layer.standard_name()), fix_fab.clone()));
            } else if found == 0 {
                problems.push(problem("copper_layer_missing", format!("no Gerber holds copper layer {}", layer.standard_name()), fix_fab.clone()));
            }
        }
        if let Some(outline) = engine.ax().outline()
            && let Some(read) = outline_file(&reads)
            && let Some(file_box) = read.image.as_ref().and_then(bbox_mm)
        {
            let board_box = [
                kelvin_engine::ax::mm(i64::from(outline.left())),
                kelvin_engine::ax::mm(i64::from(outline.top())),
                kelvin_engine::ax::mm(i64::from(outline.right())),
                kelvin_engine::ax::mm(i64::from(outline.bottom())),
            ];
            if outline_differs(file_box, board_box) {
                problems.push(problem("outline_differs", format!("{} spans {file_box:?} mm, the board outline is {board_box:?} mm (more than {OUTLINE_TOLERANCE_MM} mm apart)", read.name), fix_fab.clone()));
            }
        }
        let (board_plated, board_nonplated) = board_drills(board);
        let drills: Vec<&ReadFile> = reads.iter().filter(|read| read.kind == "excellon" && !read.skipped).collect();
        let hole_count = |read: &ReadFile| read.image.as_ref().map_or(0, |image| image.holes().len());
        if drills.iter().any(|read| is_npth(read)) {
            let file_plated: usize = drills.iter().filter(|read| !is_npth(read)).map(|read| hole_count(read)).sum();
            let file_nonplated: usize = drills.iter().filter(|read| is_npth(read)).map(|read| hole_count(read)).sum();
            if file_plated != board_plated {
                problems.push(problem("drill_count_differs", format!("the drill files hold {file_plated} plated holes, the board has {board_plated}"), fix_fab.clone()));
            }
            if file_nonplated != board_nonplated {
                problems.push(problem("drill_count_differs", format!("the drill files hold {file_nonplated} non-plated holes, the board has {board_nonplated}"), fix_fab.clone()));
            }
        } else {
            let file_total: usize = drills.iter().map(|read| hole_count(read)).sum();
            if file_total != board_plated + board_nonplated {
                problems.push(problem("drill_count_differs", format!("the drill files hold {file_total} holes, the board has {} ({} plated and {board_nonplated} non-plated)", board_plated + board_nonplated, board_plated), fix_fab.clone()));
            }
        }
        for read in &reads {
            let Some(image) = &read.image else { continue };
            let Some(function) = file_function(image, read.kind) else { continue };
            let layer = copper_layer_of(board, function).or_else(|| silk_layer_of(function));
            if image.items.is_empty()
                && let Some(layer) = layer
                && board_has_items(board, layer)
            {
                problems.push(problem("layer_empty", format!("{} holds nothing, but the board has items on {}", read.name, layer.standard_name()), fix_fab.clone()));
            }
        }
        for read in &reads {
            let items = read.image.as_ref().map_or(0, |image| image.items.len());
            let unreadable = !read.messages.is_empty() && items == 0 && (read.image.is_some() || read.kind == "job");
            if unreadable {
                problems.push(problem("file_unreadable", format!("{} cannot be read: {}", read.name, read.messages[0]), format!("check {} in a text editor, then run the fab export again", read.name)));
            }
        }
    }
    let mut folder_status = if problems.is_empty() { "passed" } else { "failed" };
    let mut zip_status = "unchecked";
    let mut board_status = "unchecked";
    if packaged {
        let sources = [board_path.clone(), board_path.with_extension("kicad_pro"), board_path.with_extension("kicad_dru")];
        for source in &sources {
            outputs::confined(engine, OP, source)?;
        }
        let current = !engine.modified().contains(&DocId::Board)
            && !engine.disk_changes().iter().any(|path| sources.contains(path))
            && report["board"].as_str() == board_path.file_name().and_then(|name| name.to_str())
            && bundle::revision(board_path).is_ok_and(|revision| revision == report["revision_blake3"]);
        if !current || !report["files_blake3"].is_object() {
            problems.push(problem("revision_unchecked", "The export report is missing or does not match the saved board and settings".into(), fix_fab.clone()));
            if folder_status == "passed" {
                folder_status = "unchecked";
            }
        } else {
            board_status = match report["board_preflight"].as_str() {
                Some("passed") => "passed",
                Some("failed") => "failed",
                _ => "unchecked",
            };
            if report["files_blake3"] != Value::Object(hashes) || reads.iter().any(|read| read.skipped && read.name.starts_with("gerbers/")) {
                folder_status = "failed";
                problems.push(problem("folder_differs", "The Gerber folder differs from the export".into(), fix_fab.clone()));
            }
            match (archives.as_slice(), report["zip_blake3"].as_str()) {
                ([name], Some(hash)) if report["zip"].as_str() == Some(name.as_str()) => {
                    match bundle::verify_zip(board, &folder.join(name), &report["files_blake3"], hash) {
                        Ok(()) => zip_status = "passed",
                        Err(error) => {
                            zip_status = "failed";
                            problems.push(problem("zip_differs", error.to_string(), fix_fab.clone()));
                        }
                    }
                }
                _ => problems.push(problem("zip_unchecked", "Expected one ZIP matching the export report".into(), fix_fab.clone())),
            }
        }
    }
    let mut reply = json!({
        "board_preflight": board_status,
        "folder_check": folder_status,
        "zip_check": zip_status,
        "folder": folder_arg,
        "ok": problems.is_empty(),
        "problems": problems,
        "files": reads.iter().map(file_entry).collect::<Vec<_>>(),
    });
    if args.picture {
        let mut paths: Vec<String> = Vec::new();
        let mut bands: Vec<(String, u32, u32, Vec<u8>)> = Vec::new();
        for read in &reads {
            let file_name = read.name.rsplit('/').next().unwrap_or(&read.name);
            if !matches!(read.kind, "gerber" | "excellon") || !args.files.is_empty() && !args.files.iter().any(|wanted| *wanted == read.name || wanted == file_name) {
                continue;
            }
            let Some(image) = &read.image else { continue };
            let Some((width, height, gray)) = render_gray(image) else { continue };
            let rel = format!("{folder_arg}/check/{file_name}.png");
            if reach.dry {
                paths.push(rel);
                continue;
            }
            let Some(png) = file_png(width, height, &gray) else { continue };
            let target = outputs::target(engine, OP, &rel, "png")?;
            written.write(OP, &target, &png)?;
            paths.push(rel);
            if bands.len() < SHOWN_PICTURES {
                bands.push((read.name.clone(), width, height, gray));
            }
        }
        if reach.dry {
            reply["would_write"] = json!(paths);
        } else {
            reply["pictures"] = json!(paths);
            reply["pictures_shown"] = json!(bands.len());
            if let Some(stacked) = stacked_pictures(&bands) {
                written.picture = Some(stacked);
                written.asked_to_show = true;
            }
        }
    }
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use kelvin_engine::core::Engine;
    use serde_json::json;

    use crate::Mode;
    use crate::tests::{error, go, value};

    use super::*;

    const DRILLED: &str = r#"(kicad_pcb
	(version 20260206)
	(generator "pcbnew")
	(generator_version "10.0")
	(general (thickness 1.6))
	(paper "A4")
	(layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user))
	(net 0 "")
	(net 1 "A")
	(gr_rect (start 100 100) (end 140 130) (stroke (width 0.1) (type default)) (fill no) (layer "Edge.Cuts") (uuid "11111111-1111-1111-1111-111111111111"))
	(segment (start 107.46 110) (end 120 115) (width 0.25) (layer "F.Cu") (net 1) (uuid "22222222-2222-2222-2222-222222222222"))
	(via (at 120 115) (size 0.6) (drill 0.3) (layers "F.Cu" "B.Cu") (net 1) (uuid "33333333-3333-3333-3333-3333-333333333333"))
	(footprint "R" (layer "F.Cu") (uuid "44444444-4444-4444-4444-444444444444") (at 110 110)
		(property "Reference" "R1" (at 0 0 0) (layer "F.SilkS") (uuid "55555555-5555-5555-5555-555555555555") (effects (font (size 1 1))))
		(property "Value" "10k" (at 0 1 0) (layer "F.Fab") (uuid "66666666-6666-6666-6666-666666666666") (effects (font (size 1 1))))
		(pad "1" thru_hole circle (at -2.54 0) (size 1.8 1.8) (drill 0.8) (layers "F.Cu" "B.Cu") (net 1 "A") (uuid "77777777-7777-7777-7777-777777777777"))
		(pad "2" thru_hole circle (at 2.54 0) (size 1.8 1.8) (drill 0.8) (layers "F.Cu" "B.Cu") (net 1 "A") (uuid "88888888-8888-8888-8888-888888888888"))
	)
)
"#;

    fn seeded(name: &str) -> Engine {
        let file = crate::testing::scratch(name).join("t.kicad_pcb");
        std::fs::write(&file, DRILLED).unwrap();
        Engine::open(&file).unwrap()
    }

    fn packaged(name: &str) -> (Engine, std::path::PathBuf) {
        let mut engine = seeded(name);
        let dir = engine.design().dir.clone();
        value(go(&mut engine, "return kelvin.fab({folder: 'fab', drc: false, refill: false})", Mode::Apply));
        (engine, dir)
    }

    fn checks(reply: &Value) -> Vec<String> {
        reply["problems"].as_array().expect("problems").iter().map(|one| one["check"].as_str().expect("a check name").to_string()).collect()
    }

    #[test]
    fn a_package_that_matches_its_board_checks_clean_with_the_counts_of_the_files() {
        let (mut engine, _dir) = packaged("fab-check-clean");
        let reply = value(go(&mut engine, "return kelvin.fab.check({folder: 'fab'})", Mode::Apply));
        assert_eq!(reply["ok"], json!(true), "{reply:#}");
        assert_eq!(reply["problems"], json!([]), "{reply:#}");
        let files = reply["files"].as_array().expect("files");
        let mut copper: Vec<&str> = files.iter().filter_map(|one| one["function"].as_str()).filter(|name| name.starts_with("Copper")).collect();
        copper.sort();
        assert_eq!(copper, ["Copper,L1,Top", "Copper,L2,Bot"], "{reply:#}");
        let holes: usize = files.iter().filter(|one| one["kind"] == "excellon").map(|one| one["total"].as_u64().unwrap_or(0) as usize).sum();
        assert_eq!(holes, 3, "{reply:#}");
        let outline = files.iter().find(|one| one["function"].as_str().is_some_and(|name| name.starts_with("Profile"))).expect("the outline file");
        let bbox = outline["bbox_mm"].as_array().expect("a bbox");
        let span = [bbox[2].as_f64().unwrap() - bbox[0].as_f64().unwrap(), bbox[3].as_f64().unwrap() - bbox[1].as_f64().unwrap()];
        assert!((span[0] - 40.0).abs() < 0.11 && (span[1] - 30.0).abs() < 0.11, "{outline:#}");
        let picture = value(go(&mut engine, "return kelvin.fab.check({folder: 'fab', picture: true}).pictures", Mode::Apply));
        let shown = picture.as_array().expect("picture paths");
        assert!(!shown.is_empty() && shown.iter().all(|path| path.as_str().is_some_and(|name| name.ends_with(".png"))), "{picture:#}");
        for path in shown {
            let file = engine.design().dir.join(path.as_str().expect("a path"));
            assert!(file.is_file(), "{}", file.display());
        }
    }

    fn shifted(text: &str, by: i64) -> String {
        let mut out = String::with_capacity(text.len());
        for line in text.lines() {
            if line.starts_with('%') || line.starts_with("G04") {
                out.push_str(line);
                out.push('\n');
                continue;
            }
            let chars: Vec<char> = line.chars().collect();
            let mut index = 0;
            while index < chars.len() {
                let ch = chars[index];
                out.push(ch);
                index += 1;
                if (ch == 'X' || ch == 'Y') && index < chars.len() && (chars[index] == '-' || chars[index].is_ascii_digit()) {
                    let start = index;
                    if chars[index] == '-' {
                        index += 1;
                    }
                    while index < chars.len() && chars[index].is_ascii_digit() {
                        index += 1;
                    }
                    let number: i64 = chars[start..index].iter().collect::<String>().parse().unwrap();
                    out.push_str(&(number + by).to_string());
                }
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn a_deleted_copper_layer_and_a_moved_outline_are_each_one_named_problem() {
        let (mut engine, dir) = packaged("fab-check-moved");
        let fab = dir.join("fab");
        let names: Vec<String> = std::fs::read_dir(&fab).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
        let back = names.iter().find(|name| name.contains("B_Cu")).unwrap_or_else(|| panic!("no B.Cu gerber in {names:?}")).clone();
        std::fs::remove_file(fab.join(&back)).unwrap();
        let edge = names.iter().find(|name| name.contains("Edge")).expect("the outline gerber").clone();
        let text = std::fs::read_to_string(fab.join(&edge)).unwrap();
        std::fs::write(fab.join(&edge), shifted(&text, 50_000)).unwrap();
        let reply = value(go(&mut engine, "return kelvin.fab.check({folder: 'fab'})", Mode::Apply));
        assert_eq!(reply["ok"], json!(false), "{reply:#}");
        assert_eq!(checks(&reply), ["copper_layer_missing", "outline_differs"], "{reply:#}");
    }

    #[test]
    fn a_fab_house_package_is_read_from_its_gerbers_folder() {
        let mut engine = seeded("fab-check-house");
        value(go(&mut engine, "return kelvin.fab({folder: 'fab', house: 'jlcpcb', drc: false, refill: false})", Mode::Apply));
        let reply = value(go(&mut engine, "return kelvin.fab.check({folder: 'fab'})", Mode::Apply));
        assert_eq!(reply["problems"], json!([]), "{reply:#}");
        let drilled: u64 = reply["files"].as_array().expect("files").iter().filter_map(|one| one["total"].as_u64()).sum();
        assert_eq!(drilled, 3, "{reply:#}");
    }

    #[test]
    fn fab_check_rejects_replaced_archives_and_stale_revisions_even_when_the_folder_matches() {
        use kelvin_engine::pcb::export::{archive, DateTime};
        use std::fs;

        let mut engine = seeded("fab-check-archive");
        value(go(&mut engine, "return kelvin.fab({folder:'fab',house:'jlcpcb',drc:false,refill:false})", Mode::Apply));
        let dir = engine.design().dir.clone();
        let zip = dir.join("fab/t-jlcpcb-gerbers.zip");
        let report = dir.join("fab/t-jlcpcb-report.json");
        let original = fs::read(&zip).unwrap();
        let manifest = fs::read(&report).unwrap();
        let check = |engine: &mut Engine| value(go(engine, "return kelvin.fab.check({folder:'fab'})", Mode::Apply));
        let good = check(&mut engine);
        assert_eq!(good["ok"], true, "{good:#}");
        assert_eq!(good["folder_check"], "passed");
        assert_eq!(good["zip_check"], "passed");

        let files = archive::unzip(&original).unwrap();
        let copper = files.iter().position(|(_, data)| String::from_utf8_lossy(data).contains("Copper,L1,Top")).unwrap();
        let drill = files.iter().position(|(_, data)| data.starts_with(b"M48") && data.windows(2).any(|w| w == b"X1")).unwrap();
        fs::write(&zip, archive::zip(&[("README", b"hello")], &DateTime::now()).unwrap()).unwrap();
        assert_eq!(check(&mut engine)["ok"], false);
        let mut missing = files.clone();
        missing.remove(copper);
        let mut duplicate = files.clone();
        duplicate.push(files[copper].clone());
        let mut changed = files.clone();
        let hole = changed[drill].1.windows(2).position(|w| w == b"X1").unwrap();
        changed[drill].1[hole + 1] = b'2';
        let mut swapped = files.clone();
        let back = files.iter().position(|(_, data)| String::from_utf8_lossy(data).contains("Copper,L2,Bot")).unwrap();
        swapped[back].1.clone_from(&files[copper].1);
        for case in [missing, duplicate, changed, swapped] {
            let rows: Vec<_> = case.iter().map(|(name, data)| (name.as_str(), data.as_slice())).collect();
            let bytes = archive::zip(&rows, &DateTime::now()).unwrap();
            fs::write(&zip, &bytes).unwrap();
            let mut updated: Value = serde_json::from_slice(&manifest).unwrap();
            updated["zip_blake3"] = json!(bundle::digest(&bytes));
            fs::write(&report, updated.to_string()).unwrap();
            let reply = check(&mut engine);
            assert_eq!(reply["ok"], false, "{reply:#}");
            assert_eq!(reply["folder_check"], "passed", "{reply:#}");
            assert_eq!(checks(&reply), ["zip_differs"], "{reply:#}");
        }
        fs::write(&zip, original).unwrap();
        let repacked = check(&mut engine);
        assert_eq!(checks(&repacked), ["zip_differs"]);
        fs::remove_file(&report).unwrap();
        let unknown = check(&mut engine);
        assert_eq!(unknown["ok"], false);
        assert_eq!(unknown["zip_check"], "unchecked");
        fs::write(&report, manifest).unwrap();
        let loose = dir.join("fab/gerbers").join(&files[drill].0);
        fs::write(&loose, b"M48\nM30\n").unwrap();
        let reply = check(&mut engine);
        assert_eq!(reply["zip_check"], "passed", "{reply:#}");
        assert_eq!(reply["folder_check"], "failed", "{reply:#}");
        assert_eq!(reply["ok"], false);
        fs::write(loose, &files[drill].1).unwrap();
        let board = dir.join("t.kicad_pcb");
        fs::write(&board, DRILLED.replace("107.46 110", "107.47 110")).unwrap();
        let stale = check(&mut Engine::open(&board).unwrap());
        assert_eq!(stale["zip_check"], "unchecked", "{stale:#}");
        assert_eq!(checks(&stale), ["revision_unchecked"]);
        assert_eq!(stale["ok"], false);
    }

    #[test]
    fn an_arc_is_measured_by_what_it_draws() {
        let quarter = "%FSLAX46Y46*%\n%MOMM*%\n%ADD10C,0.100000*%\nD10*\nG75*\nX10000000Y0D02*\nG03*\nX0Y10000000I-10000000J0D01*\nM02*\n";
        assert_eq!(bbox_mm(&read_gerber(quarter.as_bytes())), Some([-0.05, -10.05, 10.05, 0.05]));
    }

    #[test]
    fn an_empty_folder_is_not_ok() {
        let mut engine = seeded("fab-check-empty");
        std::fs::create_dir_all(engine.design().dir.join("empty")).unwrap();
        let reply = value(go(&mut engine, "return kelvin.fab.check({folder: 'empty'})", Mode::Apply));
        assert_eq!(reply["ok"], json!(false), "{reply:#}");
        assert_eq!(checks(&reply), ["no_fab_files"], "{reply:#}");
        let refused = error(go(&mut engine, "return kelvin.fab.check({folder: '../outside'})", Mode::Apply));
        assert!(refused.contains("inside the project"), "{refused}");
    }

    #[test]
    fn a_fab_picture_keeps_every_line_thinner_than_a_pixel() {
        let lines: String = (0..8).map(|line| format!("X0Y{0}D02*\nX160000000Y{0}D01*\n", line * 12_347_000)).collect();
        let text = format!("%FSLAX46Y46*%\n%MOMM*%\n%ADD10C,0.020000*%\nD10*\nG01*\n{lines}M02*\n");
        let (width, height, gray) = render_gray(&read_gerber(text.as_bytes())).expect("the lines draw");
        let column: Vec<bool> = (0..height).map(|y| gray[(y * width + width / 2) as usize] > 0).collect();
        let shown = (0..column.len()).filter(|&y| column[y] && (y == 0 || !column[y - 1])).count();
        assert_eq!(shown, 8, "lines of 0.02 mm in a {width}x{height} picture");
    }

    #[test]
    fn a_negative_polarity_layer_is_drawn_inverted() {
        let text = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,2*%\n%ADD11C,1*%\n%LPD*%\nD10*\nX50000Y50000D03*\n%LPC*%\nD11*\nX50000Y50000D03*\nM02*\n";
        let image = read_gerber(text.as_bytes());
        let (width, height, gray) = render_gray(&image).expect("the hand gerber draws");
        let at = |x: u32, y: u32| gray[(y * width + x) as usize];
        assert_eq!(at(width / 2, height / 2), 0, "the clear flash erases the centre to white");
        assert_eq!(at(width / 2 + 400, height / 2), 255, "the dark flash still draws around it");
    }
}


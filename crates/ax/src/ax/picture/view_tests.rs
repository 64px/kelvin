use std::path::PathBuf;

use kelvin_engine::ax::engine_docs;
use kelvin_engine::core::Engine;
use serde_json::{Value, json};

use crate::ax::tests::copied;
use crate::ax::{Syntax, Views, call};

fn pixels(png: &[u8]) -> Vec<u8> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    let mut out = vec![0; reader.output_buffer_size().unwrap()];
    let frame = reader.next_frame(&mut out).unwrap();
    out.truncate(frame.buffer_size());
    out
}

#[test]
fn render_3d_returns_a_png_of_the_requested_side() {
    let project = copied("pic_programmer", "render-3d", |board| board);
    let mut engine = Engine::open(&project).unwrap();
    let (mut views, docs) = (Views::default(), engine_docs());
    let mut images = Vec::new();
    for side in ["top", "bottom"] {
        let reply = call(Some(&mut engine), &mut views, &docs, "render", json!({ "view": "3d", "side": side, "size": 200, "format": "json" }), Syntax::Mcp).unwrap();
        let picture: Value = serde_json::from_str(&reply.text).unwrap();
        assert_eq!(picture["view"], json!("3d"), "{picture}");
        let png = &reply.images[0];
        let (width, height) = (u32::from_be_bytes(png[16..20].try_into().unwrap()), u32::from_be_bytes(png[20..24].try_into().unwrap()));
        assert_eq!(picture["size"], json!([width, height]), "{picture}");
        assert!(width <= 200 && width >= 100, "{picture}");
        let (file, board) = (project.with_file_name(format!("cli-{side}.png")), project.with_extension("kicad_pcb"));
        let argv = ["kelvin", "pcb", "render", "--side", side, "--width", "200", "--height", "150", "-o", file.to_str().unwrap(), board.to_str().unwrap()].map(str::to_owned);
        let ran = crate::cli::execute(&argv);
        assert_eq!(ran.code, 0, "{}", ran.stderr);
        assert!(pixels(png) == pixels(&std::fs::read(&file).unwrap()), "render view 3d draws what kelvin pcb render draws");
        images.push(png.clone());
    }
    assert_ne!(images[0], images[1], "the top and the bottom differ");
}

#[test]
fn a_layers_render_returns_a_picture_and_writes_no_file() {
    let project = copied("pic_programmer", "render-layers", |board| board);
    let dir = project.parent().unwrap().to_path_buf();
    let mut engine = Engine::open(&project).unwrap();
    let (mut views, docs) = (Views::default(), engine_docs());
    let listing = || {
        let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        names
    };
    let before = listing();
    let reply = call(Some(&mut engine), &mut views, &docs, "render", json!({ "layers": ["F.Cu"], "size": 200, "format": "json" }), Syntax::Mcp).unwrap();
    assert_eq!(listing(), before, "no file was written");
    let full = call(Some(&mut engine), &mut views, &docs, "render", json!({ "size": 200, "format": "json" }), Syntax::Mcp).unwrap();
    assert_ne!(reply.images[0], full.images[0], "one copper layer is not the whole board");
    let refused = call(Some(&mut engine), &mut views, &docs, "render", json!({ "layers": ["NoSuchLayer"], "format": "json" }), Syntax::Mcp).unwrap_err();
    assert!(refused.contains("no layer is named NoSuchLayer"), "{refused}");
}

#[test]
fn a_footprint_and_a_symbol_render_from_their_library_names() {
    let project = copied("pic_programmer", "render-library", |board| board);
    let mut engine = Engine::open(&project).unwrap();
    let (mut views, docs) = (Views::default(), engine_docs());
    for (view, of) in [("footprint", "Capacitor_SMD:C_0603_1608Metric"), ("symbol", "Device:R")] {
        let reply = call(Some(&mut engine), &mut views, &docs, "render", json!({ "view": view, "of": of, "size": 200, "format": "json" }), Syntax::Mcp).unwrap();
        let picture: Value = serde_json::from_str(&reply.text).unwrap();
        assert_eq!(picture["view"], json!(view), "{picture}");
        assert_eq!(picture["size"], json!([200, 200]), "{picture}");
        assert_eq!(reply.images[0][16..20], [0, 0, 0, 200], "the picture is the size asked");
    }
    let own = "libs/pic_programmer_fp.pretty";
    std::fs::create_dir_all(project.with_file_name(own)).unwrap();
    let part = PathBuf::from(std::env::var("KELVIN_REF").unwrap()).join("kicad/demos/pic_programmer").join(own).join("40tex-Ell600.kicad_mod");
    std::fs::copy(part, project.with_file_name(own).join("40tex-Ell600.kicad_mod")).unwrap();
    let reply = call(Some(&mut engine), &mut views, &docs, "render", json!({ "view": "footprint", "of": "footprints:40tex-Ell600", "size": 400, "format": "json" }), Syntax::Mcp).unwrap();
    let rgba = pixels(&reply.images[0]);
    let channels = rgba.len() / (400 * 400);
    let mut border = (0..400 * 400).filter(|at| [at % 400, at / 400].iter().any(|&side| !(3..397).contains(&side)));
    assert!(border.all(|at| rgba[at * channels..][..channels] == rgba[..channels]), "no drawing sheet or page line reaches the edge of a footprint picture");
    let refused = call(Some(&mut engine), &mut views, &docs, "render", json!({ "view": "footprint", "of": "Device:NoSuchPart", "format": "json" }), Syntax::Mcp).unwrap_err();
    assert!(refused.contains("footprint"), "{refused}");
    let refused = call(Some(&mut engine), &mut views, &docs, "render", json!({ "view": "symbol", "format": "json" }), Syntax::Mcp).unwrap_err();
    assert!(refused.contains("of"), "{refused}");
}

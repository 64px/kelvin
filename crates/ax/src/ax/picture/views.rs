use kelvin_engine::ax::{AxError, Fault};
use kelvin_engine::core::Engine;
use kelvin_engine::jobs::Job;
use kelvin_engine::library::split_lib_id;
use kelvin_engine::pcb::board::Board;
use kelvin_engine::pcb::export::{BoardFile, Reporter, Severity};
use kelvin_engine::pcb::layer::{Lset, PcbLayerId};
use kelvin_engine::settings::layer_ids::{LAYER_ANCHOR, LAYER_BOARD_OUTLINE_AREA, LAYER_DRAWINGSHEET, LAYER_PAD_NETNAMES, LAYER_POINTS, LAYER_RATSNEST, LAYER_VIA_NETNAMES, PCB_LAYER_ID_COUNT};
use kelvin_render::library::{footprint_preview, symbol_preview};
use kelvin_render::model3d::encode_png;
use kelvin_render::pcb::{BoardScene, DisplayOptions, Palette, ViewOptions, Visibility};

use super::save::{Delivered, SaveSpec, deliver, targets};
use super::{Picture, RenderArgs, Side, View, Views, box_mm, camera, content_box, gpu, inputs_of, mm_box, pad_frame};
use crate::cli::job_from_argv;
use crate::cli::pcb_render::trace_picture_owned;

fn plain_view(args: &RenderArgs, view: &str, box_ok: bool) -> Result<(), AxError> {
    let refused = |field: &str| AxError::argument(field, format!("{field} belongs to a board or schematic picture, not to {view}"), "leave it out for this view");
    if args.focus.is_some() {
        return Err(refused("focus"));
    }
    if args.violation.is_some() {
        return Err(refused("violation"));
    }
    if !args.annotate.is_empty() {
        return Err(refused("annotate"));
    }
    if !args.marks.is_empty() {
        return Err(refused("marks"));
    }
    if !box_ok && args.area.is_some() {
        return Err(refused("box"));
    }
    Ok(())
}

pub(super) fn render_3d(engine: &Engine, args: &RenderArgs, size: u32, save: Option<SaveSpec>, show: bool) -> Result<(Picture, Vec<u8>), AxError> {
    plain_view(args, "the 3D view", false)?;
    let Some((path, shared)) = engine.design().board.as_ref() else { return Err(AxError::no_board()) };
    let bottom = args.side == Some(Side::Bottom);
    let (width, height, file) = (size.to_string(), (size * 3 / 4).to_string(), path.to_string_lossy().into_owned());
    let argv = ["kelvin", "pcb", "render", "--side", if bottom { "bottom" } else { "top" }, "--width", &width, "--height", &height, "-o", "render.png", &file].map(str::to_owned);
    let job = match job_from_argv(&argv) {
        Ok(Job::PcbRender(job)) => job,
        Ok(_) => unreachable!("pcb render parses to a render job"),
        Err(failure) => return Err(AxError::new(Fault::Refused, None, failure.message.unwrap_or_default(), "run kelvin pcb render in a shell")),
    };
    let board_file = BoardFile::new(path);
    let mut reporter = Reporter::default();
    let Some(traced) = trace_picture_owned(&job, (**shared).clone(), &board_file, &mut reporter) else {
        let why = reporter.messages.iter().filter(|(severity, _)| *severity == Severity::Error).map(|(_, message)| message.trim()).filter(|message| !message.is_empty()).collect::<Vec<_>>().join("; ");
        let cause = if why.is_empty() { "the 3D picture could not be rendered".to_string() } else { format!("the 3D picture could not be rendered: {why}") };
        return Err(AxError::new(Fault::Refused, None, cause, "run kelvin pcb render in a shell, or open the board in the 3D viewer"));
    };
    let pixels = (traced.size[0], traced.size[1]);
    let frame = engine.ax().outline().map_or([0.0; 4], |outline| box_mm(outline, 1e6));
    let rendered = [(size, encode_png(&traced.top_down_rgba(), pixels), pixels)];
    let Delivered { pixels: shown, png, saved } = deliver(&rendered, size, size, show, save.as_ref(), pixels, frame)?;
    Ok((Picture { view: View::ThreeD, sheet: None, box_mm: frame, size: [shown.0, shown.1], revision: engine.revision(), drawn: vec![format!("3d: {}", if bottom { "bottom" } else { "top" })], saved }, png))
}

fn layer_named(board: &Board, name: &str) -> Option<PcbLayerId> {
    (0..PCB_LAYER_ID_COUNT).map(PcbLayerId).find(|layer| layer.name() == name || layer.standard_name() == name || board.layer_name(*layer) == name)
}

fn layers_view(shown: &[PcbLayerId]) -> ViewOptions {
    let mut visibility = Visibility::all();
    visibility.layers = Lset::of(shown);
    visibility.hidden_elements.extend([LAYER_RATSNEST, LAYER_ANCHOR, LAYER_DRAWINGSHEET, LAYER_PAD_NETNAMES, LAYER_VIA_NETNAMES, LAYER_POINTS, LAYER_BOARD_OUTLINE_AREA]);
    ViewOptions {
        display: DisplayOptions { net_names: 0, pad_numbers: false, pad_clearance: false, show_page_limits: false, ..DisplayOptions::default() },
        visibility,
        active_layer: shown[0].0,
        palette: Palette::KiCad,
        ..ViewOptions::default()
    }
}

pub(super) fn render_layers(engine: &Engine, views: &mut Views, args: &RenderArgs, size: u32, save: Option<SaveSpec>, show: bool, save_size: u32) -> Result<(Picture, Vec<u8>), AxError> {
    plain_view(args, "a layers picture", true)?;
    let Some((_, shared)) = engine.design().board.as_ref() else { return Err(AxError::no_board()) };
    let board: &Board = shared;
    let mut shown: Vec<PcbLayerId> = Vec::new();
    for name in &args.layers {
        shown.push(layer_named(board, name).ok_or_else(|| AxError::argument("layers", format!("no layer is named {name}"), "KiCad's names: F.Cu, B.Cu, In1.Cu, F.SilkS, F.Mask, Edge.Cuts"))?);
    }
    let ax = engine.ax();
    let names = ax.names();
    let mut frame = match args.area {
        Some(area) => mm_box(area, 1e6),
        None => ax.outline().or_else(|| content_box(board, names)).ok_or_else(|| AxError::new(Fault::Refused, None, "the board draws nothing", "open a board with an outline or items, or pass box"))?,
    };
    pad_frame(&mut frame, 1e6);
    let inputs = inputs_of(engine, board);
    let gpu = gpu(&mut views.gpu)?;
    let mut rendered: Vec<(u32, Vec<u8>, (u32, u32))> = Vec::new();
    for target in targets(show, save.as_ref(), size, save_size) {
        let (_, camera, pixels) = camera(frame, target);
        let mut scene = BoardScene::build(board, &inputs, layers_view(&shown), camera.pixels_per_nm);
        rendered.push((target, gpu.png(&mut scene.scene, &camera, pixels), pixels));
    }
    let frame_mm = box_mm(frame, 1e6);
    let Delivered { pixels: shown_px, png, saved } = deliver(&rendered, size, save_size, show, save.as_ref(), camera(frame, size).2, frame_mm)?;
    Ok((Picture { view: View::Board, sheet: None, box_mm: frame_mm, size: [shown_px.0, shown_px.1], revision: engine.revision(), drawn: vec![format!("layers: {}", args.layers.join(", "))], saved }, png))
}

pub(super) fn render_library(engine: &Engine, views: &mut Views, args: &RenderArgs, size: u32, save: Option<SaveSpec>, show: bool, footprint: bool) -> Result<(Picture, Vec<u8>), AxError> {
    let view_name = if footprint { "footprint" } else { "symbol" };
    plain_view(args, if footprint { "a footprint picture" } else { "a symbol picture" }, false)?;
    let Some(of) = args.of.as_deref() else {
        return Err(AxError::argument("of", format!("a {view_name} view names its library part"), "pass of: \"Lib:Name\""));
    };
    let (nickname, name) = split_lib_id(of).map_err(|error| AxError::argument("of", format!("{of:?} is not a library name: {error}"), "pass of as \"Lib:Name\", such as \"Device:R\""))?;
    let libraries = engine.libraries();
    let preview = if footprint {
        let library = libraries.footprint_library(nickname).map_err(|error| AxError::argument("of", format!("no footprint library {nickname:?}: {error}"), "kelvin.lib.libraries lists the libraries"))?;
        let part = library.footprint(name).map_err(|error| AxError::argument("of", format!("no footprint {of:?}: {error}"), "kelvin.lib.find lists the footprints"))?;
        footprint_preview(&part, Palette::KiCad, (size, size))
    } else {
        let library = libraries.symbol_library(nickname).map_err(|error| AxError::argument("of", format!("no symbol library {nickname:?}: {error}"), "kelvin.lib.libraries lists the libraries"))?;
        let part = library.flattened(name).map_err(|error| AxError::argument("of", format!("no symbol {of:?}: {error}"), "kelvin.lib.find lists the symbols"))?;
        let units = part.unit_count.max(1);
        (1..=units).find_map(|unit| symbol_preview(&part, unit, 0, (size, size), |_| {}))
    };
    let Some(mut preview) = preview else {
        return Err(AxError::new(Fault::Refused, Some(of), format!("the {view_name} draws nothing"), "pick another library part"));
    };
    let gpu = gpu(&mut views.gpu)?;
    let png = gpu.png(&mut preview.scene, &preview.camera, (size, size));
    let rendered = [(size, png, (size, size))];
    let Delivered { pixels: shown, png, saved } = deliver(&rendered, size, size, show, save.as_ref(), (size, size), [0.0; 4])?;
    Ok((Picture { view: if footprint { View::Footprint } else { View::Symbol }, sheet: None, box_mm: [0.0; 4], size: [shown.0, shown.1], revision: engine.revision(), drawn: vec![of.to_string()], saved }, png))
}

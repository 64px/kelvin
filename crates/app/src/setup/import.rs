// Port of KiCad 10.0.8 pcbnew/dialogs/dialog_import_settings.cpp, eeschema/dialogs/dialog_sch_import_settings.cpp,
// and the onAuxiliaryAction of dialog_board_setup.cpp and dialog_schematic_setup.cpp.

use std::path::{Path, PathBuf};

use kelvin_engine::core::setup::read_page;
use kelvin_engine::pcb::board::Board;
use kelvin_engine::project::project_file::ProjectFile;
use rune::{El, TextEdit, col, text};
use rune_kit::{Checkbox, TextInput};

use super::{Body, Dialog, Kind, dialog, fill};
use crate::shell::State;
use crate::shell::dialog_shell::{Action, Body as DialogBody, Footer, Primary, Spec, Width, dialog as shell_dialog};
use crate::theme::text as ty;

const WIDTH: f32 = 520.0;
const BOM_FORMATS: &str = "BOM format presets";

pub struct Import {
    pub path: TextEdit,
    pub chosen: Vec<bool>,
    pub error: Option<String>,
}

pub fn label(kind: Kind) -> &'static str {
    match kind {
        Kind::Board => "Import Settings from Another Board…",
        Kind::Schematic => "Import Settings from Another Project…",
    }
}

const BOARD_OPTIONS: [&str; 14] = [
    "Board layers and physical stackup",
    "Solder mask/paste defaults",
    "Zone hatched fill offsets",
    "Text & graphics default properties",
    "Text & graphics formatting",
    "Design rule constraints",
    "Predefined track & via dimensions",
    "Teardrop defaults",
    "Length-tuning pattern defaults",
    "Net classes",
    "Component classes",
    "Tuning Profiles",
    "Custom rules",
    "Violation severities",
];

fn options(d: &Dialog) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for page in &d.pages {
        if !page.import.is_empty() && !out.contains(&page.import) {
            out.push(page.import);
            if matches!(page.body, Body::BomPresets(_)) {
                out.push(BOM_FORMATS);
            }
        }
    }
    if matches!(d.kind, Kind::Board) {
        out.sort_by_key(|option| BOARD_OPTIONS.iter().position(|known| known == option));
    }
    out
}

pub fn open(s: &mut State) {
    open_with(dialog(s), |_| false);
}

pub(super) fn open_presets(s: &mut State) {
    let d = dialog(s);
    let presets = d.pages[d.current].import;
    open_with(d, |name| name == presets || name == BOM_FORMATS);
}

fn open_with(d: &mut Dialog, choose: impl Fn(&str) -> bool) {
    let chosen = options(d).into_iter().map(choose).collect();
    d.menu = None;
    d.import = Some(Import { path: TextEdit::default(), chosen, error: None });
}

fn sheet(s: &mut State) -> &mut Import {
    dialog(s).import.as_mut().expect("the import sheet is open")
}

fn read_other(kind: Kind, path: &Path) -> Result<(ProjectFile, Option<Board>), String> {
    let project = path.with_extension("kicad_pro");
    let unloaded = || match kind {
        Kind::Board => format!("Error importing settings from board:\nAssociated project file {} could not be loaded", project.display()),
        Kind::Schematic => format!("Error importing settings from project:\nProject file {} could not be loaded.", project.display()),
    };
    let text = std::fs::read_to_string(&project).map_err(|_| unloaded())?;
    let file = ProjectFile::parse(&text).map_err(|_| unloaded())?;
    let board = match kind {
        Kind::Board => {
            let failed = || format!("Error loading board file:\n{}", path.display());
            let source = std::fs::read_to_string(path).map_err(|_| failed())?;
            Some(kelvin_engine::pcb::parse_board(&source).map_err(|_| failed())?)
        }
        Kind::Schematic => None,
    };
    Ok((file, board))
}

fn run(s: &mut State) {
    let d = dialog(s);
    let offered = options(d);
    let Some(import) = d.import.as_mut() else { return };
    let path = PathBuf::from(import.path.text.trim());
    if !path.is_file() {
        import.error = Some("File not found.".to_owned());
        return;
    }
    let (file, board) = match read_other(d.kind, &path) {
        Ok(read) => read,
        Err(message) => {
            import.error = Some(message);
            return;
        }
    };
    let chosen: Vec<&'static str> = offered.into_iter().zip(&import.chosen).filter(|(_, on)| **on).map(|(o, _)| o).collect();
    let (kind, units) = (d.kind, d.units);
    for page in &mut d.pages {
        let presets = chosen.contains(&page.import);
        let formats = matches!(page.body, Body::BomPresets(_)) && chosen.contains(&BOM_FORMATS);
        if (presets || formats)
            && let Some(value) = read_page(page.query, &file, board.as_ref().map(|board| (path.as_ref(), board)))
        {
            match &mut page.body {
                Body::SchFormatting(draft) => draft.import(&value),
                Body::BomPresets(draft) => draft.import(&value, presets, formats),
                body => *body = fill(kind, page.query, &value, units),
            }
            page.changed = page.is_changed(units);
        }
    }
    d.fault = None;
    d.import = None;
}

fn close_import(s: &mut State) {
    dialog(s).import = None;
}

pub fn view(s: &State, d: &Dialog, import: &Import, window: [f32; 2]) -> El {
    let c = &s.theme.c;
    let k = &d.kit;
    let ready = import.chosen.iter().any(|on| *on) && !import.path.text.trim().is_empty();
    let all = import.chosen.iter().all(|on| *on);
    let checks = options(d).into_iter().enumerate().map(|(i, option)| {
        Checkbox::new(import.chosen[i])
            .label(option)
            .on_toggle(move |s: &mut State| {
                let import = sheet(s);
                import.chosen[i] = !import.chosen[i];
            })
            .build(k)
    });
    let placeholder = match d.kind {
        Kind::Board => "Path of a .kicad_pcb file",
        Kind::Schematic => "Path of a .kicad_pro file",
    };
    let content = col()
        .w_full()
        .padding(20.0)
        .gap(16.0)
        .child(
            col().gap(6.0).child(text("Import from:").font(ty::LABEL).color(c.ink_muted)).child(
                TextInput::new(&import.path)
                    .width(None)
                    .placeholder(placeholder)
                    .label("Import from")
                    .invalid(import.error.is_some())
                    .on_edit(|s: &mut State| &mut sheet(s).path)
                    .build(k),
            ),
        )
        .children(import.error.clone().map(|e| text(e).font(ty::LABEL).color(c.error).wrap()))
        .child(col().gap(8.0).child(text("Import:").font(ty::LABEL).color(c.ink_muted)).children(checks));
    let spec = Spec {
        key: "setup-import",
        scrim: "setup-import-scrim",
        content: "setup-import-content",
        role: "dialog",
        title: "Import Settings".to_owned(),
        subject: None,
        width: Width::Fixed(WIDTH),
        height_hint: None,
        top: None,
        click_outside: false,
        close: Some(close_import),
    };
    let primary = if ready {
        Primary::Ready { key: "setup-import-primary".to_owned(), label: "Import Settings".to_owned(), press: run }
    } else {
        Primary::Blocked { key: "setup-import-primary".to_owned(), label: "Import Settings".to_owned(), reason: "Choose a file and a setting.".to_owned() }
    };
    let footer = Footer::Actions {
        summary: None,
        error: false,
        extra: vec![Action::new("setup-import-select-all", if all { "Deselect All" } else { "Select All" }, move |s: &mut State, _| sheet(s).chosen.iter_mut().for_each(|on| *on = !all))],
        cancel: Some(("Cancel", close_import)),
        primary,
    };
    shell_dialog(s, window, spec, DialogBody::Scroll(content), footer)
}

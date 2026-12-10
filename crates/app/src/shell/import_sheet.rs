use kelvin_engine::core::Call;
use serde_json::json;

use super::{State, View, tools};

impl State {
    pub fn open_sheet_import(&mut self) {
        match self.ui.view {
            View::Schematic => crate::dialogs::open(self, &crate::dialogs::sch::IMPORT_GRAPHICS),
            View::Symbol if self.symbol_editor.open.is_some() => crate::dialogs::open(self, &crate::dialogs::sch::LIB_IMPORT_GRAPHICS),
            _ => {}
        }
    }

    pub fn dropped_files(&mut self, files: &[std::path::PathBuf]) {
        for file in files {
            self.dropped_file(file);
        }
    }

    pub fn dropped_file(&mut self, file: &std::path::Path) {
        if file.is_dir() {
            match super::os_open::classify(file) {
                super::os_open::OsOpen::Open(project) => crate::project_manager::open(self, &project, false),
                super::os_open::OsOpen::NoProject(folder) => {
                    let name = folder.file_name().map_or_else(|| folder.display().to_string(), |name| name.to_string_lossy().into_owned());
                    self.toast(format!("No project in {name}"), "This folder has no .kicad_pro file. Open a project with Open Project.", false);
                }
                super::os_open::OsOpen::CannotOpen => self.toast_cannot_use(file),
            }
            return;
        }
        let Some(extension) = file.extension().and_then(|extension| extension.to_str()) else {
            self.toast_cannot_use(file);
            return;
        };
        match (self.ui.view, extension) {
            (_, "kicad_pro") => crate::project_manager::open(self, file, false),
            (_, "kicad_pcb" | "kicad_sch") if self.engine.is_none() => crate::project_manager::open(self, file, false),
            (View::Board, "kicad_pcb") => self.ask_open_or_append_board(file),
            (View::Board | View::Footprint | View::Schematic | View::Symbol, "dxf" | "svg") => self.drop_graphics_file(file),
            (View::Footprint, "pretty") => {
                self.dropped_footprint_library(file);
            }
            (View::Schematic, "kicad_sch") => tools::drop_sheet_file(self, file),
            (View::Schematic, "png" | "jpg" | "jpeg") => tools::drop_image_file(self, file),
            (View::Footprint, "kicad_mod") => self.drop_form_file("footprint.import", "file", file),
            (View::Symbol, "kicad_sym") => self.drop_form_file("symbol_library.add", "path", file),
            _ => self.toast_cannot_use(file),
        }
    }

    fn ask_open_or_append_board(&mut self, file: &std::path::Path) {
        let path = file.to_path_buf();
        let name = file.file_name().map_or_else(|| file.display().to_string(), |name| name.to_string_lossy().into_owned());
        super::confirm::show(self, super::confirm::Dialog::new("Open board file", &format!("Open {name} or add it to this board?"), move |s, answer| {
            match answer.reply {
                super::confirm::Reply::Ok => crate::project_manager::open(s, &path, false),
                super::confirm::Reply::Yes => s.append_board_file(&path),
                _ => {}
            }
        }).icon(super::confirm::Icon::Question).buttons(&[(super::confirm::Reply::Ok, "Open"), (super::confirm::Reply::Yes, "Append"), (super::confirm::Reply::Cancel, "Cancel")], Some(super::confirm::Reply::Ok)));
    }

    fn toast_cannot_use(&mut self, file: &std::path::Path) {
        let name = file.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| file.to_string_lossy().into_owned());
        self.toast("Kelvin cannot use this file here.", format!("{name} is not a file that this view can import. Open a project with Open Project."), false);
    }

    fn drop_form_file(&mut self, form_name: &str, field: &str, file: &std::path::Path) {
        super::palette::open_form(self, form_name);
        self.ui.palette_open = true;
        if let Some(form) = self.palette.form.as_mut() {
            form.fill(field, &file.to_string_lossy());
            super::palette::form::check(self);
        }
    }

    fn drop_graphics_file(&mut self, file: &std::path::Path) {
        match self.ui.view {
            View::Board | View::Footprint => self.run(crate::shell::keymap::Action::ImportGraphics),
            _ => self.run(crate::shell::keymap::Action::ImportSheetGraphics),
        }
        if let Some(form) = self.palette.form.as_mut() {
            form.fill("file", &file.to_string_lossy());
            super::palette::form::check(self);
        }
    }

    pub fn import_sheet_graphics(&mut self, call: Call) {
        let mut args = call.args;
        if args.get("origin").is_none()
            && let Some(at) = tools::pointer_snapped(self)
        {
            args["at"] = json!([i64::from(at.x) * 100, i64::from(at.y) * 100]);
        }
        if call.command == "lib_graphics.import" {
            args["unit"] = json!(self.symbol_editor.unit);
            if args.get("at").is_some() && args.get("origin").is_none() {
                self.symbol_placed(Call { command: call.command, args });
            } else {
                self.symbol_call(&call.command, args);
            }
            return;
        }
        if call.command == "graphics.import" && args.get("origin").is_none() {
            if let Some(map) = args.as_object_mut() {
                map.remove("at");
            }
            let at = tools::pointer_snapped(self).unwrap_or(kelvin_engine::geom::V2::ZERO);
            tools::stage_sheet_import(self, Call { command: call.command, args }, at);
            return;
        }
        self.finish_sheet_import(Call { command: call.command, args });
    }

    pub fn finish_sheet_import(&mut self, call: Call) {
        match self.engine_apply(call) {
            Ok(Some((description, _))) => {
                let count = self.last_added.len();
                self.toast(description, format!("{count} item{} imported.", if count == 1 { "" } else { "s" }), true);
            }
            Ok(None) => {}
            Err(error) => self.toast("Not done", error, false),
        }
        let added = std::mem::take(&mut self.last_added).into_iter().collect();
        self.set_selection(added);
    }
}

const SCENE_SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="30mm" height="18mm" viewBox="0 0 30 18">
  <rect x="0.5" y="0.5" width="29" height="17" fill="none" stroke="#000000" stroke-width="0.3"/>
  <path d="M16 15 C 18 3, 24 3, 27 15" fill="none" stroke="#2c3e50" stroke-width="0.4"/>
  <circle cx="22" cy="12" r="2" fill="none" stroke="#2c3e50" stroke-width="0.3"/>
</svg>
"##;

pub fn scene(s: &mut State, state: &str) {
    s.set_view(View::Schematic);
    let Some(dir) = s.engine.as_ref().map(|engine| engine.design().dir.clone()) else { return };
    let file = dir.join("logo.svg");
    if std::fs::write(&file, SCENE_SVG).is_err() {
        return;
    }
    s.run(crate::shell::keymap::Action::ImportSheetGraphics);
    if let Some(form) = s.palette.form.as_mut() {
        form.fill("file", "logo.svg");
        if state != "follow" {
            form.choose("placement", "position");
            form.fill("x", "50");
            form.fill("y", "40");
        }
    }
    super::palette::form::check(s);
    if state == "follow" {
        super::palette::form::apply(s);
        tools::sheet_cursor(s, kelvin_engine::geom::V2::new(1_200_000, 700_000));
    }
    if state == "placed" {
        super::palette::form::apply(s);
        s.zoom_to_selection(false);
    }
}

pub fn symbol_scene(s: &mut State, follow: bool) {
    s.show_symbol_editor();
    s.open_library_symbol("Device:R".into(), true);
    let Some(dir) = s.engine.as_ref().map(|engine| engine.design().dir.clone()) else { return };
    if std::fs::write(dir.join("logo.svg"), SCENE_SVG).is_err() {
        return;
    }
    s.ui.pointer = Some([760.0, 360.0]);
    s.run(crate::shell::keymap::Action::ImportSheetGraphics);
    if let Some(form) = s.palette.form.as_mut() {
        form.fill("file", "logo.svg");
    }
    super::palette::form::check(s);
    if follow {
        super::palette::form::apply(s);
        tools::moved_edit(s, [820.0, 420.0]);
    }
}

pub fn is_sheet_import(command: &str) -> bool {
    matches!(command, "graphics.import" | "lib_graphics.import")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dropped_board_on_an_open_board_asks_before_merging() {
        let (directory, mut s) = crate::shell::plot_board_tests::board_copy("w1c-drop-board");
        let board = s.engine.as_ref().unwrap().design().board.as_ref().map(|(file, _)| file.clone());
        assert!(board.is_some(), "the copied project has a board open");
        let other = directory.join("other.kicad_pcb");
        s.dropped_files(&[other]);
        assert!(s.confirm.is_open(), "dropping a board on an open board asks first");
        assert_eq!(s.engine.as_ref().unwrap().design().board.as_ref().map(|(file, _)| file.clone()), board, "nothing merges before the answer");
        super::super::confirm::answer(&mut s, super::super::confirm::Reply::Cancel);
        assert!(!s.confirm.is_open());
        assert_eq!(s.engine.as_ref().unwrap().design().board.as_ref().map(|(file, _)| file.clone()), board, "cancel leaves the board unchanged");
        let _ = std::fs::remove_dir_all(directory);
    }
}

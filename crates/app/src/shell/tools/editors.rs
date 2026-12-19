use super::{BoardEditor, Editor, SheetEditor, SymbolEditor};
use crate::shell::{BOARD, FOOTPRINT, State, View};

pub fn editor(s: &State) -> &'static dyn Editor {
    editor_of(s.ui.view)
}

pub fn editor_of(view: View) -> &'static dyn Editor {
    match view {
        View::Board | View::Board3d | View::Gerber => &BoardEditor(BOARD),
        View::Footprint => &BoardEditor(FOOTPRINT),
        View::Schematic => &SheetEditor,
        View::Symbol => &SymbolEditor,
    }
}

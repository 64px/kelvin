// Port of KiCad 10.0.8 eeschema/sch_label.cpp (SCH_TEXT::ShowSyntaxHelp), pcbnew/pcb_text.cpp (PCB_TEXT::ShowSyntaxHelp) and eeschema/tools/sch_inspection_tool.cpp (ShowBusSyntaxHelp): the modeless Syntax Help window of the schematic editor.

mod pcb_text;
mod rules;
mod sch_text;
pub mod scenes;
mod view;

use rune_kit::Kit;

pub(crate) use view::PANE_W;
pub use view::{pane, view, width};

use crate::shell::State;
use crate::theme::kit;

pub enum Span {
    T(&'static str),
    It(&'static str),
    Sup(&'static str),
    Sub(&'static str),
    Over(&'static str),
}

pub enum Line {
    Header(&'static str, &'static str),
    Row(&'static str, &'static [Span]),
    Gap,
    Note(&'static str),
    Paragraph(&'static str, &'static str),
    Item(&'static str),
    Heading(&'static str),
    Bullet(&'static str),
    Code(&'static str),
    Quote(&'static str),
    Text(&'static str),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Document {
    SchText,
    PcbText,
    DrcRules,
}

impl Document {
    pub fn title(self) -> &'static str {
        match self {
            Document::SchText => sch_text::TITLE,
            Document::PcbText => pcb_text::TITLE,
            Document::DrcRules => rules::TITLE,
        }
    }

    pub fn lines(self) -> &'static [Line] {
        match self {
            Document::SchText => sch_text::LINES,
            Document::PcbText => pcb_text::LINES,
            Document::DrcRules => rules::lines(),
        }
    }
}

pub struct SyntaxHelp {
    pub document: Document,
    pub kit: Kit,
}

impl State {
    pub fn show_bus_syntax_help(&mut self) {
        self.open_syntax_help(Document::SchText);
    }

    pub fn open_syntax_help(&mut self, document: Document) {
        if let Some(editor) = self.rule_editor.as_mut() {
            editor.help = true;
            return;
        }
        if let Some(setup) = self.setup.as_mut() {
            setup.help = Some(document);
            return;
        }
        if let Some(form) = self.palette.form.as_mut() {
            form.help = Some(document);
            return;
        }
        self.syntax_help = Some(Box::new(SyntaxHelp { document, kit: kit(&self.theme.c) }));
        self.ui.palette_open = false;
    }

    pub fn close_syntax_help(&mut self) {
        self.syntax_help = None;
    }

    pub fn close_form_syntax_pane(&mut self) {
        if let Some(form) = self.palette.form.as_mut() {
            form.help = None;
        }
    }

    pub fn escape_form_syntax_pane(&mut self) -> bool {
        let on = self.palette.form.as_ref().is_some_and(|form| form.help.is_some());
        if on {
            self.close_form_syntax_pane();
        }
        on
    }

    pub fn close_rule_syntax_pane(&mut self) {
        if let Some(editor) = self.rule_editor.as_mut() {
            editor.help = false;
        }
    }

    pub fn close_setup_syntax_pane(&mut self) {
        if let Some(setup) = self.setup.as_mut() {
            setup.help = None;
        }
    }
}

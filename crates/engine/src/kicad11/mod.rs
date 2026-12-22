mod merge;
mod view;

use crate::sexpr::{FormatMode, ParseError};

pub const SEXPR_BOARD_FILE_VERSION_11: i32 = 20261031;
pub const SEXPR_SCHEMATIC_FILE_VERSION_11: i32 = 20261130;
pub const SEXPR_SYMBOL_LIB_FILE_VERSION_11: i32 = 20261130;

pub(crate) use view::Kind;

#[derive(Debug, Clone, PartialEq)]
pub struct Origin {
    kind: Kind,
    original: String,
    renamed: String,
    base: String,
}

pub(crate) struct View {
    pub text: String,
    kind: Kind,
    renamed: String,
}

impl View {
    pub(crate) fn of(source: &str, kind: Kind) -> Result<Option<View>, ViewError> {
        let Some(version) = header_version(source) else { return Ok(None) };
        let (ten, eleven) = kind.versions();
        if version <= ten || version > eleven {
            return Ok(None);
        }
        let renamed = view::rename(source, kind)?;
        let text = view::hide(&renamed, kind, ten)?;
        Ok(Some(View { text, kind, renamed }))
    }

    pub(crate) fn origin(self, source: &str, base: String) -> Origin {
        Origin { kind: self.kind, original: source.to_owned(), renamed: self.renamed, base }
    }
}

impl Origin {
    pub(crate) fn save(&self, written: String, mode: FormatMode) -> String {
        if written == self.base {
            return self.original.clone();
        }
        let merged = merge::merge(&self.renamed, &self.base, &written, self.kind, mode)
            .expect("the original and both written texts parsed when the file was opened or written");
        view::restore(&merged, &self.original, self.kind, mode).expect("the merged text is balanced")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ViewError {
    Syntax(ParseError),
    ScaledFootprint,
}

impl std::fmt::Display for ViewError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ViewError::Syntax(error) => write!(f, "syntax error: {error}"),
            ViewError::ScaledFootprint => write!(f, "this KiCad 11 file has a scaled footprint, which Kelvin cannot open yet"),
        }
    }
}

impl From<ParseError> for ViewError {
    fn from(error: ParseError) -> Self {
        ViewError::Syntax(error)
    }
}

pub fn header_version(source: &str) -> Option<i32> {
    let mut rest = source.trim_start_matches('\u{feff}');
    loop {
        rest = rest.trim_start();
        if !rest.starts_with('#') {
            break;
        }
        rest = rest.split_once('\n')?.1;
    }
    let after = rest.strip_prefix('(')?.trim_start();
    let mut after = after.split_once(|c: char| c.is_whitespace())?.1.trim_start();
    if let Some(name) = after.strip_prefix('"') {
        after = name.split_once('"')?.1.trim_start();
    }
    let digits = after.strip_prefix("(version")?.trim_start();
    digits.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
}

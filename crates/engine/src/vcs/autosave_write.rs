// Port of KiCad 10.0.8 common/eda_base_frame.cpp (doAutoSave) and the restore of common/dialogs/dialog_autosave_recovery.cpp.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::{HistoryConfig, HistoryFileData, HistoryManager, LocalHistory};
use crate::core::{DocId, Engine};
use crate::pcb::board::Board;
use crate::pcb::write_board;
use crate::sch::write_screen;

pub const AUTOSAVE_BASELINE: &str = "Saved files";

pub type AutosaveBlobs = Vec<(String, String)>;

pub fn relative_to_project(directory: &Path, file: &Path) -> Option<String> {
    Some(file.strip_prefix(directory).ok()?.to_string_lossy().replace('\\', "/"))
}

pub enum Content {
    Later(Box<dyn FnOnce() -> String + Send>),
    Board(Arc<Board>),
}

pub struct Snapshot {
    dir: PathBuf,
    pub files: Vec<(String, PathBuf, Content)>,
    pub kept_back: bool,
}

pub fn autosave_snapshot(engine: &Engine) -> Snapshot {
    let design = engine.design();
    let mut kept_back = false;
    let files = engine
        .modified()
        .iter()
        .filter(|doc| matches!(doc, DocId::Screen(_) | DocId::Board))
        .filter_map(|&doc| {
            let file = design.file(doc).to_path_buf();
            let relative = relative_to_project(&design.dir, &file)?;
            let content = match doc {
                DocId::Board => Content::Board(design.board_snapshot()?),
                DocId::Screen(index) => {
                    let schematic = design.schematic.as_ref()?;
                    if schematic.kept_from_writing(&file).is_some() {
                        kept_back = true;
                        return None;
                    }
                    let (screen, context) = (schematic.screens[index].screen.clone(), schematic.save_context(index));
                    Content::Later(Box::new(move || write_screen(&screen, &context)))
                }
                _ => return None,
            };
            Some((relative, file, content))
        })
        .collect();
    Snapshot { dir: design.dir.clone(), files, kept_back }
}

pub fn autosave_write(snapshot: Snapshot, config: &HistoryConfig, baseline: Option<AutosaveBlobs>, files_at_open: &[String]) -> bool {
    if snapshot.files.is_empty() {
        return snapshot.kept_back;
    }
    if let Some(as_opened) = baseline.filter(|_| config.enabled) {
        let edited: Vec<&str> = snapshot.files.iter().map(|(relative, ..)| relative.as_str()).collect();
        LocalHistory::with_config(&snapshot.dir, config.clone()).mark_as_saved(as_opened, &edited, AUTOSAVE_BASELINE);
    }
    let files: Vec<HistoryFileData> = snapshot
        .files
        .into_iter()
        .map(|(relative_path, source, content)| {
            let text = match content {
                Content::Later(render) => render(),
                Content::Board(board) => write_board(&board),
            };
            HistoryFileData { relative_path, content: text.into_bytes(), source_path: Some(source), prettify: None }
        })
        .collect();
    let config = config.clone();
    let mut manager = HistoryManager::new(LocalHistory::with_config(&snapshot.dir, config.clone()));
    manager.register_saver(1, Box::new(move |_, data| data.extend(files.clone())), Default::default());
    if !config.enabled {
        return manager.run_registered_savers_as_autosave_files();
    }
    let written = manager.run_registered_savers_and_commit("Autosave", "") && manager.wait_for_pending_save();
    let noted = manager.history().note_the_files_under_the_autosave(files_at_open);
    written && noted
}

pub fn restore_autosave_files(stale: &[(PathBuf, PathBuf)]) -> Vec<String> {
    let mut failures = Vec::new();
    for (autosave, source) in stale {
        match crate::atomic_file::copy(autosave, source) {
            Ok(_) => {
                let _ = std::fs::remove_file(autosave);
            }
            Err(_) => failures.push(format!("Failed to recover auto-saved file '{}'.", source.display())),
        }
    }
    failures
}

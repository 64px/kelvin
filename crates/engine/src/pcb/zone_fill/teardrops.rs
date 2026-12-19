use std::path::Path;

use crate::project::project_file::ProjectFile;

use super::super::board::Board;
use super::super::drc::engine::RulesError;
use super::{with_rules_texts, FillReport};

pub fn update_board_teardrops_after_edit(
    board: &mut Board,
    path: &Path,
    project: Option<&ProjectFile>,
    rules_text: Option<&str>,
    rules_name: &str,
    anchors: &std::collections::BTreeMap<crate::kiid::Kiid, super::super::teardrop::ZoneAnchors>,
    edit: super::super::teardrop::TeardropEdit,
    other_ids: &std::collections::BTreeSet<crate::kiid::Kiid>,
) -> Result<(), RulesError> {
    let mut outcome = Ok(());
    with_rules_texts(board, path, project, rules_text, rules_name, |board, rules| {
        outcome = super::super::teardrop::update_teardrops_after_edit(board, rules, anchors, edit, other_ids);
        FillReport::done(true, Vec::new())
    });
    outcome
}

pub fn update_board_teardrops(
    board: &mut Board,
    path: &Path,
    project: &ProjectFile,
    rules_text: Option<&str>,
    rules_name: &str,
    other_ids: &std::collections::BTreeSet<crate::kiid::Kiid>,
) -> Result<(), RulesError> {
    let mut outcome = Ok(());
    with_rules_texts(board, path, Some(project), rules_text, rules_name, |board, rules| {
        outcome = super::super::teardrop::update_teardrops_with(board, rules, other_ids).map(drop);
        FillReport::done(true, Vec::new())
    });
    outcome
}

// Port of KiCad 10.0.8 pcbnew/api/api_handler_pcb.cpp (handleSetTitleBlockInfo, handleSetBoardOrigin), with
// pcbnew/tools/pcb_control.cpp (GridSetOrigin) and pcbnew/tools/board_editor_control.cpp (DrillSetOrigin).

use serde_json::{Value, json};

use crate::geom::V2;
use crate::pcb::board::Board;

use super::args::{ArgDef, ArgKind, Args};
use super::commands::CommandDef;
use super::commit::Commit;
use super::CommandError;

pub const SET_TITLE_BLOCK: CommandDef = CommandDef {
    name: "board.set_title_block",
    effects: &[],
    title: "Set the title block of the board",
    description: "Replaces the title, date, revision, company and the nine comments of the board's title block. \
                  An argument that is absent sets that field to the empty text, as the IPC API command does.",
    args: &[
        ArgDef::new("title", ArgKind::Text, "The title."),
        ArgDef::new("date", ArgKind::Text, "The date."),
        ArgDef::new("revision", ArgKind::Text, "The revision."),
        ArgDef::new("company", ArgKind::Text, "The company."),
        ArgDef::new("comment1", ArgKind::Text, "Comment 1."),
        ArgDef::new("comment2", ArgKind::Text, "Comment 2."),
        ArgDef::new("comment3", ArgKind::Text, "Comment 3."),
        ArgDef::new("comment4", ArgKind::Text, "Comment 4."),
        ArgDef::new("comment5", ArgKind::Text, "Comment 5."),
        ArgDef::new("comment6", ArgKind::Text, "Comment 6."),
        ArgDef::new("comment7", ArgKind::Text, "Comment 7."),
        ArgDef::new("comment8", ArgKind::Text, "Comment 8."),
        ArgDef::new("comment9", ArgKind::Text, "Comment 9."),
    ],
    kicad_actions: &[],
    run: set_title_block,
};

pub const SET_ORIGIN: CommandDef = CommandDef {
    name: "board.set_origin",
    effects: &[],
    title: "Set the grid origin or the drill origin",
    description: "Sets the grid origin or the drill and place file origin of the board, in nanometres.",
    args: &[
        ArgDef::new("type", ArgKind::Text, "Which origin: grid or drill.").required().values(&["grid", "drill"]),
        ArgDef::new("point", ArgKind::Point, "The new origin, [x, y] in nanometres.").required(),
    ],
    kicad_actions: &["common.Control.gridSetOrigin", "pcbnew.EditorControl.drillSetOrigin"],
    run: set_origin,
};

pub(crate) fn read_title_block(board: Option<&Board>) -> Value {
    let Some(board) = board else { return json!({ "board_only": true }) };
    let block = &board.title_block;
    json!({
        "title": block.title,
        "date": block.date,
        "revision": block.revision,
        "company": block.company,
        "comment1": block.comments[0],
        "comment2": block.comments[1],
        "comment3": block.comments[2],
        "comment4": block.comments[3],
        "comment5": block.comments[4],
        "comment6": block.comments[5],
        "comment7": block.comments[6],
        "comment8": block.comments[7],
        "comment9": block.comments[8],
    })
}

fn set_title_block(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    commit.edit_board_settings(|settings| {
        let block = &mut settings.title_block;
        block.title = args.opt_text("title").unwrap_or_default().to_string();
        block.date = args.opt_text("date").unwrap_or_default().to_string();
        block.revision = args.opt_text("revision").unwrap_or_default().to_string();
        block.company = args.opt_text("company").unwrap_or_default().to_string();
        for (index, name) in ["comment1", "comment2", "comment3", "comment4", "comment5", "comment6", "comment7", "comment8", "comment9"].into_iter().enumerate() {
            block.comments[index] = args.opt_text(name).unwrap_or_default().to_string();
        }
        Ok(())
    })
}

fn set_origin(commit: &mut Commit, args: &Args) -> Result<(), CommandError> {
    let [x, y] = args.point("point");
    let origin = match (i32::try_from(x), i32::try_from(y)) {
        (Ok(x), Ok(y)) => V2::new(x, y),
        _ => return Err(CommandError::argument("point", "a coordinate is out of range".to_string())),
    };
    let grid = args.text("type") == "grid";
    commit.edit_board_settings(|settings| {
        if grid {
            settings.design.grid_origin = origin;
        } else {
            settings.design.aux_origin = origin;
        }
        Ok(())
    })
}

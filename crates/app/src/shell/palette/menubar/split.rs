use super::*;

pub(super) const SPLIT_MENU: [Item; 7] = [
    L("kelvin.Workspace.splitWithSchematic", "Split with Schematic"), L("kelvin.Workspace.splitWithBoard", "Split with Board"),
    L("kelvin.Workspace.splitWith3d", "Split with 3D Viewer"), Sep,
    L("kelvin.Workspace.toggleSplitLink", "Link Selection"),
    L("kelvin.Workspace.swapSplitSides", "Swap Sides"), L("kelvin.Workspace.closeSplit", "Close Split"),
];
pub(crate) fn split_rows(s: &State) -> Vec<Row> {
    menu_rows(s, &SPLIT_MENU)
}

pub(super) fn offered(s: &State, name: &str) -> bool {
    use crate::shell::workspace::split;
    let partner = match name {
        "kelvin.Workspace.splitWithSchematic" => View::Schematic,
        "kelvin.Workspace.splitWithBoard" => View::Board,
        "kelvin.Workspace.splitWith3d" => View::Board3d,
        "kelvin.Workspace.toggleSplitLink" | "kelvin.Workspace.swapSplitSides" => return split::active(s),
        "kelvin.Workspace.closeSplit" => return s.split.on,
        _ => return true,
    };
    s.ui.view != partner && split::available(s, partner)
}

pub(super) fn paired(s: &State, action: Action) -> Option<bool> {
    let pair = *s.split;
    let paired = |partner| Some(pair.on && pair.holds(s.ui.view) && pair.holds(partner));
    match action {
        Action::SplitWithSchematic => paired(View::Schematic),
        Action::ToggleSplitLink => Some(pair.linked),
        Action::SplitWithBoard => paired(View::Board),
        Action::SplitWith3d => paired(View::Board3d),
        _ => None,
    }
}

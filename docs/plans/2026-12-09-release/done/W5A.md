# W5A Split view, the model
Lane: the lead of group W (Sonnet 5.5)   Branch: t3/w5a-split   Merged into int/W: f215eabe9
Files changed: workspace/split.rs (rewritten), workspace/scenes.rs, workspace/tests.rs, shell/stage.rs, shell/dock.rs, shell/mod.rs, shell/keymap.rs, viewer3d/stage.rs, scene_table.rs, xtask/checks/scene-contract.tsv
Steps done: 1-9   Steps not done: none
Deviations from the package:
- the half rectangles are the pure function `split::halves(free, share)` with `split::rects`, not `Frame::half_rects`: it is testable without a `State`;
- the divider is drawn in split.rs (rule, grip, accent line on hover, keyboard, double press), not through `dock::splitter`, which has no between-panes side.
Tests added (each seen failing with one line of the code broken, then passing restored): the_halves_fill_the_free_rectangle_and_keep_their_minimum, choosing_an_editor_in_a_split_follows_one_rule, a_press_in_the_3d_half_takes_focus_and_keeps_the_selection, the_split_pauses_for_a_single_view_editor_and_resumes, a_split_needs_two_available_views, the_full_width_half_follows_the_focus
Scenes rendered and judged (macOS layout, before the W4A merge): workspace-split, workspace-split-board, workspace-split-full, workspace-split-model-selected, workspace-sync-split, workspace-split-schematic-3d, workspace-split-3d-focused, workspace-split-swapped, split-schematic-board, split-board-3d; 1440x900, and 1280x720 and 960x640 for a subset. Halves, divider and focus mark are right and no panel lies over a half.
Not done by hand: orbit and edit-then-3D-refresh on a real window (no Mac build in this group).
Known limits:
- the 3D half uses KiCad's home camera, which cuts a wide board at the sides in a narrow half; Zoom to Fit frames it;
- the tool strip still centres on the whole canvas and the docks still follow the focused editor's own layout: both are W5B.
Lead's verdict: accepted (own package).

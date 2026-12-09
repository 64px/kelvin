# Kelvin UI audit: themes, singles, staging, missed faults

Consolidation of the eight examiner reports `ui/findings/b0.md` to `b7.md` (1,182 screens, 148 per batch). Written 2026-12-09. Read-only on the repository; code locations are for branch `v02` at `7ea6faf8f` (crates/app and vendor/rune are identical to the audit worktree commit `98a8c364c`).

## Read this first

- 516 finding blocks exist in the eight files (512 parse into findings.json; 4 more have an `x` suffix: UI-b5-07x, UI-b5-30x, UI-b5-46x, UI-b5-47x). The brief says 509; the true count is **516**. Three of the 512 (UI-b3-25, UI-b3-30, UI-b3-45) are stubs the examiner merged into other findings; they sit in the theme of the finding they point to. UI-b5-50 is a systemic note without a block; it is attached to UIT theme "Active modes" and is not counted among the 516.
- 51 themes: 42 product, 7 staging, 2 mixed. By severity: S1 2, S2 35, S3 14. They hold 368 of the 516 findings; 148 are singles; 6 new findings (UI-X-01 to UI-X-06) are in themes.
- **Biggest correction to the examiners:** the "orphan capsule" in 45 or more board pictures (UIT-38) is not a UI artefact. It is the lever of ZIF socket P3 in the demo board, drawn above the Edge.Cuts line. Seven findings blame the product for it. Also: 181 of 1,180 pictures (51 groups) are byte-identical to another scene (UIT-02): states were never staged, and 113 of the 195 D grades are such scenes.
- One examiner finding does not match the picture on disk: UI-b3-14 (update-schematic-from-pcb) describes a blank sheet and a thumbnail board; `snaps/light/update-schematic-from-pcb.png` shows a normal Update Schematic from PCB dialog over the board. It is a single marked "unverified" below. Spot check of 18 other claims against pictures: 17 matched, 1 matched only in part (UI-b4-25, models are present but 54 are missing because of the partial KiCad install).
- Pictures I opened myself (not counting the extra renders of the examiners): 96 screens in 24 contact sheets (four per sheet), 3 full-size views and one 3x crop; code read for every product theme.

## Themes

Order: severity, then number of distinct scenes. "Screens" counts scene names found in the findings' Scenes fields; a theme marked "every dialog" is wider than the named scenes. Class `product` = a real user sees it; `staging` = fault of the snapshot scenes or the audit machine; `mixed` = both.

### UIT-01 Dialogs are fixed-size boxes: they overflow the window, clip their footer and middle rows, or sit half empty
- Severity: S1
- Class: product
- Kind: layout
- Findings: UI-b0-13, UI-b0-14, UI-b0-22, UI-b0-27, UI-b0-40, UI-b1-04, UI-b1-09, UI-b1-15, UI-b1-17, UI-b1-24, UI-b2-38, UI-b2-60, UI-b2-83, UI-b2-88, UI-b2-116, UI-b3-12, UI-b3-18, UI-b3-21, UI-b4-04, UI-b4-06, UI-b4-16, UI-b5-14, UI-b5-22, UI-b5-66, UI-b6-55, UI-b6-67, UI-b6-68, UI-b6-75, UI-b7-03, UI-b7-05, UI-b7-06, UI-b7-18, UI-b7-31
- Screens: 161, for example edit-grids, grid-origin, update-footprints, board-footprint-properties, workspace-bom
- What is wrong: Dialog size is a constant of the dialog, not a function of its content and the window. Tall dialogs (Footprint Properties, Reannotate, Update Footprints, rule editor conditions, preferences pages) run past 900 pt or 640 pt, lose the footer (OK unreachable) or show half-cut rows under the next section. Sparse dialogs (item colors, preferences search results, design-block libraries, about, rule-editor empty state) keep the full size and show 40 to 85 percent blank. At 960x640 they go edge to edge; at 2200x1200 they stay small.
- Where in code: No shared shell. 30 files declare both `const WIDTH` and `const HEIGHT` (69 declare a WIDTH), each with its own hand-built 48 pt header and footer: library_tables/view.rs:13-14 (1240x760), preferences/view.rs:19-20 (980x680), setup/mod.rs:51-52 (1040x620), bom_dialog/view.rs:12-13, pcm_dialog/view.rs:13-14, simulator/view.rs:805 and 27 more. Engine-command dialogs share shell/palette/form.rs:1717 `view(s, form, room)`; `room` comes from shell/palette.rs:30 `DIALOG_CHROME_H = 140` and :792, and the card is capped only when the dialog has a report (form.rs:1766). `rune_kit::Dialog` (vendor/rune-kit/src/dialog.rs:7, has close slot and `fit`) is not used by any of them.
- Fix: One dialog shell in `shell/chrome.rs` (used by all hand-built views and by form.rs): width = clamp(ideal, 480, window-64), height = min(content, window-48), body scrolls with the existing 24 pt edge fade (form.rs:1615), footer pinned, header carries subject and a close button (replaces the Esc keycap). Migrate the 30 fixed-size views one by one; the form.rs fix (compute `room` from the real header, footer and report heights, cap every card) is S and lifts the 77 engine-command dialog definitions under dialogs/pcb and dialogs/sch. Size L.
- Proof: Re-render footprint-properties, board-footprint-properties, reannotate, update-footprints, rule-editor-overlay-hole-to-hole, preferences-3d-raytracing, item-colors-own, design-block-libraries at 1440x900 and 960x640: footer buttons visible, no row cut mid-line, blank area under 25 percent; at 2200x1200 wide dialogs grow to the ideal width.

### UIT-02 181 scenes are byte-identical to another scene: the harness never staged the state the scene name promises
- Severity: S1
- Class: staging
- Kind: harness
- Findings: UI-b0-05, UI-b0-06, UI-b0-07, UI-b1-29, UI-b2-40, UI-b2-95, UI-b3-28, UI-b3-29, UI-b3-35, UI-b3-43, UI-b4-11, UI-b5-08, UI-b5-09, UI-b5-35, UI-b6-48, UI-b6-53, UI-b6-71, UI-b7-01, UI-b7-02, UI-b7-29
- Screens: 144, for example plugin-form, plugin-suggestions, plugin-proposal, plugin-form-dark, plugin-proposal-dark
- What is wrong: md5 of the 1,180 PNGs gives 51 groups holding 181 scenes with the same picture (list in Staging list). Examples: 20 vcs-* states are one "not in a Git repository" card; 14 compare-* states are one error; 17 ds-* scenes plus default, board, checks-not-run, draw-import, inspect-dimension are the plain board; manager-tree-* (7) are one picture; welcome equals welcome-first-run; preferences equals preferences-invalid. The examiners graded these D or C and wrote product findings for states nobody saw.
- Where in code: Harness: crates/app/src/shell/scene_table.rs (2,301 lines) and the per-editor `scenes.rs` staging functions (for example shell/workspace/scenes.rs:40); runner is `--scene/--snap` in crates/app/src/main.rs.
- Fix: Add a harness check (xtask or the snap script) that fails when two scene PNGs have the same md5 unless the scene is tagged `alias`, and give each group the seed listed in the Staging list (git repo with commits, drawing sheet open, group/directive items, rule list, tree menu). Size M.
- Proof: Run the md5 check over the next snapshot sweep: 0 untagged duplicate groups; vcs-changes shows a changed-files list, compare-board shows a canvas.

### UIT-03 The same result is announced two or three times (toast, History pill, status bar, dialog report) and the toast outlives or precedes the action
- Severity: S2
- Class: product
- Kind: feedback
- Findings: UI-b0-21, UI-b0-23, UI-b1-02, UI-b1-07, UI-b1-22, UI-b1-41, UI-b2-03, UI-b2-45, UI-b2-66, UI-b2-97, UI-b4-07, UI-b7-15
- Screens: 77, for example workspace-sync, workspace-sync-off-open, workspace-sync-off-checked, workspace-sync-open, workspace-sync-split
- What is wrong: One edit produces a 320 pt toast over the board corner, a History pill entry, a status-bar line and, when a dialog is open, its own report. Toasts say "done" while the dialog is still open or the carry is not placed, stack three at a time and sometimes contradict the dialog (18 actions pending versus "nothing changed").
- Where in code: shell/toasts.rs:45 `view` (320 pt card, no queue limit); `State::toast` shell/mod.rs:1625 and `toast_applied` :1863; the "answered in place" table shell/words.rs:22 `ANSWERED_IN_PLACE` (21 command prefixes) is the only suppression; History pill shell/history.rs:111; stack mounted at shell/mod.rs:3326.
- Fix: One announcer per event: apply `ANSWERED_IN_PLACE` to every command, drop the toast while a modal owns the result, at most one toast visible, clear on tool or view change. Size M.
- Proof: Re-render generators, update-footprints-report, group-properties, paste-carry, pf-ux-notices: one message per event, none while a dialog or carry is open.

### UIT-04 Panels, cards and pills float over the canvas instead of docking, and Gerber and 3D never reserve room for their side panels
- Severity: S2
- Class: product
- Kind: layout
- Findings: UI-b0-04, UI-b0-49, UI-b1-13, UI-b1-31, UI-b2-89, UI-b3-05, UI-b3-54, UI-b4-12, UI-b6-26, UI-b7-16, UI-X-02
- Screens: 68, for example default, workspace-circuit, workspace-edit, plugin-proposal-sheet, plugin-panel-preview
- What is wrong: Layers, Inspector, Checks, Generator Objects, agent bar, History pill and the Gerber Print, Export and Item panels are absolutely pinned cards drawn over the work. They hide mounting holes, board edges and the item being edited, and change height between states. For Gerber and 3D the canvas inset is zero on the right, so the Print panel (x 1130 to 1430) covers about a quarter of the board and the board does not move.
- Where in code: shell/mod.rs:3270 `view` pins every card with `pin(..)`: Layers/hierarchy at :3308, Inspector/Checks at :3309, History at :3310, agent bar at :3325, toasts at :3326. Canvas room comes from shell/stage.rs:393 `panel_insets`; line :407 sets `right_open = !matches!(view, View::Gerber | View::Board3d) && ...`, so Gerber and 3D never reserve the right column. Fixed widths: shell/layers_panel.rs:23 (240), shell/inspector.rs:28 (296), shell/hierarchy.rs:13 (240). Generator Objects (generators_dialog) and simulator dock are mounted as overlays at shell/mod.rs:3353 and the simulator view.
- Fix: Every side card reports its width to `panel_insets` (add Gerber Print/Export/Item and 3D side panels, Generator Objects, Checks, simulator dock) so the canvas refits beside it; bottom cards (History, agent bar) reserve bottom inset the same way. Cards keep the floating look, the canvas just stops being under them. Size M.
- Proof: Re-render gerber-print, gerber-dcode, generators, checks-drc, plugin-panel-scored, simulator-dock: the board is fully visible beside the open panel, no mounting hole or edge under a card, History pill does not overlap a panel.

### UIT-05 Text is cut with an ellipsis and nothing reveals it: no tooltip, wrap or resize
- Severity: S2
- Class: product
- Kind: component
- Findings: UI-b0-09, UI-b2-49, UI-b2-53, UI-b2-80, UI-b2-90, UI-b2-114, UI-b3-04, UI-b3-20, UI-b4-05, UI-b4-33, UI-b6-15, UI-b6-19, UI-b6-21, UI-b7-19
- Screens: 65, for example plugin-aligned, plugin-failed, plugin-part-form, plugin-stitch-preview, plugin-panel-scored
- What is wrong: Library names, plugin descriptions, check messages (left-truncated so the verb vanishes), file names whose distinguishing tail is cut, table columns and history pills end in "…" with no way to read them; inspector panel is fixed width.
- Where in code: 276 `.truncate()` calls in 109 files; 385 `.help(` tooltips, mostly on icon buttons; no shared helper (no `truncated()` that carries the full text).
- Fix: One `truncated(text, mode)` helper: middle-ellipsis for names and paths, tail for sentences, wrap for messages, always with the full text as tooltip and a copy action. Size M.
- Proof: Re-render footprint-context-menu, checks, gerber-export, footprint-assignment: hover shows the full string; no message loses its verb.

### UIT-06 Paths are typed, absolute and truncated, with no picker, and the home directory leaks into titles and fields
- Severity: S2
- Class: mixed
- Kind: platform
- Findings: UI-b0-51, UI-b1-32, UI-b2-34, UI-b3-50, UI-b5-16, UI-b5-46, UI-b5-46x, UI-b5-56, UI-b6-17, UI-b6-31, UI-b6-44, UI-b6-58
- Screens: 59, for example footprint-3d-models, select-3d-model, agent-bar-empty, microwave-polygon-file, draw-import-browse
- What is wrong: Plot, print, BOM, import and export dialogs ask for a typed absolute path with no Browse; symbol viewer titles are file paths; library tables show 224 rows of absolute paths; a hand-rolled inline file browser shows /Users/<name>/. Part is staging (the audit machine's path), part is product (no picker, path as title).
- Where in code: Path fields built per dialog (shell/plot_board.rs, bom_dialog/view.rs, destination_dialog/, setup/); one `FileDialogOptions` use exists in library_tables/view.rs:5 and the Browse button is wired in few dialogs.
- Fix: One path field component: Browse button (native picker), display "~/..." or last two components, full path on hover, titles never contain a path. Size M.
- Proof: Re-render plot-board, symbol-viewer, generate-bom, symbol-libraries: Browse present, no home directory in titles.

### UIT-07 Primary buttons stay enabled when there is nothing to do, over a visible error, or on zero defaults
- Severity: S2
- Class: product
- Kind: feedback
- Findings: UI-b0-10, UI-b1-01, UI-b5-48, UI-b5-53, UI-b6-49, UI-b6-51, UI-b6-72, UI-b6-73, UI-b7-10, UI-b7-17
- Screens: 50, for example plugin-stitch-preview, plugin-panel-scored, plugin-panel-preview, plugin-running, background-jobs
- What is wrong: Run, Replace Models, Save, Plot, Import and Update stay black and live next to "No changes.", a red error, duplicate pads, invalid references or all-zero constraints. Rule editor saves a 0 mm clearance rule.
- Where in code: Footers are built per dialog; the form engine footer is shell/palette/form.rs:1655 `footer`, hand-built footers in each of the 30 fixed-size dialogs; no shared `primary_enabled` rule.
- Fix: One rule in the dialog shell: primary disabled while the dialog has an error or no change, with the reason as footer text; warnings relabel the primary ("Plot anyway"). Size M.
- Proof: Re-render migrate-3d-models, import-netlist, rule-editor-new-clearance, plot-board-drc, symbol-library-references-invalid: primary greyed with a reason, or labelled for the risk.

### UIT-08 Placement previews and carried ghosts are invisible, hair-thin, stale, or cover the sheet
- Severity: S2
- Class: product
- Kind: canvas
- Findings: UI-b1-33, UI-b1-42, UI-b1-56, UI-b2-02, UI-b2-04, UI-b2-41, UI-b2-58, UI-b4-03, UI-b4-17, UI-b4-19, UI-b7-13
- Screens: 48, for example agent-ghost-added, proposal, draw-rectangle, draw-circle, draw-textbox
- What is wrong: Rectangle, circle, text box, table and dimension first-click previews show nothing; carried paste items show frozen coordinates; the imported sheet ghost covers the whole sheet; added-item ghost is invisible; pad placement preview covers the pads it sits among.
- Where in code: Preview drawing in crates/app/src/shell/tools/ (sheet_draw.rs, pad_tool.rs, draw tools) and the ghost painter in shell/ghost_diff.rs; stroke width is the model width (0.381 mm) so it is sub-pixel at fit zoom.
- Fix: One screen-space preview style: 2 px outline, 50 percent fill, endpoint markers, live coordinates; shared by all draw and carry tools. Size M.
- Proof: Re-render draw-rectangle, draw-dim-aligned, paste-carry, sheet-tool-rectangle, footprint-pad-place: the shape being drawn is visible at fit zoom.

### UIT-09 Engine identifiers, UUIDs, snake_case keys and internal codes appear as labels
- Severity: S2
- Class: product
- Kind: words
- Findings: UI-b1-11, UI-b1-30, UI-b1-58, UI-b3-31, UI-b3-46, UI-b4-15, UI-b5-19, UI-b5-51, UI-b5-54, UI-b7-23
- Screens: 47, for example import-netlist, import-netlist-browse, proposal, agent-ghost, agent-ghost-removed
- What is wrong: Agent proposals print `item.move dx 2.54, ids C1`; import-netlist prints zero UUIDs; forms print "Engine command" in the header; jobsets print `pcb_export_gerbers`; padstack tables print F.SilkS codes; advanced config prints PascalCase keys; model editor prints DFAST, VBIC. The glossary (docs/polish/glossary.md) bans these.
- Where in code: shell/palette/form.rs:1725 (`"Engine command"` tag), shell/palette.rs:34 `ENGINE_META`, shell/agent.rs proposal text, project_manager/jobset.rs (job kind ids), advanced_config_dialog/view.rs.
- Fix: A display-name layer at the label boundary (glossary map) used by forms, jobsets, proposals and tables; engine ids only in the log. Size M.
- Proof: Re-render proposal, import-netlist, manager-jobset, board-setup-stackup: no dotted id, UUID or snake_case.

### UIT-10 The audit machine leaks into product states: no ngspice, partial 3D models, no Git repo, locked output folder
- Severity: S2
- Class: staging
- Kind: harness
- Findings: UI-b3-44, UI-b3-45, UI-b4-25, UI-b6-24, UI-b6-27, UI-b6-29, UI-b6-30, UI-b6-35
- Screens: 42, for example manager, manager-files, manager-jobset, manager-clone, welcome-dark
- What is wrong: The simulator shows "The simulator library is missing" in every state (which is the correct product answer), so 25 simulator scenes collapse to 5 pictures; the 3D "54 3D models not found" pill and bare boards come from the partial KiCad install (3D folders after Transformer_THT missing); manager says "No recent projects" while a project is open; 3d-capture hits "Permission denied" writing next to the project.
- Where in code: Environment of the harness machine (AGENTS.md: partial KiCad install, no libngspice, sandboxed output folder); stand-in ngspice library is not wired into the snap runner.
- Fix: Give the snap runner a stand-in ngspice library, a full 3D model folder (or a small model set), a recent-projects list and a writable output folder. Size M.
- Proof: simulator-tran shows a plot, simulator-dark differs from simulator-ac, 3d-raytraced shows no "not found" pill, manager lists recent projects.

### UIT-11 Hover, selected, active, disabled, read-only and edited are separated by 3 percent alpha steps, so states cannot be told apart
- Severity: S2
- Class: product
- Kind: theme
- Findings: UI-b0-18, UI-b1-43, UI-b2-35, UI-b2-77, UI-b2-84, UI-b2-111, UI-b2-112, UI-b4-27, UI-b5-25, UI-b5-30x, UI-b5-37, UI-b6-45, UI-b6-50, UI-b6-63, UI-b7-09, UI-b7-20
- Screens: 42, for example control-states, pin-alternates, microwave-polygon-file, tune-settings, tune-settings-target
- What is wrong: Selected rows are a pale wash equal to hover; selected symbols turn grey like a disabled item; beige read-only fields look disabled but are editable (tuning settings, palette forms); disabled controls under an off switch look enabled; danger resets look disabled; segmented selections are near invisible; orange means on, edited, focus and caret.
- Where in code: Tokens in theme/colors.rs: porcelain `hover` ink at 0.04 (:109), `active` 0.07 (:110), `accent_wash` ink at 0.07 (:117); same three values are the selected and pressed state in `well`, rows and segmented pills; disabled is `.opacity(0.4)` per call site (project_manager/new.rs, many).
- Fix: Define the ladder once in the Colors token set: selected = accent wash plus 2 pt leading bar or check, hover half of that, disabled = 45 percent ink with no fill, read-only = no border, edited = left bar; focus ring a different hue from the on-state. Size M.
- Proof: Re-render control-states, footprint-viewer, symbol-selected, tune-settings, preferences-maintenance: each state is distinguishable at 100 percent without hover.

### UIT-12 Dark theme: primary buttons turn pale blue, selection washes vanish, canvases sink to near-black
- Severity: S2
- Class: product
- Kind: theme
- Findings: UI-b0-35, UI-b1-34, UI-b1-61, UI-b3-42, UI-b6-76, UI-b7-21
- Screens: 41, for example plugin-panel-preview-dark, plugin-fab-written-dark, assembly-dark, plugin-proposal-dark, plugin-form-dark
- What is wrong: Light primary is black ink; dark primary is the sky-blue accent. Dialogs lose their edges, selection washes disappear, the accent changes hue between themes.
- Where in code: theme/colors.rs:84 (dark `primary` = accent, oklch 0.82/0.085/232) versus :118 (light `primary` = ink); `accent` differs by theme (:81 sky blue vs :115 orange).
- Fix: Define `primary` as a token pair with equal contrast role in both themes (white-on-ink in dark), keep one accent hue. Size S.
- Proof: Re-render zone-manager, change-symbols, increment and welcome in dark: same primary look, edges visible.

### UIT-13 Canvas text collides with graphics: fields drawn through bodies, net names inside copper, hidden fields shown
- Severity: S2
- Class: product
- Kind: canvas
- Findings: UI-b0-32, UI-b0-44, UI-b3-57, UI-b4-18, UI-b5-05, UI-b7-08, UI-b7-14, UI-b7-30
- Screens: 35, for example symbol-point-editor, chooser-header, net-colors-shape, layer-viewports, layer-viewport-switcher
- What is wrong: Value and reference text sit behind or across symbol bodies (symbol-open), hidden fields render, red silkscreen text sits on blue copper, pad numbers are punched through by drill holes, net-colour labels print inside copper.
- Where in code: Text pass in crates/render (scene text layer order) and the symbol and footprint painters; hidden-field filter in the symbol editor scene builder.
- Fix: Text collision pass: fields above graphics with a halo, offset outside body and pad bounding boxes, hidden fields never drawn. Size M.
- Proof: Re-render symbol-open, symbol-hidden-shown, footprint-edit-library, net-colors: no overlapped glyphs.

### UIT-14 Board and Schematic Setup are 25-page dialogs without search, with empty pages and cramped tables
- Severity: S2
- Class: product
- Kind: flow
- Findings: UI-b3-36, UI-b3-38, UI-b3-41
- Screens: 35, for example board-setup, board-setup-constraints, board-setup-sizes, board-setup-netclasses, board-setup-severities
- What is wrong: No search across pages, clipped sections, headers and units cramped, schematic pages emptier than board pages.
- Where in code: setup/mod.rs:51-52 (1040x620) and setup/ pages.
- Fix: Searchable settings, grouped sections, dirty markers, scroll bar. Size L.
- Proof: Re-render board-setup, board-setup-netclasses, schematic-setup at 960x640: footer reachable, search present.

### UIT-15 Scrolling lists and tables give no cue that more rows exist: no scrollbar at rest, rows cut mid-line, no count or position
- Severity: S2
- Class: mixed
- Kind: component
- Findings: UI-b0-25, UI-b2-108, UI-b3-51, UI-b3-60, UI-b5-26, UI-b5-55, UI-b6-13
- Screens: 34, for example nets, net-display-options, nets-filtered, assembly-nothing, parts-offline
- What is wrong: Lists end in a half-cut row or at a panel edge. rune uses overlay scrollbars that are invisible until scrolled (and the preference "Show scrollbars in editors" is unchecked by default), so a still picture and a real user at rest see no cue. The 24 pt edge fade exists in form dialogs only.
- Where in code: Hand-built scroll regions in about 70 views (`.scroll(rune::ScrollSpec ..)`); the only fade is shell/palette/form.rs:1615 and :1738 `scroll_edge_fade(24.0)`; scrollbar rendering in vendor/rune-kit/src/scroll_bar.rs.
- Fix: Make `scroll_edge_fade` and a rest-state thin scrollbar part of the scroll container default (one change in rune `ScrollSpec`), snap list height to whole rows. Size M.
- Proof: Re-render nets, search-pane, board-setup, manager-template-recent, preferences-hotkeys, footprint-viewer: every overflowing list shows a bottom fade or a scrollbar thumb, last visible row is whole or fully faded.

### UIT-16 The inspector is a fixed 296 pt column: labels and values truncate and cannot be widened
- Severity: S2
- Class: product
- Kind: layout
- Findings: UI-b0-03, UI-b2-24, UI-b3-26
- Screens: 31, for example default, workspace-edit, selection, sheet-resize-editor, move-free-pad
- What is wrong: Value cells end in "…" (sheet name, footprint library, net), labels truncate, units and toggles mix; the column cannot be resized.
- Where in code: shell/inspector.rs:28 `WIDTH = 296.0`; rows built in shell/inspector.rs:381 `view` with fixed label width; right inset returned at shell/stage.rs:415.
- Fix: Resizable inspector (drag edge, persisted), label column auto-sized, values wrap to two lines or tooltip. Size M.
- Proof: Re-render inspect-sheet-path, inspect-track, footprint-pad-point-editor at 296 and 420 pt: no truncated value.

### UIT-17 Active modes are never named on screen: highlight, XOR, sketch, flip, opacity, zone mesh, rule-area hatch
- Severity: S2
- Class: product
- Kind: feedback
- Findings: UI-b2-27, UI-b4-01, UI-b4-32, UI-b5-01, UI-b5-03, UI-b5-20, UI-b5-50
- Screens: 28, for example footprint-rule-area, sheet-net-probe, sheet-net-highlight, sheet-net-highlight-thick, sheet-net-highlight-members
- What is wrong: The canvas changes (net highlighted, layers XORed, zones triangulated, hatch fills the board) and nothing says which mode is on or how to leave it. UI-b5-50 is the examiner's systemic note (no heading block in b5.md).
- Where in code: Mode state lives in `State` flags (net highlight in shell/net_navigator.rs, gerbview display modes in gerbview/panel.rs:139, board zone display); no shared mode chip.
- Fix: A mode chip near the canvas corner naming each active mode with its exit ("Highlight VCC · Esc clears"). Size M.
- Proof: Re-render sheet-net-highlight, gerber-sketch-all, board-zone-triangulated: a chip names the mode.

### UIT-18 Staged states exist but the picture shows nothing of them (not byte-identical, state invisible)
- Severity: S2
- Class: staging
- Kind: harness
- Findings: UI-b0-31, UI-b0-33, UI-b0-43, UI-b1-39, UI-b1-47, UI-b1-52, UI-b1-60, UI-b2-12, UI-b2-17, UI-b3-33, UI-b6-23, UI-b6-40, UI-b6-59
- Screens: 27, for example sheet-image-point-editor, plugins-menu, plugins-toolbar, plugins-run, dogbone-corners-no-slots
- What is wrong: The scene runs but the staged object is off screen, 1.7 mm wide, or not selected: reference image 1.6933 mm, plugin menu scenes without a menu, dogbone no-slots still showing slots On, route-selected staging the draw tool, inspect-error showing a normal inspector, pin-function search with no result, export-empty and export-failed looking like the working dialog. The product may be fine; the scene cannot tell.
- Where in code: Scene functions named in crates/app/src/shell/scene_table.rs for plugins-menu, force-show-fields, route-selected, craft-rubber, break-track-locked, reference-image-carry, table-cell-point-editor, inspect-error, footprint-assignment-pins, export-empty.
- Fix: Per scene: seed a size and position the picture can show (reference image 60 mm, selection set, open menu, error injected) and add a visible-difference check against the base scene (pixel diff above a threshold). Size M.
- Proof: Each listed scene differs from its base scene by more than 1 percent of pixels in the intended region.

### UIT-19 A modal dialog and the docked inspector edit the same object at once
- Severity: S2
- Class: product
- Kind: flow
- Findings: UI-b0-37, UI-b1-26, UI-b2-43, UI-b2-46, UI-b3-27, UI-b3-30, UI-b3-32, UI-b4-23
- Screens: 22, for example zone-properties, zone-properties-hatched, convert-to-zone, rule-area-properties, rule-area-properties-placement
- What is wrong: Footprint, zone, rule area, pad, via, track, table, text item and image properties are editable in the inspector and again in a modal that covers it. Values can disagree (Scale 0.5 in the dialog, 1 in the inspector). KiCad users expect the dialog; Kelvin's design bar says inline first.
- Where in code: Dialogs: dialogs/pcb/footprint_properties.rs:61, dialogs/pcb/board_footprint_properties.rs:50 and the pad, via, track, zone, table, text-item dialogs; inspector shell/inspector.rs:381.
- Fix: Inspector is the editor; the dialog stays only as an "advanced" overflow with the inspector suspended while it is open. Size L.
- Proof: Re-render board-footprint-properties, table-properties, image-properties: no second editing surface, or the inspector shows a lock while the modal is open.

### UIT-20 Preferences pages are misfiled, duplicated and unnamed
- Severity: S2
- Class: product
- Kind: flow
- Findings: UI-b5-15, UI-b5-36, UI-b5-40, UI-b5-42, UI-b5-44, UI-b5-45
- Screens: 22, for example preferences, preferences-hotkey-options, preferences-dimming, preferences-mouse, preferences-mouse-resets
- What is wrong: Sidebar repeats group and leaf names and is cut at the bottom; Simulator holds touchpad gestures; Footprint and Drawing Sheet Display pages are identical and never name their editor; five colour-page layouts; footprint Origin page has no origin control.
- Where in code: preferences/ (page registry and sidebar in preferences/view.rs).
- Fix: Rebuild the page tree once: one name per page with the editor in the heading, one colour-page layout. Size L.
- Proof: Re-render preferences-footprint-display, preferences-drawing-sheet-display, preferences-simulator: each page names its editor and content matches its title.

### UIT-21 Fit-to-view ignores text and fields, so previews and edge-on views are cropped or tiny
- Severity: S2
- Class: product
- Kind: canvas
- Findings: UI-b2-21, UI-b2-31, UI-b2-79, UI-b4-24, UI-b5-10, UI-b6-14, UI-b6-16
- Screens: 20, for example footprint-dimensions, footprint-point-editor, footprint-text-box-point-editor, footprint-dimension-point-editor, footprint-rule-area
- What is wrong: Footprint previews are zoomed past fit (REF** cropped), page fit leaves the board tiny, edge-on 3D framing is mostly empty, viewer previews overflow their frame.
- Where in code: shell/pcb.rs:693 `zoom_to_fit_extent`, shell/stage.rs `fit`, canvas/mod.rs:135 `fit`; viewer previews in footprint_viewer/ and chooser.rs.
- Fix: Fit includes text and fields with margin; previews use the same fit with a minimum margin. Size S.
- Proof: Re-render place-footprint-chooser, footprint-viewer, gerber-page-zoom: whole footprint with REF** visible.

### UIT-22 Toolbars are icon-only and menus hide behind a "…" overflow
- Severity: S2
- Class: product
- Kind: component
- Findings: UI-b0-46, UI-b2-22, UI-b2-50, UI-b3-02, UI-b4-02
- Screens: 20, for example toolbar-icons-large, plugins-toolbar, board-tools-flyout, schematic-tools-flyout, default
- What is wrong: Fifteen to twenty unlabeled glyphs per strip at mixed sizes; the whole menu bar is one overflow button in the footprint editor; no names visible at rest.
- Where in code: Strips: shell/board_strip.rs, gerbview/strip.rs, viewer3d/strip.rs, shell/sheet_strip.rs, symbol_editor::tool_strip; icon buttons shell/chrome.rs:175 `icon_button`.
- Fix: Labels on hover are not enough: show a name chip for the active tool, group tools with separators, give the overflow menu names. Size M.
- Proof: Re-render default, 3d, gerber-front, footprint-tools-menu: active tool named, overflow shows labelled items.

### UIT-23 Checkboxes, radios and switches are drawn by hand in a dozen places, and a radio is a round check mark
- Severity: S2
- Class: product
- Kind: component
- Findings: UI-X-01, UI-X-03, UI-b3-47, UI-b5-24, UI-b6-03
- Screens: 19, for example gerber-print, confirm-unsaved, control-states, edit-text-graphics, update-footprints
- What is wrong: Print uses one 16 pt orange control for both: checkbox is a rounded square with a tick, radio is a circle with the same tick. Command dialogs draw their own 28x16 switch and add the word "On" or "Off" (ten rows of "On"). Jobset toggles read as buttons; agent rows mix glyphs.
- Where in code: 12 `CHECK_SMALL` hand-built tick controls (gerbview/print.rs:95 `checkbox(on, round, c)`, project_manager/new.rs:90, start_wizard/view.rs:70 `radio_mark` and :79 `tick`, shell/layers_panel.rs, shell/agentbar/view.rs, palette/form.rs) against `rune_kit::Checkbox` (75 uses) and `RadioItem` (17 uses); switch at shell/palette/form.rs:1343 `toggle_field`, words at :1347.
- Fix: Use rune_kit Checkbox, RadioItem and Switch everywhere; radio gets a dot, not a tick; no On/Off words. Size M.
- Proof: Re-render gerber-print, confirm-unsaved, edit-text-graphics, start-wizard-agents: radios round with a dot, checkboxes square, switches without words.

### UIT-24 Menus and popovers open off-screen, far from the click, or over the thing they act on
- Severity: S2
- Class: product
- Kind: layout
- Findings: UI-b0-12, UI-b2-48, UI-b2-57, UI-b2-107, UI-b2-124, UI-b2-127, UI-b4-20, UI-b6-70
- Screens: 19, for example grid-menu, footprint-context-menu, context-menu, show-context-menu, context-select
- What is wrong: The grid menu opens below the window; the footprint context menu is taller than the window; cascades cover the inspector; net and pin popovers float far from the pin; violation context menu opens away from its row.
- Where in code: shell/palette/menu.rs:1311 `view(s, window, anchor)` places menus; popovers in shell/sheet_pin.rs and chooser.rs use their own placement.
- Fix: One placement engine: flip at edges, cap height with scroll, anchor to the trigger, never cover the selected object. Size M.
- Proof: Re-render grid-menu, footprint-context-menu, context-select, sheet-pin-form: menu fully inside the window next to its trigger.

### UIT-25 A dialog opens over a dialog, giving two OK/Cancel pairs and two Escape targets
- Severity: S2
- Class: product
- Kind: flow
- Findings: UI-b0-39, UI-b1-27, UI-b2-54, UI-b5-29, UI-b5-47, UI-b5-59, UI-b6-33, UI-b6-52, UI-b6-69, UI-b7-07
- Screens: 19, for example chooser-columns, text-item-properties-footprint, table-properties-syntax-help, preferences-footprint-layer-names, preferences-grid-list
- What is wrong: Choose Footprint over Text Item Properties, Syntax Help over Table Properties and the rule editor, Library Options over Library Tables, Simulation Model Editor over Symbol Properties, Import Settings over Schematic Setup, layer mapping over import. The design bar forbids dialog-over-dialog.
- Where in code: Each nested dialog is its own `Option<Dialog>` field on `State` opened from another (shell/mod.rs:3353 to :3377 mounts more than 20 dialogs); no modal stack abstraction in the app.
- Fix: Steps inside one dialog, a popover or inline section for pickers and help, progress as a non-modal panel. Size L.
- Proof: Re-render text-item-properties-footprint, table-properties-syntax-help, symbol-properties-sim-model, schematic-setup-import: single modal.

### UIT-26 Point-editor handles are a few pixels and construction geometry overwhelms the edited shape
- Severity: S2
- Class: product
- Kind: canvas
- Findings: UI-b0-15, UI-b0-29, UI-b0-30, UI-b2-13, UI-b2-18, UI-b2-19, UI-b2-23
- Screens: 18, for example point-editor-arc-keep-radius, point-editor, point-editor-angles, point-editor-fixed-length, point-editor-arc-keep-center
- What is wrong: Handles are smaller than a pointer, unlabeled and sometimes absent; angle and radius construction circles dwarf the shape; keep-radius shows no arc; debug text prints onto the canvas.
- Where in code: shell/vertex_pane.rs:250 `overlay` and the point-editor handle painter in shell/tools/.
- Fix: Screen-space handles (10 pt drawn, 24 pt hit), construction geometry faint and clipped, labels in backed pills, debug text behind a flag. Size M.
- Proof: Re-render point-editor-arc-keep-radius, reference-image-point-editor, footprint-pad-point-editor: handles visible and the edited shape dominant.

### UIT-27 Confirm dialogs flip button order and default, make the destructive choice the black primary, and use inconsistent icons
- Severity: S2
- Class: product
- Kind: flow
- Findings: UI-b2-120, UI-b3-49, UI-b6-06, UI-b6-60, UI-b6-61, UI-b6-62
- Screens: 17, for example hotkeys-conflict, manager-locked, manager-overwrite, start-wizard-cancel, confirm-is-ok
- What is wrong: Save is left of Cancel in one dialog, right in the next; Enter triggers Discard or Replace; warning shows a red cross; four buttons at one weight in Unsaved.
- Where in code: shell/confirm.rs:198 `buttons(..., default)` and :703 `view`; each caller passes its own order and default.
- Fix: Default is always the rightmost, Enter never destructive, labels carry scope and count, one icon per severity. Size S.
- Proof: Re-render confirm-unsaved, confirm-revert, manager-overwrite: same order and icon rules.

### UIT-28 Errors land in the footer instead of at the field, and some are wrong
- Severity: S2
- Class: product
- Kind: feedback
- Findings: UI-b1-14, UI-b1-21, UI-b2-36, UI-b2-113, UI-b2-115, UI-b3-39, UI-b6-43
- Screens: 17, for example outset, outset-error, outset-presets, outset-layer, draw-import-form
- What is wrong: The footer says "Correct the marked field." while the field is unmarked; offset says "expected an integer" for a 2.54 mm field; setup errors are hints, not errors.
- Where in code: shell/palette/form.rs:1655 `footer` and `check` :906 (validation messages by type).
- Fix: Red border and inline message at the field from the real validator, footer as summary only. Size S.
- Proof: Re-render offset, palette-form-error, draw-import-error: message under the field, correct wording.

### UIT-29 Errors print raw OS, engine or driver text with no cause and no next step
- Severity: S2
- Class: product
- Kind: words
- Findings: UI-b0-08, UI-b3-48, UI-b4-28, UI-b4-31, UI-b5-41, UI-b5-52, UI-b5-57
- Screens: 17, for example plugin-panel-written, plugin-fab-written, plugin-fab-written-dark, assembly, assembly-dark
- What is wrong: Python tracebacks in Preferences, unixODBC strings, "os error 13" with a full path, git output, index.js line numbers and "Failed to create file." with empty Messages reach the screen as the message.
- Where in code: Error toasts are built from `err.to_string()` at the call site (3d-capture at viewer3d/studio.rs:444 passes the OS message straight to `toast`; bom run in bom_dialog/, vcs clone, plugin host); `State::toast_refusal` shell/words.rs:107 is the only presenter and is used for engine refusals only.
- Fix: One error presenter: sentence-case cause, named recovery button, raw text behind "Details" and in the log. Size M.
- Proof: Re-render 3d-capture, preferences-action-plugins, database-settings-unreachable, manager-clone-error: a sentence and a button, raw text collapsed.

### UIT-30 Destructive buttons sit beside routine ones at equal weight
- Severity: S2
- Class: product
- Kind: flow
- Findings: UI-b1-20, UI-b2-98, UI-b7-26
- Screens: 11, for example footprint-checker, footprint-checker-chosen, drc-path, checks-detail, checks-comment
- What is wrong: Footprint Checker offers Delete with no marker chosen, the violation card puts Delete next to its label, Pin Table's toolbar is destructive by default.
- Where in code: footprint_editor checker, shell/checks.rs detail card, pin_table/view.rs.
- Fix: Separate destructive actions, require a selection, confirm with undo toast. Size S.
- Proof: Re-render footprint-checker, drc-path, symbol-pin-table: delete is disabled without a target and visually separate.

### UIT-31 Long work shows no progress, count or cancel
- Severity: S2
- Class: product
- Kind: feedback
- Findings: UI-b1-53, UI-b2-51, UI-b5-65, UI-b6-12
- Screens: 11, for example route-autoroute-failed, route-autoroute-running, autoplace-progress, remote-panel-showing, remote-panel-preparing
- What is wrong: Autoroute, autoplace, remote symbol preparing and sign-in give no percentage, spinner or Cancel.
- Where in code: shell/autoplace.rs, remote_symbols/view.rs, remote_panel/, route job in shell/job_run.rs.
- Fix: One progress row with count and Cancel used by every job. Size M.
- Proof: Re-render route-autoplace-running, autoplace-progress, remote-symbols-signing-in: count and Cancel.

### UIT-32 The Checks panel counts and verdicts disagree with each other
- Severity: S2
- Class: product
- Kind: feedback
- Findings: UI-b2-91, UI-b2-99, UI-b2-100, UI-b2-101, UI-b2-102, UI-b2-104
- Screens: 9, for example checks, drc, checks-filtered, checks-parity, checks-ignored
- What is wrong: Header, tabs and toast show different counts (44 versus 0 when filtered), "No errors" while 41 violations are one tab away, resolution cards contradict their own header, unlabeled severity counters.
- Where in code: shell/checks.rs:715 `view` and shell/checks/ (counting model per tab).
- Fix: One counting model shared by header, tabs and toast, labelled counters. Size M.
- Proof: Re-render checks, checks-filtered, checks-parity, checks-inspect-clearance: counts agree everywhere.

### UIT-33 Multi-selection inspector is a wall of "Mixed" and the mixed-value sentinel has three spellings
- Severity: S2
- Class: product
- Kind: state
- Findings: UI-b0-50, UI-b2-16, UI-b2-52, UI-b2-126
- Screens: 9, for example move-free-pad, symbol-point-editor, sheet-resize-editor, control-states, table-cells-selected
- What is wrong: Selecting several objects shows Mixed for nearly every field and hides the list of objects; "Mixed", "-" and empty mean the same thing in different places.
- Where in code: shell/inspector.rs:381 `view` and `switch` :67; mixed rendering in shell/inspector/.
- Fix: Member list first, common fields only, one "- mixed -" spelling, empty shown as "(none)". Size S.
- Proof: Re-render autoplace-selected, table-cells-selected, context-zone: member list present, one spelling.

### UIT-34 Escaped net names ("/VPP{slash}MCLR") reach labels, titles and panels
- Severity: S2
- Class: product
- Kind: words
- Findings: UI-b1-62, UI-b2-73
- Screens: 9, for example old-skool-via-color, old-skool-via-color-off, force-show-fields, force-show-fields-off, generators
- What is wrong: KiCad stores `{slash}`; Kelvin prints it in inspector titles ("/VPP{slash}MCLR"), generator rows ("/VPP(slash)MCLR") and canvas labels, next to the unescaped net on the same screen.
- Where in code: Net display in shell/inspector.rs, generators_dialog/ and the canvas label painter; no shared `display_net` function.
- Fix: Unescape at the display boundary with one function used by every surface. Size S.
- Proof: Re-render tune-drag, generators, old-skool-via-color: "/VPP/MCLR" everywhere.

### UIT-35 Ghosted and selection-dimmed boards collapse to near-white or near-black mud
- Severity: S2
- Class: product
- Kind: canvas
- Findings: UI-b2-61, UI-b2-106, UI-b2-123
- Screens: 8, for example paste-carry, draw-via, draw-dim-aligned, ds-all, board
- What is wrong: When the board is dimmed for carry, inspect or context menus, unselected content is almost invisible, in both themes, so the user cannot see what to act on.
- Where in code: Dim/ghost alpha in the canvas scene (crates/render scene ghost style, shell/ghost_diff.rs) and the dimming applied by `shell/tools/` while a tool is active.
- Fix: Dim only unselected items by a fixed legible amount with a substrate luminance floor. Size S.
- Proof: Re-render paste-carry, checks-inspect-empty, context-menu in both themes: dimmed items still readable.

### UIT-36 Grid and origin settings live on four surfaces and contradict each other
- Severity: S2
- Class: product
- Kind: state
- Findings: UI-b3-23, UI-b3-25, UI-b5-39, UI-b5-43
- Screens: 8, for example context-grid, footprint-dialog-display-origin, footprint-editor-display-origin, inspect-via-display-origin, preferences-pcb-grids
- What is wrong: Status bar, context menu, Preferences grids pages and the origin dialogs each show a different "current grid"; the Preferences grid page shows three selected grids at once and draws the same values twice.
- Where in code: Status bar shell/hud.rs:150; shell/origin.rs; preferences/ grids pages; dialogs for display origin.
- Fix: One grid model, one editor (Preferences), a single read-only readout elsewhere. Size M.
- Proof: Re-render preferences-pcb-grids, preferences-grid-list: one selected grid, matches the status bar.

### UIT-37 Two scenes fail to render
- Severity: S2
- Class: staging
- Kind: harness
- Findings: UI-b5-47x, UI-b6-54
- Screens: 2, for example symbol-libraries-nested, import-non-kicad-board-ready
- What is wrong: symbol-libraries-nested and import-non-kicad-board-ready have a .err file and no picture; the second panics on a missing reference file.
- Where in code: Harness staging for those scenes in crates/app/src/shell/scene_table.rs and the import and library-table scene functions.
- Fix: Fix the staging (missing reference file) and keep the scenes in the sweep. Size S.
- Proof: Both scenes produce a PNG without an .err file.

### UIT-38 The "orphan capsule" is the P3 ZIF lever of the demo board, not a UI artefact
- Severity: S3
- Class: staging
- Kind: harness
- Findings: UI-b0-02, UI-b1-37, UI-b2-01, UI-b2-62, UI-b2-94, UI-b5-02, UI-b7-32
- Screens: 108, for example default, workspace-tabs, workspace-split, workspace-split-board, workspace-sync-off
- What is wrong: Seven findings call a black vertical capsule that hangs over the top edge of the board a stray UI element. The wide render (extra-b2/wide/ds-all.png) shows it joined to the body of footprint `footprints:40tex-Ell600` (P3, at 175.26, 50.8 mm in pic_programmer.kicad_pcb) and its courtyard: it is the ZIF socket lever, real board geometry above the Edge.Cuts line. Nothing is anchored to the window.
- Where in code: Data: ~/kelvin-build/audit/proj/pic_programmer/pic_programmer.kicad_pcb, footprint P3. No app code involved. Minor real effect: the default fit (shell/stage.rs `fit`, shell/pcb.rs:693 `zoom_to_fit_extent`) includes the lever, so the board top sits close to the chrome.
- Fix: Close all seven findings as not a product fault. Harness: add a note to the scene brief that P3 draws a lever outside the outline, or audit a board without off-outline geometry. Optional product tweak: fit view that ignores off-outline silkscreen. Size S.
- Proof: Open pic_programmer in KiCad: the same capsule is attached to P3. No change expected in Kelvin renders.

### UIT-39 Canvas hint pills repeat the status bar, cover geometry, and every draw tool opens with "0.381 mm ·"
- Severity: S3
- Class: product
- Kind: feedback
- Findings: UI-b0-45, UI-b1-50, UI-b1-51, UI-b2-06, UI-b2-63, UI-b2-64, UI-b7-12
- Screens: 38, for example pick-tool, pick-tool-done, route-drag-ratsnest, move-reference, move-individually
- What is wrong: A floating tooltip beside the cursor says what the status bar already says ("click to place a point" and "Place Point · click to place a point"), covers pads and tracks, and leads with the line width. Footprint Draw shows three conflicting hints at once. Leader hint reads "a form takes the text".
- Where in code: shell/tools/mod.rs:1322 `overlay` (hint pill) and the status text in shell/hud.rs:150 `status`; width prefix is built in the draw tool hint strings under shell/tools/.
- Fix: Hint pill only for the first use of a tool or when the status bar is hidden; status bar owns the sentence; options (width, layer) go in a separate segment. Size S.
- Proof: Re-render draw-point, draw-leader, route-tool, footprint-draw: one hint location, no width prefix, nothing over the cursor target.

### UIT-40 Numbers speak several dialects: 2 to 6 decimals, mixed units, no unit in the field
- Severity: S3
- Class: product
- Kind: density
- Findings: UI-b0-41, UI-b0-52, UI-b2-20, UI-b2-32, UI-b4-14, UI-b5-28, UI-b5-34
- Screens: 31, for example search-pane, search-pane-zones, search-pane-drills, search-pane-symbols, search-pane-labels
- What is wrong: Inspector shows 110.4900 mm, dialogs 12.5, move dialogs six decimals, custom page size absurd precision, speed numbers without units, line width "0 mils".
- Where in code: Number formatting is scattered: shell/palette/form.rs:362 `exact_length`, shell/inspector.rs, status bar shell/hud.rs:150; no single formatter.
- Fix: One formatter (mm 3 decimals trimmed, tabular figures, unit inside the field) used by inspector, dialogs, status bar and tables. Size M.
- Proof: Re-render move-exact, page-settings-board, inspect-track, preferences-mouse: one precision rule, units shown.

### UIT-41 The top strip is three independent pills with no title bar: traffic lights misaligned, no drag region, right pill clipped at 960 pt and ignores Windows caption buttons
- Severity: S3
- Class: product
- Kind: chrome
- Findings: UI-b0-01, UI-b0-19, UI-b0-34, UI-b2-59, UI-b3-58, UI-b7-22, UI-X-05
- Screens: 26, for example board, default, update-footprints, workspace-tabs, workspace-sync-off
- What is wrong: Tab pill, tool strip and search pill float in a 48 pt band. Kelvin never places the macOS traffic lights (examiner b0 measured them at y 8 to 22 in --chrome renders; the stills I opened do not draw them, so this rests on that measure and the code) while the identity pill is centred at y=30; there is no drag region; at 960 pt the search pill is clipped. Only the leading inset is read: on Windows and Linux the caption buttons sit on the right where the search pill is pinned.
- Where in code: shell/mod.rs:3291 `lead = e.max(cx.titlebar_inset() + 8.0)` reads only the leading inset; identity pill pinned at :3306 (`hud::identity`, shell/hud.rs:54) and search pill at :3307 (`hud::search_trigger`, hud.rs:97) with `pin(None, Some(e), Some(e), None)`. `Cx::chrome_insets()` (vendor/rune/src/runtime/cx.rs:157) is never called; no `traffic_lights` position is set anywhere in crates/app. The same `lead` logic is copied in vcs/compare/view.rs:687.
- Fix: One 44 pt top bar component: traffic lights placed at the bar centre via the window chrome option, drag region on every empty pixel, leading and trailing insets from `chrome_insets()`, tabs collapse into the existing overflow before the search pill clips. Size M.
- Proof: Render default with --chrome at 1440x900 and 960x640 and a Windows run: traffic lights and pill share one centre line, search pill never under caption buttons or clipped.

### UIT-42 Every dialog header carries an "Esc" keycap instead of a close button
- Severity: S3
- Class: product
- Kind: component
- Findings: UI-b2-29, UI-b2-96, UI-b2-121, UI-b6-11
- Screens: 22, for example page-settings-schematic, page-settings-board, offset-tool, microwave-polygon-file, draw-import-form
- What is wrong: A tiny "Esc" chip sits where a close x belongs; some dialogs also show "Enter" inside the primary button and a stray "<<<" token. Pointer-only users have no obvious way out; macOS users expect a close affordance in the title row.
- Where in code: 38 call sites of `caps(c, &["Esc".into()])` in 38 files, each in a hand-built header row (library_tables/view.rs:214, bom_dialog/view.rs:182, simulator/view.rs:805, pcm_dialog/view.rs:462 ...); `caps` is shell/chrome.rs:85. Engine forms: shell/palette/form.rs:1725.
- Fix: Part of the dialog shell: close icon button top right with tooltip "Close (Esc)"; drop the chip and the Enter chip inside buttons. Size S once the shell exists.
- Proof: Re-render any dialog: a close x at top right, no Esc chip.

### UIT-43 Dialog footers report "N changed" in the past tense before anything is applied
- Severity: S3
- Class: product
- Kind: copy
- Findings: UI-b0-36, UI-b1-23, UI-b1-44, UI-b2-08, UI-b2-47
- Screens: 22, for example edit-text-graphics, edit-text-graphics-defaults, delete-items, swap-layers, edit-tracks-vias
- What is wrong: Footers read "2 changed · footprint", "1 changed · settings", "48 added, 2 changed" and "No changes." beside values the user just typed, and Apply buttons in the same row. Bulk-edit dialogs announce results of an action that has not run.
- Where in code: Footer summary text in shell/palette/form.rs:1136 `creating_summary` and :1655 `footer`; the same string builders for the 30 hand-built dialogs.
- Fix: Future tense with a count ("Will change 2 footprints"), shown only for bulk dialogs; remove it from single-object dialogs. Size S.
- Proof: Re-render grid-origin, edit-text-graphics, create-array, offset-tool: footer says what will happen or says nothing.

### UIT-44 Disabled controls and empty pages give no reason
- Severity: S3
- Class: product
- Kind: feedback
- Findings: UI-b3-07, UI-b3-17, UI-b3-40, UI-b4-09, UI-b5-18, UI-b6-20
- Screens: 20, for example symbol-context-menu, route-menu, draw-menu, select-connection-pins, import-symbols
- What is wrong: Disabled primaries and menu items are pale with no explanation (new symbol, select connection, import symbols, design blocks, synchronize); empty rule and constraint pages disable their own remedy button.
- Where in code: Disabled buttons are drawn per call site (`.disabled(true).opacity(0.4)`, e.g. project_manager/new.rs); only the palette shows a reason (shell/palette.rs:164 `with_reason`).
- Fix: Disabled button component takes a reason string shown as tooltip and inline caption; empty pages get an enabled primary. Size S.
- Proof: Re-render new-symbol, select-connection-pins, board-setup-rules, sheet-design-blocks: each disabled control names what is missing.

### UIT-45 Shortcut text uses "Ctrl", "Alt" and "Cmd+" words in places and glyph keycaps in others
- Severity: S3
- Class: product
- Kind: copy
- Findings: UI-b2-44, UI-b2-119, UI-b3-59, UI-b5-21, UI-b5-23
- Screens: 16, for example table-properties, table-properties-empty, hotkeys, hotkeys-changed, hotkeys-conflict
- What is wrong: Hotkey List shows "Cmd+Home", Preferences shows "Ctrl" and "Alt" pills, Table dialog says "Ctrl+Enter", palette rows use bare "+" and arrows; menus and palette use real ⌘⌥⇧ keycaps.
- Where in code: Keycap renderer shell/chrome.rs:74 `keycaps` is correct; text paths bypass it (preferences/ mouse page, shell/palette/hotkeys.rs, table dialog strings).
- Fix: All shortcut display through `keycaps`; modifier words never appear in strings. Size S.
- Proof: Re-render hotkeys, preferences-mouse, table-properties: glyphs only.

### UIT-46 Context menus are 30-item dumps, repeat toolbar choices and bury zoom and grid in fixed lists
- Severity: S3
- Class: product
- Kind: flow
- Findings: UI-b2-125, UI-b3-06, UI-b3-08, UI-b3-09
- Screens: 14, for example context-zoom, context-footprint-editor-zoom, symbol-context-menu, symbol-actions-flyout, wire-tool-menu
- What is wrong: The symbol context menu lists 30 items without search; the same tool choice exists in toolbar and menu; zoom list shows bare factors with no current mark.
- Where in code: shell/palette/menu.rs and the context-menu builders in shell/keymap.rs (kicad_menu_source.rs).
- Fix: Group by task, show only applicable items, add current-value marks, drop toolbar duplicates. Size M.
- Proof: Re-render symbol-context-menu, context-zoom: grouped, shorter, current zoom marked.

### UIT-47 Scenes are staged at absurd zoom levels (500 to 3,300 percent) and judged as if that were the product
- Severity: S3
- Class: staging
- Kind: harness
- Findings: UI-b1-49, UI-b2-82, UI-b2-129, UI-b3-22, UI-b4-22
- Screens: 14, for example clarify-highlight, place-footprint, context-table-cell, draw-menu, tune-menu
- What is wrong: place-footprint at 722 percent, context-table-cell at 2,646 percent, inspect-track-edit at 3,322 percent, clarify-highlight at an extreme zoom, schematic pin popovers at 1,843 percent. The scene chose the zoom; real users reach it only by zooming in.
- Where in code: Scene staging in crates/app/src/shell/scene_table.rs (the `zoom`/`fit` calls of the named scenes).
- Fix: Stage board-task scenes at fit or 100 to 400 percent unless the scene is about zoom. Size S.
- Proof: The listed scenes render between 50 and 400 percent with the target item and its inspector visible together.

### UIT-48 Dialog titles never name the object being edited, and several dialogs open on blank names
- Severity: S3
- Class: product
- Kind: copy
- Findings: UI-X-04, UI-b0-38, UI-b3-19, UI-b5-12, UI-b6-64
- Screens: 11, for example board-footprint-properties, footprint-properties, text-item-properties-footprint, table-properties, pad-properties
- What is wrong: Footprint Properties for C1, Pin Properties for an unnamed pin, Table Properties, Select Preferred Editor with no file, "What is the value?" with the prefilled word "test". The zone dialog opens on an empty name for a named zone.
- Where in code: Titles are static strings in the dialog definitions (dialogs/pcb/footprint_properties.rs:61, board_footprint_properties.rs:50, shell/confirm.rs).
- Fix: Title = verb plus object ("Footprint C1 properties"), subtitle with sheet or layer. Size S.
- Proof: Re-render board-footprint-properties, pin-properties, gerber-show-source: title names the object.

### UIT-49 Report tabs show All/Errors/Warnings/Actions/Infos even when every count is zero
- Severity: S3
- Class: product
- Kind: component
- Findings: UI-b1-06
- Screens: 9, for example update-footprints-report, cleanup-graphics, cleanup-tracks, import-netlist, import-netlist-browse
- What is wrong: Nearly every bulk dialog shows five pill tabs with 0 counts that lead to empty lists.
- Where in code: Report panel shell/palette/form_report.rs:142 `report_panel`, shared by all engine dialogs.
- Fix: Show only non-zero categories or one summary sentence. Size S.
- Proof: Re-render update-footprints-report, cleanup-graphics, annotate: only categories with items.

### UIT-50 Muted grey is used for values and result text, not only labels
- Severity: S3
- Class: product
- Kind: theme
- Findings: UI-b1-08, UI-b1-16, UI-b2-55
- Screens: 8, for example migrate-3d-models, migrate-3d-models-rows, reannotate, update-footprints-report, zone-manager
- What is wrong: Grey section labels and grey values compete with content (push pad properties, syntax help results).
- Where in code: theme/colors.rs:114 `ink_muted` used for values at several call sites.
- Fix: Reserve ink_muted for labels; values in full ink. Size S.
- Proof: Re-render push-pad-properties, table-properties-syntax-help: values in ink.

### UIT-51 No scene stages an empty board, schematic or symbol, a large board, a long project name or a scale-2 display
- Severity: S3
- Class: staging
- Kind: harness
- Findings: UI-X-06
- Screens: 5, for example palette-empty, footprint-empty, symbol-empty, gerber-empty, generators-empty
- What is wrong: All 1,182 scenes load the same 40 by 90 mm demo design (pic_programmer). The first picture a new user sees in each editor (a blank board, a blank sheet, a blank symbol), the cm5_minima, stickhub and complex_hierarchy boards the brief offers, long names and scale 2 are never in the audit set, so their faults are unseen.
- Where in code: Scene list ~/kelvin-build/audit/ui/scenes.txt (names containing empty or new: palette-empty, generators-empty, footprint-empty, symbol-empty, gerber-empty only); runner `DESIGN=` override in ui/snap-scene.sh.
- Fix: Add scenes board-new, sheet-new, symbol-new, footprint-new, a dense multi-layer board, long-name project and a scale-2 sweep of the 100 most used scenes. Size M.
- Proof: Next audit contains the new scenes and every editor has a first-run picture.

## Singles

148 findings belong to no theme: each lives on one screen or one component. Editor is taken from the first scene of the finding (prefix rule, so a few dialog findings sit under "board"). Format: id, scene, title. Severity in brackets is the examiner's.

### Singles: board (45)

- UI-b0-17 `board-bounding-boxes` [S2] Board bounding boxes run off the top and under panels
- UI-b0-20 `workspace-split` [S2] Split panes have mismatched zooms and one-sided chrome
- UI-b0-24 `default` [S3] Layers panel explains none of its numbers
- UI-b0-26 `net-row-colors` [S2] Colour picker is a foreign (wx-style) dialog with unlabelled preview
- UI-b0-48 `layer-presets` [S2] Layer presets blank the board without saying so, and order differs per surface
- UI-b1-18 `board-group-entered` [S2] Entering a board group leaves a banner over the board and an empty inspector
- UI-b1-35 `collapsed` [S3] Collapsed panels reduce to a cryptic layer pill
- UI-b1-36 `kicad-colors` [S2] KiCad colour schemes make text unreadable (classic green especially)
- UI-b1-38 `old-skool-via-color` [S2] Old-skool via colour on makes pads blank white holes
- UI-b1-40 `python-console` [S1] Python console scene has no console - only an apology toast
- UI-b1-46 `craft-guides` [S3] Craft guides: magenta line spans the board, label is a tiny pill
- UI-b1-54 `route-sizes` [S2] Track sizes popover contradicts itself: header, field and tooltip give three widths
- UI-b1-55 `layer-pair` [S3] Layer-pair popover: two check lists side by side with different meanings
- UI-b1-57 `draw-characteristics` [S2] Characteristics and stackup tables overflow the board and overlap tracks
- UI-b1-59 `draw-barcode-placed` [S3] Placed barcode defaults to a 40 by 40 mm QR covering the board centre
- UI-b1-63 `route-highlight` [S3] Highlighted nets are not visibly highlighted
- UI-b2-05 `duplicate-carry` [S2] Duplicate copy is clipped off the board edge with no warning
- UI-b2-07 `rehatch` [S2] Re-hatch result covers components with no feedback at all
- UI-b2-10 `microwave-line-preview` [S2] Microwave line preview has no length or clearance readout
- UI-b2-11 `microwave-gap-carry` [S2] Microwave gap inspector shows REF** at 0,0 with unexplained orange toggles
- UI-b2-33 `microwave-polygon-file` [S2] Microwave polygon dialog help text is truncated mid-sentence; At field format is code-like
- UI-b2-37 `draw-import-form` [S3] Import dialog section labels float far from fields; dropdown is a detached chevron button
- UI-b2-39 `draw-import-position` [S3] "Place at position" reveals unexplained magic X/Y defaults and shifts the whole dialog
- UI-b2-42 `draw-table-commit` [S2] Committed table is a small thick black grid stamped over components; inspector duplicates Position and Start
- UI-b2-56 `draw-via` [S1] Via tools run on the F.Silkscreen layer (black square in status bar) instead of copper
- UI-b2-65 `draw-dim-aligned-commit` [S2] Committed aligned dimension: black diagonal slashes the board, its value hides under the next tooltip
- UI-b2-67 `draw-polygon-commit` [S1] Committed graphic polygon is a solid black opaque blob hiding the board
- UI-b2-68 `draw-zone-idle` [S1] Zone tool starts with "no net" and never asks for one - a netless zone can be drawn to completion
- UI-b2-69 `draw-zone-commit` [S2] Netless zone commits happily and restarts with the same warning as a hint
- UI-b2-70 `tune-hover` [S2] Tune hover: hint floats in empty space, hovered track does not visibly answer
- UI-b2-71 `tune-preview` [S3] Tune length readout chip is detached from the meander it measures
- UI-b2-72 `tune-commit` [S3] Tune commit toast length (135.246 mm) matches no preview the user saw here (101.684 mm)
- UI-b2-74 `tune-drag` [S2] "169 items changed" for tuning one track - bulk-change count with no breakdown
- UI-b2-75 `draw-rule-area` [S3] Rule-area preview is pixel-identical in style to the zone preview
- UI-b2-76 `tune-click` [S2] Inspector layer (bottom_layer) contradicts the status-bar layer chip (top_layer)
- UI-b2-78 `tune-settings-target` [S3] Target length/delay defaults (50 mm / 750 ps) appear with no derivation or warning
- UI-b2-85 `tune-pair-preview` [S3] Pair tuning chip does not say whether 35.996 mm is per-track or pair total
- UI-b2-86 `tune-skew-preview` [S2] Skew preview chip reads "0.000 mm tuned" while a skew bump is visibly being added
- UI-b2-87 `draw-zone-settings` [S2] Zone/rule-area settings dialogs open mid-draw; required Net/Name fields look disabled while empty
- UI-b2-103 `checks-inspect-violation` [S2] Inspect-violation staging shows the DRC list with no inspection detail and no selected row
- UI-b2-105 `checks-inspect-diff` [S3] Compare summary: recovery action "Manage Footprint Libraries" is styled as body text; library item name breaks mid-token
- UI-b2-128 `context-symbol-units` [S3] Symbol Unit submenu: letters A–D "already placed" with check only on A; inspector says Unit 1
- UI-b3-01 `probe-pin` [S2] Probe shows a pin but never the answer
- UI-b6-34 `kiway-lib-edit` [S2] kiway-lib-edit: symbol editor opens on a huge empty canvas with a 300px tree and no toolbar
- UI-b7-28 `route-settings` [S3] Router settings controls are indented and the dialog reflows by mode

### Singles: schematic (10)

- UI-b0-16 `sheet-bounding-boxes` [S1] Schematic bounding boxes render as grey blobs
- UI-b1-28 `migrate-buses` [S3] Migrate Buses uses cryptic chips and a singular button for a table
- UI-b2-15 `table-cells-selected` [S2] Selected table is a board-wide red outline; cells are indistinguishable
- UI-b3-14 `update-schematic-from-pcb` [S1] Update-from-PCB presents a blank page and a thumbnail board (unverified: picture on disk shows a normal dialog)
- UI-b3-16 `select-connection-pins` [S2] Select-connection dialog: the only clear action is Cancel
- UI-b3-56 `sheet-sim-marked` [S1] Simulation marking renders as grey ghost squares
- UI-b4-08 `sheet-chooser-blocks` [S1] Design-block flow fails before it starts
- UI-b4-10 `sheet-tool-drag` [S1] A thick red diagonal line crosses drag scenes unexplained
- UI-b4-13 `sheet-unfold-menu` [S2] Unfold changes tool and words mid-task
- UI-b4-21 `sheet-sync` [S2] Synchronize dialog columns misalign; template words unexplained

### Singles: footprint (9)

- UI-b1-05 `footprint-associations` [S2] Footprint Associations has Close and Cancel doing the same thing, swapped sides
- UI-b1-19 `footprint-wizard` [S2] Footprint Wizard has two footers and nonsense parameter labels
- UI-b2-25 `footprint-text-box-point-editor` [S1] Inspector title text overlaps itself in the text box editor
- UI-b2-26 `footprint-dimension-point-editor` [S2] Dimension editor: units say Inches while every number is mm, and text collides with value
- UI-b2-28 `footprint-text-table` [S1] Footprint text table is drawn off-screen below the viewport
- UI-b2-81 `place-footprint-chooser-3d` [S3] 3D preview: model sits on a cropped board fragment with an unexplained gizmo
- UI-b6-18 `footprint-assignment` [S2] Assign Footprints: seven actions in the header, three save paths in the footer, no primary hierarchy
- UI-b6-22 `footprint-assignment-assigned` [S2] Assigned state is visually identical to unassigned, and "0 changed" contradicts the scene name
- UI-b7-11 `footprint-fields-layers` [S1] Field Layer dropdown lists copper layers only

### Singles: symbol (13)

- UI-b3-10 `lib-shape-properties` [S2] Library shape inspector fields have no names a user can parse
- UI-b3-11 `symbol-editor-colors` [S1] Color settings screens show no colors and no preview
- UI-b3-13 `new-symbol` [S2] New-symbol dialogs hide their one required choice
- UI-b3-15 `rescue-symbols` [S2] Rescue and remap report success as a toast over the wrong editor
- UI-b3-34 `inspect-symbol` [S2] Symbol inspector pin rows show dashes instead of pin names
- UI-b6-36 `symbol-fields-table` [S2] Symbol Fields Table: left configuration column is cramped, right-aligned grey headers, Esc-only dismissal in title
- UI-b6-37 `symbol-fields-table` [S3] Fields table filter placeholder doubles as instruction, and the focused field's caret clips its first letter
- UI-b6-38 `symbol-fields-table` [S2] Grouped vs Default presets render identically; Group symbols checkbox contradicts the Preset list
- UI-b6-39 `symbol-fields-table-inherited` [S3] Inherited scene adds a DNP column but shows no inheritance origin; History pill overlaps the window footer
- UI-b6-41 `symbol-fields-table-export` [S2] Fields export: TSV keeps a .csv filename; field-delimiter glyph renders as "J"; preview columns mislead
- UI-b6-42 `symbol-fields-table-filter` [S3] Fields filter/edit/edited/none: filter good, edit loses place, empty state lacks the button it describes
- UI-b7-25 `symbol-checker-warnings` [S2] Symbol Checker lists warnings with no severity, link or fix
- UI-b7-27 `symbol-properties` [S2] Symbol Properties uses cryptic letter controls and shifting columns

### Singles: gerber (10)

- UI-b3-55 `gerber-empty` [S3] Empty states: one good, one cryptic
- UI-b4-30 `gerber-measure` [S1] Gerber measure draws a line but reports no distance
- UI-b4-34 `gerber-grid-cursor` [S3] Gerber crosshair spans the entire window
- UI-b5-04 `gerber-sketch-all` [S2] Sketch-all draws every layer as thin red/blue outlines until nothing is legible
- UI-b5-06 `gerber-cleared` [S2] "Layer 21 cleared" toast uses an internal layer number and covers the board corner
- UI-b5-07 `gerber-cleared-undo` [S3] Undoing a Gerber clear gives no visible confirmation
- UI-b5-07x `gerber-cleared-all-undo` [S3] (extends UI-b5-07) Undoing clear-all also gives no confirmation
- UI-b5-11 `gerber-page-a4` [S3] A4/A3 pages carry a blank, illegible KiCad title block
- UI-b5-13 `gerber-cleared-all` [S3] Empty-Gerber call to action uses "(s)" placeholder wording
- UI-b5-17 `gerber-kicad` [S2] KiCad-colours mode blacks out the canvas, explains itself only in a fading toast, and spells "colours"

### Singles: 3D (3)

- UI-b4-26 `3d-appearance-presets` [S2] 3D appearance controls overflow and carry three names
- UI-b4-29 `3d-export` [S2] Export 3D dialog omits the destination and button says OK
- UI-b4-35 `3d-palette` [S2] Duplicate palette rows and three-dot menus

### Singles: dialogs (34)

- UI-b0-11 `produce-pcb` [S1] Produce PCB dialog shows literal "%s" placeholders
- UI-b0-42 `create-array` [S2] Create Array dialogs cover the board and preview nothing
- UI-b1-03 `zone-manager` [S2] Zone Manager preview is a useless tiny diagram
- UI-b1-10 `find` [S2] Find bar is cramped, cryptic, and hides scope in a "More" expander
- UI-b1-12 `get-footprint` [S3] Get and Move Footprint chips overflow the reference prefix logic
- UI-b1-25 `assign-netclass` [S3] Assign Netclass defaults a data net to Power and dead-ends at Setup
- UI-b1-45 `move-courtyard-conflict` [S2] Move courtyard conflict floods the screen red with no resolution affordance
- UI-b1-48 `move-ratsnest` [S2] Ratsnest lines are hair-thin grey and the move scene carries a Delete toast
- UI-b2-09 `offset-tool` [S3] Offset dialog fields float far from their labels; Esc chip unexplained
- UI-b2-14 `reference-image-point-editor` [S2] Error toast numbers contradict the inspector and offer no recovery
- UI-b2-30 `page-settings-schematic` [S3] Paper-size buttons wrap raggedly; preview title block is illegible red scribble
- UI-b2-109 `palette-recent` [S3] Palette mode syntax (> / @ #) is footer-only trivia; an "Engine command" sits in Recent
- UI-b2-110 `palette-engine` [S3] Palette engine rows: blank shortcut column and "Item(s)" naming
- UI-b2-117 `about-version` [S2] "Copled…" - misspelled transient button label in About Version
- UI-b3-03 `edit-symbol-copy` [S2] Editors open mostly empty, with the work clipped at the edges
- UI-b3-24 `palette-menus` [S2] Two palettes overlap and search ignores the query
- UI-b3-37 `board-setup` [S3] Board Setup footer: import action reads as a label, OK/Cancel order is fine but lonely
- UI-b5-58 `image-converter` [S3] Image Converter: empty state enables size fields, footprint scene clips its left pane, greyscale tab shows the negative
- UI-b5-60 `destination-folder` [S3] Jobset destination dialogs: error-on-open, static Format, blind relative-path prompt, differing job defaults
- UI-b5-61 `job-copy-files` [S3] Job-settings dialogs duplicate the behind-panel under different names and disagree on variables/units
- UI-b5-62 `render-job` [S2] Render job settings: axis order unstated, bare intensity/zoom numbers, empty output file unflagged
- UI-b6-10 `remote-symbols` [S2] Remote symbols dialog: two providers expanded at once, status text right-aligned far from its row
- UI-b6-25 `simulator` [S2] Docked vs expanded simulator are two different layouts with the same controls in different places; "Expand"/"Dock" + Esc chip
- UI-b6-28 `simulator-probe` [S2] Probe/tune hint pills are clipped by the docked panel; tune rows use three different control idioms
- UI-b6-32 `simulator-measure` [S3] Measurements: "not run yet" rows and a Format editor with unlabeled range letters
- UI-b6-46 `plot-board` [S2] Plot Board layer grid: Edge.Cuts unchecked by default, divider "required" wording, unexplained ^v on auxiliary layers
- UI-b6-47 `print-board-scale` [S3] Print Custom scale field appears at the clipped bottom edge with no unit
- UI-b6-56 `drill-files` [S2] Drill/placement/export dialogs share one template with format-specific leftovers
- UI-b6-57 `export-idf` [S3] Export format details: type names leak ("IJPEG", "AP214IS", "GenCAD 1.5"), units default silently to mm
- UI-b6-65 `confirm-reorder` [S3] Reorder confirm: plain-text rows with floating up/down glyphs at right, no drag affordance
- UI-b6-66 `confirm-html-message` [S2] HTML message confirm: inline link styled as a button that opens a save sheet; message is placeholder lorem
- UI-b6-74 `rule-editor-overlay-courtyard` [S2] Overlay illustrations: lavender dimension lines nearly invisible; Conditions/Add-condition clipped by footer in half the overlays
- UI-b7-04 `rule-editor-menu` [S1] Constraint values are unlabeled floating zeros, unit outside the field
- UI-b7-24 `rule-editor-new-custom` [S1] Custom rule is a raw S-expression box with no help or validation

### Singles: start and project (13)

- UI-b0-28 `language-german` [S2] German locale is half-translated
- UI-b0-47 `update-notice` [S3] Update notice has no action
- UI-b3-52 `manager-calculator` [S2] Calculator takes over the window and strands its empty controls
- UI-b3-53 `manager-clone` [S2] Clone form: staged credentials, unreachable primary at small sizes
- UI-b5-63 `start-wizard` [S3] Start wizard: KiCad-branded preview art, identical 9.0/10.0 import summaries, Skip vs Next ambiguity
- UI-b5-64 `start-wizard-agents` [S2] Agents step pre-checks both agents, i.e. pre-consents to writing their config files
- UI-b6-01 `start-wizard-agents-connected` [S2] Wizard footer contradicts itself: Skip, Back and a counting primary button
- UI-b6-02 `start-wizard-agents-connected` [S2] Conflict row offers "Replace" with no consequence and no diff
- UI-b6-04 `start-wizard-agents-files` [S3] "Show files" reveals a second, divergent agent list with no actions
- UI-b6-05 `start-wizard-start` [S2] Start cards: equal-looking cards with unequal affordance, dead space in two of three
- UI-b6-07 `intro` [S3] Intro appearance cards: preview boards are illegible, "KiCad" branding inside a Kelvin welcome
- UI-b6-08 `support-prompt` [S2] Project-manager screen behind support popover: three stacked empty explanations
- UI-b6-09 `support-prompt` [S2] Support popover interrupts creation and covers the form's bottom-right

### Singles: preferences (9)

- UI-b2-118 `hotkeys` [S2] Hotkey List: ten buttons in two rows, two "defaults" actions, descriptions truncated and ungrammatical
- UI-b2-122 `hotkeys-changed` [S3] Changed-binding asterisk "*" has no legend
- UI-b5-27 `preferences-footprint-field-defaults` [S3] Footprint field defaults bury the choice in three 18-chip layer grids with cryptic patterns
- UI-b5-30 `preferences-field-names` [S3] Field-name rows are edited by four unlabeled icon glyphs (+ ↑ ↓ trash)
- UI-b5-31 `preferences-data-sources` [S2] Data Sources page shows sample-like entries in an oversized empty grey box and offers no controls
- UI-b5-32 `preferences-editing` [S2] Sheet border/background "colors" are blank white squares that look broken
- UI-b5-33 `preferences-display` [S3] "Default font" is a text field with no picker, and "OP voltages" is unexplained jargon
- UI-b5-38 `preferences-packages` [S3] "Library nickname prefix PCM_" and the two update checks are never explained
- UI-b5-49 `preferences-3d-swatch` [S3] 3D color/lighting controls are lone swatches and unexplained angles; the swatch scene shows no picker at all

### Singles: version control (2)

- UI-b2-92 `compare-symbol` [S2] Compare Symbol lives nested inside the Checks card; identical symbols show no diff; caption illegible
- UI-b2-93 `compare-footprint` [S2] Compare Footprint: slider and segmented control disagree; board/library labels collide into mush

### Singles: plugins and agent (0)

- none

## Staging list

Scenes whose picture does not show the state the name promises. Source: md5 of all 1,180 PNGs in `ui/snaps/light` (51 groups, 181 scenes), plus the examiners' non-identical cases (UIT-18), the audit-machine cases (UIT-10), zoom cases (UIT-47) and the two failed renders (UIT-37). Each group lists its scenes and what the harness must seed so the next audit sees real states. Legitimate aliases are marked.

### A. Byte-identical groups (UIT-02)

- **26 scenes** `autosave-recovery`, `autosave-recovery-none`, `board`, `board-sketch-none`, `checks-not-run`, `default`, `draw-import`, `draw-import-commit`, `ds-all`, `ds-append`, `ds-bitmap`, `ds-choice`, `ds-empty`, `ds-error`, `ds-grid`, `ds-item`, `ds-keywords`, `ds-light`, `ds-line`, `ds-options`, `ds-page`, `ds-polygon`, `ds-rect`, `ds-user-theme`, `inspect-dimension`, `inspect-dimension-edit`
  - Seed: Open the drawing sheet editor (set `s.ds`) on a sheet that has a line, rectangle, polygon, bitmap and text item; then stage per scene: ds-all (everything), ds-line, ds-rect, ds-polygon, ds-bitmap, ds-item (one selected item), ds-grid (grid shown), ds-crosshair (crosshair cursor), ds-page (page settings), ds-options, ds-choice, ds-keywords, ds-light, ds-user-theme (colour theme chosen), ds-append (append from file), ds-error (invalid sheet message), ds-empty (blank sheet). The board plus the base scenes `default`, `board` and `board-sketch-none` are the correct picture for those three. Open the Checks panel before the first run (not-run state). Scene checks-not-run must show the panel. Import a DXF or SVG so graphics exist: draw-import shows the dialog result with graphics following the cursor, draw-import-commit shows them placed and selected. Place an aligned dimension, select it at fit zoom with the inspector open; inspect-dimension-edit additionally focuses a field. Write an autosave file newer than the project: autosave-recovery shows the recover dialog; autosave-recovery-none has no file and shows nothing (legitimate alias of the board).
- **20 scenes** `vcs-amend`, `vcs-branches`, `vcs-branches-chosen`, `vcs-changes`, `vcs-clean`, `vcs-history-selected`, `vcs-none`, `vcs-prefs`, `vcs-prefs-bad-interval`, `vcs-prefs-own-author`, `vcs-ready`, `vcs-remote`, `vcs-remote-https`, `vcs-remote-https-user-missing`, `vcs-remote-local`, `vcs-remote-ssh`, `vcs-remote-ssh-encrypted`, `vcs-remote-ssh-missing-key`, `vcs-repository-add-problem`, `vcs-repository-edit`
  - Seed: Seed pic_programmer as a Git repository with 3 commits, a modified file, a staged file, 2 branches and a bare remote: vcs-changes (modified list), vcs-ready (staged), vcs-clean (nothing), vcs-amend (last commit open), vcs-branches and vcs-branches-chosen, vcs-history-selected, vcs-remote* (https, ssh, ssh-encrypted, missing key, user missing, local), vcs-prefs* (own author, bad interval), vcs-repository-add-problem and vcs-repository-edit. vcs-none is the only scene that is right as staged.
- **14 scenes** `image-staged`, `import-non-kicad-done`, `item-colors-own`, `sheet-alt-icons`, `sheet-alt-icons-off`, `sheet-directive`, `sheet-directive-hidden`, `sheet-group-entered`, `sheet-group-inner`, `sheet-group-selected`, `sheet-import-graphics`, `sheet-import-graphics-follow`, `sheet-import-graphics-placed`, `sheet-plain`
  - Seed: Per scene: image-staged (place an image item and leave it selected), item-colors-own (open Item Colors on the own-colours tab), sheet-alt-icons and sheet-alt-icons-off (symbols with alternate pin icons on and off), sheet-directive and sheet-directive-hidden (a directive label, hidden fields shown and hidden), sheet-group-selected, sheet-group-entered, sheet-group-inner (group three symbols, select the group, enter it, select an inner symbol), sheet-import-graphics, -placed, -follow (import a DXF, graphics follow the cursor, then placed), import-non-kicad-done (a finished import with its result). sheet-plain is the base.
- **7 scenes** `manager-files`, `manager-tree-editor`, `manager-tree-folder`, `manager-tree-jobs`, `manager-tree-menu`, `manager-tree-rename`, `manager-tree-select`
  - Seed: Open the project manager with the tree: manager-tree-menu (context menu at a row), -rename (inline rename field), -folder (new folder row), -select (a selected row), -jobs (jobs filter), -editor (editor filter). manager-files is the base.
- **6 scenes** `rule-editor`, `rule-editor-delete`, `rule-editor-first-rule`, `rule-editor-hole-size`, `rule-editor-menu`, `rule-editor-unsaved`
  - Seed: Rule editor states: rule-editor-first-rule (one rule created and selected), -hole-size (hole-size constraint form), -delete (delete confirmation), -unsaved (dirty marker after an edit), -menu (add-rule menu open). rule-editor is the base.
- **5 scenes** `3d-aa-2x`, `3d-aa-8x`, `3d-aa-off`, `3d-aa-on`, `3d-while-moving`
  - Seed: Anti-aliasing scenes need a zoom on a diagonal copper edge so off, 2x, 8x and on differ; 3d-while-moving needs a mid-orbit low-quality frame.
- **4 scenes** `gerber-cleared-all-undo`, `gerber-cleared-undo`, `gerber-moved`, `gerber-page-limits`
  - Seed: gerber-cleared-undo: clear one layer then undo (layer back, toast); gerber-cleared-all-undo: clear all then undo; gerber-moved: move a layer offset so it is visibly shifted; gerber-page-limits: draw the page limits over the board.
- **3 scenes** `symbol-import-graphics`, `symbol-import-graphics-follow`, `symbol-open`
  - Seed: Import graphics in the symbol editor: -follow shows them following the cursor, plain shows the dialog; symbol-open is the base.
- **3 scenes** `simulator-power`, `simulator-signal-menu`, `simulator-tran`
  - Seed: Needs a stand-in ngspice library (see ENV): tran, power and signal-menu each need their own plot and an open signal menu.
- **3 scenes** `simulator-cursor-format`, `simulator-cursors`, `simulator-wheel`
  - Seed: Needs ngspice: a plot with two cursors, the cursor format popover, the wheel zoom state.
- **3 scenes** `simulator-ac`, `simulator-dark`, `simulator-zoom`
  - Seed: Needs ngspice: ac plot, zoom box, and dark theme (the scene simulator-dark must pass THEME=dark).
- **3 scenes** `sheet-tool-wire`, `sheet-tool-wire-45`, `sheet-tool-wire-free`
  - Seed: Wire tool mid-draw with a bend: sheet-tool-wire (default), -45 (45 degree mode), -free (free angle) must show the segment angle chip.
- **3 scenes** `sheet-errors-hidden`, `sheet-exclusions`, `sheet-markers`
  - Seed: Run ERC so markers exist: sheet-markers (markers visible), sheet-errors-hidden (markers hidden), sheet-exclusions (an excluded marker listed).
- **3 scenes** `plugin-form`, `plugin-proposal`, `plugin-suggestions`
  - Seed: Plugin card states: plugin-form (input fields), plugin-suggestions (ranked rows), plugin-proposal (diff with Accept and Reject); the dark pair needs THEME=dark.
- **3 scenes** `footprint-import-graphics`, `footprint-import-graphics-placed`, `footprint-open`
  - Seed: Footprint editor import: footprint-import-graphics (dialog result), -placed (graphics placed); footprint-open is the base.
- **3 scenes** `design-block-properties`, `sheet-design-blocks`, `sheet-design-blocks-recent`
  - Seed: Create a design-block library with two blocks: sheet-design-blocks, -recent (recent list) and design-block-properties (properties dialog).
- **3 scenes** `compare-board`, `compare-board-draft`, `compare-board-focus`
  - Seed: Seed Git history with two board revisions: compare-board (changes list with canvas), -focus (one item focused), -draft (draft state).
- **3 scenes** `3d-diffuse`, `3d-grid`, `3d-turned`
  - Seed: 3d-diffuse (diffuse lighting preset), 3d-grid (3D grid on), 3d-turned (orbit applied) must differ from 3d.
- **2 scenes** `welcome`, `welcome-first-run`
  - Seed: welcome-first-run needs an empty config (no recent projects, greeting); welcome shows the returning user.
- **2 scenes** `simulator-user-signal`, `simulator-user-signal-edit`
  - Seed: Needs ngspice: user-signal edit state with the expression editor open.
- **2 scenes** `simulator`, `simulator-run`
  - Seed: Needs ngspice: a finished run.
- **2 scenes** `sheet-net-highlight`, `sheet-net-highlight-members`
  - Seed: Highlight a net and list members: -members shows the member list.
- **2 scenes** `rule-editor-new-width`, `rule-editor-overlay-routing-width`
  - Seed: The rule-editor-new-X and rule-editor-overlay-X pairs (width, vias-under-smd, via-style, text-height, spoke-count, permitted-layers, orientation, matched-length, length, diff-pair) show the same picture; keep one scene per constraint or make "new" show a just-created rule in the tree.
- **2 scenes** `rule-editor-new-vias-under-smd`, `rule-editor-overlay-vias-under-smd`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-via-style`, `rule-editor-overlay-via-style`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-text-height`, `rule-editor-overlay-text-height`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-spoke-count`, `rule-editor-overlay-spoke-count`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-permitted-layers`, `rule-editor-overlay-permitted-layers`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-orientation`, `rule-editor-overlay-orientation`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-matched-length`, `rule-editor-overlay-matched-length`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-length`, `rule-editor-overlay-absolute-length`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `rule-editor-new-diff-pair`, `rule-editor-overlay-diff-pair`
  - Seed: Same pair as rule-editor-new-width: keep one scene per constraint, or make the new-X scene show the just-created rule selected in the tree with its default value.
- **2 scenes** `preferences`, `preferences-invalid`
  - Seed: Type an invalid value (letters in a number field) so the invalid state with its message is visible; preferences is the plain dialog.
- **2 scenes** `preferences-3d-opengl`, `preferences-3d-swatch`
  - Seed: preferences-3d-swatch must open the colour picker over a swatch.
- **2 scenes** `plugin-form-dark`, `plugin-proposal-dark`
  - Seed: Same states as plugin-form and plugin-proposal, run with THEME=dark.
- **2 scenes** `plugin-aligned`, `plugin-failed`
  - Seed: plugin-failed must show an error card; plugin-aligned must show a success card.
- **2 scenes** `parts-imported-3d`, `parts-imported-footprint`
  - Seed: parts-imported-3d shows the 3D import result; parts-imported-footprint shows the footprint import result.
- **2 scenes** `pad-backdrill`, `pad-properties`
  - Seed: Open a through-hole pad with backdrill enabled in the padstack tab.
- **2 scenes** `manager`, `manager-error`
  - Seed: manager-error must show a project-creation error (invalid name or folder).
- **2 scenes** `intro`, `start-wizard`
  - Seed: start-wizard must be at step 2 or later; intro is step 1.
- **2 scenes** `inspect-footprint`, `inspect-footprint-edit`
  - Seed: inspect-footprint-edit must focus a field and show the edit state.
- **2 scenes** `gerber-page-both`, `gerber-page-sheet`
  - Seed: gerber-page-sheet shows the drawing sheet border only; gerber-page-both shows sheet and page limits.
- **2 scenes** `edit-grids`, `preferences-pcb-grids`
  - Seed: Legitimate alias (the Edit Grids page is the preferences page).
- **2 scenes** `draw-stackup`, `draw-stackup-idle`
  - Seed: draw-stackup-idle (tool armed, no table) versus draw-stackup (table placed); same for draw-characteristics.
- **2 scenes** `draw-characteristics`, `draw-characteristics-idle`
  - Seed: draw-characteristics-idle: tool armed, table not yet placed; draw-characteristics: table placed on the sheet.
- **2 scenes** `compare-schematic`, `compare-schematic-focus`
  - Seed: Seed Git history with two schematic revisions; -focus focuses one change.
- **2 scenes** `compare-board-before`, `compare-board-buried`
  - Seed: Seed Git history; compare-board-before shows the earlier revision, -buried a change under another layer.
- **2 scenes** `board-setup`, `board-setup-layers`
  - Seed: Legitimate alias of board-setup (first page is Layers).
- **2 scenes** `board-design-block-ghost`, `board-design-blocks`
  - Seed: Armed place-design-block tool with a ghost following the cursor.
- **2 scenes** `appearance-dark`, `board-dark`
  - Seed: Legitimate alias of board-dark.
- **2 scenes** `3d`, `3d-appearance`
  - Seed: Open the appearance panel with presets expanded so it differs from 3d.

### B. Not identical, still not showing the state (UIT-18)

- `sheet-image-point-editor`: Sheet image editor edits an invisible image (finding UI-b0-31)
- `plugins-menu, plugins-toolbar, plugins-run`: Plugin menu/run scenes do not show a menu or a result (finding UI-b0-33)
- `dogbone-corners-no-slots, dogbone-corners`: "No slots" dogbone scene still shows slots On (finding UI-b0-43)
- `force-show-fields, force-show-fields-off`: Force-show-fields on/off scenes are indistinguishable (finding UI-b1-39)
- `craft-rubber`: Craft rubber scene shows no rubber band (finding UI-b1-47)
- `route-selected`: route-selected is a mis-staged draw-lines scene (finding UI-b1-52)
- `break-track-locked, inspect-pick-clearance`: Promised canvas states are invisible: locked break track and clearance pick (finding UI-b1-60)
- `reference-image-carry, paste-image-carry, reference-image-point-editor, image-properties`: Reference/paste image is 1.6933 mm square and effectively invisible on the board (finding UI-b2-12)
- `table-cell-point-editor`: Table cell point editor shows no points at all (finding UI-b2-17)
- `inspect-error, inspect-zone, inspect-zone-edit`: Inspect-error shows a normal inspector; the error is nowhere (finding UI-b3-33)
- `footprint-assignment-pins`: Pin-function search yields a blank preview and a blank result area with no explanation (finding UI-b6-23)
- `symbol-fields-table-probe, symbol-fields-table-variants, symbol-fields-table-preset-name, symbol-fields-table-export-name`: Fields table probe/variants/preset-name: probe invisible, variant good, preset error repeats in Export (finding UI-b6-40)
- `export-empty, export-failed`: Export empty/failed scenes are indistinguishable from the working dialogs (finding UI-b6-59)

### C. Audit machine (UIT-10)

- Simulator scenes (25): stand-in libngspice in the snap runner; then simulator-tran, -power, -signal-menu, -ac, -zoom, -cursors, -wheel, -user-signal need a plot each and simulator-dark must run with `THEME=dark`.
- 3D scenes: full model folders (partial install since 2026-11-17 hides every model after Transformer_THT); 3d-raytraced and 3d-classic show "54 3D models not found".
- manager, welcome: a recent-projects list, a writable output folder (3d-capture hits "Permission denied"), a template folder with templates (manager says "No templates were found").

### D. Absurd zoom (UIT-47)

- `clarify-highlight`: stage at fit or 100 to 400 percent (finding UI-b1-49).
- `place-footprint`: stage at fit or 100 to 400 percent (finding UI-b2-82).
- `context-table-cell`: stage at fit or 100 to 400 percent (finding UI-b2-129).
- `draw-menu, tune-menu, via-menu`: stage at fit or 100 to 400 percent (finding UI-b3-22).
- `sheet-pin-selected, sheet-pin-font-list, table-cell-selected`: stage at fit or 100 to 400 percent (finding UI-b4-22).

### E. Failed renders (UIT-37)

- `import-non-kicad-board-ready`: panics on a missing reference file; `symbol-libraries-nested`: no picture. Fix the staging and keep both in the sweep.

### F. Not in the audit set (UIT-51, UI-X-06)

- board-new, sheet-new, symbol-new, footprint-new (blank documents), a dense multi-layer board, a long-name project, a scale-2 sweep of the 100 busiest scenes.

## Missed by all examiners

Found by opening pictures and reading code, not in any of the 516 blocks. All are placed in a theme above. I also checked and found clean: contrast of muted text (5.3 to 4.9 to 1 sampled on default.png), the 4 pt spacing of panels, and keycap rendering in menus.

### UI-X-01 Radio buttons are drawn as a round orange check mark, the same control as a checkbox
- Severity: S2
- Kind: consistency
- Scenes: gerber-print, confirm-unsaved, control-states
- Where: Print panel right column x 1130 to 1430, rows "Print mirrored", "Color", "Black and white", "Scale" (gerber-print.png); "Apply to all" in confirm-unsaved. Code: crates/app/src/gerbview/print.rs:95 `checkbox(on, round, c)` and :104 `choice_row(.., round, ..)`.
- What is wrong: Checkbox ("Print mirrored") is a 16 pt rounded square with an orange fill and a white tick. Radio ("Color", "Fit to page") is a 16 pt circle with the same orange fill and the same tick, not a dot; unselected radios are a pale grey circle that looks like a disabled checkbox. The kit radio (control-states.png) has a dot, so the app draws three different radios (kit, start wizard `radio_mark`, Print). Twelve places hand-build a tick control (CHECK_SMALL).
- Why it matters: A user cannot tell "pick one" from "pick any" until clicking, and a ticked circle reads as a checkbox with odd corners. Mixed families make every dialog look hand-assembled.
- Fix: Replace the hand-built controls with rune_kit `Checkbox`, `RadioItem` and `Switch` (75 and 17 existing uses); radio selected state is a centred dot. Size M.
- Seen in: `snaps/light/gerber-print.png` (crop at 3x), `snaps/light/control-states.png`, `snaps/light/confirm-unsaved.png`
- Theme: UIT-23

### UI-X-02 Gerber and 3D side panels cover the board instead of resizing the canvas
- Severity: S2
- Kind: layout
- Scenes: gerber-print, gerber-dcode, gerber-export, gerber-export-stored
- Where: Right column x 1130 to 1430 in gerber-print.png (Print) and x 1340 to 1495 in gerber-dcode.png (Item); code crates/app/src/shell/stage.rs:407 `right_open = !matches!(view, View::Gerber | View::Board3d) && ...`.
- What is wrong: The canvas inset on the right is forced to zero for Gerber and 3D, so Print, Export and Item panels sit over the board edge, the P104 mounting hole and the right quarter of the board (Print covers x 1130 to 1350 of a board spanning 395 to 1350); opening the panel does not move or refit the board. Board and schematic do reserve the inset (`panel_insets`, stage.rs:393).
- Why it matters: The thing being printed or exported is hidden by the panel that configures it; the user must pan the board by hand.
- Fix: Include Gerber and 3D right panels in `panel_insets` and refit when they open or close. Size S.
- Seen in: `snaps/light/gerber-print.png`, `snaps/light/gerber-dcode.png`
- Theme: UIT-04

### UI-X-03 Every boolean in a command dialog is a switch plus the word "On" or "Off"
- Severity: S3
- Kind: hierarchy
- Scenes: edit-text-graphics, update-footprints, import-netlist, reannotate, board-footprint-properties
- Where: Dialog body, one row per boolean (edit-text-graphics.png shows ten rows of "On"). Code: crates/app/src/shell/palette/form.rs:1343 `toggle_field`, words at :1346 to :1351.
- What is wrong: A hand-built 28 by 16 switch (not rune_kit Switch) is followed by muted "On", "Off" or "Default" text. A column of ten switches reads as ten identical lines of "On"; the word repeats what the switch shows and the label to its left does not become a question.
- Why it matters: Noise in the most common control of every bulk dialog, and a third on/off vocabulary beside checkbox and the kit switch.
- Fix: Use the kit Switch with no state word; keep "Default" only for the three-state case as a segmented control. Size S.
- Seen in: `snaps/light/edit-text-graphics.png`, `snaps/light/import-netlist.png`, `snaps/light/update-footprints.png`
- Theme: UIT-23

### UI-X-04 Dialog titles never name the object: Footprint Properties for C1, Table Properties, Pad Properties
- Severity: S3
- Kind: words
- Scenes: board-footprint-properties, footprint-properties, text-item-properties-footprint, table-properties, pad-properties
- Where: Dialog header row (board-footprint-properties.png, title "Footprint Properties" over a footprint C1 selected behind). Code: dialogs/pcb/board_footprint_properties.rs:50, dialogs/pcb/footprint_properties.rs:61 (static `title`).
- What is wrong: The header carries a static class name. Reference, value or layer of the object is nowhere in the dialog; with the inspector hidden under the scrim the user cannot confirm which footprint they are editing.
- Why it matters: Wrong-object edits in a PCB tool are expensive; KiCad shows the reference in the title.
- Fix: Title "Footprint C1 properties", subtitle value and layer. Size S.
- Seen in: `snaps/light/board-footprint-properties.png`, `snaps/light/pad-properties.png`
- Theme: UIT-48

### UI-X-05 Windows and Linux window chrome is not reserved: the search pill sits where the caption buttons are
- Severity: S2
- Kind: platform
- Scenes: default, welcome, manager, board, palette
- Where: Top right, search pill x 1150 to 1425, y 12 to 48. Code: crates/app/src/shell/mod.rs:3291 `lead = e.max(cx.titlebar_inset() + 8.0)` (leading side only); :3307 pins `hud::search_trigger` with `pin(None, Some(e), Some(e), None)`; vendor/rune/src/runtime/cx.rs:157 `Cx::chrome_insets()` is never called.
- What is wrong: Only the macOS leading inset is honoured. On Windows the rune custom frame draws Minimise, Maximise and Close over the view at the top right; the pill is pinned to the same corner. Headless pictures cannot show it because the harness reports a macOS inset; the fault is provable in the code.
- Why it matters: Close and Maximise cover the command search, or the pill covers the window buttons, on two of the three target platforms. All eight examiners judged macOS only.
- Fix: Read `chrome_insets()` start and end and pin both pills inside them; add a Windows render to the snap sweep. Size S.
- Seen in: Code only: shell/mod.rs:3291 to :3307, vendor/rune/src/runtime/cx.rs:149 to :159; `snaps/light/default.png` for the pill position
- Theme: UIT-41

### UI-X-06 The audit never saw a blank board, schematic or symbol, a large board, or scale 2 except for 30 scenes
- Severity: S3
- Kind: missing
- Scenes: palette-empty, footprint-empty, symbol-empty, gerber-empty, generators-empty
- Where: Scene list ~/kelvin-build/audit/ui/scenes.txt; snap runner ui/snap-scene.sh (`DESIGN=` and `SCALE=` are optional and were used for about 30 renders).
- What is wrong: 1,182 scenes show one demo design. No scene stages the first-run state of the board, sheet or symbol editor, so empty-state copy, first-click guidance and new-project defaults were never judged.
- Why it matters: A new user meets exactly those screens first.
- Fix: Add board-new, sheet-new, symbol-new, footprint-new, one dense board, one long-name project; run the 100 busiest scenes at scale 2. Size M.
- Seen in: `ui/scenes.txt`; `snaps/light/footprint-empty.png`, `snaps/light/symbol-empty.png`
- Theme: UIT-51

## Grade check

Examiner totals: A 1, B 291, C 693, D 195, X 2.

Per batch (examiner grade, share of B, and what the B and C screens carry):

| batch | A | B | C | D | X | B share | B screens with an S2 or S1 finding | B screens with only S3 or none | S1-carrying screens graded C instead of D |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| b0 | 0 | 37 | 84 | 27 | 0 | 25% | 29 | 8 | 10 of 33 (30%) |
| b1 | 0 | 55 | 79 | 14 | 0 | 37% | 38 | 17 | 21 of 34 (62%) |
| b2 | 0 | 50 | 72 | 26 | 0 | 34% | 32 | 18 | 26 of 52 (50%) |
| b3 | 0 | 13 | 124 | 11 | 0 | 9% | 11 | 2 | 8 of 19 (42%) |
| b4 | 1 | 33 | 87 | 27 | 0 | 22% | 21 | 12 | 23 of 50 (46%) |
| b5 | 0 | 71 | 71 | 5 | 1 | 48% | 40 | 31 | 5 of 8 (62%) |
| b6 | 0 | 19 | 103 | 25 | 1 | 13% | 16 | 3 | 37 of 62 (60%) |
| b7 | 0 | 13 | 73 | 60 | 0 | 9% | 12 | 1 | 29 of 87 (33%) |

**The batches did not use the same scale.** B share runs from 9 percent (b3, b7) through 22 to 25 percent (b4, b0) and 34 to 37 percent (b2, b1) to 48 percent (b5). In b5, 31 of 71 B screens carry only S3 findings or none; in b3 and b7, 11 of 13 and 12 of 13 B screens carry an S2. Screens whose worst finding is S1 are graded C in 62 percent of b1 and 60 percent of b6 but 30 percent of b0 and 33 percent of b7.

Drift measurement: I re-graded 56 screens with the examiner rubric (A release quality, B small faults only, C poor, D broken), opened by contact sheet: 40 stratified (per batch 2 B, 2 C, 1 D, random seed 7), 8 paired preferences and setup pages (b5 B against b3 C on similar dialogs), 8 more paired dialog and menu pages. Agreement 44 of 56 (79 percent).

| examiner grade | n | mine B | mine C | mine D |
| --- | --- | --- | --- | --- |
| B | 23 | 19 | 4 | 0 |
| C | 25 | 7 | 18 | 0 |
| D | 8 | 0 | 1 | 7 |

Where we differ: I graded lower than b5 for clipped content (preferences-3d-raytracing, design-block-libraries), lower than b1 for the contradictory Close and Cancel pair (footprint-associations, B to C); I graded higher than b4 (sheet-chooser-power, gerber-dcode: B), b3 (appearance-dark-3d, schematic-setup-annotation: B), b7 (vcs-integration-off: B) and b5 (gerber-show-source, C to B). Direction: b3 and b4 are the strictest, b5 and b1 the loosest, b7 mixed. The rubric rule "any S1 finding means D" does not reproduce my grades (agreement 22 of 48), so I do not use it.

Corrected counts (stratified by examiner grade; the sample is 56, so read each number as plus or minus 60):

| | A | B | C | D | X |
| --- | --- | --- | --- | --- | --- |
| examiners | 1 | 291 | 693 | 195 | 2 |
| corrected, same scale for all batches | 1 | about 434 | about 574 | about 171 | 2 |

Of the 195 D grades, 113 are staging duplicates (UIT-02), which say nothing about the product; product D is about 82. Of the 693 C grades, 55 are duplicates; of the 291 B, 13. Counting only product screens (997 after removing the 181 duplicates and 2 failed renders), the corrected split is A 1, B about 410, C about 520, D about 70 (the unusable ones: UIT-01 overflow, %s placeholders, opaque fills, missing console).

## The fifty worst screens

Ranks 1 to 15 are my own order after looking at each picture (product impact: task blocked, wrong data, object hidden). Ranks 16 to 50 are computed: sum of finding weights (S1 3, S2 2, S3 1) over findings in product or mixed themes and singles, staging-theme findings not counted, plus 3 for D and 1 for C on scenes that are not duplicates. Reason is the heaviest finding of the screen. Themes lists the product themes whose fix lifts it.

| rank | scene | grade | score | reason | themes |
| --- | --- | --- | --- | --- | --- |
| 1 | board-footprint-properties | D | - | Dialog runs off the bottom of the window, no footer, OK unreachable; repeats the inspector behind it | UIT-01, UIT-19, UIT-48 |
| 2 | produce-pcb | D | - | Literal "%s" placeholders and no destination; one OK button (UI-b0-11) | single |
| 3 | rule-editor-overlay-hole-to-hole | D | - | Conditions clipped under the footer, a bare floating 0 value, Save enabled | UIT-01, UIT-07 |
| 4 | reannotate | C | - | Middle options half-cut under the change log, footer reports a result before Apply | UIT-01, UIT-43 |
| 5 | point-editor-arc-keep-radius | D | - | The edited arc is invisible; a construction circle fills the view | UIT-26 |
| 6 | draw-polygon-commit | C | - | Committed polygon is a solid opaque black blob hiding the board (UI-b2-67) | single |
| 7 | text-item-properties-footprint | D | - | Modal over a modal; preview cropped to unreadable giant text | UIT-25 |
| 8 | sheet-bounding-boxes | D | - | Bounding boxes render as opaque grey blobs over the sheet (UI-b0-16) | single |
| 9 | gerber-print | C | - | Print panel covers a quarter of the board; radios drawn as ticks; path truncated | UIT-04, UIT-23, UIT-06 |
| 10 | footprint-context-menu | C | - | Menu taller than the window, library names middle-truncated | UIT-24, UIT-05 |
| 11 | update-footprints | C | - | Last option row half-cut under the report, zero-count tabs, "No changes" style footer | UIT-01, UIT-49, UIT-43 |
| 12 | symbol-open | C | - | Hidden Description text drawn through the symbol body | UIT-13 |
| 13 | import-netlist | C | - | Raw zero UUIDs in the change list, tail-truncated path | UIT-09, UIT-05 |
| 14 | migrate-3d-models | C | - | Primary "Replace Models" live beside "No changes." | UIT-07 |
| 15 | generators | C | - | Panel covers footprints, History pill half hidden, "/VPP(slash)MCLR", toast over board | UIT-04, UIT-34, UIT-03 |
| 16 | footprint-text-box-point-editor | D | 9 | UI-b2-13: Point-editor handles are a few screen pixels and unlabelled | UIT-26 |
| 17 | preferences-grid-list | C | 9 | UI-b5-43: Grids edit page shows three different "selected/current" grids at once | UIT-36, UIT-25 |
| 18 | preferences-mouse | C | 9 | UI-b5-22: Preferences content is clipped by the dialog footer - half-rows visible, no scrollbars anywhere | UIT-01, UIT-45, UIT-23, UIT-40, UIT-20 |
| 19 | rule-editor-overlay-silk-to-silk | D | 9 | UI-b7-03: Rule-editor Conditions are clipped by the dialog footer | UIT-01 |
| 20 | rule-editor-overlay-via-count | D | 9 | UI-b7-03: Rule-editor Conditions are clipped by the dialog footer | UIT-01 |
| 21 | sheet-chooser-blocks | D | 9 | UI-b4-07: Toasts stack, repeat and answer the wrong action | UIT-03 |
| 22 | assembly-dark | D | 8 | UI-b0-08: Plugin errors leak raw paths and overflow the card | UIT-29, UIT-12 |
| 23 | draw-zone-settings | C | 8 | UI-b2-68: Zone tool starts with "no net" and never asks for one - a netless zone can be drawn to completio | UIT-11 |
| 24 | footprint-draw | D | 8 | UI-b7-12: Footprint Draw shows three conflicting tool hints at once | UIT-39, UIT-03 |
| 25 | footprint-text-table | D | 8 | UI-b2-28: Footprint text table is drawn off-screen below the viewport | UIT-21 |
| 26 | paste-carry | C | 8 | UI-b2-02: Carried/ghost item is invisible or stale in the inspector while carrying | UIT-08, UIT-03 |
| 27 | paste-image-carry | D | 8 | UI-b2-02: Carried/ghost item is invisible or stale in the inspector while carrying | UIT-08, UIT-03 |
| 28 | plugin-fab-written | D | 8 | UI-b0-08: Plugin errors leak raw paths and overflow the card | UIT-29, UIT-05 |
| 29 | plugin-fab-written-dark | D | 8 | UI-b0-08: Plugin errors leak raw paths and overflow the card | UIT-29, UIT-12 |
| 30 | plugin-panel-written | D | 8 | UI-b0-08: Plugin errors leak raw paths and overflow the card | UIT-29, UIT-05 |
| 31 | reference-image-point-editor | D | 8 | UI-b2-13: Point-editor handles are a few screen pixels and unlabelled | UIT-26 |
| 32 | rule-editor-new-orientation | D | 8 | UI-b7-03: Rule-editor Conditions are clipped by the dialog footer | UIT-01, UIT-07 |
| 33 | sheet-design-blocks | C | 8 | UI-b4-07: Toasts stack, repeat and answer the wrong action | UIT-03, UIT-44 |
| 34 | symbol-de-morgan | D | 8 | UI-b7-08: Hidden symbol fields render on canvas and collide with the drawing | UIT-13 |
| 35 | symbol-export-view | C | 8 | UI-b7-08: Hidden symbol fields render on canvas and collide with the drawing | UIT-13, UIT-05, UIT-09 |
| 36 | symbol-library-fields-edited | D | 8 | UI-b7-06: Symbol Fields Table overflows the window; columns and rows are cut | UIT-01, UIT-11 |
| 37 | symbol-library-fields-grouped | D | 8 | UI-b7-06: Symbol Fields Table overflows the window; columns and rows are cut | UIT-01 |
| 38 | symbol-selected-field | D | 8 | UI-b7-09: Selection turns the symbol grey, like a disabled item | UIT-11, UIT-13 |
| 39 | board-design-blocks | C | 7 | UI-b4-07: Toasts stack, repeat and answer the wrong action | UIT-03, UIT-44, UIT-04 |
| 40 | change-symbols | C | 7 | UI-b1-04: Long dialogs clip their middle options under the footer | UIT-01 |
| 41 | drc | C | 7 | UI-b2-90: Checks list messages are left-truncated ("… library 'Capacitor_THT'") and contain indistinguisha | UIT-05, UIT-32, UIT-03 |
| 42 | gerber-sketch-all | D | 7 | UI-b5-03: Gerber display mode (sketch lines/flashed/polygons, D-code text, flip) is never named on screen | UIT-17 |
| 43 | remote-symbols-invalid | C | 7 | UI-b6-10: Remote symbols dialog: two providers expanded at once, status text right-aligned far from its ro | UIT-42, UIT-31 |
| 44 | sheet-chooser | B | 7 | UI-b4-06: Dialogs are fixed-height: dead space tall, footer lost small | UIT-01, UIT-05 |
| 45 | table-properties | C | 7 | UI-b2-29: Dialog chrome: stray Esc chip, "OK Enter" black pill, and a KiCad "<<<" token | UIT-42, UIT-19, UIT-45 |
| 46 | table-properties-empty | C | 7 | UI-b2-29: Dialog chrome: stray Esc chip, "OK Enter" black pill, and a KiCad "<<<" token | UIT-42, UIT-19, UIT-43 |
| 47 | update-pcb-report | C | 7 | UI-b1-02: Dialog report and toast contradict each other on screen at once | UIT-03, UIT-49 |
| 48 | agent-bar | C | 6 | UI-b1-30: Agent proposals print raw engine calls and UUIDs, and duplicate Accept/Reject | UIT-09, UIT-04 |
| 49 | agent-bar-waiting | C | 6 | UI-b1-30: Agent proposals print raw engine calls and UUIDs, and duplicate Accept/Reject | UIT-09, UIT-04 |
| 50 | agent-ghost-added | D | 6 | UI-b1-33: Added-item ghost is invisible | UIT-08 |

## Coverage

- Finding blocks in b0.md to b7.md: **516** (512 parsed by build/parse.py + 4 `x` extensions).
- In themes: **368** (themes hold 375 ids in total: 368 findings + 6 new UI-X + 1 systemic note UI-b5-50).
- Singles: **148**.
- Themes total + singles total = 368 + 148 = **516** = 516 (every id exactly once: yes).
- New findings by me: **6** (UI-X-01 to UI-X-06); with them the audit has 522 findings: 374 in 51 themes plus 148 singles.
- The brief's 509 is the 512 parsed findings minus the 3 stubs whose severity did not parse (UI-b3-25, UI-b3-30, UI-b3-45); the 4 `x` blocks make it 516. All 516 are counted here.

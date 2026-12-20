# 021-manual

Lane `manual` of Kelvin 0.2.1. Branch `021-manual`, PC seat `seat-app1` (shared with other lanes; `pc-sh` exit 76 means wait).

## Done

- `docs/manual/`: `README.md` (index, "Find it fast"), `window.md`, `schematic.md`, `board.md`, `checks.md`, `fabrication.md`, `ai.md`, `from-kicad-and-altium.md`, `keyboard-shortcuts.md`, `command-line.md`. Every key, menu name, command and flag was checked against `crates/app/src/shell/keymap.rs`, the menu tables, the action table, the plugin manifests, or the `--help` text of the built `kelvin` (a dump of 80 commands, `help/` of the evidence folder).
- Shortcut tables are generated: `the_manual_shortcut_tables_list_exactly_the_keys_the_keymap_binds` (`crates/app/src/shell/keymap/manual.rs`) writes them between the markers of `keyboard-shortcuts.md` with `KELVIN_WRITE_MANUAL=1` and fails on any difference without it. After a keymap change, run `KELVIN_WRITE_MANUAL=1 cargo test -p kelvin-app the_manual_shortcut_tables` and commit the file.
- Site: `site/scripts/manual.mjs` turns `docs/manual/*.md` into `site/manual/**/index.html` and `site/src/content/manual.json` (`pnpm manual`; `pnpm build` runs it first). The generated pages are committed, because the site may build with `site/` as its root and no `docs/` beside it. The generator fails on a Markdown file that is not in `PAGES`, on a link to a page that does not exist, and on a link to a heading that does not exist. `site/scripts/manual.test.mjs` (in `pnpm test`) fails when a committed page differs from what the Markdown generates.
- Site chrome: the sidebar has a Manual group and a Guides group; the top nav "Docs" goes to `/manual/`; the home footer links the manual; `llms.txt` lists the pages (`{{MANUAL_LINKS}}`); `sitemap.xml` lists them (`{{MANUAL_URLS}}`), both filled from `manual.json` in `vite.config.ts`. `docs.css` styles `code` in table header cells and lays the two sidebar groups out as one strip on narrow screens.
- In-app Help (`crates/app/src/shell/web_help.rs`): Getting Started opens `https://trykelvin.app/manual/`; Help opens `board/` (board, footprint, 3D), `schematic/` (schematic, symbol) or `fabrication/` (Gerber viewer). Get Involved and Donate still open KiCad's pages. Entry "Help and Getting Started open the Kelvin manual" in `docs/deviations.md`, section "Lane 021-manual (0.2.1)".

## Decisions

- Domain: `site/.env` and `docs-chrome.ts` say `trykelvin.app`. The orchestrator's memory notes say `trykelvin.dev`. The manual, the llms files and the in-app links use `trykelvin.app`, the value in the site configuration. Check that before release.
- The Help menu entry and its palette command read "Kelvin Manual" (a label override in the keymap row and the menu item, so the palette parity test still matches).
- No screenshots in the pages except the ones listed under Evidence. A page without a picture is better than one with a mocked picture.
- `F8` is bound twice in the keymap (Update PCB from Schematic in the board and schematic scopes, Next Marker in Everywhere); `Ctrl+G` is Search in the board and schematic scopes and something else in others. The manual does not teach `F8` for markers. Listed here so the keymap owner can decide.

## For the orchestrator: 0.2.1 features that other lanes add

Add these to the manual after the merges, then run `KELVIN_WRITE_MANUAL=1 cargo test -p kelvin-app the_manual_shortcut_tables` for the key tables and `pnpm manual` in `site/`:

| Feature (lane) | Page to edit |
| --- | --- |
| Auto-pan while moving or routing near the canvas edge; preference "Automatically pan while moving object" | `board.md`, section Move, rotate and flip, and `window.md` |
| `Shift+R` rotate by angle (today `Shift+R` rotates clockwise and also cycles the router mode in the router scope; the manual documents Move Exactly for an exact angle) | `board.md` Move, rotate and flip; the README row "Rotate by an exact angle" |
| Orthogonal pad entry in the router | `board.md`, section Route |
| `kelvin pcb optimize-tracks` and the Optimize Tracks command | `board.md`, `command-line.md` (Edit a board from the shell) |
| Teardrops | `board.md`, section Zones or a new Teardrops heading |
| The guided tour | `window.md` and the README; the manual has no tutorial page by decision of the owner |
| The router fixes from the KiCad forks (walkaround overflow, arc hull, via pushout) | none; no user-visible control |

## Evidence

2026-12-18, PC seat `seat-app1`, debug build, `KELVIN_OFFLINE=1`:

- `cargo test -p kelvin-app the_manual_shortcut_tables`: passes. With the `"Board editor and Gerber viewer"` title in `manual.rs` changed by one character it fails (exit 101), then restored.
- `cargo test -p kelvin-app help_and_getting_started`: passes. With `"board/"` changed to `"boards/"` in `web_help.rs` it fails (exit 101), then restored.
- `cargo build --bin kelvin-app`: ok. Snapshots by `kelvin-app --scene NAME --size 1440x900 --scale 1 --at 2 --snap OUT.png pic_programmer.kicad_pro`, copied to `~/kelvin-build/021/manual/snaps/`: `board.png`, `checks-drc.png`, `agent-bar.png` (judged by eye, used in `docs/manual/images/`), and `workspace-split.png`, `palette.png`, `route-tool.png` (not used).
- Site: `pnpm build` ok (10 manual pages, sitemap and `llms.txt` list them). `node --test scripts/manual.test.mjs` passes, and fails when `docs/manual/checks.md` changes without `pnpm manual`. Headless Chrome screenshots of `/manual/board/`, `/manual/keyboard-shortcuts/`, `/manual/checks/` at 1440 px and `/manual/ai/` at 390 px are in `/private/tmp/claude-501/scratch/m-*.png`; the Docs link of the top nav is current on them.
- Not run, by the speed rule of the common brief: `cargo check --workspace --all-targets`, `cargo xtask comments`, `file-size`, `dead-pub`, `dup-fn`, `swallow`. The orchestrator runs them on `main`.
- One `pc-sh` attempt ended with exit 75 (C 9733 MB of 10000); the second attempt ran after drive C had 36 GB free.

## Round 2 (2026-12-19, after merging main at 26e2fc35b)

Added to the manual, checked against the code and the lane progress files on main: auto-pan and its two preferences, Rotate by Angle (`Ctrl+R`), straight pad exits, Optimize tracks (palette and `kelvin pcb optimize-tracks`), Trusted agent mode, What's new, automatic updates and `kelvin update`, the empty board of a schematic-only project. Already on main from other lanes: FABRICATION.md (`fabrication.md`), Report a problem (`window.md`). Skipped by order: teardrops, the guided tour.

- `KELVIN_WRITE_MANUAL=1 cargo test -p kelvin-app the_manual_shortcut_tables` on seat-app4: the key tables came out identical to the committed file, and the check run passes.
- `pnpm manual` and `node --test scripts/manual.test.mjs` in `site/`: pass. The site was not built for deployment or published.

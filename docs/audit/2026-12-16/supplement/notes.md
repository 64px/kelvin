# Supplement to the Opus entry-point audit

**Verdict.** The original 900 entries miss 182 entry points. The largest gaps are the 70 KiCad IPC requests, the pcbnew Python API and six engine operations. Three findings are new and rank high:

1. Direct IPC edits are recorded as the person's own edits (S-IPC-09). This affects 15 KiCad requests and three Kelvin messages.
2. In the app, the IPC view requests do not reach the canvas (S-IPC-01).
3. The attach dispatcher answers far more tool names than any surface lists (S-ATT-01).

Every new entry has exactly three ranked improvements. The original files in `../opus` are unchanged.

## Files

| File | Holds |
| --- | --- |
| [entries.json](entries.json) | 182 new entries. The schema matches `../opus/entries.json`. |
| [recommendations.json](recommendations.json) | 46 new recommendations, numbered `S-*`. The schema matches `../opus/recommendations.json`. Each one sits in an existing batch (B01 to B08). |
| notes.md | This page: the method, corrections to the original audit and status drift. |

An improvement that ties to an existing recommendation keeps its `K-*` id in `rec`, so a worker on that batch picks it up with no new id. A new recommendation names its tie in `fix` ("Lands with K-IPC-02", "Lands with K-JS-02", "Lands with K-DO-02", "Lands with S-IPC-05"). Of the 546 improvements, 157 tie to 37 existing recommendations.

## What the original missed

The reference is the compiled snapshot in `~/kelvin-build/release-exec/access-1216` (`registry.json`, `before.json`, `engine-ops.json`, `digits.py`). The builder (kept outside the repository) asserts four conditions over the original and the supplement together:

- every compiled operation has an entry;
- every handled IPC request has an entry;
- every callable script method has an entry;
- every CLI path and every search-pool row has an entry.

| Family | New entries | Where they come from |
| --- | --- | --- |
| Engine operations | 6 | `board.model3d`, `board.migrate_3d_models`, `board.auto_migrate_3d_models`, `board.migrate_3d_models_missing`, `board.unresolved_wrl_references`, `project.set_ipc2581_bom`. The extractor's `[a-z_]+` path pattern skipped `model3d`, `pcb_migrate_3d` and `project_ipc2581` (see `digits.py`). Their six full-tools rows were missed too: the snapshot lists 682 full-mode tools, not 676. |
| KiCad IPC requests | 70 | The 70 members of `excluded.ipc_kicad_messages`, each given its Kelvin handler and its KiCad 10.0.8 handler line from `~/kelvin-ref/kicad`. |
| Kelvin IPC message | 1 | `KelvinCheckedSave`, new in the working tree after the snapshot. |
| Script helpers | 5 | `kelvin.mm`, `kelvin.mil`, `kelvin.toMm`, `kelvin.toMil` and `kelvin.log` (`js_excluded_helpers`). |
| Script globals and aliases | 7 | The global aliases `mm`, `mil`, `toMm` and `toMil`, plus `console`, `params` and `KelvinError`. These are search rows or global names that the 67 `kelvin.*` keys do not cover. |
| Search namespace rows | 5 | `kelvin.blender` (empty summary), `kelvin.export`, `kelvin.panel`, `kelvin.parts`, `kelvin.sim`. |
| Search type rows | 16 | The `via: execute` type rows of the pool, such as `Footprint`, `Item`, `Row` and `Report`. |
| CLI groups and dispatchers | 19 | The 15 group paths in the snapshot (`kelvin pcb`, `kelvin pcb export`, `kelvin fab` and the rest) and the bare `kelvin ax setup`. The working tree adds `kelvin parts` and its three subcommands. |
| CLI flags | 2 | `kelvin mcp --attach`, whose help probe read the parent help, and `kelvin mcp --level` / `KELVIN_LEVEL` (working tree). |
| MCP protocol | 4 | `initialize`, `tools/list`, the `tools/call` dispatcher, and `ping` with unknown methods. |
| `do` keys | 3 | `path` (the original README counts it, but no entry exists), `limit`/`why`, and `drop_copper`/`replace_missing` (working tree). |
| Attach | 2 | The wire (hello, token, level, run, `{tool, args}`, cancel) and the app's dispatcher, which answers raw names (`crates/app/src/shell/attach.rs:425-546`). |
| Plugin manifests | 2 | `plugin.toml` (`crates/plugins/src/manifest.rs`) and KiCad's `plugin.json` (`crates/api/src/plugin/manifest.rs`). |
| pcbnew functions and classes | 36 | The module functions that touch files, sessions or the editor, plus `ActionPlugin`, `FootprintWizardPlugin`, `BOARD`, `PLOT_CONTROLLER`, `ZONE_FILLER` and the six writers. |
| pcbnew helper groups | 4 | The unit, layer-predicate, type/field and version helpers. |

### Grain of the pcbnew entries

The package has 232 public classes with 2,985 public methods. No method has its own entry. Class methods are reached through the class entries, and the pure helpers are grouped by module. At method grain, each entry would repeat the same three recommendations: S-PY-11 (property test against KiCad's module), S-PY-12 (index the API) and K-IPC-04 (gap table). This is the only aggregation left. A worker who wants method grain can generate it from `__init__.py` with those three recommendations.

`RunAction` reaches every pcbnew action name in the app except the 37 in `NOT_PORTED` (`crates/app/src/shell/api_actions.rs:62-64`). Those names are argument values of one entry, like the `do` keys. The `RunAction` entry asks for them to be listed.

## Corrections to the original audit

1. **The IPC exclusion reason does not hold.** `coverage.json` excluded the 70 KiCad messages as "exact ports covered by the xtask kipy oracle; the porting rule forbids per-message behaviour changes". Both halves are wrong.
   - `cargo xtask api` builds its expected replies from Kelvin's own engine (`xtask/src/api.rs:562-671`).
   - `cargo xtask kipy` runs a KiCad client against Kelvin only, on two boards (`xtask/src/kipy.rs:23`).
   - Nothing compares a reply with KiCad's (S-IPC-02).
   - The porting rules allow a deviation where KiCad loses the user's work. `docs/deviations.md:242` already holds one for `InteractiveMoveItems`. S-IPC-04 uses the same rule.
2. **K-IPC-01 rested on a false premise.** It said the KiCad source is on the PC, not on this Mac. The 10.0.8 source is at `~/kelvin-ref/kicad`. It declares `UpdateBoardStackup` (`api/proto/board/board_commands.proto:50`) and `RefreshEditor` (`api/proto/common/commands/editor_commands.proto:33`) and registers no handler for either. "Port the handlers that KiCad has" therefore ports nothing, and answering them would invent behaviour. Only the documentation half applies, and the working tree has done it (`docs/ax/ipc.md`, `crates/api/tests/ipc_docs.rs`).
3. **The helper exclusion is wrong.** The original excluded `mm`, `mil`, `toMm`, `toMil` and `log` as "pure conversions and logging". These are the most used calls, and each has a defect:
   - `mm(3000)` and `mil(100000)` overflow the i32 board range with no error (S-JS-01).
   - `toMm(1.27)` accepts a millimetre value without complaint (S-JS-02).
   - `log` cuts lines and runs, and that limit is not declared (S-JS-03).
4. **"No app GUI action is audited because agents reach the app only through attach" is not true.** Plugins reach the app through IPC `RunAction`, `InteractiveMoveItems` and the view requests. S-IPC-01 found that the view requests stop at the server.
5. **Do not "fix" these two KiCad faults.** Both are exact ports:
   - The error text `copper_layer_count must be below %d` comes from KiCad's own `fmt::format` call with a printf placeholder (`pcbnew/api/api_handler_pcb.cpp:1033`).
   - `pcbnew.FootprintIsWritable` returns `None` because KiCad's `footprint.i:174-176` lacks the `return`.
6. **The extension entries miss a defect.** `IPC.kiapi.board.commands.KelvinCommand`, `KelvinFillZones` and `KelvinImportSpecctraSession` apply through `Engine::apply_batch`, which records `Author::Human` (`crates/engine/src/core/engine_apply.rs:27-29`). S-IPC-09 belongs on those three entries as well. They are not edited here, because the original stays unchanged.
7. **`MCP.v2.attached.*` understates the attached surface.** The app's dispatcher answers `redo`, `preview_batch`, `vcs`, `project`, `execute`, `plugin`, the ten legacy tools and 154 queries by tool name (S-ATT-01).

## Status drift since the original's 17:09 probe

Another session changed the tree while this supplement was written. The supplement's statuses use the state at 17:20 to 17:34. The original's statuses are stale for these recommendations:

| Recommendation | State now |
| --- | --- |
| K-IPC-01, K-IPC-04 | Addressed: `docs/ax/ipc.md` and `crates/api/tests/ipc_docs.rs`. |
| K-IPC-02 | Partly addressed: `docs/ax/ipc.md` covers the Kelvin messages. No search rows exist. |
| K-IPC-06 | Addressed by `KelvinCheckedSave`. `SaveDocument` stays unchecked by design. |
| K-CLI-08, K-CLI-09 | Addressed: `kelvin parts` with `lib` as an alias, and `--json` prints `{imported, failed}`. |
| K-CLI-11 | Addressed: `KELVIN_API_READY=1`, "runs until it is killed", `--exit-after-idle`. |
| K-DO-01 | Addressed: `drop_copper` and `replace_missing`. The schema still advertises `discard` (S-DO-04). |
| Unknown-tool reply | Partly addressed: `crates/cli/src/mcp/catalog.rs` gives suggestions. Nothing has measured it (S-MCP-01). |

The `before.json` help probe also shows group help with kicad-cli branding. The working tree's `crates/cli/src/help.rs` routes groups through `from_tree` and `extensions()`. S-CLI-01 asks for a probe that proves this.

## Limits

- No build, binary run, network call or agent was used. All claims come from reading source on branch `v02`, the KiCad 10.0.8 source at `~/kelvin-ref/kicad`, and the snapshot JSON.
- Line numbers in `kelvin.d.ts`, `crates/cli/src/surface.rs` and `crates/api/src/pcb/mod.rs` moved during the run. Entries cite those files by function or declaration name rather than by line.
- S-IPC-01 and S-IPC-04 need an interactive test in the desktop session (rule 31). S-IPC-02 and S-PY-11 need KiCad on the PC.

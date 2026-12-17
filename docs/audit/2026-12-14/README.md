# Offline agent-workflow diagnostics

`workflows.py` tests rows of the acceptance matrix in [the workflow plan](../../plans/2026-12-14-agent-workflows.md) against a built `kelvin` binary over real MCP. No model runs. It uses copies of StickHub and synthetic projects in a temporary folder, sets `KELVIN_OFFLINE=1` and isolates the settings folders. Python 3.10 or later, standard library only.

## Run

Run in a Windows build seat with `KICAD_CLI` set for stock libraries.

```sh
KICAD_CLI=D:/KiCad/bin/kicad-cli.exe python docs/audit/2026-12-14/workflows.py \
  --kelvin "$CARGO_TARGET_DIR/debug/kelvin.exe" \
  --stickhub D:/kelvin/ref/kicad/demos/stickhub \
  --report "$TMP/workflows.json"
python docs/audit/2026-12-14/guide_recipes.py "$CARGO_TARGET_DIR/debug/kelvin.exe"
python docs/audit/2026-12-14/library_workflows.py "$CARGO_TARGET_DIR/debug/kelvin.exe" "$TMP"
```

`--only NAME` selects one scenario from the table. Repeat it for additional scenarios. Exit code 0 means every executed check passed.

## Access through the shell and MCP

Run `python docs/audit/2026-12-14/sweep.py "$CARGO_TARGET_DIR/debug/kelvin.exe" D:/kelvin/bench-runs/pins-four-1215/pilot/specs/01/input`. The archived StickHub input is the reference for the exact counts and identifiers in this check. The script copies it to a temporary directory and hashes every file before and after the reads.

Append `--baseline PATH` to compare footprint lookups with an earlier Kelvin executable on the same installation. Each executable starts three fresh sessions. The median times cover the MCP round trip after opening the project. The five requests run in a fixed order, so only the first measures a cold session. All returned rows, totals and cursors must match.

The runner inspects the schema of every tool advertised in each MCP mode. It checks the functions on the JavaScript object against both script help and search. It walks the library directory without loading item counts, then checks the project count separately. It compares the ranked pages from script and raw library search and checks both search and footprint candidates against the project files. An unknown nickname must report which library was unavailable. It follows the actual page cursors for footprints and tracks, retries a missing projection on retained data, and checks that shell queries refuse edits and Git operations. These are offline protocol checks. They do not measure how often a model chooses the right call.

## Expected observations

The runner reports passes, failures and skipped cases separately. The guide runner copies the built CLI to a temporary package, installs it in an empty Claude Code profile, checks the registration and installed guide against the CLI, and repeats the installation. It runs the installed examples on a temporary lamp project through MCP. It substitutes existing reference names, a net from the saved board and a track minimum different from the fixture default. It reads the saved board and project independently to verify copper layers, dielectric thicknesses, drill dimensions and the track minimum.

| Scenario | Expected |
| --- | --- |
| `search` | "hide R1's reference label, leave the value", the exact name and `board.patch_feilds` name `board.patch_fields` first. "show me R1's reference field" names `board.footprint_field_table` first. A three-clause query names the patch first, names a DRC operation and says `no match` for the unknown clause. The exact lookup shows a whole `kelvin.apply('board.patch_fields', ...)` call that previews without error (the runner replaces its footprint values with `pcb:R1`). |
| `patch` | The plan's `hide-two-labels` request says `persisted: true`, names R1, R2 and `Reference`, and lists `written[1]: StickHub.kicad_pcb`. An independent S-expression reader finds only `(hide yes)` added to those two properties. A fresh process agrees. The same key replays without applying, a changed request under that key is refused, the same edit without a key changes no byte, and one Undo plus save restores the base board. |
| `refusals` | A missing, locked, ambiguous or conflicting second change is refused by `board.patch_fields` with a specific reason. The disk, R1 and the Undo history stay as they were. |
| `recover` | One reply holds `bad_argument`, both paths (`changes[0].shown`, `changes[1].layerName`), `unknown_key`, `total 2`, `memory: unchanged`, `disk: unchanged` and a runnable `kelvin.help` lookup. One corrected request saves. |
| `review` | One scoped `crystal` finding for Y1 on `/XI` and `/XO`, with a stable id across processes and one rendered image. No file is created or changed. |
| `repeated_checks` | A rules-only edit reruns DRC. A new blocker is named on both save attempts. Undo restores the first verdict. A file changed on disk refuses the save and keeps the external bytes. |
| `mixed_plan` | A plan that fails at step 2 writes nothing. A later explicit save holds exactly what the reply said stayed. |
| `paraphrases` | Report top-one and top-three matches on twelve extra phrasings. A forbidden write first for a read fails the check. These phrases are now known and must stay separate from the paid sample. |
| `setup_drill` | Conflicting units fail before writing. Read the resulting drill from the saved files independently. |
| `delivery` | Check the source digest, every artifact hash, both copper layers and drills. Repeat unchanged, then tamper with one file and require refusal. |
| `libraries` | Resolve stock parts and a temporary project library, without silently substituting a different part. |
| `simulation` | ngspice measures 3 V on the selected output. The schematic is unchanged. |
| `continue_route` | A timeout does not save. The reply shows two examples and a cursor. A changed scope is refused without consuming the continuation. The original scope works once, then expires. |
| `route_summary` | Route six of 42 synthetic connections in one call. A nested result keeps sibling data and the board measurements within 2 KiB. Reading the retained result confirms the original run ID and trace width. |
| `discarded` | Discard an acknowledged checkpoint, restart, and check that no new copper or offer remains. |
| `backup_files` | Kill the process with ordinary backups enabled. Verify recovery and refuse a copy altered after the offer. |
| `blocked_backup` | Block the backup path, kill the process after a failed checkpoint, and check the directory and project hashes. |
| `interrupted` | Terminate the MCP process after a checked checkpoint. Offer an unfinished route on restart and keep the project unchanged. |

`refusals` and `recover` checks fail when the command does not exist, so an "unknown command" refusal never counts as safe.

## Negative controls

`library_workflows.py` reads the example from the installed guide, renders both drafts, then checks the saved symbol link, pin map and drilled pad geometry independently. It also creates a surface-mount part in one call. It checks that conflicts, bad geometry, unrelated library edits and changes outside the project cannot silently pass the same save. The optional second argument names an existing folder for `symbol.png` and `footprint.png`.

- `patch/oracle-control`: the diff reader rejects a planted deletion of R4's `MPN` row.
- `review/control-planted-capacitors`: capacitors planted on `/XI` and `/XO` make the crystal finding disappear.
- `repeated_checks/control-uncached`: a fresh process is the uncached reference.

## Metrics

The table after the checks gives calls, errors, searches, seconds, text bytes, image bytes, exposure and cold or warm calls per scenario. Exposure is the sum of each reply's text bytes times the number of later calls in the same conversation. It estimates repeated context only and is not tokens or money. Sessions that the harness uses to read results back are excluded. `--report` also stores the base and final file hashes and every call.

To compare two builds, run each once. The base board is rewritten by the binary under test, so compare the printed `base` hash first.

## Not covered

This runner cannot see the engine pass counter or the editor selection. The fixture has no variants. Separate engine tests cover check counts and exact continuation with a protected rail. The blocked backup test covers one failed write. It does not emulate a full disk or prove every possible ordering of discard and publication.

## Verification on 14 December 2026

After the four paid pairs had finished, Windows CLI `9771e1ee669a79ca85bad9679f68a21d3b0644013da42cb735d76712ff967c16` passed 108 checks across 18 scenarios, 44 guide checks and 34 library checks. The same three items remain outside the runner. See the [paired record](../../progress/paired-1214.md#follow-up-after-the-four-pairs) for the measurements.

### Earlier build

Run on macOS against `/Applications/Kelvin.app/Contents/MacOS/kelvin` (built 14 December 11:39, SHA-256 `e37d5490…`), which has no `board.patch_fields`: `selected=7 executed=65 passed=19 failed=46 ignored=8`. The failures are the missing command and the search ranking.

As a control of the harness, a temporary copy replaced `PATCH` with the same edit through `board.edit_footprint_fields`: `patch` passed 13 of 14. The one failure was `names-both`, because that command's reply does not name R1 or R2.

Windows CLI `695c43c279605bf3bdc909ace2be1d903cce52c358ef1120f2d034d1c4c07015` passed 105 checks across all 17 scenarios. Three matrix items were outside this runner. The installed guide passed 36 checks on the same binary.

The five-call continuation scenario includes two intentional errors. With the same fixture and limits, the earlier CLI returned 31,194 bytes and this CLI returned 10,534 bytes. The first stopped reply fell from 13,990 to 3,889 bytes. The resumed reply fell from 14,383 to 3,824 bytes. These are observations on a timed route. To check the retained result, the harness then asks for the original pages and reassembles them. Those additional validation reads are excluded from both five-call measurements. This comparison measures text volume only. No model ran.

## Library packages, setup and context accounting

Use a new output directory. The runner stores tool replies and drawings there. It keeps the actual projects in a temporary directory.

```sh
python3 docs/audit/2026-12-14/parts_setup.py /path/to/kelvin /path/to/results
python3 docs/audit/2026-12-14/context_cost_test.py
python3 docs/audit/2026-12-14/context_cost.py /path/to/one/campaign --baseline kicad-skill --candidate kelvin
```

The first command runs real MCP calls without a model. It reads the registration example from the built guide, previews and writes a connector, then reopens the library in a new process. It parses saved symbols and footprints for three more packages. It also compares the saved layer tables and stackups from two ways of applying an eight-layer board setup. The deliberate refusal checks run separately from the two successful sequences counted for that comparison.

The last command reads existing `run.json` files. Use the tool names recorded in that campaign. Each family, task and repeat needs one record on each side with matching model and Claude Code version. Read the grades alongside cost and token counts. An incomplete task can cost less. Check the application versions separately.

`traffic()` counts compact argument JSON and reply text. Cumulative bytes include earlier exchanges once per later call. This excludes the shared instructions, images, tool schemas, model output and protocol framing. It assumes no compaction. Only the campaign records measure tokens and charges.

## Finish a routed design

Run [finish.py](finish.py) with the Windows binary and the saved room-node project from the completed parts pilot. This regression uses a copy of a known design. It does not start an agent or contribute a new benchmark score.

```sh
project=$(echo D:/kelvin/bench-runs/parts-four-1214/pilot/runs/03-kelvin/kelvin/*/work/room-node.kicad_pro)
proof=$(mktemp -d "$TMP/finish-oracle.XXXXXX")
python docs/audit/2026-12-14/finish.py "$CARGO_TARGET_DIR/debug/kelvin.exe" "$project" --oracle "$proof"
```

The USB connector has two VBUS pads with CC pads between them. The direct shortcut must fail and leave the draft usable. A preview then proposes local ground connections. Applying them must keep every original track, arc and via and respect the rectangular antenna keepout inside the module footprint. The geometry check uses bounding boxes and applies to this fixture only. A pad can have a valid route without a local plane connection.

The script also checks selected BOM columns and quantities, refuses a modified package, retries after Undo, and retrieves the full list behind a compact rule reply. A rule approval from an earlier revision must fail. The optional proof folder keeps before and after projects for independent checks. Use copies with the same stock library tables on both sides. Run the PC's private KiCad wrapper with the stream settings, a timeout and the user files check after each call. Compare all ERC findings, board violations, opens and schematic parity after a refill with all track errors enabled.

## Review a project and retrieve individual findings

Run [inspection.py](inspection.py) on copies of projects with both a board and a schematic. The optional video fixture is the saved input with an empty back silkscreen. Never run these checks on an agent's active workspace.

```sh
python -X utf8 docs/audit/2026-12-14/inspection.py "$CARGO_TARGET_DIR/debug/kelvin.exe" \
  "$mixer/multichannel_mixer.kicad_pro" "$pic/pic_programmer.kicad_pro" \
  D:/kelvin/ref/kicad/demos/stickhub/StickHub.kicad_pro --damaged-video "$video/video.kicad_pro"
```

The script opens a fresh session for each copy, checks coverage, reads one result by JSON pointer, and checks that a custom summary can retain an individual footprint without repeating the other data. It compares project file hashes before and after. The fabrication check must identify the empty layer in both reply formats. Byte counts measure returned text only. Use a fresh paired run to measure model behavior.

## Fabrication, simulation and review replay

Run [agent_paths.py](agent_paths.py) on copies of the saved Windows inputs. It never starts an agent. The optional baseline is the CLI from the earlier paid run.

```sh
base=D:/kelvin/bench-runs/wide-four-1215
project=$(echo D:/kelvin/bench-runs/parts-four-1214/pilot/runs/03-kelvin/kelvin/*/work/room-node.kicad_pro)
KELVIN_NGSPICE=D:/KiCad/bin/ngspice.dll python -B -X utf8 docs/audit/2026-12-14/agent_paths.py \
  "$CARGO_TARGET_DIR/debug/kelvin.exe" \
  "$base/pilot/specs/03/input/video.kicad_pro" \
  "$base/pilot/specs/02/input" \
  D:/kelvin/bench-runs/finish-four-1214/pilot/specs/03/input \
  --house-project "$project" --baseline "$base/kelvin.exe"
```

The house project must pass as exported, then fail preflight on a separate copy with one track reduced to 0.02 mm. The ZIP and folder should still match in both cases. The two damaged folders must return exit 5 with the affected layer in both text and JSON. For simulation, compare a low-pass cutoff and a band-pass width against independent circuit calculations. The brief reply must shrink and the default output must still match the baseline. For review, read evidence from a combined script, compare existing and fresh zone fills and recheck the original design. All project and package bytes must stay unchanged. The replay measures what Kelvin returns. It cannot tell us whether a model chooses the shortest path.

The video replay also walks 13 findings in order. It starts with one example, resumes after that example, and checks the remaining pages against a single review. It reads three IDs from the inspection snapshot in reverse order, compares two batches with a single column read, checks ID and description alignment and asks for three missing fields at once. The fabrication replay corrupts the ZIP in a scratch copy, rebuilds with the original JLCPCB preset in a fresh folder, and checks that the new ZIP passes while the corrupt one stays unchanged.

# AX audit: Kelvin's agent surface (MCP server, `do` code mode, AX facade, `kelvin` CLI)

Worktree `/Users/hridyaagrawal/Honey/kelvin-wt/audit` @ `98a8c364c` (branch `v02`). Read-only audit, nothing built or run. Byte sizes below come from the source text (a Python pass over the Rust string constants) and from the size bounds that the repo's own tests enforce; token estimates are bytes / 4. Where I could not measure I say so.

---

# PART 2: the surface as an agent meets it (inventory)

## 2.1 Which surface an agent gets

| How it is started | Tool list | Server instructions |
| --- | --- | --- |
| `kelvin mcp [PROJECT]` (default) | `open`, `do`, `render`, `search` (4 tools) | `do_tool::INSTRUCTIONS`, 3,954 B (test caps it at 4,095 chars: "Claude Code cuts at about 4,096") |
| `kelvin mcp --attach [PORT]` (talks to the running app) | `open` (no `path`/`discard`), `do` (no `path`), `render`, `search`; all forwarded to the app, a change waits for the user to accept | the same 3,954 B string |
| `KELVIN_MCP_TOOLS=legacy` | 10 tools: `summary check render edit search open save undo execute plugin` (attached: 9, no `open`) | `codemode::INSTRUCTIONS`, 1,280 B |
| `kelvin mcp --full-tools` | `open save undo redo apply_batch preview_batch render execute plugin` + one tool per engine query, per VCS query, per VCS command, per command (docs say 528 commands), per project op, per route step. `search` is NOT among them. | `codemode::INSTRUCTIONS` (1,280 B; it tells the agent to use `search "name"`, a tool this surface does not have) |

Not measured: the size of the `--full-tools` tools/list. 528 commands at roughly 300-800 B of schema each is on the order of 150-400 KB (40k-100k tokens). Estimate only.

## 2.2 Default surface, tool by tool (bytes of description; schema in short form)

| Tool | Description | Input schema (all properties) | Reply |
| --- | --- | --- | --- |
| `open` | 333 B | `path`:string **required**; `focus`:string; `check`:bool; `erc`:bool; `discard`:bool | TOON digest (board, layers, counts, pours, net classes, ref ranges, sheets, unrouted); with `focus` and `check` the details and DRC/ERC are appended as separate TOON documents in one string. Reloads from disk (drops undo history, handles, last check) when nothing is unsaved. |
| `do` | 1,874 B (+92 B when attached) | `code`:string; `plan`:[{command:string **required**, args:object}]; `plugin`:object; `undo`: "undo"\|"redo"; `preview`:bool; `verify`: drc\|erc\|both\|none; `save`:bool; `path`:string (not attached). Exactly one of code/plan/plugin/undo (or `save` alone). | TOON: script result or `changed`, `applied`, `verify{drc{errors[b,a],warnings[b,a],worse[],better[],not_countable[],rules_changed,not_checked}, erc{..}}`, `saved{written,revision,warning,...}` or `saved{no: reason}`, `no_check_covers`, `not_written_yet`; PNG when the script asked for a picture |
| `render` | 173 B | `view`: board\|schematic; `focus`:string; `violation`:int; `box`:number[] (no length bound in the schema); `sheet`:string; `annotate`:[refs\|nets\|drc\|ratsnest\|pads]; `size`:int (px, max 1000, default 800) | TOON picture facts + one PNG |
| `search` | 202 B | `query`:string **required**; `detail`:bool; `limit`:int (default 8) | TOON: `matches`, `showing`, `results[]` one line per hit (`name(sig) [via] gist`); exact name or `detail` gives the arguments |

- `tools/list` is bounded by test at 4,600 B (about 1,150 tokens); instructions 3,954 B (about 990 tokens); the repo test caps both together at 8,700 B. **Cost before the first call: at most about 8.6 KB, about 2,150 tokens.** I could not run it to get the real figure.
- Optional extras an agent pays only when it looks: `kelvin.d.ts` 16,328 B (about 4,100 tokens), the installed `SKILL.md` (the same 3,954 B instructions plus a shell table and flags, about 6-7 KB, about 1,700 tokens), `search` calls.
- `format: "json"` is accepted by `search` and `render` (and by every legacy tool) but is in no schema; an agent cannot discover it.

### Legacy surface (`KELVIN_MCP_TOOLS=legacy`), same detail

| Tool | Description | Schema |
| --- | --- | --- |
| `summary` | 189 B | `of`:string |
| `check` | 219 B | `erc`, `review`, `pin`:bool; `checks`:string[]; `box`:number[]; `near`:string\|[x,y]; `radius`:number; `parts`:string[]; `per_rule`:int (default 3) |
| `render` | 173 B | same as the default `render` |
| `edit` | 176 B | `calls`:[{command,args}] **required**; `preview`:bool |
| `search` | 202 B | `query` **required**, `detail`, `limit` |
| `open` | 98 B | `path` **required** |
| `save` | 108 B | none (the `checked` object that `do` sends is not in the schema) |
| `undo` | 62 B | `redo`:bool |
| `execute` | 968 B | `code` **required**, `preview` |
| `plugin` | 364 B | `action` **required** (list\|scaffold\|test\|run\|reload), `id`, `dir`, `params`, `preview`, `board`, `selection`, `name`, `description`, `runtime`, `scope` |
| (hidden: `find`, `query`) | 425 B, 138 B | reachable only through `kelvin.find` / `kelvin.query` in scripts; `find` says "Default 50", the script `find` returns every match |

## 2.3 `kelvin.*` of code mode (all synchronous; a failure throws `KelvinError{error,target,cause,hint}`)

Source: `crates/plugins/src/prelude.js`, `crates/plugins/kelvin.d.ts`. Units: mm for the "facade" calls, nm for the "engine" calls.

| Call | Takes | Returns | Unit |
| --- | --- | --- | --- |
| `summary(of?)` | name | the digest, or one part/pad/net/symbol | mm |
| `find(filter \| kind, filter \| ref \| #id)` | `{kind,ref,value,net,layer,near,radius,box,fields,limit}`, many aliases (`type`, `reference`, `refs`, `part`, `pad`, `pin`, `detail`, `all`, `name`) | an ARRAY of rows that also carries `.matches .showing .items .rows .parts/.pads/...`; a lone `#id` or uuid string returns ONE object instead | mm |
| `item(id \| id[])` | name, #handle, uuid | one find-row (mm) for part/pad/track/via/zone, else `{id, properties_nm, kind}` (nm) | mm or nm, depends on the item |
| `near(place, {radius,limit})` | name or [x,y] | `{near, radius_mm, parts, pads, tracks, vias, zones}` | mm |
| `documents()`, `items({document,kind,box})` | | counts per document; `Item[]` | nm |
| `footprints(refs?)`, `footprint(ref)`, `symbols(refs?)`, `pads(refs?)`, `nets()`, `layers()`, `properties(id)` | refs: string with `,`/glob, or list | typed rows (`Footprint{id,reference,value,footprint,layer,x,y,path}`, pads `{id,reference,number,net,x,y,layers,tracks}`) | nm |
| `drc(opts?)`, `erc(opts?)` | | `{errors,warnings,exclusions,rules[{rule,severity,count}],violations[],unconnected[],parity[]}` | mm (`at`, `from`, `to`) |
| `drc.local({box\|near+radius\|parts, per_rule})` | | `{check,scope,revision,errors,warnings,not_checked?,took_ms,rules[{rule,severity,count,violations[{x,y,items,detail}]}]}` | mm |
| `apply(calls\|call\|command,args, {preview})` | engine commands | `{revision, description, diff, output?, warnings?, touched}` | nm / `mm()` / "1.27mm" |
| `attempt(fn)` | | `{ok,value}` or `{ok:false,error}`; rewinds on throw or `false` | |
| `query(name,args)` | engine query | the query's own shape; on a KelvinError it may be answered by `find`/`item` instead (AX-19) | nm |
| `commands(words?)`, `help(name)` | | counts and groups, or `{name,kind,title}[]`; description + arg schema | |
| `selection()`, `plugins()`, `plugin(id,params)` | | refs; plugin list; result of a nested plugin | |
| `board.outline()`, `board.zonesAt(points)`, `board.pours(net)`, `board.stitchPlan(opts)` | | polygons; per point `{net,layer}[]`; zones; places `[x,y,fits]` | nm (zonesAt guesses, AX-09) |
| `export.fab/ibom/model/render3d/layers(opts)`, `blender.open`, `panel.plan/write`, `parts.search/import/datasheet/create` | | files written + facts | |
| `mm(x) mil(x) toMm(n) toMil(n) log(...)` | | | |

## 2.4 CLI an agent is told about

- In the `do` description and the installed skill: `kelvin pcb render --side top -o 3d.png X.kicad_pcb`; `kelvin pcb export gerbers -o fab/ -l F.Cu,... X.kicad_pcb`; `kelvin pcb export drill`; `kelvin pcb export pos --format csv --units mm --side both -o fab/cpl.csv`; `kelvin sch export bom --fields ... -o fab/bom.csv`; `kelvin plugin trust DIR`; `kelvin lib create-part --help` (from the d.ts); `kelvin ax setup --print`.
- `kelvin ax` (installed skill): `summary`, `inspect NAME`, `find`, `check`, `review`, `render`, `diff`, `setup`; flags `--project PATH --json`; exit 0 done, 1 error, 2 bad flag; **errors and usage are printed to stdout**.
- `main.rs` also routes (undocumented to the agent): `kelvin mcp`, `api`, `lib`, `plugin`, `render` (symbol/footprint preview), `pcb plot|fab|ibom|stitch|models|stackup|place|vrml|jobfile|drill|diff|update|export glb|export pcb3d`, `sch diff|sim`, then kicad-cli's tree (`pcb`, `sch`, `fp`, `sym`, `jobset`, `version`).
- There is no CLI way to edit a design (no `kelvin ax edit`/`do`).

## 2.5 Inconsistencies an agent will trip on

1. **Same field, two units, in sibling calls.** `kelvin.find({kind:"part"})[0].x` is mm; `kelvin.footprint("R1").x` and `kelvin.pads("U1")[0].x` are nm; `kelvin.item("R1").x` is mm but `kelvin.item(<silk id>).properties_nm` is nm. The instructions say only "find, summary and drc.local take and give mm; apply, query and board.* take and give nm"; `footprints/pads/items/item` are not named, and the legacy `execute` text says "Reads give nm" (which is false for `find`).
2. **Same question, three DRC shapes.** `kelvin.drc()` (flat `violations[]`, `at`), `kelvin.drc.local()` (`rules[].violations[{x,y,items,detail}]`), the `check`/`open {check}` TOON report and the `do` delta (`rules[].violations[{n,x,y,items,ids,detail}]`). `drc()` has `exclusions`, the others do not.
3. **Names.** `ref` (find filter) vs `reference` (Footprint row, find aliases) vs `refs` (footprints/pads) vs `parts` (check scope) vs `selection`/`ids` (commands) vs `of` (summary) vs `focus` (render) vs `near` (find/check). Row key `pad` (find) vs `number` (pads()). `layer` ("F.Cu") on a Footprint vs `side` ("front") on a find row. `size` is pixels in `render`, via diameter in find rows, and `[w,h]` as a field alias. `box` (mm, render/find/check) vs `region`+`zoom` (the `--full-tools` render) vs `box` (nm in `items`).
4. **Two ways to run a change.** `do {plan:[...]}` runs each step as its own `kelvin.apply` (names are re-read between steps), `do {code: kelvin.apply([...])}` reads all names before the batch runs. The instructions describe only the second rule. `plan` returns only steps that had output, in a list without step indexes (AX-15).
5. **Hints name tools that do not exist** on the default surface (AX-06).
6. **`path` is accepted by `do` locally, refused when attached**, while the shared instructions say to pass it (AX-05).
7. **The skill is for "MCP not connected" yet embeds the MCP-only notes**, and `kelvin ax` cannot edit; an agent without MCP is told to call `do {path, code}` and has no tool for it.
8. **Replies with no way to ask for less or more.** `open {check:true}` fixes `per_rule` at 3 and has no argument for it; `find` has `limit` but no offset/cursor (the hint is "limit x4" which resends the same rows); `execute` results are cut at 6 KB with `result_bytes` and no paging; `do` verify lists at most 3 sample spots per rule; the `edit/undo` reply lists 20 items and `items_more` is wrong (AX-14).
9. **No dry run** for `open`/`save` alone; `do {preview:true}` covers code/plan/plugin (undo refuses preview, `save` with preview answers `saved{no}`). **No revision precondition**: `do` and `edit` take no expected revision; the only stale guard is the save-time `checked` pair that `do` builds itself (and skips with `verify:"none"`, AX-03).
10. **No batch form for reads** except inside `code`; `search` takes `;`-separated needs (good).
11. **Undo is one step per `do`, but `open` throws the stack away silently.**
12. **Docs drift:** legacy `execute` says "30 s in all", the limit is 120 s (AX-13); `--full-tools` instructions mention `search`, which that surface lacks.
13. **`kelvin ax find`, `check` flags** differ from MCP names: `--per-rule` vs `per_rule`, `--out` has no MCP twin, shell `render` has no `--violation` (hints are rewritten to `--box`), `review` is a shell verb but `check {review:true}` over MCP (and a hidden `review` tool).

---

# PART 1: defects

### AX-01 `kelvin mcp <project>` leaves `Session.opened` empty, so `open`/`do {path}` of the same design is refused once it has unsaved changes
- Severity: S2
- Confidence: confirmed (whole path read)
- Where: crates/cli/src/session.rs:43 `serve` (`Session::new(engine)` sets `opened: None`, line 32 `new`); crates/cli/src/surface.rs:94 `is_open`, :98 `open_local`, :139 `do_local`
- Trigger: `kelvin mcp board.kicad_pro`; `do {code: <any change>}` (unsaved); then `open {path: "board.kicad_pro"}` or `do {path: "board.kicad_pro", code}`.
- What happens: error "the open design has unsaved changes. Save them (do {save: true}), take them back (do {undo: "undo"}), or open with discard: true to lose them", although the path names the design that is open. Started without a project argument the same calls work (digest with a note). Following the hint `discard: true` throws the agent's work away.
- Cause: `serve` builds the engine from the command-line project but `Session::new(engine)` sets `opened: None`; `is_open` is `session.opened.as_deref().is_some_and(..)`, always false in this session.
- Fix: S. Pass the opened path into `Session::new` (`project.map(PathBuf::from)`), or make `is_open` compare against `engine.design()` files.
- Check: start `kelvin mcp X.kicad_pro`, `do {code: move a part}`, `open {path: X.kicad_pro}`: must return the digest with the unsaved note, not UNSAVED.

### AX-02 `kelvin pcb update` and `kelvin pcb stitch` write the board text into whatever file they were given (a `.kicad_pro` is destroyed)
- Severity: S1 (a first-save backup is taken before the write, which limits the loss)
- Confidence: confirmed
- Where: crates/ax/src/update.rs:41 `run` (`Engine::open(Path::new(board))`) and :61 (`write_text(Path::new(board), &engine.design().render(DocId::Board))`); crates/ax/src/stitch.rs:91 `run`, :86 `save`, `output` defaults to `board` in `options`
- Trigger: `kelvin pcb update hw/x.kicad_pro` (natural: every other `kelvin` command and the MCP `open` accept the project file), or `kelvin pcb stitch hw/x.kicad_pro --net GND`.
- What happens: `Engine::open` accepts `.kicad_pro`/`.kicad_sch`/`.kicad_wks` (core/engine_open.rs:32). The command runs on the board, then the rendered board S-expression is written over `hw/x.kicad_pro`. The project file is now not JSON; KiCad cannot open the project. Nothing validates the extension, nothing says the argument is wrong.
- Cause: the written path is the user's argument, not `engine.design().file(DocId::Board)`.
```
if let Err(error) = engine.backup_before_first_save()...and_then(|()| kelvin_engine::atomic_file::write_text(Path::new(board), &engine.design().render(DocId::Board)))
```
- Fix: S. Write to `engine.design().file(DocId::Board)` (or refuse arguments whose extension is not `kicad_pcb`); same in `stitch::save` when `-o` is absent.
- Check: copy a project, run both commands with the `.kicad_pro` path, assert the `.kicad_pro` bytes are unchanged and the `.kicad_pcb` carries the change.

### AX-03 A plain save has no "file changed on disk" guard; `do {save:true, verify:"none"}`, the legacy `save` tool, and the CLI commands overwrite an outside edit
- Severity: S1
- Confidence: confirmed
- Where: crates/ax/src/do_tool.rs:389 `run` (`let mut args = json!({}); if checks { args["checked"] = ... }`); crates/ax/src/ax/mod.rs:501 `save`; crates/engine/src/core/save.rs:130 `write_modified`; the guard exists only at crates/engine/src/ax/saved.rs:211 `checked_save_holds`
- Trigger: the user edits and saves the board in KiCad (or another `kelvin mcp` saves) after the agent opened it; the agent then calls `do {code, save:true, verify:"none"}` (the documented way to write unchecked), or the legacy `save`, or `kelvin plugin run`.
- What happens: Kelvin writes its in-memory board over the newer file; the outside changes are lost with no message. With the default `verify` the call is refused ("was written on disk after Kelvin read it"), so the guard is real but bypassed by exactly the option the description offers.
- Cause: `checked_save_holds` compares `(len, mtime)` recorded by `note_disk`; `Engine::save` never consults it. `verify:"none"` sends `{}` to `save`.
- Fix: M. Run the disk comparison inside `Engine::save` (refuse unless a `force`/`overwrite` argument is given), keep the `checked` pair only for the revision check.
- Check: open, touch the file from outside, `do {save:true, verify:"none"}` must refuse and name the file.

### AX-04 `kelvin mcp` and the CLI neither read nor take the project lock; the app does not notice an agent's writes
- Severity: S1
- Confidence: likely (lock use traced; app-side absence of a disk watcher traced only for the attach and sync code)
- Where: lock is used only in crates/app/src/project_manager/mod.rs:231 (`Lockfile::new`); crates/cli/src/session.rs:306 `open` and crates/ax/src/ax/mod.rs:142 `open` call `Engine::open` with no lock check; crates/engine/src/project/lockfile.rs
- Trigger: the user has the project open in kelvin-app (holds `~x.kicad_pro.lck`); an agent runs `kelvin mcp X.kicad_pro` (not `--attach`), edits, `do {save:true}`. Or two agents run two `kelvin mcp` processes on one project.
- What happens: both processes write the same files from their own in-memory copies; whoever saves last wins and the app shows no warning. The agent-side `checked` save catches a write that happened after ITS read (AX-03 aside) but the app side has no equivalent, and a second agent's save is only caught by the first agent's next checked save.
- Cause: the lock file is an app project-manager feature; the headless engine entry points never call it.
- Fix: M. In `ax::open`/`session::open`, if `lock_path(file)` exists and is held by another process, refuse with a hint ("use `kelvin mcp --attach`, or close the app"); take the lock for the session.
- Check: create `~x.kicad_pro.lck` from another pid, call `open`, expect a refusal that names `--attach`.

### AX-05 The attached `do` refuses `path`, but the server instructions and the tool description tell the agent to pass it on the first call
- Severity: S2
- Confidence: confirmed
- Where: crates/cli/src/session.rs:164 `attach` (instructions = `surface::INSTRUCTIONS` = `do_tool::INSTRUCTIONS`); crates/cli/src/surface.rs:71 `attached` (`do_schema(false)`, description `{DO} Attached: ...`); crates/ax/src/do_tool.rs:89 `parse` (`TAKES` has no `path`)
- Trigger: any agent that follows the instructions ("Do a whole task in one or two `do` calls: {path, code, save: true}") against `kelvin mcp --attach`.
- What happens: first call fails with "do has no argument path; it takes code, plan, plugin, undo, preview, verify, save" (no hint that the app holds its own project). One wasted turn per session; the same text also says `open` is "only for the digest".
- Cause: one shared instructions string for two surfaces.
- Fix: S. Build the attached instructions without the `path` clause (a `fn instructions(attached: bool)`), and add the app-holds-its-project hint to the unknown-argument error when `path` is the culprit.
- Check: `kelvin mcp --attach` initialize reply must not contain "path (a project folder"; `do {path, code}` error names the attached mode.

### AX-06 Hints in replies name tools that the default surface does not have
- Severity: S2
- Confidence: confirmed (path read; reply text not run)
- Where: crates/ax/src/ax/reply.rs:90 `Out::call` / :106 `script_of` (a `find` hint becomes `execute {code: ...}`); crates/ax/src/ax/mod.rs:196 `check` (keeps `check {box: [...]}` hints under `Syntax::Mcp`); crates/engine/src/ax/names.rs:275, summary.rs, edit.rs:595 (`find`, `check`, `summary`, `undo`, `edit` hints)
- Trigger: `render {focus: "ZZ9"}` (unknown name) on the default surface; or `open {path, check: true}` on a board where a rule hit KiCad's 199/499 cap.
- What happens: the reply's `next` rows say `execute {code: "return kelvin.find({kind: 'part'})"}` or `check {box: [..]}`. The default surface has `open`, `do`, `render`, `search` only; the agent calls a tool that is not there. The capped-rule hint is the only way the reply explains how to see past the cap.
- Cause: hints are written against the 10-tool surface and rendered per syntax (`Mcp`/`Shell`), not per tool list.
- Fix: M. Give `Out` a `Surface::Do` mode that rewrites `find/query/execute` to `do {code: ...}`, `check` to `do {code: "return kelvin.drc.local({box:..})"}`, and drops `summary/undo/edit/save` hints (or maps them to `open {focus}` / `do {undo}` / `do {save:true}`).
- Check: for each tool of the default list, grep every reply's `next[].call` and assert its head word is one of `open do render search`.

### AX-07 DRC and ERC share one "last check" slot; violation numbers in a `do` reply point at the wrong list after the ERC runs
- Severity: S2
- Confidence: likely
- Where: crates/engine/src/ax/mod.rs:60 `Verdicts.last` (one slot); crates/engine/src/ax/check.rs:366 `CheckJob::run` (stores it unless `saved`); :345 `last_check`; crates/ax/src/do_tool.rs:331 loop (DRC then ERC when the design has both); crates/ax/src/ax/picture.rs:161 `start`
- Trigger: a project with board and schematic; `do {code, ...}` (default `verify: both`) returns `verify.drc.worse[].spots[].n = 2`; the agent calls `render {violation: 2}`.
- What happens: the slot now holds the ERC report (the second check), so `render` draws schematic violation 2 (the view switches to the schematic) or says the last check found fewer violations. The agent believes it is looking at the DRC marker it was told about.
- Cause: `last` is `Mutex<Option<Arc<Report>>>`, replaced by whichever check ran last; `do` runs both.
- Fix: S. Keep one slot per `Checked` kind and let `render {violation}` take `erc: bool` (or default to the board slot when `view` is board).
- Check: `do` on a two-document project, then `render {violation: 1, view: "board"}` must show the DRC marker.

### AX-08 `do {save:true}` is refused for good on any design with a rule at KiCad's cap, with no hint that points out
- Severity: S2
- Confidence: confirmed
- Where: crates/ax/src/do_tool.rs:224 `delta` (`complete = !capped_before && !capped_after && listed.len() == count`; `if !complete && key.1 == "error" && *count > 0 { new_errors = true; unproven.push(..) }`), :272 `UNCOUNTED`, :385 the `saved{no}` text; crates/engine/src/ax/check.rs `capped_codes`
- Trigger: a board with 199 or more errors of one rule (499 for `clearance` and `unconnected_items`), such as a half-routed board with 500+ airwires; any `do {code, save:true}`.
- What happens: `saved: {no: "a rule has more errors than are listed, so a new one cannot be ruled out. Nothing was written; fix what is named, or leave it unsaved for the user to review"}`, every time, even for a change that touches one footprint far from the errors. The text tells the agent to fix what is named (impossible) and does not mention `verify:"none"` or a scoped `kelvin.drc.local`.
- Cause: a capped rule can never be "complete", so the flag is raised whenever the count is above zero.
- Fix: S/M. When both sides are capped, compare the box checks around `touched` (the edit reply already carries `touched`), or name `verify:"none"` and the capped rule in the refusal. At least add the hint.
- Check: fixture with 600 unconnected pairs, `do {code: nudge a part, save:true}`: expect either a save or a refusal that names the way out.

### AX-09 `kelvin.board.zonesAt` guesses mm versus nm from the numbers
- Severity: S3
- Confidence: confirmed
- Where: crates/plugins/src/prelude.js:134 `inNm`, :334 `zonesAt`; documented unit: "board.* take and give whole nm" (do_tool.rs:13)
- Trigger: `kelvin.board.zonesAt([[(a.x+b.x)/2, y]])` with odd nm (a half value, e.g. 12500000.5) or a point of two integers below 2000 (nm or mm).
- What happens: a point with any non-integer is taken as mm and multiplied by 1e6 (12,500 km): the answer is an empty list, no error. Integers under 2000 are taken as mm although the docs say nm.
- Cause: `const millimetres = !Array.isArray(point) || pair.some((v) => !Number.isInteger(v)) || pair.every((v) => Math.abs(v) < 2000)`.
- Fix: S. Take nm only (as documented), refuse non-integers with the existing `mm(...)` hint.
- Check: `zonesAt([[12500000.5, 3000000]])` throws a KelvinError naming nm.

### AX-10 Attached calls block the whole MCP server while the user decides; there is no timeout, no cancel, no reconnect
- Severity: S2
- Confidence: likely
- Where: crates/cli/src/session.rs:201 `forward` (blocking `read_line`, no timeout); crates/cli/src/mcp.rs:38 `serve` (single thread, `notifications/cancelled` and `ping` only read after the call returns); crates/app/src/shell/attach/wire.rs `serve`
- Trigger: attached `do` that changes the design; the user takes minutes or the client times out and retries the call.
- What happens: stdin of the server is not read until the proposal is accepted or rejected, so a client cancel is not seen; a retried `do` is queued behind the first and runs again after the first is accepted, proposing the same change twice. After an app restart every call fails with "the app did not answer; ... restart this MCP server", which the agent cannot do; `serve` never reconnects.
- Cause: synchronous request/response over one TCP stream inside the single-threaded stdio loop.
- Fix: M. Read stdin on a second thread so `cancelled`/`ping` are handled; on cancel tell the app to withdraw the proposal; reconnect once on a broken pipe.
- Check: attach, issue a changing `do`, send `notifications/cancelled` for it, expect the proposal withdrawn and the next call answered.

### AX-11 `#handle`s are 6 hex digits, never checked for uniqueness, and are matched on a leading-zero-stripped key
- Severity: S3
- Confidence: confirmed
- Where: crates/engine/src/ax/handles.rs:13 `key`, :20 `handle`, :50 `lookup`
- Trigger: `check`/`do` replies list `#abc123` for loose items (tracks, vias, zones); a board of 40,000 items has about 48 colliding pairs at 24 bits (expected number of pairs N^2/2/2^24); also a uuid `0a1b2c...` and a uuid `a1b2c...` share the key prefix.
- What happens: the later call that takes the handle as a name fails with "N items have an id that starts with #abc123: ..." (recoverable with the longer handle in `choices`). `lookup` walks and string-allocates every id of the design on every name.
- Cause: `handle()` truncates to 6 chars with no collision test; `key()` does `trim_start_matches('0')`.
- Fix: S. Emit the shortest prefix that is unique within the report's design (length grows), build the id index once per revision.
- Check: a design with two ids sharing 6 digits: the reply must show distinct handles.

### AX-12 `kelvin.find` with a list for `ref`/`net`/`value` merges the sub-results: duplicates, summed `matches`, lost `near` order
- Severity: S3
- Confidence: confirmed
- Where: crates/plugins/src/prelude.js:264 `find` (the `many` branch)
- Trigger: `kelvin.find({ref: ["R*", "R1"]})` or `{kind:"pad", near:"U1", net:["GND","VCC"]}`.
- What happens: R1 appears twice and `matches` counts it twice; with `near`, each sub-list is sorted by distance and the lists are concatenated, so the array is no longer "nearest first"; `limit` applies per list.
- Cause: `rows = replies.flatMap(...)`, `matches = sum`, no de-duplication by `id`, no re-sort.
- Fix: S. De-duplicate by `id`, re-sort by `dist` when present, apply `limit` to the merged list.
- Check: `find({ref:["R*","R1"]}).length` equals the number of resistors.

### AX-13 The legacy `execute` description says "30 s in all"; the limit is 120 s
- Severity: S3
- Confidence: confirmed
- Where: crates/ax/src/codemode.rs:29 `EXECUTE`; crates/plugins/src/clock.rs:21 `Limits::default` (`wall: 120 s`), pinned by crates/plugins/src/tests.rs:383
- Trigger: an agent budgets its run from the text.
- What happens: wrong budget; also nothing interrupts a single engine call (`zone.fill`, `board.autoroute`) that runs past 120 s: `answer()` checks the clock only before the next call, and the server is single-threaded.
- Cause: text not updated when the limit changed; `Clock::over` is polled between calls only.
- Fix: S for the text; M to give long engine commands a cancel flag.
- Check: grep the text against `Limits::agent()`.

### AX-14 `items_more` of an `edit`/`undo` reply counts from the 20 already cut items
- Severity: S3
- Confidence: confirmed
- Where: crates/engine/src/ax/edit.rs:637 `edited` (`.take(LISTED_CHANGES)` = 20); crates/ax/src/ax/mod.rs:538 `briefly` (`items_more = items.len() - 8`)
- Trigger: `do {undo: "undo"}` after a change of 5,000 items.
- What happens: `added: 5000` next to `items_more: 12`; a reader of the second field believes 20 items changed.
- Cause: the second truncation sees an already truncated list.
- Fix: S. Compute `items_more = added + changed + removed - shown`.
- Check: undo of a 100-item change reports `items_more: 92`.

### AX-15 `do {plan}` returns outputs without their step index
- Severity: S3
- Confidence: confirmed
- Where: crates/ax/src/do_tool.rs:48 `script_of` (`if (done.output !== undefined) made.push(done.output)`)
- Trigger: a plan where only step 3 of 5 produces output.
- What happens: a one-element list; the agent cannot tell which step it belongs to.
- Fix: S. Push `{step: at, command, output}`.
- Check: plan of `[item.move, board.stitch_vias]` returns the stitch output with `step: 1`.

### AX-16 The server dies on one invalid UTF-8 line and ignores JSON-RPC batches
- Severity: S3
- Confidence: confirmed
- Where: crates/cli/src/mcp.rs:38 `serve` (`let line = line?;` returns the io error and the process exits 1); :56 `handle` (`request.get("id").cloned()?` is `None` for an array, so a batch gets no reply, although protocol 2025-03-26 is negotiated)
- Trigger: a client that writes a non-UTF-8 byte, or one that sends a batch array.
- What happens: the first kills the MCP server mid-session with no JSON-RPC error; the second leaves the client waiting.
- Fix: S. Read bytes with `read_until(b'\n')` and answer -32700 for invalid text; answer a batch element by element or with -32600.
- Check: pipe `\xff\n` then a `ping`; the server must answer both.

### AX-17 `open` reloads the design and drops undo history without saying so
- Severity: S3
- Confidence: confirmed
- Where: crates/cli/src/surface.rs:98 `open_local` (calls `agent_open` whenever nothing is unsaved); crates/cli/src/session.rs:35 `adopt` (resets `views`, `plugins`)
- Trigger: save, then `open {path}` "for the digest" (the description invites this), then `do {undo: "undo"}`.
- What happens: "there is nothing to take back": the history, the last check and the plugin registry are gone. The description says only "Needed only for this digest".
- Fix: S. When the path is the open design and nothing is unsaved, return the digest of the held engine and say "reloaded" only with `discard`.
- Check: `do` change, `do {save:true}`, `open {path}`, `do {undo}` must undo.

### AX-18 `kelvin ax` prints errors and usage on stdout; `check` exits 0 with errors
- Severity: S3
- Confidence: confirmed
- Where: crates/ax/src/ax/shell.rs:99-110 `command`, `usage` (`say!` to stdout for every error), `kelvin ax check` returns 0 whatever it finds
- Trigger: `kelvin ax find --kind net --bogus x | jq` or a CI step on `kelvin ax check`.
- What happens: error text goes into the pipe; a CI step cannot fail on DRC errors (no flag for it).
- Fix: S. Errors to stderr; `--fail-on error` flag for check.
- Check: `kelvin ax find --nope 2>/dev/null` prints nothing and exits 2.

### AX-19 `kelvin.query` answers a failed query with an error from a different call
- Severity: S3
- Confidence: confirmed
- Where: crates/plugins/src/prelude.js:`query` / `guessed`
- Trigger: `kelvin.query("nets", {bogus: 1})`, `kelvin.query("item", {id: "nope"})`: the real query fails with a KelvinError, `guessed(name, args)` finds a "close" kelvin call and runs it instead.
- What happens: the thrown error names `kelvin.find` or `kelvin.item` and its own arguments, not the query the script called; a lenient name such as `kelvin.query("tracks", {net: "GND"})` returns a `find` array (with `.matches`) where a query returns an object. The agent cannot tell which call answered.
- Cause: `catch (error) { const instead = error instanceof KelvinError ? guessed(name, args ?? {}) : undefined; if (instead === undefined) throw error; return instead(); }`
- Fix: S. Keep the aliases but add `via: "kelvin.find"` to the reply, or rethrow the original error with a hint "did you mean kelvin.find(...)".
- Check: the error of `kelvin.query("nets", {bogus:1})` names `kelvin.query nets`.

---

## Counts by severity

| Severity | Count | Findings |
| --- | --- | --- |
| S0 | 0 | |
| S1 | 3 | AX-02, AX-03, AX-04 |
| S2 | 6 | AX-01, AX-05, AX-06, AX-07, AX-08, AX-10 |
| S3 | 10 | AX-09, AX-11, AX-12, AX-13, AX-14, AX-15, AX-16, AX-17, AX-18, AX-19 |
| Total | 19 | |

## The ten I would fix first

1. AX-02 (project file overwritten by `pcb update`/`pcb stitch`).
2. AX-03 (plain save without the on-disk guard; make `verify:"none"` safe).
3. AX-04 (lock files for headless sessions).
4. AX-06 (hints name tools that are not there).
5. AX-05 (attached `do` refuses what the instructions require).
6. AX-08 (capped rules block every save).
7. AX-01 (project argument session cannot re-open its own design).
8. AX-07 (DRC/ERC share the last-check slot).
9. AX-10 (attached call blocks, no cancel or reconnect).
10. AX-17 (`open` drops undo) together with AX-16 (server dies on bad input).

## Not covered

Read fully: crates/cli/src/{main,mcp,session,surface,render,plugin_tools}.rs; crates/ax/src/{do_tool,codemode,attach,lib,update,stitch,preview}.rs; crates/ax/src/ax/{mod,surface,reply,shell,diff}.rs; crates/plugins/src/{prelude.js,facade.rs,host.rs,clock.rs,outputs.rs}, kelvin.d.ts; crates/engine/src/ax/{mod,error,edit,saved,handles,sought,check,find,units,toon}.rs; app attach `shell/attach.rs` (first 640 lines), `attach/wire.rs`, `attach/outside.rs`.
Read in part: crates/ax/src/ax/install.rs (lines 1-330 only), crates/ax/src/cli/mod.rs (tree and dispatch only), crates/engine/src/ax/{names.rs (1-300), summary.rs (1-215), reference.rs (1-160)}, crates/plugins/src/run.rs (1-384), crates/ax/src/plugin.rs (150-225), crates/ax/src/ax/picture.rs (60-200).
Not read: crates/cli/src/replay.rs (test-only), crates/cli/tests/mcp.rs, crates/ax/src/ax/{clients,tests}.rs, crates/ax/src/ax/picture.rs (rest), install.rs 330-601, crates/ax/src/cli/{argparse,common,pcb,pcb_render,pcb_studio,sch,sch_jobs,sim,schema,export3d,jobset_run,misc,api,tests}.rs (KiCad CLI port), crates/ax/src/{fab,ibom,plot,models,stackup,exporters,studio,parts,strip,diff}.rs, crates/engine/src/ax/{narrow,region,scene,geometry,diff,review/*}.rs, crates/plugins/src/{sandbox,python,reads,report,trust,policy,export/*,scaffold,registry}.rs (sandbox escape and hang review was limited to limits and path confinement), crates/app/src/shell/attach.rs lines 640-976 and `attach/sheet_ghost*.rs`, `plugin_agent_call`, the `SKILL.md` generator beyond `shell::skill`.

# Kelvin audit: plugins, IPC API, rendering

Worktree: `/Users/hridyaagrawal/Honey/kelvin-wt/audit` (98a8c364c). Prefixes PLUG, API, REND.

## Part 1 — JavaScript plugin host (PLUG)

Risk order read: `sandbox.rs`, `trust.rs`, `host.rs`, `run.rs`, `policy.rs`, `clock.rs`, `heap.rs`, `reads.rs`, `outside.rs`, `outputs.rs`, `panel.rs` (plugins crate), `python.rs`+`worker.py`, `invoke.rs`, `manifest.rs`, `registry.rs`, `facade.rs`, `prelude.js`; app: `shell/plugin_runner.rs`, `shell/plugins/{run,panel,mod,params,agent,watch}.rs`.

### PLUG-01 Project JavaScript plugin grants itself permissions; zero-parameter plugins auto-run on panel open
- Severity: S0
- Confidence: confirmed
- Where: crates/plugins/src/invoke.rs:218 `script`; crates/plugins/src/trust.rs:296 `verified`; crates/app/src/shell/plugins/panel.rs:49-51 `open_plugin_form`
- Trigger: Clone an untrusted project containing `.kelvin/plugins/evil/kelvin-plugin.toml` with `runtime="js"`, `permissions=["network","files.write","files.read","programs.open"]` and no `[[params]]`. Open the project, click the plugin in the palette/panel list. No trust prompt, no permission prompt, no Run click.
- What happens: `verified` returns `Ok(None)` for every JS plugin (only project Python needs trust), `script()` builds `Permissions::of(&manifest.permissions)` — the plugin's own declaration is the grant. `open_plugin_form` auto-runs when the plugin has no fields (`let direct = panel.fields.is_empty() && panel.said.is_none()` then `run_panel_plugin()`). The plugin can immediately use `kelvin.parts.import` (network download + write to the parts cache), `kelvin.export.*`/`panel.write` (write project files), read project files via `datasheet`/`panel.plan` with `also`, all in a design the user never agreed to touch. Should: a project plugin that asks for elevated permissions needs the same explicit consent as Python trust, and opening a panel must never execute code by itself.
- Cause:
```rust
if plugin.manifest.runtime == Runtime::Js || plugin.scope == Scope::User {
    return Ok(None);
}
```
```rust
permissions: Permissions::of(&manifest.permissions),
```
- Fix: Require trust (or a separate permission consent listing the requested permissions) before a project/user JS plugin runs with anything beyond board/schematic read+write; never auto-run on panel open; show requested permissions in the panel. Size M.
- Check: Fixture project plugin with `network` permission and no params: opening its panel must show a consent/trust state and must not execute (assert no file written / no marker item added); after consent it runs.

### PLUG-02 Schematic contents readable with only `board.read` via `kelvin.item` / `kelvin.summary(of)`
- Severity: S1
- Confidence: confirmed
- Where: crates/plugins/src/host.rs:224-227 `"item"`, :216-219 `"summary"`; crates/plugins/src/facade.rs:65-80 `item`, :37-43 `summary`; crates/plugins/src/reads.rs:56-60 `document_of` (the correct check, used only by `properties`)
- Trigger: Plugin manifest grants only `board.read`. Script calls `kelvin.item("<schematic symbol uuid>")` or `kelvin.summary({of:"<sheet name>"})`, or `kelvin.query("item",...)`-style guessed names that the prelude reroutes to `item`.
- What happens: Both ops require only `require_any_read` (either read permission passes), then `facade::item` returns `row_of(uuid)` for a symbol on any sheet plus its properties; `summary` calls `ax.inspect(name)` for any named document. A board-only plugin reads schematic symbols, nets and properties it was never granted. Should: the permission must follow the document the id/name belongs to, as `properties` already does via `reads::document_of`.
- Cause:
```rust
"item" => {
    permissions.require_any_read("kelvin.item")?;
    facade::item(self.engine, parse(op, args)?)
}
```
- Fix: In `facade::item` and the `summary` named-document branch, require the read permission of the resolved document (`reads::document_of` / design lookup) before returning rows. Size S.
- Check: Board-read-only fixture plugin calling `kelvin.item` on a schematic symbol id must get "permission denied"; the same call with `schematic.read` still works.

### PLUG-03 One engine call is uninterruptible: wall limit and Cancel do nothing until it returns
- Severity: S1
- Confidence: likely
- Where: crates/plugins/src/run.rs:265-308 `answer`, :166-204 `step`; crates/plugins/src/clock.rs:70-82 `over`/`remaining`; crates/app/src/shell/plugins/run.rs:83-110 `step_plugin`/`step_plugin_away`
- Trigger: Run a plugin (or agent script) whose first call is a long engine operation on a large board: `kelvin.drc()`, a big `kelvin.apply` with routing/`zone.fill_dirty`, or `kelvin.find({kind:"pad"})` with fields `*` on a huge board. During the call press Cancel / Esc.
- What happens: `answer()` executes the whole host call synchronously; the clock is only consulted before and after (`frame.clock.over()`), and the QuickJS interrupt handler cannot interrupt Rust engine code. The 120 s wall limit and the Cancel button take effect only after the call returns — the UI thread (when not away) or the engine worker (when away) is frozen for the duration, which on a big board can be minutes. Should: deadline/cancel must interrupt long engine work, or long calls must be refused/chunked with progress.
- Cause:
```rust
let reply = catch_unwind(AssertUnwindSafe(|| {
    ...
    _ => Host { engine, state }.call(&op, args).map(Ok),
}));
frame.clock.add_host(started.elapsed());
```
- Fix: Thread a deadline/cancel flag into engine entry points used by host calls (queries and batch apply) so they abort at the limit; until then, at least check `clock.must_stop()` between commands inside a batch. Size L.
- Check: Plugin calling `kelvin.drc()` on the large-board fixture with a short test limit must return a "time limit" failure near the limit, and Cancel during it must end the run promptly (before: it returns only after DRC finishes).

### PLUG-04 Hot reload can miss edits: stamp ignores deep, dotted and cache-named files
- Severity: S2
- Confidence: confirmed
- Where: crates/plugins/src/registry.rs:52-68 `Stamp::add`, :184-192 `Registry::refresh`; crates/plugins/src/registry.rs:86 `Plugin::load` (source cached in `Plugin.source`)
- Trigger: JavaScript plugin with entry at `a/b/c/d/index.js` (depth ≥3 below the plugin dir) or any edited file inside a dotted directory (`.lib/x.js`), `node_modules/`, or a file whose edit preserves size+mtime (editor/git checkout with preserved timestamps). Save the edit; the watcher rescans and refreshes.
- What happens: `Stamp::add` stops recursing at depth 3, skips dotted dirs, `__pycache__` and `node_modules`, and otherwise compares only (newest mtime, wrapping byte sum, file count). `refresh` sees an unchanged stamp and keeps the old `Plugin` with its cached `source`. The user re-runs the panel and silently executes the old code. Should: any file the loader can read must be able to invalidate the cached source.
- Cause:
```rust
let skipped = name.to_str().is_some_and(|name| name.starts_with('.') || name == "__pycache__" || name == "node_modules");
if depth < 3 && !skipped {
```
- Fix: Stamp the entry and preview files (and every file under the plugin dir) by path+mtime+size without depth/dot exclusions, or re-read the entry file when the manifest mtime changes. Size S.
- Check: Edit `a/b/c/d/index.js` changing only the returned marker string; after a watcher refresh the next run must return the new marker (before: the old marker).

### PLUG-05 Failed run keeps half-written exports; only panel writes roll back
- Severity: S2
- Confidence: confirmed
- Where: crates/plugins/src/run.rs:233-242 `finish`; crates/plugins/src/outputs.rs:40-70 `provisional`/`withdraw`; crates/plugins/src/panel.rs:292-294 (sole `provisional` caller); crates/plugins/src/export/fab.rs:85 `record`
- Trigger: Plugin calls `kelvin.export.fab(...)` into an existing output folder, then throws (or the run times out). Same with `export.layers`, `export.model`, `parts.import` (parts.rs:78).
- What happens: Exports write files directly via `outputs::write` and only `record()` them after success; they never call `provisional()`, so on failure `withdraw()` restores nothing for them. A fab export that fails midway leaves a mixed set: some files new, some from the previous export, none matching the current board. The error text does list kept files (`The run failed, but these files it wrote stay:`), but the folder is now internally inconsistent and looks like a valid export. Panel writes, by contrast, snapshot and restore. Should: exports stage to a scratch folder and move into place only on run success, like panel provisional writes (or the panel-style snapshot for every written file).
- Cause:
```rust
let result = result.map_err(|mut failure| {
    if let Some(withdrawn) = self.state.outputs.withdraw() {
```
- Fix: Call `written.provisional(op, path)` before every export/part write (record the bytes before first write), so `withdraw()` restores the pre-run set on any failure. Size S.
- Check: Pre-create `out/top-F_Cu.gtl` with sentinel bytes and an older sibling; run a plugin that calls `export.fab` then throws after the first file write; after the fix the folder is byte-identical to before the run.

### PLUG-06 Python worker reused across runs keeps the plugin's monkeypatches and module state
- Severity: S2
- Confidence: likely
- Where: crates/plugins/src/python.rs:251-259 `Drop for PythonGuest`, :281-297 `guest_in`; crates/plugins/src/worker.py:311-325 `load`
- Trigger: Run a Python plugin that patches stdlib or its own helper modules (e.g. `json.dumps = ...`, `socket.socket.connect = ...`, or caches a value in a helper module global), then run it again unchanged.
- What happens: `PythonGuest` returns the still-idle worker to the pool keyed by plugin dir; the next run reuses it. `load()` evicts only modules whose `__file__` is inside the plugin dir, so patched stdlib functions, mutated singletons (including the shared `kelvin` object) and non-plugin modules survive. The second run behaves differently from a fresh process, with failures that point at the host instead of the first run's leftovers. Should: a pooled worker is only safe if each run starts from a pristine interpreter, or the pool is dropped after any run that could have mutated global state (i.e. always).
- Cause:
```python
for name, module in list(sys.modules.items()):
    if os.path.realpath(getattr(module, "__file__", None) or "/").startswith(inside):
        del sys.modules[name]
```
- Fix: Do not pool Python workers across runs (kill on guest drop), or snapshot/restore `sys.modules` keys outside the plugin dir. Size S.
- Check: Fixture plugin run 1 monkeypatches `json.dumps` to raise; run 2 of the same unmodified plugin must still return its value (before: run 2 fails inside the worker).

### PLUG-07 Editing a running Python plugin kills its worker mid-run with a misleading error
- Severity: S2
- Confidence: likely
- Where: crates/app/src/shell/plugins/mod.rs:70-83 `adopt`; crates/plugins/src/python.rs:268-270 `stop`; crates/plugins/src/python.rs:207-212 `wait` (`Event::Lost`)
- Trigger: Start a long-running project/user Python plugin from its panel; while it runs, save any file in its folder (the watcher fires within ~25–500 ms).
- What happens: `adopt` sees the plugin id in `changed` and calls `runner.python.stop(&plugin.dir)`, which removes the pooled `Worker` — dropping it kills the child process the live `PythonGuest` is talking to. The run ends as "the script stopped: the Python process ended (SIGKILL)…" although nothing the plugin did failed; the draft is aborted and the user is told their plugin crashed. Should: hot reload must not touch a worker with a live guest; stop only idle pooled workers, and let the running session finish (or cancel it cleanly with a "reloading" message).
- Cause:
```rust
for plugin in self.found.iter().filter(|plugin| found.changed.contains(&plugin.manifest.id) || found.removed.contains(&plugin.manifest.id)) {
    self.runner.python.stop(&plugin.dir);
}
```
- Fix: In `Python::stop`, skip workers currently lent to a guest (track lent state), or check in `adopt` that no session for this plugin is running before stopping. Size S.
- Check: Start a Python plugin that sleeps between host calls and returns a marker; edit its folder mid-run; the run must still return the marker (before: `Event::Lost` process-ended failure).

### PLUG-08 Panel form outlives a removed plugin and silently does nothing on Run
- Severity: S3
- Confidence: confirmed
- Where: crates/app/src/shell/plugins/params.rs:83-98 `Panel::of`; crates/app/src/shell/plugins/mod.rs:80-82 `adopt`; crates/app/src/shell/plugins/panel.rs:418-433 `view`
- Trigger: Open a plugin's panel, then delete (or rename the id of) its folder so the watcher reports it removed.
- What happens: `adopt` rebuilds the panel via `Panel::of(self,&id,old)`; with no plugin and no broken entry, `params` is empty, so the form renders with no fields, no explanation, and a disabled Run — the panel looks like a plugin with nothing to configure. Pressing keys (Enter) calls `run_panel_plugin`, which returns silently. Should: close the panel or show "this plugin is no longer installed".
- Cause:
```rust
let params = native.plugin(id).map(|plugin| plugin.manifest.params.as_slice()).unwrap_or_default();
```
- Fix: In `adopt`, if the panel's plugin is in `found.removed` and not broken/re-added, clear `self.panel` (or set a `Said::failed` "no longer installed" message). Size S.
- Check: Open panel, delete the plugin folder, wait for the watcher; the panel must close or show the not-installed message (before: empty form, Run silently inert).

### PLUG-09 Trust hash does not cover the contents of a symlinked directory inside the plugin
- Severity: S2
- Confidence: suspected
- Where: crates/plugins/src/trust.rs:170-177 `Walk::folder`, :226-241 `content`
- Trigger: Project Python plugin with `vendor -> sub` where `sub` is a real directory inside the plugin that is only reached through the link in the walk order (or a link to a directory whose real entry is skipped as compiled cache but not rejected), plus a helper imported through the link.
- What happens: A linked directory is recorded as `Source::LinkedDir(target)` whose "content" hashed is only the target pathname bytes, and it is never recursed into. Any file reachable only through that link can change without changing the trust SHA, while `covers()` only guarantees the entry file itself is hashed. The worker then executes the changed helper under a still-valid trust entry. (Paths where the real directory is also walked normally are covered, which is why this is suspected until a bypassing layout is built.)
- Cause:
```rust
if linked {
    let target = portable(real.strip_prefix(&self.root).expect("the target is inside"));
    self.add(format!("{relative}/"), Source::LinkedDir(target))?;
}
```
- Fix: Hash the contents of linked directories too (walk them once via the canonical target, deduplicated by canonical path), or reject linked directories outright like links out of the folder. Size S.
- Check: Build the layout, trust it, change only the helper reachable through the link, and assert `check` now fails with "differ from what was trusted".

Notes traced and found sound (no finding): batch `apply` is atomic — `Engine::run_with` (`engine_apply.rs:179-192`) reverts a failed batch and `host.rs` rewinds on permission denial after execution; a throwing top-level script aborts the draft in `Session::finish` (`run.rs:249-260`). The JS pool discards the used interpreter and builds a fresh prebuilt one per run (`sandbox.rs:110-138`), so prototype pollution does not carry across runs. Nested plugins rewind to the outer mark on child error (`run.rs:330-336`) and permissions are narrowed to the intersection (`run.rs:375`). Path confinement for exports (`outputs.rs:91-148`) canonicalizes the existing ancestor chain and rejects `.git`/`.history`, `..`, absolute escapes and Windows device names. Two plugin runs cannot overlap through the panel or agent paths (`agent_busy`, `native.running()` guards).

## Part 2 — KiCad IPC API and Python bridge (API)

Risk order read: `server.rs`, `nng.rs`, `pcb/commit.rs`, `editor.rs`, `pcb/session.rs`, `pcb/mod.rs`, `pcb/document.rs`, `utils.rs`, `plugin/{mod,jobs,python}.rs`, app `shell/api_host.rs` + `shell/plugin_runner.rs`, python `pcbnew/_runner.py`, `pcbnew/_session.py`. KiCad comparison in `~/kelvin-ref/kicad/common/api/api_server.cpp`, `libs/kinng/src/kinng.cpp`, `common/api/api_text_attributes.cpp`.

### API-01 Disconnecting client leaves its commit open forever; two clients with the same name share one commit
- Severity: S1
- Confidence: confirmed
- Where: crates/api/src/editor.rs:28-45 `Commits` (keyed by client name string), :69-98 `begin`/`end`; crates/api/src/server.rs:51 (`client_name` from request header, `""` when absent); crates/api/src/nng.rs:67-79 `serve_pipe` (no cleanup when the pipe ends)
- Trigger: Client "kipy" sends BeginCommit, stages items with CreateItems, then disconnects (crash, timeout, kill) without EndCommit. Reconnect (any client presenting the same `client_name`, including the empty default) and send BeginCommit. Or: two live clients both presenting `client_name="test"` interleave CreateItems.
- What happens: Nothing ever removes the disconnected client's entry from `Commits.commits`/`active_clients`: its BeginCommit is rejected forever ("already has a commit in progress"), its staged calls sit in memory, and a second client reusing the name appends to the first client's pending commit and can even EndCommit it (the commit id is the only guard, and BeginCommitResponse gave it to the first client only by accident of ordering). In the two-client case, client A's EndCommit pushes client B's staged items under A's message/author. Should: commits belong to a connection; disconnect drops them, and identical names on different connections are independent.
- Cause:
```rust
pub fn current(&mut self, client: &str) -> &mut PendingCommit {
    &mut self.commits.entry(client.to_string()).or_insert_with(|| (Kiid::random(), PendingCommit::default())).1
}
```
- Fix: Key commits by a per-connection id assigned in `serve_pipe`/`handle_with`, and drop that connection's pending commit when the pipe closes; treat empty client_name as its own connection, not a shared bucket. Size M.
- Check: Client A (name "x") begins and stages, disconnects; client B (name "x") BeginCommit must succeed and an EndCommit by B must not push A's items (before: BeginCommit rejected / A's items pushed).

### API-02 Hard 1 MiB message cap silently drops the connection on large valid requests and responses
- Severity: S1
- Confidence: confirmed
- Where: crates/api/src/nng.rs:11 `NNG_MAX_RECV_SIZE`, :105-119 `read_message`, :69 `serve_pipe`; crates/api/src/nng.rs:141 `RequestClient` (`recv_max_size` same 1 MiB)
- Trigger: A KiCad plugin asks for all items of a board with many pads/tracks (GetItems), or creates hundreds of items in one CreateItems request, so either direction exceeds 1 MiB. KiCad's kinng sets no recv-size cap (only a 500 ms recv timeout, `libs/kinng/src/kinng.cpp:112`).
- What happens: Server: `read_message` returns InvalidData, `serve_pipe` returns Err and the thread drops the stream — the client gets EOF with no ApiResponse at all, not a BadRequest it could handle or split around. Client (Kelvin's own RequestClient, used by the in-app bridge): `request()` errors on the oversized reply the same way. A normal large board therefore cannot be read through the API at all. Should: only a sanity cap far above real messages (KiCad-era boards), and oversize must produce an error response, not a dropped connection.
- Cause:
```rust
const NNG_MAX_RECV_SIZE: u64 = 1024 * 1024;
```
```rust
if head[0] != MESSAGE_TYPE || (max_size > 0 && len > max_size) {
    return Err(io::Error::new(io::ErrorKind::InvalidData, "the message is malformed or too large"));
}
```
- Fix: Raise the cap (e.g. 64 MiB) on both client and server and, for oversize requests, reply with a BadRequest ApiResponse before closing. Size S.
- Check: CreateItems with enough tracks to exceed 1 MiB (and GetItems on the largest corpus board) must round-trip with AsOk (before: EOF/disconnect).

### API-03 Plugin subprocess output over 1 MiB deadlocks; plugin actions have no timeout
- Severity: S1
- Confidence: confirmed
- Where: crates/api/src/plugin/python.rs:74-105 `read_capped`/`finish`; crates/api/src/plugin/jobs.rs:280-300 `run_job`; crates/api/src/plugin/mod.rs:232-239 and :253 (`python::execute`, `wait_with_output` with no timeout); crates/app/src/shell/plugin_runner.rs:393-405 (SWIG runner thread, `command.output()` no timeout)
- Trigger: Run a Python action plugin (api bridge) that prints more than 1 MiB to stderr (verbose pip-like logging, a traceback loop), or any action that simply never exits.
- What happens: `read_capped` reads at most `MAX_OUTPUT_LEN` via `take()` and then stops draining; the child blocks forever on the full pipe while `finish()` blocks in `child.wait()`. The job thread (with `running=true` in jobs) and, for actions, the `ApiRun` thread in the app never finish, so the panel reports "Another plugin is running" until Kelvin is restarted. There is no timeout or kill path for action processes at all. Should: drain-and-discard beyond the cap, and time out + kill hung plugin processes with a clear message.
- Cause:
```rust
fn read_capped(mut stream: impl Read) -> String {
    let mut bytes = Vec::new();
    let _ = stream.by_ref().take(MAX_OUTPUT_LEN).read_to_end(&mut bytes);
```
- Fix: Read both pipes to EOF discarding past the cap kept for display; add a timeout in `finish`/`wait_with_output` wrappers that kills the child (process group) and reports it. Size M.
- Check: Fixture action printing 2 MiB to stderr must exit and be reported finished (before: hangs); a fixture that sleeps forever must be killed and reported after the timeout.

### API-04 API token rotates on every document switch; plugin sessions break and staged commits vanish
- Severity: S2
- Confidence: confirmed
- Where: crates/app/src/shell/api_host.rs:64-71 `server_for`; crates/api/src/server.rs:71-75 `for_session` (fresh random token per ApiServer)
- Trigger: Start the API server, read the token (as a running plugin does via `KICAD_API_TOKEN`), then in Kelvin switch to another board/project or Save-As (board path changes). Send further requests with the original token.
- What happens: `server_for` compares the board path and recreates the whole `ApiServer` — new random token, empty selection/commits/item-settings. The plugin's next request gets AsTokenMismatch (or, if it sends no token, silently works against a fresh session), and any commit the plugin had begun is silently dropped without a Drop or error to the client. KiCad's token lives for the server's lifetime (`m_token` in KICAD_API_SERVER). Should: one token per server start; document switches must not rotate credentials or discard in-flight commits silently.
- Cause:
```rust
if self.server.is_none() || self.session != session {
    self.server = Some(ApiServer::for_session(engine));
```
- Fix: Own the token in `ApiHost` (generated once at `start`), pass it into `ApiServer::for_session`, and recreate only the document handlers on switch. Size S.
- Check: Record token, switch documents in the app, reuse the token: requests still return AsOk and a commit begun before the switch can still be ended (before: AsTokenMismatch / "does not has a commit in progress").

### API-05 `expect` on a missing board panics the request instead of returning an API error
- Severity: S2
- Confidence: likely
- Where: crates/api/src/editor.rs:56 `push` (`expect("a staged footprint belongs to a board")`); crates/api/src/pcb/mod.rs:58-61 `board()` (`expect("the board handler serves a board")`), used by handlers in `pcb/document.rs`, `pcb/session.rs`, `pcb/commit.rs`
- Trigger: Through a long-lived `ApiServer` (CLI `kelvin api serve` session, `server.rs:71`): BeginCommit, CreateItems a footprint so a staged footprint exists, close/replace the board in the engine (or serve replaces the engine with one lacking a board via `handle_with`), then EndCommit(CMA_COMMIT). Direct handler calls after the board disappears hit the same `board()` expect.
- What happens: `push` panics while holding the callback mutex in `serve_pipe`; the nng thread unwinds and dies, the client connection is dropped with no response (the poisoned mutex is recovered with `into_inner`, so later requests work, but this client sees an unexplained disconnect and cannot tell whether its commit landed). Should: a missing board is a BadRequest ("document not open"), never a panic across the IPC boundary.
- Cause:
```rust
let board = &engine.design().board.as_ref().expect("a staged footprint belongs to a board").1;
```
- Fix: Return `bad_request("the board is not open")` from `push` when no board is present, and make `board()`-dependent handlers validate first (they mostly call `validate_document`, which itself calls `board()` — fix that helper to return false without a board). Size S.
- Check: Stage a footprint, remove the board from the session engine, EndCommit: response must be an ApiResponse with BadRequest and the connection stays usable (before: EOF, no response).

### API-06 No read timeouts on the IPC socket: a partial/slow client parks a thread and stalls every other client
- Severity: S2
- Confidence: confirmed
- Where: crates/api/src/nng.rs:91-103 `negotiate`, :105-119 `read_message`, :50-64 `run`/`serve_pipe`; crates/app/src/shell/api_host.rs:41-51 (callback blocks on `answer.recv()` holding the `serve_pipe` callback lock)
- Trigger: Connect to the socket and send nothing (or half a length header). Or: send a valid request while the app UI is busy in a modal/long operation, then send a second request from another client.
- What happens: `read_exact` blocks forever — there is no socket timeout anywhere (KiCad sets NNG_OPT_RECVTIMEO 500 ms). Each idle connection leaks a thread permanently. Worse, the app callback waits for the UI thread (`answer.recv()`) while `serve_pipe` holds the shared callback Mutex, so one slow-to-answer request head-of-line blocks all other clients indefinitely. Should: bounded reads with timeouts and disconnect of stalled peers; the UI wait must not freeze unrelated connections.
- Cause:
```rust
stream.read_exact(&mut received)?;
```
```rust
let mut callback = callback.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
callback(body)
```
- Fix: `set_read_timeout` on accepted streams (and in `dial`), treat timeout in negotiate/first read as disconnect; in the app, answer with a queued/busy error instead of blocking holding the lock when the UI does not pick up promptly. Size M.
- Check: Open a connection, send 4 partial bytes, wait past the timeout: the server thread must end and the socket file/accept loop must serve a fresh client normally (before: thread parked forever).

### API-07 Text attributes lose `underlined` (and misreport `visible`) through the API
- Severity: S2
- Confidence: confirmed
- Where: crates/api/src/utils.rs:165-199 `pack_text_attributes`/`unpack_text_attributes`, :201-210 `pack_text`
- Trigger: Any API client reads a board text with underline on (GetItems/GetItemsById), or updates a text through UpdateItems after a round-trip through Kelvin's packing.
- What happens: `pack_text_attributes` hardcodes `underlined: false` and `visible: false`; `pack_text` then forces `visible: true` regardless of the text. `unpack_text_attributes` ignores both fields entirely, so an update built from a packed message silently clears underline on the board. KiCad packs both from the item (`common/api/api_text_attributes.cpp:43,56`: `set_underlined(aInput.m_Underlined)` / `m_Underlined = aInput.underlined()`). An existing KiCad plugin therefore sees wrong data and corrupts text it merely copies. Should: pack the real values and honor them on unpack, exactly as KiCad.
- Cause:
```rust
italic: text.italic,
bold: text.bold,
underlined: false,
visible: false,
```
- Fix: Set `underlined` from the EdaText field and `visible` from the item in `pack_text_attributes` (drop the override in `pack_text`), and apply both in `unpack_text_attributes` when the attributes message is present. Size S.
- Check: Create underlined, hidden board text via UpdateItems round-trip (pack → unpack → pack) in a unit test at the utils level and through the socket: flags must survive (before: `underlined=false`, `visible=true`).

### API-08 Out-of-range coordinates wrap silently instead of BadRequest
- Severity: S2
- Confidence: confirmed
- Where: crates/api/src/utils.rs:30-40 `unpack_vector2`/`unpack_distance` (`v.x_nm as i32`, `d.value_nm as i32`)
- Trigger: API client sends a Track/Arc/Text with `x_nm = 3_000_000_000` (or a distance above i32::MAX) — e.g. a plugin computing positions from float millimetres that overflowed, or a hostile/malformed client.
- What happens: The `as i32` cast wraps (3_000_000_000 → −1_294_967_296), so the item is created at a wrapped position on the opposite side of the board and reported IscOk. The same wrap applies to widths, margins and radii everywhere `unpack_distance`/`unpack_vector2` feed `deserialize`. Should: out-of-i32-range values are invalid data — an item-level error (IscInvalidData) or BadRequest, never a wrapped placement.
- Cause:
```rust
pub fn unpack_vector2(v: Option<&ct::Vector2>) -> V2 {
    v.map_or(V2::default(), |v| V2 { x: v.x_nm as i32, y: v.y_nm as i32 })
}
```
- Fix: Checked conversion in the unpack helpers used by `deserialize` (return None → existing "could not unpack" BadRequest path), keeping the infallible helpers only for server-generated values. Size M.
- Check: CreateItems with a track endpoint at x_nm=3_000_000_000 must return an error status and create nothing (before: IscOk and a track at the wrapped coordinate).

### API-09 Plugin environment jobs leak `busy` on failure; plugin can never become ready again
- Severity: S3
- Confidence: confirmed
- Where: crates/api/src/plugin/jobs.rs:249-262 `finish`, :280-287 `run_job` (plan None), :99-136 `process_plugin_dependencies`
- Trigger: A Python plugin whose venv creation fails (bad interpreter path) or whose `pip install -r requirements.txt` fails once (e.g. offline moment), then the environment problem is fixed and plugins are reloaded / the interpreter is re-detected.
- What happens: On InstallRequirements failure `finish` does nothing — `busy` is never cleared and `ready` never inserted. On CreateEnv failure it still queues SetupEnv, whose plan returns None ("missing plugin environment") and `run_job` returns without `finish`, again leaving `busy` set. `process_plugin_dependencies` skips busy plugins, and `reload_plugins` clears `ready` but not `busy`, so the plugin is stuck half-initialised for the life of the manager: never listed as ready, never retried, no actionable message beyond the first failure. Should: terminal job failure clears `busy` (and only success sets `ready`), so a reload retries.
- Cause:
```rust
JobType::InstallRequirements => {}
```
- Fix: In `finish`, treat any terminal failure (including plan-None in `run_job`) as: `busy.remove(identifier)`, keep the report message; do not chain SetupEnv after a failed CreateEnv. Size S.
- Check: Fixture plugin with a failing requirements install: after the failure is reported, fix the fixture and reload plugins; the plugin must become ready and its action listed (before: stays unready forever).

### API-10 Malformed item ids are silently replaced with random UUIDs
- Severity: S3
- Confidence: confirmed
- Where: crates/api/src/utils.rs:22-24 `unpack_kiid`; crates/api/src/pcb/mod.rs:178 `validate_item_header_document` (container), :225-239 `handle_delete_items`; crates/api/src/pcb/commit.rs:435-445 (existing-item checks compare the randomized id)
- Trigger: DeleteItems with ids `["not-a-uuid", "<valid>"]`, or CreateItems whose ItemHeader container is garbage, or UpdateItems with a malformed item id.
- What happens: Each unparseable id becomes a fresh random Kiid. DeleteItems then reports results keyed by the random ids (the client cannot tell which of its ids failed), duplicates in the request collapse in the BTreeMap, and the response count differs from the request count. For containers, a garbage container id becomes "container <random> does not exist" instead of naming the client's bad value. Should: keep the client's string, report it back with a Nonexistent/invalid status, one result per requested id.
- Cause:
```rust
pub fn unpack_kiid(id: Option<&ct::Kiid>) -> Kiid {
    id.and_then(|id| Kiid::parse(&id.value)).unwrap_or_else(Kiid::random)
}
```
- Fix: In `handle_delete_items` key results by the original string and mark unparseable ids IdsNonexistent; in the header validator return BadRequest naming the unparseable container value (create-item uuids may keep random-on-missing only where KiCad does). Size S.
- Check: DeleteItems `["bogus", "<valid-id>"]` returns exactly two results, the first echoing `"bogus"` with a nonexistent status (before: one random-uuid result for "bogus").

### API-11 SWIG python runner can hang forever after `plugin.Run()` returns (wx MainLoop, no kill path)
- Severity: S2
- Confidence: suspected
- Where: crates/api/python/pcbnew/_runner.py:56-68 `_keep_windows_open`, :83-86 `run_plugin`; crates/app/src/shell/plugin_runner.rs:391-406 (runner thread `command.output()`, no timeout/kill; `Running` has no cancel)
- Trigger: Run a SWIG action plugin in the live-API mode that opens a wx top-level window (dialog/modeless frame) and returns without closing it; or any plugin that blocks in `Run()`.
- What happens: After `plugin.Run()` returns, the runner enters `application.MainLoop()` because a window `IsShown()`, and never exits while that window exists. On the app side the thread waits in `command.output()` with no timeout and no way to kill the child, so `Plugins.running` stays Some forever: every later plugin run is refused with "Another plugin is running" until Kelvin is restarted. (Suspected because it needs a wx window; the no-timeout/no-kill half is confirmed by reading.) Should: a finished plugin run must be reaped or killed with a timeout, and the runner must not park in MainLoop after Run() returned.
- Cause:
```python
def _keep_windows_open(application):
    import wx
    if any(window.IsShown() for window in wx.GetTopLevelWindows()):
        application.MainLoop()
```
- Fix: Drop the MainLoop re-entry (destroy/close remaining top-level windows on return), and add a timeout+kill in the app runner thread like API-03. Size S.
- Check: Fixture SWIG plugin that shows a wx Frame and returns: the run must report finished within the timeout (before: runner process lives, app refuses further plugins).

Notes traced and found sound (no finding): the empty-token acceptance (`server.rs:119`) matches KiCad exactly (`api_server.cpp:226` accepts an empty token), so it is parity, listed here once because it surprises: any local process that can connect to the socket can send no token at all — the socket's filesystem permissions are the real boundary. `handle_create_update_items_internal` correctly returns per-item IscExisting/IscNonexistent/IscInvalidType statuses and stages into the client's pending commit (`commit.rs:399-523`), and `Commits::push` applies via one typed transaction (`editor.rs:64-67`). Document validation matches KiCad's basename scheme (`pcb/mod.rs:345-354`).

## Part 3 — Rendering (REND)

Risk order read: `renderer/{mod,frame,buffers,upload}.rs`, `camera.rs`, `headless.rs`, `scene/moving.rs` (+ `scene.rs` slot indexing), app `canvas/{mod,compositor,timer}.rs`, `viewer3d/{mod,gpu,raytrace}.rs`, `model3d/{canvas,camera,raytrace_buffer}.rs`, export callers in `ax/preview.rs`, `cli/render.rs`, `project_manager/plate.rs`. Surface configure/lost handling lives in the rune runtime (out of this area; Kelvin's compositors key all GPU state by `DeviceKey` and recreate on change — `canvas/compositor.rs:110-112`, `viewer3d/gpu.rs:66-68`).

### REND-01 `--size 0x0` (or enormous) crashes headless PNG export instead of returning an error
- Severity: S1
- Confidence: confirmed
- Where: crates/ax/src/preview.rs:31-35 `parse` (size unvalidated), :62 `run`; crates/render/src/headless.rs:98-107 `draw_frames` (texture from raw size), :109 `(size.0 * 4)`, :171 `(size.0 * size.1 * 4)`, :29-31 `png_of` expects; contrast crates/cli/src/render.rs:117-120 (`MAX_PIXELS` check exists there)
- Trigger: `kelvin render --symbol LIB:SYM --snap out.png --size 0x0`, or `--size 99999x99999`, or `--size 5000x5000` on a small-VRAM machine.
- What happens: `parse` accepts any `u32x u32`. `draw_frames` then calls `create_texture` with width/height 0 (wgpu validation panic) or with an enormous extent (allocation failure panic / OOM), the u32 arithmetic at :109/:171 overflows, and `png_of` panics on `expect` when the RGBA length does not match the declared size. The CLI dies with a panic backtrace instead of the usage error the sibling `cli/render.rs` path returns. Should: validate 1..=8192 (the existing MAX_PIXELS limit) at parse time and return a clean error.
- Cause:
```rust
"--size" => {
    let text = value()?;
    let size = text.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?)));
    request.size = size.ok_or_else(|| format!("--size needs WIDTHxHEIGHT\n{USAGE}"))?;
}
```
- Fix: Reject zero and >8192 sides in `preview.rs::parse` (reuse the cli limit), and guard `render_rgba_cameras` against a zero size with an early return of empty/transparent pixels instead of texture creation. Size S.
- Check: `kelvin render --symbol <any> --snap out.png --size 0x0` exits 1 with a usage message and no panic (before: panic in `create_texture`); `--size 8000x8000` also errors cleanly.

### REND-02 App requires timestamp-query GPU features Kelvin only uses optionally
- Severity: S2
- Confidence: suspected
- Where: crates/app/src/canvas/compositor.rs:82-84 `features`; crates/app/src/main.rs:75-77 `ShellCompositor::features`; crates/app/src/canvas/timer.rs:79-83 `Timer::new` (already handles their absence)
- Trigger: Start Kelvin on an adapter/driver without `TIMESTAMP_QUERY` or `TIMESTAMP_QUERY_INSIDE_ENCODERS` (some virtual/remote-desktop GPUs, older Metal devices).
- What happens: The compositor trait's `features()` is what the runtime asks the device for; returning these two features unconditionally makes them required. If the runtime requests the device with exactly the returned set, device creation fails on such adapters and the app cannot start — even though the only consumer, `Timer::new`, explicitly returns None and disables timing when the feature is absent. The requirement buys nothing but startup fragility. (Suspected because the rune side of the contract was not in this worktree to confirm it treats the set as required.) Should: request only features the adapter reports, or drop the timestamp requirement and let `Timer` self-disable.
- Cause:
```rust
fn features(&self) -> wgpu::Features {
    wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS
}
```
- Fix: Intersect with the adapter's supported features at device-key creation (the compositor already keys everything by DeviceKey), or return `Features::empty()` and let `Timer::new` gate on `device.features()`. Size S.
- Check: On an adapter enumerated without timestamp queries (test via forced adapter list), the app reaches its first frame with timing disabled (before: device request fails at startup).

### REND-03 Stale scene handles index `slots` unchecked and can panic the UI thread
- Severity: S2
- Confidence: suspected
- Where: crates/render/src/scene/moving.rs:45 `start_moving` (`self.slots[h.0 as usize]`), :23 `translate_all`; crates/render/src/scene.rs:706-707 `slot`, :742-743 `slot_bounds`, :870-876 `is_moving`/`set_moving` (`emphasis.items[id as usize / 4]`)
- Trigger: Begin dragging items on the canvas (handles captured), then rebuild the scene mid-drag — undo/redo from the keyboard, a board switch, or an API/plugin edit that replaces the scene with fewer slots — then move the pointer again so `translate_all`/`start_moving` runs with the old handles.
- What happens: Every handle dereference is a raw `slots[id as usize]` / `items[id/4]` index with no bounds check. A handle from the previous scene generation either indexes out of bounds (panic on the UI thread → app crash) or, worse, lands on an unrelated slot of the new scene and drags the wrong items. Should: handles must be validated against the current scene generation and stale ones ignored.
- Cause:
```rust
let layer = self.slots[h.0 as usize].layer() as usize;
```
- Fix: Add a `slot_checked(id) -> Option<&Placed>` used by `start_moving`/`translate_all` (abort the move when any handle is stale), and generation-stamp handles if the app can hold them across rebuilds. Size S.
- Check: Unit test: build a scene, take a handle, clear/rebuild the scene smaller, call `translate_all` with the old handle — must no-op instead of panicking (before: index-out-of-bounds panic).

### REND-04 Only the last overflowing layer is reported; triangle overflow is mislabeled as primitives
- Severity: S3
- Confidence: confirmed
- Where: crates/render/src/renderer/upload.rs:149-156 (single `self.overflow = Some(...)` overwritten per layer); crates/app/src/shell/mod.rs:3080-3081 (one toast from the single slot); crates/app/src/canvas/compositor.rs:201-203 (`overflow.take()`)
- Trigger: A board where two layers each exceed the storage-buffer binding limit (e.g. silk + tracks on a huge board), or one layer whose triangles (not primitives) overflow.
- What happens: `overflow` is a single slot overwritten by each overflowing layer, so the user is toasted about only the last one and told "the GPU draws the first N" while other layers are also silently truncated (their items past the limit simply never draw — `Grown::write` truncates at `buffers.rs:38`). When triangles overflow, the toast still says "holds … primitives" using the triangle count. Should: collect every overflowing layer and name primitives vs triangles correctly.
- Cause:
```rust
if prims.len() > prim_room || tris.len() > tri_room {
    let room = if prims.len() > prim_room { prim_room } else { tri_room };
    let primitives = if prims.len() > prim_room { prims.len() } else { tris.len() };
    self.overflow = Some(Overflow { layer: index, primitives, room });
}
```
- Fix: Change the report to `Vec<Overflow>` (or keep the worst per kind and say so), add a `triangles` flag/lengths to `Overflow`, and toast all affected layers. Size S.
- Check: Scene with two over-limit layers: the toast/status must name both layers (before: only the last); a triangle-only overflow must say triangles.

### REND-05 3D view keeps showing the previous ray-traced pose while the camera moves
- Severity: S3
- Confidence: suspected
- Where: crates/app/src/viewer3d/gpu.rs:83-89 `render_view` (shows `tracing.picture` whenever present); crates/app/src/viewer3d/raytrace.rs:90-127 `advance` (replaces the picture only when a job completes; cancels mismatched jobs at :104-108)
- Trigger: Switch the 3D view to raytracing, let a picture complete, then orbit/zoom continuously.
- What happens: `render_view` composites `tracing.picture` whenever it is `Some`, with no check that its view/generation matches the current camera. During motion `advance` cancels the in-flight job and returns without clearing the picture, so the window shows the frozen previous pose — including after the board itself changed generation — instead of the low-resolution preview the code intends to show first. The fresh picture only appears once the camera stops long enough for a non-cancelled job to finish. Should: show the picture only when its View+generation match the camera; otherwise fall through to the GPU render (or the preview job's result when it lands).
- Cause:
```rust
if let Some(picture) = &viewer.tracing.picture {
    gpu.canvas.show_picture(device, queue, &picture.rgba, (picture.size[0], picture.size[1]));
    return;
}
```
- Fix: Gate the early return on `picture` matching the current view — expose the comparison from `Tracing` (it already stores `view`/`generation` per picture) — and clear it in `invalidate` paths that change generation. Size S.
- Check: In a headless 3D test, complete a trace, move the camera, render one frame: the displayed image must be the GPU/preview render of the new pose, not the traced old pose (before: old pose composited).

### REND-06 3D build/trace thread spawns panic instead of degrading
- Severity: S3
- Confidence: confirmed
- Where: crates/app/src/viewer3d/mod.rs:500-508 `start_3d_build` (`.expect("the 3D view thread starts")`); crates/app/src/viewer3d/raytrace.rs:137-147 `Tracing::start` (`.expect("the 3D trace thread starts")`)
- Trigger: Thread creation fails (resource exhaustion after many leaked plugin/API threads, tight ulimit) exactly when the user opens the 3D view or toggles raytracing.
- What happens: Both call sites `expect` the spawn, so a failed spawn panics on the UI thread and crashes the app instead of leaving the 3D view in its existing failed/empty state (`viewer.failed` / no picture). Should: on spawn failure, set the failed message and continue like other build errors.
- Cause:
```rust
.expect("the 3D view thread starts");
```
- Fix: Match on the `Builder::spawn` result; on Err set `viewer.failed = Some("could not start the 3D view thread")` (and skip the trace job) instead of expecting. Size S.
- Check: Force spawn failure in a test (or by exhausting threads in a harness): opening the 3D view shows the failure message and the app stays alive (before: panic).

Notes traced and found sound (no finding): buffer growth is capped at the device binding limit with an `Overflow` report and a user toast (`buffers.rs:36-45`, `upload.rs:152`, `shell/mod.rs:3081`); resize-to-zero is clamped to 1×1 at every target creation (`frame.rs:13`, `compositor.rs:181`, `model3d/canvas.rs:150`); zoom is clamped in the canvas (`canvas/mod.rs:219,224,347`); the split/partial draw machinery (`frame.rs:293-350`) keeps a pending frame keyed by the full view key and discards it on any change (`:91-94`), and headless export forces whole draws (`headless.rs:48-50`) — the stale-frame risk found is the raytrace picture above, not the 2D path. Parked 2D renderers are bounded (6) with targets released (`compositor.rs:25,41-49`).

## Counts

| Severity | PLUG | API | REND | Total |
|---|---|---|---|---|
| S0 | 1 | 0 | 0 | 1 |
| S1 | 2 | 3 | 1 | 6 |
| S2 | 5 | 5 | 2 | 12 |
| S3 | 1 | 3 | 3 | 7 |
| All | 9 | 11 | 6 | 26 |

## Fix first (ten)

1. PLUG-01 — project JS plugins self-grant permissions and zero-param plugins auto-run on panel open (S0).
2. API-01 — disconnected/shared-name clients wedge or cross-contaminate commits forever (S1).
3. API-02 — 1 MiB IPC cap drops connections on large boards (S1).
4. API-03 — >1 MiB plugin output deadlocks; no action timeouts (S1).
5. REND-01 — `--size 0x0`/enormous panics headless PNG export (S1).
6. PLUG-02 — schematic reads leak to board-only plugins via `item`/`summary` (S1).
7. PLUG-03 — one long engine call ignores the wall limit and Cancel (S1).
8. API-04 — token rotation on document switch breaks plugin sessions (S2).
9. API-05 — `expect` panics across the IPC boundary when the board vanishes (S2).
10. PLUG-05 — failed runs leave half-written fab/part exports on disk (S2).

## Not covered

Part 1 (PLUG): `crates/plugins/src/export/{fab,ibom,layers,model,render3d,blender}.rs` internals beyond the provisional/record pattern and target confinement; `parts.rs`, `stitch.rs`, `changed.rs`, `logs.rs`, `guest.rs`, `anchors.rs`, `reference.rs`, `scaffold.rs`, `preview.rs`, `builtin.rs` contents; `sandbox.rs` `code_lines`/`module_syntax` edge cases beyond pool reuse; the `Meter::bind` double-bind accounting path in `heap.rs`; the app's `shell/plugins/{assembly,ghost,preview,scenes}.rs` beyond skim (assembly/iBOM panel behaviour not traced).

Part 2 (API): `crates/api/src/pcb/query_*.rs` (in particular the 640-line `query_shape.rs`), `board/*` pack/unpack details beyond `utils.rs`, `sch.rs`, `common.rs`, `enums.rs` conversions beyond spot checks, `text.rs`, `net_classes.rs`, `pcb/{flip,move_items,geometry,info,items,embedded,specctra,stackup,variants,arc_centers,merge_primitives,item_settings}.rs` internals, `plugin/manifest.rs` validation details, and the `crates/api/python/pcbnew/` modules beyond `_runner.py`/`_session.py` (~33k lines of item/board shims not read); no field-by-field proto diff against KiCad beyond token handling, nng limits and text attributes.

Part 3 (REND): scene construction in `crates/render/src/pcb/*` and `sch/*` painters, `diff/*`, `gerber/*`, `export/*` (glTF/3D export correctness), `model3d/{raytracing,pbr,synth}` internals beyond canvas/camera/entry points, WGSL shader correctness, `hit.rs`, `encode.rs`, `library.rs`, the remaining `viewer3d/` files (`appearance`, `studio`, `export_dialog`, `models_panel`, `select_model`, `stand_ins`, `stock_models`, `navlib`, `spnav`, `parts`, `stage`, `look_bar`, `switcher`, `viewports`, `strip`), `canvas/{guides,wheel,auto_pan,picture}.rs` beyond the parts cited, `shell/board_display.rs` beyond its function list, text/glyph fallback inside the engine's font layout (outside the render files read), and surface Lost/Outdated handling which lives in the rune runtime, not in this worktree's Kelvin code.

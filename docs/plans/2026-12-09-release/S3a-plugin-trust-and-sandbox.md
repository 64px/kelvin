# S3a Plugin consent, trust and sandbox edges

| | |
| --- | --- |
| Track | Safety of the user's work |
| Executor | **Sonnet 5.5**: the lead of group S-2 builds this package itself, before it starts its Ember lanes (staffing ruling of 2026-12-09: this is one of the packages that stay with Sonnet). Sonnet 5.5: a security boundary and a shared mechanism (the trust list, the run gate, the panel). A wrong shape here is expensive. |
| Reviewer | the orchestrator. Before the ruling: orchestrator (security) |
| Size | L, about 1,100 changed lines (about 400 in `crates/plugins`, 250 in `crates/app`, 100 in `crates/ax`, 350 in tests) |
| Depends on | none |
| Blocks | S3d (it edits the same `host.rs` and `run.rs` after this lands) |
| Owns | `crates/plugins/src/trust.rs`, `registry.rs`, `invoke.rs`, `python.rs`, `facade.rs`, `reads.rs`, `worker.py`, `crates/app/src/shell/plugins/{panel,params,mod,run,tests}.rs`, `crates/ax/src/codemode.rs` (scaffold only), `crates/ax/src/plugin.rs` (the `trust` and `list` commands only) |
| Shares | `crates/plugins/src/host.rs` (lines 216 to 228 only; S3d edits `answer` and the apply path later), `crates/plugins/src/run.rs` (`nested`, line 368 only; S3d owns the rest). Order: S3a first. |

## Outcome

- Opening a downloaded project never runs plugin code, for either runtime, and a project plugin never starts by itself when its panel opens.
- A project plugin that asks for `files.read`, `files.write`, `network` or `programs.open` (or is Python) does not run until the user has read what it asks for in its panel and pressed "Trust and run". A change to any file of the plugin, its manifest included, takes the trust back.
- The panel shows, before any run, what a project plugin can do, in words.
- A plugin with only `board.read` can no longer read schematic symbols, nets or properties through `kelvin.item`, `kelvin.summary` or `kelvin.find`.
- A Python plugin starts every run in a fresh interpreter, and saving a file of a running plugin does not kill the run.
- The agent surface cannot write a plugin into the user's plugin folder, where plugins run without trust.

## Findings covered

| Id | Sev | One line | Anchor in the live tree |
| --- | --- | --- | --- |
| PLUG-01 | S0 | A project JS plugin grants itself its permissions; zero-parameter plugins auto-run on panel open | `trust.rs:295` `verified`, `invoke.rs:218` `script`, `app/.../plugins/panel.rs:49` `open_plugin_form` (`direct`) |
| PLUG-02 | S1 | `kelvin.item` and `kelvin.summary({of})` read schematic data with only `board.read`; `find_needs` has the same hole for wires, labels and sheets | `host.rs:216` `"summary"`, `host.rs:224` `"item"`, `facade.rs:37` `summary`, `facade.rs:65` `item`, `facade.rs:49` `find_needs`, `reads.rs:39` `SCHEMATIC_ONLY`, `reads.rs:56` `document_of` |
| PLUG-04 | S2 | Hot reload misses edits deeper than 3 folders, in dotted folders, or with preserved size and mtime | `registry.rs:52` `Stamp::add`, `registry.rs:86` `Plugin::load`, `registry.rs:184` `Registry::refresh` |
| PLUG-06 | S2 | A pooled Python worker keeps monkeypatches and module state between runs | `python.rs:251` `Drop for PythonGuest`, `python.rs:281` `guest_in`, `worker.py:311` `load` |
| PLUG-07 | S2 | Saving a file of a running Python plugin kills its worker mid-run | `app/.../plugins/mod.rs:70` `adopt`, `python.rs:268` `stop` |
| PLUG-08 | S3 | A panel outlives a removed plugin and Run does nothing | `app/.../plugins/params.rs:83` `Panel::of`, `mod.rs:70` `adopt`, `panel.rs:418` `view` |
| PLUG-09 | S2 | Trust hash does not cover a symlinked directory inside the plugin | Dropped, see "Dropped" |

New finding found while anchoring (not in the audit), covered here: `ax/src/codemode.rs:213` `scaffold` accepts `scope: "user"` from the agent, and a user-scope plugin runs with no trust at all (`trust.rs:296`). An agent could write a Python plugin into the user folder and run it. Closed in step 6.

## How the code works today

**Scopes.** `registry.rs:8` `Scope { BuiltIn, User, Project }`. User plugins live in `<config>/plugins`, project plugins in `<project>/.kelvin/plugins` (`registry.rs:115`, `:127`). `Registry::plugins` (`registry.rs:158`) lets a file plugin replace a built-in of the same id and lets a project plugin replace a user plugin.

**The only gate is `trust::verified`** (`trust.rs:295`):

```rust
if plugin.manifest.runtime == Runtime::Js || plugin.scope == Scope::User {
    return Ok(None);
}
```

So only project Python needs `kelvin plugin trust`. The trust list is `<config>/plugin-trust.json`, entries `{dir (canonical), sha256}`. `content()` (`trust.rs:218`) hashes every file of the folder (names and bytes, sorted, `.git` and `.DS_Store` skipped, compiled `.pyc` removed before a run, links out of the folder refused, at most 4,096 files and 64 MiB), and `covers()` makes sure the entry file is among them. The manifest `kelvin-plugin.toml` is one of the hashed files, so its `permissions` list is covered.

**Permissions are self-granted.** `invoke.rs:218` `script` builds `Permissions::of(&manifest.permissions)`. `policy.rs:21` has nine permissions. The host checks them per operation in `host.rs` (`require`, `require_any_read`, `require_writes`). Commands that take a file path are refused to scripts by `policy::refusal` (`policy.rs:158`), so a plugin with only design permissions cannot touch the file system, the network, Git, the simulator or a program. That is why the consent model below splits the nine permissions in two:

- design: `board.read`, `board.write`, `schematic.read`, `schematic.write`, `project.write`. These act on the open design in memory, inside an undoable draft.
- reach: `files.read`, `files.write`, `network`, `programs.open`. These leave the design.

**Run path.** `Runner::start` (`invoke.rs:160`) calls `trust::check(plugin)`, then `script(...)`, then starts a QuickJS `Session` (JS) or a Python guest (`python.rs:278` `guest`, which calls `trust::admit_in`). `Runner::start_preview` (`invoke.rs:174`) does the same for previews. A nested plugin call (`run.rs:368`) calls `trust::check` too. `plugin.source` is the entry text cached by `Plugin::load` (`registry.rs:86`) at the last registry refresh, not read again at run time.

**Panel.** `open_plugin` (`panel.rs:34`) calls `open_plugin_form`, which builds `Panel::of` (`params.rs:83`) and runs the plugin at once when the panel has no fields (`panel.rs:49`: `let direct = panel.fields.is_empty() && panel.said.is_none(); ... if direct { self.run_panel_plugin() }`). A failed run with error text `plugin not trusted` shows a "Trust and run" button (`panel.rs:332` `report`, `panel.rs:357`), which calls `kelvin_plugins::trust(&dir)` (`panel.rs:112` `trust_and_run`) and runs.

**Python workers.** `python.rs:193` `Pool = Arc<Mutex<HashMap<PathBuf, Worker>>>`. `PythonGuest::drop` puts an idle worker back (`python.rs:251`). `guest_in` takes it out again for the next run of the same folder. `Python::stop` (`python.rs:268`) removes a pooled worker; `Worker::drop` kills the child (`python.rs:186`). The app calls `stop` for every changed or removed plugin in `Native::adopt` (`mod.rs:70`), and `ax/src/codemode.rs:297` calls `keep_only`.

## Design of the consent model

The executor implements this and does not redesign it. Reasons are given so a later reader can judge it.

**What is hashed.** The whole plugin folder, by the existing `content()`: relative names and bytes of every file, so the manifest (the permissions) and every helper are covered. Nothing new. Trust is keyed by the canonical folder path as today. A project cloned to a second path asks again. That is deliberate: a path-free key would let one trusted copy vouch for a different checkout only if the bytes match, which is also safe, but it would also make a trust entry impossible to explain to the user ("trusted where?").

**Who needs consent.**

| Scope | Runtime | Permissions | Needs trust |
| --- | --- | --- | --- |
| built-in | any | any | no, ships with Kelvin |
| user | any | any | no, the user put it in their own config folder (same as KiCad's user plugin folder) |
| project | Python | any | yes (unchanged; Python has no sandbox) |
| project | JS | any reach permission | yes (new) |
| project | JS | design permissions only | no, but it never starts by itself, and the panel says it came with the project |

A design-only project JS plugin needs no trust because it can only do what the user can undo: it runs in a draft, its diff is shown, and the sandbox refuses files, network, programs and Git structurally. Asking for trust there would train the user to click through a prompt for plugins that cannot hurt.

**What the user is asked, and when.** At first use, not at project open: the user opens the plugin's panel. If the plugin needs trust and has none, the panel shows a consent block in place of the Run footer: the plugin name and id, "Project plugin", the language, one line per requested permission in words, and, for Python, "Python is not sandboxed. It can do anything you can." Buttons: "Show files" (opens the plugin folder, same helper as the "Open folder" link in `panel.rs`), "Trust and run", and the panel's existing close control. If the plugin had a trust entry whose hash no longer matches, the block says "Its files changed since you trusted it." There is no "trust all plugins of this project" button.

**What "trusted" survives.** A trust entry lives until the folder content changes (any file, including the manifest), the folder is moved, or the user removes it with `kelvin plugin untrust DIR`. Entries for folders that no longer exist are dropped when the list is next written. Trust does not survive a permission change, because the manifest is part of the hash.

**Compared with VS Code Workspace Trust.** VS Code asks once per folder when the folder opens, trusts the whole folder and its tasks and extensions together, remembers the folder by path with no content check, and in Restricted Mode simply switches the code-running features off. A `git pull` that changes `.vscode/tasks.json` in a trusted folder runs without a new prompt. Kelvin differs on three points on purpose. It asks per plugin and per use, because a project can hold ten plugins of very different reach. It binds the answer to the bytes, so a later edit or pull asks again. It leaves the design-only plugins usable without asking, where VS Code would disable them in Restricted Mode.

**Compared with KiCad.** KiCad has no project-scoped plugins. Its Python action plugins load from the user's and the system's `scripting/plugins` folders, and API plugins from the stock, third-party (PCM) and user plugin folders (Kelvin's port of that lookup is `crates/api/src/plugin/mod.rs:31` to `:41`). Installing a plugin is the consent, and a project file can never bring code. This comes from memory of the KiCad source and from the port; it was not re-checked against `D:/kelvin/ref/kicad/scripting` and `common/api/api_plugin_manager.cpp` in this plan, and the executor should confirm both before the sentence is quoted in the README or in a doc. Kelvin's project plugins are a Kelvin feature with no KiCad counterpart, so no deviation entry is needed in `docs/deviations.md`. The user-scope rule is the KiCad rule.

**Limits of the model, to state in `docs/` text, not hide.** The trust list is a file the user can write, and so can any local process or an agent that has a shell. The consent protects against a project the user did not write, not against a process that already runs as the user. A plugin changed between the hash and the read of its source is a race that needs a local writer; step 2 shrinks it by reading the source after the check, and does not remove it.

## Work, in order

1. **The rule in `trust.rs`.** Add `pub fn reach(manifest: &Manifest) -> Vec<Permission>` (the four reach permissions the manifest asks for) in `policy.rs` as `Permission::is_reach(self)`, and `pub fn needs_trust(plugin: &Plugin) -> bool` in `trust.rs`: `plugin.scope == Scope::Project && (plugin.manifest.runtime == Runtime::Python || plugin.manifest.permissions.iter().any(|p| p.is_reach()))`. Replace the condition at `trust.rs:296` with `if !needs_trust(plugin) { return Ok(None) }`. Keep the error name `plugin not trusted` (the panel matches on that string, `panel.rs:332`). Rewrite the `cause` and `hint` text per runtime: for JS "it came with the project and asks for network, files.write", for Python the current text. Trap: `admit_in` (`trust.rs:278`) removes compiled `.pyc` files, and is only for Python; JS goes through `check_in`. Unchanged: `content`, `Walk`, the list format, the 4,096 and 64 MiB limits.

2. **Run what was checked.** In `Runner::start` and `Runner::start_preview` (`invoke.rs:160`, `:174`), for `Scope::Project` plugins: after `trust::check`, reload with `Plugin::load(&plugin.dir, Scope::Project)` and build the script from the fresh plugin (source, preview, manifest and so permissions). A load failure is the run's failure. Reason: the hash covers the disk, and `plugin.source` can be older than the disk (PLUG-04), so without this the code that runs is not the code that was approved. Also do it in `run.rs:368` for nested calls. Trap: `Runner::start` takes `&Plugin`; clone the fresh one into a local, do not change the signature that the CLI, the app and the MCP tools share.

3. **No automatic start.** In `open_plugin_form` (`panel.rs:46`) compute `direct` as `panel.fields.is_empty() && panel.said.is_none() && plugin.scope != Scope::Project`. For a project plugin with no fields, focus the Run button (`tx.focus_when_shown(RUN, true)`, already the branch for `first == None`). Built-in and user plugins keep their one-click behaviour because the user chose the entry in the palette and the code is theirs or Kelvin's. Unchanged: `open_plugin` and the assembly special case.

4. **The consent block.** Add `Panel.consent: Option<Consent>` in `params.rs` with `struct Consent { reach: Vec<&'static str>, python: bool, changed: bool }`, built in `Panel::of` when `trust::needs_trust(plugin)` and `trust::check(plugin)` fails with `plugin not trusted` (`changed` is true when the failure cause says the files differ; expose that as a field on a small enum returned by a new `trust::state(plugin) -> State { NotNeeded, Trusted, Untrusted, Changed }` instead of matching message text). Hash once per `Panel::of`, never per frame (`view` runs every frame; `content()` reads the whole folder). `Panel::of` runs on open and when the watcher reports a change (`mod.rs:80`), which is the right time. In `panel.rs` `view`: when `panel.consent` is `Some`, render the block described above in place of `footer` (Run), and make the plugin's fields read-only or hidden. "Trust and run" calls `trust_and_run` (`panel.rs:112`, unchanged) which on success clears `consent` and runs. Enter in a field must not trust: `input_key` and `control_key` call `run_panel_plugin`, which calls the runner, which refuses; leave that as the second line of defence and do not add a trust call to the key path. Copy: plain sentences, no em dashes, per `clean-copy` and `docs/design-bar.md`. Words for permissions (use exactly): `board.read` "read the board", `board.write` "change the board", `schematic.read` "read the schematic", `schematic.write` "change the schematic", `project.write` "change the project settings", `files.read` "read files on this computer", `files.write` "write files in the project folder", `network` "use the network", `programs.open` "start other programs". Show the design permissions on every project plugin panel, trusted or not, as a muted line under the title ("Project plugin, JavaScript. Can read and change the board.").

5. **Trust list upkeep.** Add `trust::forget(dir)` and `pub fn untrust(dir)`; call `forget` for the folder in `trust_in` as today (it already filters the old entry) and drop entries whose `dir` no longer exists whenever the list is written. Add `kelvin plugin untrust DIR` next to `trust` in `ax/src/plugin.rs:168`, and a `trust` field (`"not needed" | "trusted" | "needs trust" | "changed"`) to `kelvin plugin list` output (`ax/src/plugin.rs` `listing`) so the user and the agent can see the state. Update `USAGE` text there.

6. **The agent cannot write into the user folder.** In `ax/src/codemode.rs:213` `scaffold`, refuse `Where::User` with `AxError` text "an agent writes plugins into the project only; the user folder is for plugins you installed yourself". Keep the CLI `kelvin plugin scaffold` (user-run, `ax/src/plugin.rs:155`) as is. `crates/cli/src/replay.rs:504` already scaffolds with `scope: "project"`; check that no other replay step uses `user`. Also extend the `next` hint at `codemode.rs:229` so that it says the user must trust any project plugin that asks for reach permissions, not only Python (`scope_of(&made.dir) == Scope::Project && (runtime == Python || scaffold asks reach)`; the scaffold template asks for none, so the Python case stays the only trigger today; write the condition with `trust::needs_trust` on the loaded plugin so it stays right).

7. **A project plugin cannot replace a built-in.** In `Registry::plugins` (`registry.rs:158`) keep the built-in when a file plugin of the same id comes from `Scope::Project`; report the project plugin in `Registry::broken` with a failure `id collides with a built-in plugin` and hint "rename id in kelvin-plugin.toml". A user plugin may still replace a built-in, and a project plugin may still replace a user plugin. Reason: built-ins carry special handling in the app (`panel.rs:34` opens the assembly view only for `Scope::BuiltIn`) and users pick them by name. If a test asserts the override, it pins the hole: rewrite it.

8. **PLUG-02, permissions follow the document.**
   - `host.rs:224` `"item"`: resolve the id first, then require. Move the require into `facade::item` or split it: `let uuid = ax.id_named(&id)?; permissions.require(reads::document_of(engine, &uuid.to_string()), "kelvin.item")?;` before `row_of`. Trap: `document_of` returns `SchematicRead` only for ids found on a sheet and `BoardRead` otherwise, including ids that exist nowhere; that is fine (the lookup then fails the same way for both).
   - `host.rs:216` `"summary"` with `of`: map the named document to board or schematic through `reads::documents(engine)` (the helper behind `item_documents`), require that permission, and refuse an unknown name before `ax.inspect`. Without `of`: `ax.summary()` returns both documents; drop the part the plugin has no permission for (read `facade::summary` and `plain(ax.summary())` to see the shape; if the shape does not separate the two, call the summary per document).
   - `facade.rs:49` `find_needs`: return `SchematicRead` when `kind` is in `reads::SCHEMATIC_ONLY` (make the constant `pub(crate)`), not only for `"symbol"`.
   - `kelvin.near`, `kelvin.drc.local`, `kelvin.board.*` already require `BoardRead` and read the board only; leave them. Read `host.rs:176` to `:330` once more at the end and list in the progress file every operation with the document it can return; the table is the proof that no sibling is left.

9. **PLUG-04, the stamp.** In `registry.rs:52` `Stamp::add`: remove the depth limit and the dotted-folder skip. Skip only `.git`, `__pycache__` and `.DS_Store` (the same set `trust.rs` skips) and stop after 4,096 files with a `truncated` marker in the stamp so a huge tree does not stall the watcher. Replace the three folded numbers by one hash over sorted `(relative path, mtime, length)` triples. A stamp cannot see an edit that keeps size and mtime; step 2 makes that harmless for running, and the manifest listing may stay stale until the next real change. Trap: the stamp runs on every watcher tick (`watch.rs`); keep it a `read_dir` and `metadata` walk, do not read file contents.

10. **PLUG-06 and PLUG-07, no pooled Python workers.** Delete the pool: `Pool`, `Python.workers`, `PythonGuest.home`, `.dir`, `.idle`, the reuse branch in `guest_in`, `Python::stop` and `Python::keep_only`, `Worker.trusted` if nothing else reads it, and the calls at `app/.../plugins/mod.rs:72`, `crates/plugins/src/testing.rs:174` and `crates/ax/src/codemode.rs:297`. `guest_in` always spawns; `Drop for PythonGuest` drops the worker, whose `Drop` kills and waits (`python.rs:186`). Reason: a worker is only safe to reuse if every run starts from a pristine interpreter, and Python offers no way to guarantee that; and with no pool, `adopt` has no worker to kill, so saving a file mid-run cannot end the run. Trap: start-up cost. The pool existed to avoid it. Measure `Worker::spawn` on the lane's machine (time to first `done` of the trivial plugin used in `python.rs` tests) before and after, and write both numbers in the progress file. If a cold start is above 300 ms, report it to the orchestrator and do not re-add the pool; a pre-forked pristine worker kept idle per project is the fallback and is a separate decision. Delete `workers_of_gone_plugins_stop` (`python.rs:340`), which tests only the pool.

11. **PLUG-08, a panel for a removed plugin.** In `Native::adopt` (`mod.rs:80`): when the panel's id is in `found.removed`, and `self.plugin(&id)` is `None` after the swap, and it is not in `found.broken`, set `panel.said = Some(Said::failed(Failure::new("plugin removed", id, "its folder is gone", "close this panel")))`. `footer` already disables Run when `plugin.is_some()` is false (`panel.rs:411`). Unchanged: broken-manifest handling.

## Proof

Commands run on the lane's machine with the lane's build directory (`docs/briefs/lanes.md` rule 6): `blaze test -p kelvin-plugins <filter>`, `blaze test -p kelvin-app shell::plugins`, `blaze test -p kelvin-ax plugin`. Each new test below is of the kind named, and its author breaks the named line and sees it fail before keeping it.

| Finding | Reproduction before, after |
| --- | --- |
| PLUG-01 | Test `a_project_js_plugin_that_asks_for_network_is_refused_until_trusted` in `crates/plugins/src/tests.rs` (guards a contract: the plugin API and a sandbox limit). Fixture: project-scope JS plugin with `permissions=["network","files.write"]` whose script calls `kelvin.export.layers` and would write a marker file. Before: runs, the marker exists. After: `Runner::run` fails with `plugin not trusted` and no file exists; after `trust_in` the run succeeds. Break to see it fail: restore the old `Runtime::Js ||` in `verified`. Second test `a_manifest_edit_that_adds_a_permission_takes_the_trust_back` (pins the bug): trust, add `network` to the manifest, `check_in` fails with "differ". Third, in `crates/app/src/shell/plugins/tests.rs`: `opening_the_panel_of_a_project_plugin_with_no_fields_does_not_run_it` (pins the bug): `open_plugin` on such a plugin, then assert `!native.running()` and no `said`. Before: runs. Break: restore `direct` without the scope term. |
| PLUG-01, agent route | Test `an_agent_cannot_scaffold_into_the_user_folder` in `crates/ax` (guards a contract: the MCP surface): `scaffold` with `scope: user` returns the refusal and the user folder is unchanged (point `KICAD_CONFIG_HOME` at a scratch folder). |
| PLUG-02 | Test `a_board_only_plugin_cannot_read_a_schematic_symbol` (guards a contract): fixture with `permissions=["board.read"]` calls `kelvin.item(<symbol uuid>)`, `kelvin.summary({of:"<sheet>"})`, `kelvin.find({kind:"wire"})`; each returns `permission denied`; with `schematic.read` each works. Use a corpus-free fixture project under `crates/plugins/src/testing.rs` helpers. |
| PLUG-04 | Test `an_edit_four_folders_deep_reaches_the_next_run` (pins the bug): plugin with entry `a/b/c/d/index.js`, run, change only the returned marker, `Registry::refresh`, run: new marker. Before: old marker. Also a dotted folder (`.lib/x.js`). |
| PLUG-06 | Test `a_second_run_starts_from_a_fresh_interpreter` in `python.rs` (pins the bug): run 1 sets `json.dumps = broken`; run 2 of the unchanged plugin returns its value. Before: run 2 fails. Needs a Python interpreter, like the neighbouring tests. |
| PLUG-07 | Test `saving_a_file_of_a_running_python_plugin_does_not_end_the_run` in `app/.../plugins/tests.rs` (pins the bug): plugin sleeps between two host calls; call `Native::adopt` with the plugin id in `changed` between them; the run returns its marker. Before: `the script stopped ... SIGKILL`. |
| PLUG-08 | Test `a_panel_of_a_removed_plugin_says_so` (pins the bug): open a panel, remove the folder, `adopt` with `removed`, assert `panel.said` is the failure and Run is not offered. |
| Screens | Render with `--snap`: the plugin panel in three states: untrusted project JS plugin with `network` (consent block), untrusted Python plugin (consent block with the "not sandboxed" line), trusted project plugin (Run footer with the permission line). Scene names: add `plugin_consent_js`, `plugin_consent_python`, `plugin_project_trusted` to `crates/app/src/shell/plugins/scenes.rs` (it already hosts the plugin scenes). The reviewer must see: the permission sentences, "Show files" and "Trust and run" as the only two actions besides close, no Run button, nothing clipped at 320 px width, and the panel matching `docs/design-bar.md`. |

Run `cargo xtask comments` (no new comments) and `cargo xtask network-check` before handing back.

## Out of scope

- Interrupting a long engine call and rolling back exports: S3d.
- The API plugin processes of the KiCad IPC bridge (`crates/api/src/plugin`): S3e. Those run as the user by KiCad's own model.
- Hash coverage of linked directories: dropped, below.
- A Preferences page listing trusted plugins: not planned. `kelvin plugin list` shows the state.
- Making the CLI `kelvin plugin run` of a project plugin interactive. It keeps refusing with the `kelvin plugin trust DIR` instruction.

## Owner decisions

1. Should design-only project JS plugins run without a prompt? Recommendation: yes (the table above). Default if no answer: as recommended. The stricter alternative (trust for every project plugin) is a one-line change in `needs_trust` and costs the agent its sandboxed plugin loop (`plugin test` would refuse until the user trusts each scaffolded plugin).
2. Should a project plugin be allowed to replace a built-in? Recommendation: no. Default: no, as in step 7.

## Dropped

- **PLUG-09** (hash does not cover a symlinked directory). Traced in `trust.rs:156` `Walk::folder` and `:143` `inside`. A link to a directory is recorded as `Source::LinkedDir(target path)`, but the target is a real directory inside the plugin root (links out of the root are refused at `:146`), and every real directory under the root is walked at its real path by the same loop (`:175`, `self.seen.insert(real)`), except `.git` (skipped by name, and a link into it is refused at `:150` because `inside` marks it skipped) and `__pycache__` (a link into it is refused the same way). So every file reachable through a link is also hashed under its real name, and retargeting the link changes the recorded target string. The existing test `a_link_out_of_the_plugin_is_refused_and_a_link_within_it_is_followed_once` (`trust.rs:425`) covers a link to the root and a link to a folder. The audit itself marked this "suspected until a bypassing layout is built", and I could not build one by reading. Not verified by running. If the executor finds a layout that bypasses it while working in `trust.rs`, add it back with the layout as the test.

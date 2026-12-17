# S-IPC-01 and S-IPC-04: view requests and recovery points in the app

Status: written on the Mac. **Not compiled, not run, no snapshot.** `rustfmt` parses the edited files. No build, GUI, git write or network use.

## Behaviour

S-IPC-01. In the app, `SetVisibleLayers`, `SetActiveLayer` and `SetBoardEditorAppearanceSettings` change the canvas and the layer panel. The three get requests answer from the panel. `kelvin api serve` still uses server memory.

S-IPC-04. In the app:

| Request | Before handling | After | Restore |
| --- | --- | --- | --- |
| `RevertDocument` | autosave copy of unsaved board and sheets; a running canvas tool is cancelled | old `Engine` kept in memory; sticky notice with Restore if it had unsaved edits or undo history | swaps the old design back, with undo history. A reverted design that has since been edited becomes the next recovery point |
| `SetTextVariables`, `MMM_REPLACE`, variables present | project file and unsaved documents stored | sticky notice if a variable was removed or changed | sets the old variables and saves the project; undoable |

- If the copy cannot be written: `AS_BAD_REQUEST`, "Kelvin could not store a recovery copy, so it changed nothing", and a notice.
- The reply of a successful request is unchanged.
- Restore is also the command "Restore what a plugin discarded" (palette, no shortcut). `RunAction` cannot reach it.
- Recovery points are per project tab, at most 4.
- No new component: the toast with an action, the autosave writer and local history.

## Files

| File | Change |
| --- | --- |
| `crates/app/src/shell/api_host.rs` | view sync, recovery points, Restore, 3 tests |
| `crates/app/src/autosave.rs` | `keep_recovery_copy`, `keep_project_file`, `Autosave::engine_replaced` |
| `crates/app/src/shell/{mod,keymap,feedback}.rs` | `api_discarded` field, `RestoreDiscarded` action, `say_kept` |
| `crates/api/src/pcb/session.rs` | `EditorView`, `Appearance` made public, `set_view`, `view` |
| `crates/api/src/pcb/{mod,document}.rs` | revert hands the replaced engine to a `for_session` server |
| `crates/api/src/server.rs` | `Discards`, `discards`, `set_view`, `view`, `take_reverted` |
| `docs/ax/ipc.md`, `docs/deviations.md` | app behaviour; new deviation entry, **orchestrator decides** |

Other streams edit `crates/api` and `api_host.rs` in the same tree (`apply_as`, save gate). Those edits are preserved.

## PC proof (parent)

```
cargo check --workspace --all-targets
cargo test -p kelvin-app api_host
cargo test -p kelvin-app keymap
cargo test -p kelvin-app menu_reach
cargo test -p kelvin-api
cargo test -p kelvin-ax ipc_docs
cargo xtask comments
cargo xtask dead-pub
cargo xtask swallow
cargo xtask dup-fn
cargo xtask file-size
cargo xtask test-bar
```

Mutations to run (none run):

| Test | Change that must make it fail |
| --- | --- |
| `a_client_s_view_requests_drive_the_layer_panel_and_read_it_back` | `api_host.rs`: delete the `take_view_of_api` call; then, separately, delete `server.set_view(view)` |
| `restore_brings_back_what_a_client_s_revert_discarded_…` | `document.rs`: drop `self.reverted = Some(previous)` |
| `restore_brings_back_the_text_variables_…` | `api_host.rs`: skip `save_project` in the restore |

Snapshots (`--snap`) still needed: canvas before and after a hidden layer; the two sticky notices in light and dark, with long text and a narrow window. Judge against `docs/design-bar.md`; run `design-slop` in audit mode. Keyboard: reach Restore by Tab on the notice and by the palette.

## Limits

- The kept design lives in memory. It is lost when the project or the app closes. The autosave copy stays in local history. With history off it is an `_autosave-` file, offered at the next open. With backups off there is no copy on disk.
- The close prompt does not mention a kept design.
- The recovery copy holds the board and sheets. Unsaved project settings, drawing sheet and library edits are only in the kept engine. A sheet that is kept from writing is also only there.
- The recovery write runs on the interface thread, for these two requests only. On a large project this may exceed one frame.
- A failed copy refuses the request, also for a folder that local history does not accept as a project.
- A revert calls `agents_forget_project`, as the app's own Revert does. A pending agent proposal is dropped, and its reply says that the user opened another project.
- `RevertDocument` from a `kicad-cli`-style headless server is unchanged.
- The two-request classification is by message name. A new destructive request needs an arm in `ApiServer::discards`.
- The socket test does not cover the refusal path, appearance settings, or the durable copy's content.

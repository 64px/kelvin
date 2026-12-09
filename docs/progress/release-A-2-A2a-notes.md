# A2a notes from reading the tree at `737c7623b` (before A1a)

## Where the package is wrong about the live code

- Step 5(a): script `kelvin.drc()` / `kelvin.erc()` never reach `run_aside`. The host op `report` (`crates/plugins/src/host.rs:208`) calls `reads::report`, which runs the `drc.markers` / `erc.markers` queries, so no AX report is stored. Plan: in `engine/src/ax/check.rs`, one run that yields both the stored AX report and the window lists (`drc_lists` takes the same inputs the `CheckJob` closure has), so each script row gets the same `n` as `render {violation: n}`. Only for empty `options`; with options, keep today's query and give no numbers. `drc.local` stays aside.
- Step 3, attached surface: hints come from the app, which renders `Syntax::Mcp` (`crates/app/src/shell/attach.rs`, `agent_start`). Plan: pass the syntax like `format` (a hidden argument that `ax::start` takes out), added by `forward` for the default attached surface; the app's `open|edit|undo` arm reads it too. Check `codemode::parse` (`codemode.rs:159`, hard-coded `Mcp`) for `execute` and `plugin`.

## Plan per step

- 1: `Session::for_project`.
- 3: `Syntax::Do` in `reply.rs`; `find`, `query`, `check`, `summary`, `edit`, `undo`, `save` become `do {...}`; `render`, `search` stay; `diff` and `check {review}` are dropped (no `do` form). `Session.syntax`, set by the default surface's `local_call`; `agent_open` passes it to `ax::open`.
- 4: `Verdicts.last_drc` / `last_erc`; `Spots::Aside` in `picture.rs` then has no user and goes.
- 5(b): `picture.rs`: board view runs the check inside `BoardDraw::run` (off the app thread), then frames the spot; sheet view runs it where it is.
- 6: `enum Held`, `accept` in `TAKES` and `do_schema`; `delta` returns the capped rule names.
- 7: measure first (`ms.engine`, with and without zones).

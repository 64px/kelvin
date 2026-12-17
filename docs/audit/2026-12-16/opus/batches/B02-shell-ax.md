# B02: kelvin ax shell

Files: crates/ax/src/ax/shell.rs, crates/cli/tests/help.rs

Independent of other batches.

## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, KICAD_CLI set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.

## Recommendations, highest value first

### K-AX-02 (value 4, 9 entries): kelvin ax check --fail-on must fail when the check did not run

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. --fail-on counts only the errors and warnings keys. A refused DRC input, a refused region scene or a cancelled check returns Report::of_nothing with errors: 0 and the reason in unread, so the command exits 0 in CI while nothing was checked.

Evidence:
- crates/ax/src/ax/shell.rs:195-199 (failed = counted errors/warnings)
- crates/ax/src/ax/shell.rs:232-237 (counted)
- crates/engine/src/ax/check.rs:512-546 (unread on refusal or cancel)

Fix. When --fail-on is error or warning, also fail on a present unread key. Return a distinct exit code, for example 3, and print 'not checked: <unread>' on stderr.

Verify. Shell test with a board that the DRC refuses (or a stopped check): --fail-on error exits non-zero; a clean board still exits 0.

Risk. CI that ran on unreadable boards starts failing, which is the point.

Entries: `DO.verify`, `AX.summary`, `AX.check`, `AX.review`, `JS.kelvin.inspect`, `JS.kelvin.drc`, `JS.kelvin.drc.local`, `JS.kelvin.review`, `JS.kelvin.erc`

### K-AX-01 (value 3, 10 entries): kelvin ax render/diff: never overwrite an existing picture without --out

Status: open: write_picture overwrites

Problem. Without --out the shell writes ./kelvin-render.png and replaces any file of that name. Two renders in one folder lose the first. diff writes PNGs too.

Evidence:
- crates/ax/src/ax/shell.rs:109 (DEFAULT_PICTURE)
- crates/ax/src/ax/shell.rs:239-252 (write_picture: std::fs::write)

Fix. If the default path exists, write kelvin-render-2.png, -3 and so on, and print the path; or refuse with a hint to pass --out. Prefer the numbered name: scripts already read the printed path.

Verify. Run render twice in a scratch folder; both files exist and both paths are printed.

Risk. Scripts that expect the fixed name must read the printed png path; the reply already carries it.

Entries: `AX.(root)`, `AX.render`, `AX.diff`, `CLI.plugin test`, `CLI.plugin preview`, `CLI.render`, `CLI.pcb ibom`, `CLI.pcb diff`, `CLI.sch diff`, `GUIDE.workflows`

### K-AX-03 (value 2, 2 entries): Add --fail-on to kelvin ax review

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. check has --fail-on, review does not, so a CI step cannot gate on review findings without parsing TOON. Review findings carry a severity.

Evidence:
- crates/ax/src/ax/shell.rs:84-89 (review flags)
- crates/ax/src/ax/shell.rs:154-158 (fail_on parsed only from flags a command declares)

Fix. Accept fail-on on review and count findings by severity from the review reply; reuse counted().

Verify. help.rs: kelvin ax review --fail-on error exits 1 on the crystal fixture and 0 on a clean fixture.

Risk. Low; review severities must be mapped to error/warning words.

Entries: `AX.check`, `AX.review`

### K-AX-04 (value 2, 5 entries): kelvin ax setup --print should include kelvin.d.ts or say where to get it

Status: open (read in source on 2026-12-16; no automatic probe)

Problem. The printed SKILL links [API](kelvin.d.ts) beside it, but --print emits only the skill, workflows and registration. --install writes the d.ts; a manual setup from --print has a dead link.

Evidence:
- crates/ax/src/ax/shell.rs:774-800 (setup --print)
- crates/ax/src/ax/install.rs:119-121 (install writes kelvin.d.ts)

Fix. In --print add a line: 'save `kelvin plugin api` as kelvin.d.ts beside SKILL.md', or add a "types" key in --json.

Verify. kelvin ax setup --print --json has a types key or the text names kelvin plugin api.

Risk. None.

Entries: `AX.(root)`, `AX.setup --print`, `AX.setup --install`, `CLI.plugin api`, `GUIDE.skill`

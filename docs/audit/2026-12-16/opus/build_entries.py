#!/usr/bin/env python3
"""Assemble entries.json, recommendations.json and coverage.json for the audit.

Usage (from the repo root):
  python3 -I docs/audit/2026-12-16/opus/extract_ops.py . $TMP/ops.json
  python3 -I docs/audit/2026-12-16/opus/op_signals.py . $TMP/ops.json docs/audit/2026-12-16/opus/ops_signals.json
  python3 -I docs/audit/2026-12-16/opus/build_entries.py . $TMP/ops.json
"""
import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from catalogue import REC  # noqa: E402

REC["K-MCP-14"]["evidence"].append("xtask/src/agent_text.rs:71-74 (agent_text serves the legacy surface)")

E = []


def entry(id, family, name, reached, source, picks):
    E.append(dict(id=id, family=family, name=name, reached_by=reached, source=source,
                  improvements=[dict(rank=i + 1, rec=r, why_here=w) for i, (r, w) in enumerate(picks)]))


def mcp_entries():
    entry("MCP.v2.local.open", "mcp-v2-local", "open", "kelvin mcp [PROJECT] (default surface)", "crates/cli/src/surface.rs:198-226", [
        ("K-MCP-08", "the reopen-after-disk-change branch is this tool's"),
        ("K-MCP-05", "path, check and erc carry no description or constraint"),
        ("K-DO-01", "open {discard} loses unsaved edits; the same word means two other things on do")])
    entry("MCP.v2.local.do", "mcp-v2-local", "do", "kelvin mcp [PROJECT]", "crates/cli/src/surface.rs:287-412", [
        ("K-CLI-05", "do {plan} is where a job.run step would live; today no do form reaches the KiCad CLI tree"),
        ("K-MCP-05", "16 of 21 properties are unconstrained"),
        ("K-DO-01", "discard means drop-router-copper or replace-missing-project depending on the other keys")])
    entry("MCP.v2.local.render", "mcp-v2-local", "render", "kelvin mcp [PROJECT]", "crates/cli/src/surface.rs:93-99 -> crates/ax/src/ax/picture.rs", [
        ("K-MCP-09", "render {save} replaces an existing PNG"),
        ("K-MCP-05", "9 of 15 properties lack a description"),
        ("K-MCP-13", "marks items are untyped")])
    entry("MCP.v2.local.search", "mcp-v2-local", "search", "kelvin mcp [PROJECT]", "crates/ax/src/ax/mod.rs search() + crates/ax/src/codemode.rs:86-102 docs()", [
        ("K-CLI-03", "shell Docs found here have no flags"),
        ("K-CLI-02", "hidden Kelvin commands are absent from the corpus this tool ranks"),
        ("K-CLI-04", "removed HPGL commands can rank")])
    entry("MCP.v2.attached.open", "mcp-v2-attached", "open", "kelvin mcp --attach [PORT]", "crates/cli/src/surface.rs:232-248", [
        ("K-MCP-06", "unknown keys such as path are ignored"),
        ("K-MCP-12", "digest has no selection"),
        ("K-MCP-05", "focus, check and erc have no description")])
    entry("MCP.v2.attached.do", "mcp-v2-attached", "do", "kelvin mcp --attach [PORT]", "crates/cli/src/surface.rs:415-423", [
        ("K-DO-02", "deliver and setup are listed but refused here"),
        ("K-MCP-05", "same schema gaps as local do"),
        ("K-DO-01", "job+stop+discard is valid here")])
    entry("MCP.v2.attached.render", "mcp-v2-attached", "render", "kelvin mcp --attach [PORT]", "crates/cli/src/surface.rs:106", [
        ("K-MCP-10", "description lacks the approval note"),
        ("K-MCP-09", "save replaces a PNG in the app's project"),
        ("K-MCP-13", "marks items are untyped")])
    entry("MCP.v2.attached.search", "mcp-v2-attached", "search", "kelvin mcp --attach [PORT]", "crates/cli/src/surface.rs:106", [
        ("K-CLI-03", "same corpus as local search"), ("K-CLI-02", "same corpus"), ("K-CLI-04", "same corpus")])
    legacy = {
        "summary": [("K-MCP-14", "legacy-only tool"), ("K-MCP-04", "read-only tool without readOnlyHint"), ("K-JS-01", "inspect replies give positions; summary of a pad and kelvin.pads disagree on unit")],
        "check": [("K-MCP-14", "legacy-only tool"), ("K-MCP-04", "read-only tool without readOnlyHint"), ("K-MCP-05", "erc, review, pin and from have no description")],
        "render": [("K-MCP-09", "same save path"), ("K-MCP-14", "duplicate of v2 render"), ("K-MCP-13", "marks untyped")],
        "edit": [("K-MCP-14", "v2 reaches the same engine via do {plan}"), ("K-MCP-05", "command, args, preview lack description"), ("K-MCP-04", "no destructiveHint")],
        "search": [("K-CLI-03", "same corpus"), ("K-MCP-04", "read-only without hint"), ("K-MCP-14", "duplicate of v2 search")],
        "open": [("K-MCP-14", "legacy-only; v2 open refuses on unsaved work"), ("K-MCP-08", "same reopen behaviour through agent_open"), ("K-MCP-04", "no hints at all")],
        "save": [("K-MCP-14", "v2 saves through do {save}"), ("K-MCP-04", "no destructiveHint"), ("K-DO-01", "the refusal text points at discard")],
        "undo": [("K-MCP-14", "v2 undoes through do {undo}"), ("K-MCP-05", "redo has no description"), ("K-MCP-04", "no hints")],
        "execute": [("K-MCP-14", "v2 runs scripts through do {code}"), ("K-MCP-04", "no destructiveHint"), ("K-CLI-05", "scripts cannot reach job exports")],
        "plugin": [("K-MCP-14", "v2 runs plugins through do {plugin}"), ("K-MCP-05", "id, dir, params, board lack description"), ("K-CLI-07", "the MCP plugin test shares kelvin_plugins::test and its pass rule")],
    }
    for name, picks in legacy.items():
        entry(f"MCP.legacy.local.{name}", "mcp-legacy-local", name, "KELVIN_MCP_TOOLS=legacy kelvin mcp", "crates/cli/src/session.rs:158-174, crates/cli/src/surface.rs:149-151", picks)
        if name != "open":
            entry(f"MCP.legacy.attached.{name}", "mcp-legacy-attached", name, "KELVIN_MCP_TOOLS=legacy kelvin mcp --attach", "crates/cli/src/session.rs:367-373", [
                (r, w) for r, w in picks])
    full = {
        "open": [("K-MCP-03", "drops unsaved work"), ("K-MCP-01", "surface too large"), ("K-MCP-08", "no reopen note either")],
        "save": [("K-MCP-01", "surface too large"), ("K-MCP-14", "third save path beside do {save} and legacy save"), ("K-MCP-04", "no hints")],
        "undo": [("K-MCP-01", "surface too large"), ("K-MCP-04", "no hints"), ("K-MCP-14", "duplicate undo path")],
        "redo": [("K-MCP-01", "surface too large"), ("K-MCP-04", "no hints"), ("K-MCP-14", "duplicate redo path")],
        "apply_batch": [("K-MCP-01", "surface too large"), ("K-OP-DTS", "calls.items.args is {type: object}; command enum lists 440 names with no per-command args"), ("K-MCP-04", "no destructiveHint")],
        "preview_batch": [("K-MCP-01", "surface too large"), ("K-OP-DTS", "same untyped args"), ("K-MCP-04", "read-only but unhinted")],
        "render": [("K-MCP-01", "surface too large"), ("K-MCP-09", "a second render implementation (crates/cli/src/render.rs) without save; keep one"), ("K-MCP-04", "no hints")],
        "execute": [("K-MCP-01", "surface too large"), ("K-MCP-04", "no hints"), ("K-CLI-05", "scripts cannot reach job exports")],
        "plugin": [("K-MCP-01", "surface too large"), ("K-MCP-04", "no hints"), ("K-CLI-07", "shared plugin test pass rule")],
    }
    for name, picks in full.items():
        entry(f"MCP.full.{name}", "mcp-full", name, "kelvin mcp --full-tools", "crates/cli/src/session.rs:456-509", picks)
    entry("MCP.full.project_ops", "mcp-full", "project_* (22 tools)", "kelvin mcp --full-tools", "crates/cli/src/session.rs:656-660", [
        ("K-MCP-02", "level all and no reload"), ("K-MCP-01", "surface too large"), ("K-OP-OUTPUT", "replies undocumented")])


def do_entries():
    rows = [
        ("code", "crates/ax/src/do_tool/parse.rs:103", [("K-JS-01", "most do {code} reads mix pads (nm) and find (mm)"), ("K-CLI-05", "no script path to KiCad CLI jobs"), ("K-MCP-05", "code has no description; sync-only rule lives in instructions")]),
        ("plan", "crates/ax/src/do_tool/plan.rs:293", [("K-CLI-05", "job.run would be a plan step"), ("K-OP-DTS", "plan steps are {command, args: object}"), ("K-OP-EXAMPLE", "refused-in-script ops point to plan with args {...}")]),
        ("setup", "crates/cli/src/surface.rs:271-286", [("K-DO-02", "setup is advertised only locally but parsed everywhere"), ("K-MCP-05", "setup is {type: object} with a one-line description"), ("K-OP-OUTPUT", "impedance_report and declared_rules shapes are only in the guide")]),
        ("plugin", "crates/ax/src/do_tool/parse.rs:105", [("K-CLI-07", "plugin test pass rule"), ("K-MCP-05", "plugin is an object described in prose"), ("K-JS-03", "plugin authors read kelvin.d.ts, which has undocumented calls")]),
        ("undo", "crates/ax/src/do_tool/parse.rs:106-125", [("K-MCP-05", "undo accepts four forms; the schema says string"), ("K-DO-01", "undo is the safe alternative the UNSAVED text offers beside discard"), ("K-OP-UNDO", "non-undoable ops in a batch are invisible to undo")]),
        ("checkpoint", "crates/ax/src/do_tool/parse.rs:130-133", [("K-MCP-05", "checkpoint name has no constraint"), ("K-OP-UNDO", "undo to:NAME cannot cross a non-undoable op"), ("K-DO-01", "checkpoints are the documented way back instead of discard")]),
        ("save/expected_rules/accept", "crates/ax/src/do_tool/saving.rs", [("K-MCP-05", "accept and expected_rules shapes only in prose"), ("K-CLI-06", "the CLI update path skips this gate"), ("K-CLI-07", "plugin run skips this gate")]),
        ("preview", "crates/ax/src/do_tool/parse.rs:96", [("K-MCP-05", "no description"), ("K-OP-UNDO", "preview of a non-undoable op"), ("K-CLI-05", "a job.run step needs a preview rule")]),
        ("verify", "crates/ax/src/do_tool.rs", [("K-MCP-05", "enum without meaning"), ("K-AX-02", "a check that did not run must not pass verify"), ("K-OP-OUTPUT", "verified block shape undocumented")]),
        ("key", "crates/ax/src/do_keys.rs", [("K-MCP-05", "idempotency key unexplained in schema"), ("K-DO-01", "key + create + discard interplay"), ("K-MCP-14", "legacy surface has its own key store")]),
        ("job/wait/stop/discard", "crates/cli/src/jobs.rs", [("K-DO-01", "discard beside stop drops router copper"), ("K-MCP-05", "job, wait and stop lack constraints"), ("K-CLI-06", "the CLI autoroute saves a stopped route that do {job, stop} holds back; one rule for both")]),
        ("select/snapshot/from", "crates/ax/src/do_keys.rs, crates/ax/src/do_tool/parse.rs:84-95", [("K-MCP-05", "from has no minimum; job id has no pattern"), ("K-JS-02", "selected paths come from untyped results"), ("K-OP-OUTPUT", "JSON pointers need documented shapes")]),
        ("deliver", "crates/cli/src/delivery.rs:153", [("K-DO-02", "refused on attached after parsing"), ("K-CLI-05", "deliver writes a fixed package; other formats need job.run"), ("K-MCP-05", "deliver is {type: object}")]),
        ("create", "crates/cli/src/surface.rs:318-356", [("K-DO-01", "create + discard replaces a missing project"), ("K-MCP-05", "create has no description"), ("K-MCP-08", "a reopen after create reads files silently")]),
        ("recover", "crates/cli/src/surface.rs:300-381", [("K-MCP-05", "recover enum load|true is described in 6 words"), ("K-DO-01", "loaded_only replies offer open {discard} as the way out"), ("K-MCP-08", "recovery note and reopen note should share one place")]),
    ]
    for name, source, picks in rows:
        entry(f"DO.{name}", "do-submode", f"do {{{name}}}", "MCP do (local and attached)", source, picks)


def ax_entries():
    rows = [
        ("(root)", "kelvin ax", [("K-AX-04", "home lists setup --print"), ("K-CLI-02", "the home rows omit hidden commands too"), ("K-AX-01", "the default picture name is decided here")]),
        ("search", "kelvin ax search", [("K-CLI-03", "shell results carry no flags"), ("K-CLI-02", "hidden commands not indexed"), ("K-CLI-04", "HPGL indexed")]),
        ("query", "kelvin ax query", [("K-OP-OUTPUT", "query replies undocumented"), ("K-OP-OMIT", "optional query args without omission rule"), ("K-OP-EXAMPLE", "no runnable example for most queries")]),
        ("summary", "kelvin ax summary", [("K-AX-02", "summary reports DRC/ERC totals that may come from an unread check"), ("K-JS-01", "summary of a pad vs kelvin.pads units"), ("K-MCP-12", "no selection in summary, same struct")]),
        ("inspect", "kelvin ax inspect NAME", [("K-JS-01", "inspect positions vs script reads"), ("K-OP-OUTPUT", "Inspected shape undocumented"), ("K-CLI-03", "search detail for shell verbs is thin")]),
        ("find", "kelvin ax find", [("K-JS-01", "find gives mm, pads gives nm"), ("K-MCP-05", "kind/name/text/field/from undocumented"), ("K-CLI-03", "flags absent from search")]),
        ("check", "kelvin ax check", [("K-AX-02", "fail-on ignores unread"), ("K-AX-03", "review lacks the same gate"), ("K-KCLI-REPORT", "the pcb drc alternative is shown with a text report")]),
        ("review", "kelvin ax review", [("K-AX-03", "no fail-on"), ("K-AX-02", "a review on an unreadable design must not pass"), ("K-OP-OUTPUT", "findings shape documented only in d.ts")]),
        ("render", "kelvin ax render", [("K-AX-01", "overwrites kelvin-render.png"), ("K-MCP-13", "marks untyped on the shared args"), ("K-MCP-09", "same overwrite rule for save")]),
        ("diff", "kelvin ax diff", [("K-AX-01", "diff pictures share the default-name rule"), ("K-CLI-03", "diff flags absent from search"), ("K-CLI-01", "help covered, but sch/pcb diff siblings are not")]),
        ("setup --print", "kelvin ax setup --print", [("K-AX-04", "no kelvin.d.ts"), ("K-KCLI-REPORT", "printed workflows show text DRC reports"), ("K-MCP-07", "printed BODY-equivalent shell routes")]),
        ("setup --install", "kelvin ax setup --install CLIENT", [("K-KCLI-REPORT", "installs the same workflows"), ("K-CLI-07", "installed text recommends plugin run after test"), ("K-AX-04", "install and print diverge")]),
    ]
    for name, reached, picks in rows:
        entry(f"AX.{name}", "shell-ax", f"kelvin ax {name}", reached, "crates/ax/src/ax/shell.rs", picks)


def cli_entries():
    rows = [
        ("mcp", "crates/cli/src/main.rs:48-62, crates/cli/src/help.rs:7", [("K-MCP-01", "--full-tools advertised here"), ("K-MCP-14", "KELVIN_MCP_TOOLS=legacy is read here"), ("K-CLI-01", "help path is special-cased in main.rs")]),
        ("api serve", "crates/ax/src/cli/api.rs", [("K-CLI-11", "blocks forever"), ("K-IPC-06", "SaveDocument through it skips the gate"), ("K-CLI-01", "--help exits 2")]),
        ("lib import", "crates/ax/src/parts.rs:77-108", [("K-CLI-08", "--json drops failures"), ("K-CLI-09", "lib means LCSC here"), ("K-CLI-01", "--help is an unknown flag")]),
        ("lib search", "crates/ax/src/parts.rs", [("K-CLI-09", "naming collides with kelvin.lib.find"), ("K-CLI-01", "--help is an unknown flag"), ("K-CLI-03", "not in search corpus with flags")]),
        ("lib create-part", "crates/ax/src/parts.rs:57-60", [("K-CLI-09", "kelvin.lib.create is a different API with a different spec"), ("K-CLI-08", "same JSON error rule"), ("K-CLI-03", "flags absent from search")]),
        ("plugin list", "crates/ax/src/plugin.rs:166-169", [("K-CLI-01", "plugin list --help fails"), ("K-IPC-04", "Python plugins' pcbnew gaps not listed"), ("K-CLI-03", "not in search with flags")]),
        ("plugin scaffold", "crates/ax/src/plugin.rs:171-175", [("K-JS-03", "scaffold copies kelvin.d.ts with undocumented calls"), ("K-JS-01", "copied d.ts has unitless positions"), ("K-CLI-01", "scaffold --help fails")]),
        ("plugin test", "crates/ax/src/plugin.rs:188-200", [("K-CLI-07", "exit 0 on new errors"), ("K-CLI-01", "--help fails"), ("K-AX-01", "writes the strip PNG to a fixed temp name")]),
        ("plugin run", "crates/ax/src/plugin.rs:201-216", [("K-CLI-07", "saves on new errors"), ("K-CLI-06", "same unchecked-save pattern as pcb update"), ("K-CLI-01", "--help fails")]),
        ("plugin preview", "crates/ax/src/plugin.rs:218-229", [("K-AX-01", "fixed temp picture name"), ("K-CLI-01", "--help fails"), ("K-JS-03", "preview scripts read the same d.ts")]),
        ("plugin trust", "crates/ax/src/plugin.rs:176-182", [("K-CLI-01", "--help fails"), ("K-IPC-04", "trust also gates Python plugins whose gaps are unlisted"), ("K-CLI-03", "not in search with flags")]),
        ("plugin untrust", "crates/ax/src/plugin.rs:183-187", [("K-CLI-01", "--help fails"), ("K-CLI-03", "not in search with flags"), ("K-CLI-02", "not in kelvin --help rows individually")]),
        ("plugin api", "crates/ax/src/plugin.rs:170", [("K-JS-01", "prints the d.ts with unitless positions"), ("K-JS-02", "any/object returns"), ("K-AX-04", "setup --print should point here")]),
        ("render", "crates/ax/src/preview.rs", [("K-CLI-01", "--help only works as the sole argument"), ("K-AX-01", "--snap overwrites without notice"), ("K-CLI-03", "not in search with flags")]),
        ("pcb fab", "crates/ax/src/fab.rs", [("K-CLI-05", "MCP agents use kelvin.fab instead; job.run would cover other formats"), ("K-CLI-03", "not in search with flags"), ("K-KCLI-REPORT", "guide shows text reports")]),
        ("pcb ibom", "crates/ax/src/ibom.rs", [("K-CLI-03", "not in search with flags"), ("K-CLI-02", "listed, but search cannot find it"), ("K-AX-01", "default output name overwrites")]),
        ("pcb stitch", "crates/ax/src/stitch.rs", [("K-CLI-03", "not in search with flags"), ("K-CLI-06", "saves when a via was placed, exit 0 even when the DRC loop gave up"), ("K-CLI-02", "search cannot find it")]),
        ("pcb autoroute", "crates/ax/src/autoroute.rs", [("K-CLI-06", "saves a stopped or incomplete route and exits 2 after writing with --require-complete"), ("K-CLI-03", "not in search with flags"), ("K-CLI-02", "search cannot find it")]),
        ("pcb update", "crates/ax/src/update.rs", [("K-CLI-06", "saves before reporting failure"), ("K-CLI-01", "--help exits 1"), ("K-CLI-03", "not in search")]),
        ("pcb diff", "crates/ax/src/diff.rs", [("K-CLI-03", "not in search with flags"), ("K-AX-01", "pictures overwrite"), ("K-CLI-02", "search cannot find it")]),
        ("pcb place", "crates/ax/src/exporters.rs:21-52", [("K-CLI-10", "JSON-wrapped file text, no --output"), ("K-CLI-01", "--help exits 1"), ("K-CLI-03", "not in search")]),
        ("pcb plot", "crates/ax/src/plot.rs", [("K-CLI-01", "--help is an error"), ("K-CLI-03", "not in search"), ("K-CLI-05", "MCP has kelvin.export.layers only")]),
        ("pcb models", "crates/ax/src/models.rs", [("K-CLI-03", "not in search"), ("K-CLI-02", "search cannot find it"), ("K-CLI-05", "MCP cannot fetch models except via plan ops")]),
        ("pcb stackup", "crates/ax/src/stackup.rs", [("K-CLI-03", "not in search"), ("K-CLI-02", "search cannot find it"), ("K-OP-EXAMPLE", "board_stackup.apply_preset has no example")]),
        ("pcb vrml", "crates/ax/src/exporters.rs:84-106", [("K-CLI-01", "--help swallowed, then usage error"), ("K-CLI-03", "not in search"), ("K-CLI-05", "no MCP route")]),
        ("pcb jobfile", "crates/ax/src/exporters.rs:55-82", [("K-CLI-01", "--help exits 1"), ("K-CLI-03", "not in search"), ("K-CLI-05", "no MCP route")]),
        ("pcb drill", "crates/ax/src/plot.rs:130-155", [("K-CLI-01", "--help is an error"), ("K-CLI-03", "not in search"), ("K-CLI-05", "fab covers drill only as a package")]),
        ("sch diff", "crates/ax/src/diff.rs", [("K-CLI-03", "not in search"), ("K-AX-01", "pictures overwrite"), ("K-CLI-02", "search cannot find it")]),
        ("fab check", "crates/ax/src/cli/fab_check.rs", [("K-CLI-03", "not in search with flags"), ("K-MCP-07", "MCP instructions send agents here instead of kelvin.fab.check"), ("K-KCLI-REPORT", "exit 5 meaning only in workflows")]),
        ("sim netlist", "crates/ax/src/cli/sim_netlist.rs", [("K-MCP-07", "MCP instructions route here with no script equivalent"), ("K-CLI-03", "not in search with flags"), ("K-CLI-05", "MCP-only agents cannot simulate a standalone netlist")]),
        ("sch sim", "crates/ax/src/cli/sim.rs", [("K-CLI-02", "hidden from kelvin --help"), ("K-CLI-03", "not in search"), ("K-CLI-05", "kelvin.sim.run needs level all; no project-level route")]),
        ("pcb render --studio", "crates/ax/src/cli/pcb_studio.rs", [("K-CLI-02", "hidden"), ("K-CLI-01", "no help branch"), ("K-CLI-03", "not in search")]),
        ("pcb export glb --studio", "crates/ax/src/studio.rs:100-115", [("K-CLI-02", "hidden"), ("K-CLI-01", "help returned as error"), ("K-CLI-03", "not in search")]),
        ("pcb export pcb3d", "crates/ax/src/studio.rs:120-143", [("K-CLI-02", "hidden"), ("K-CLI-01", "help returned as error"), ("K-CLI-03", "not in search")]),
        ("--help / --version", "crates/cli/src/main.rs:44-48, crates/cli/src/help.rs", [("K-CLI-02", "the root list is incomplete"), ("K-CLI-09", "the lib row says parts"), ("K-MCP-01", "mcp row advertises --full-tools")]),
    ]
    for name, source, picks in rows:
        entry(f"CLI.{name}", "cli-kelvin", f"kelvin {name}", f"kelvin {name}", source, picks)


KCLI = ["pcb drc", "pcb import", "pcb render", "pcb upgrade", "pcb export drill", "pcb export dxf", "pcb export gencad", "pcb export gerbers",
        "pcb export hpgl", "pcb export ipc2581", "pcb export ipcd356", "pcb export odb", "pcb export pdf", "pcb export pos", "pcb export ps",
        "pcb export stats", "pcb export svg", "pcb export 3dpdf", "pcb export brep", "pcb export glb", "pcb export ply", "pcb export step",
        "pcb export stl", "pcb export stpz", "pcb export u3d", "pcb export vrml", "pcb export xao", "sch erc", "sch upgrade", "sch export bom",
        "sch export netlist", "sch export python-bom", "sch export dxf", "sch export hpgl", "sch export pdf", "sch export ps", "sch export svg",
        "fp export svg", "fp upgrade", "sym export svg", "sym upgrade", "jobset run", "version"]
MCP_COVERED = {"pcb export gerbers": "deliver/kelvin.fab", "pcb export drill": "deliver/kelvin.fab", "pcb export pos": "deliver/kelvin.fab",
               "sch export bom": "deliver/kelvin.fab", "pcb export glb": "kelvin.export.model", "pcb render": "render {view:'3d'}",
               "pcb drc": "kelvin.drc", "sch erc": "kelvin.erc"}


def kcli_entries():
    for name in KCLI:
        picks = []
        if "hpgl" in name:
            picks.append(("K-CLI-04", "only prints 'no longer supported'"))
        if name not in MCP_COVERED and "hpgl" not in name and name != "version":
            picks.append(("K-CLI-05", "no MCP route; an MCP-only agent cannot run it"))
        if name in ("pcb drc", "sch erc"):
            picks.append(("K-KCLI-REPORT", "--format json exists but the guide shows the text report"))
        picks.append(("K-CLI-03", "search detail has no flags"))
        if name in MCP_COVERED:
            picks.append(("K-OP-EXAMPLE", f"the MCP equivalent ({MCP_COVERED[name]}) should be named in this command's search entry"))
        picks.append(("K-CLI-01", "kicad-tree help works; listed for the shared help test that must cover it"))
        picks.append(("K-CLI-02", "covered by the same help/search listing test"))
        seen, unique = set(), []
        for r, w in picks:
            if r not in seen:
                seen.add(r)
                unique.append((r, w))
        entry(f"KCLI.{name}", "cli-kicad-tree", f"kelvin {name}", f"kelvin {name} (KiCad CLI compatible)", "crates/ax/src/cli/{pcb,sch,misc,export3d}.rs", unique[:3])


JS = ["query", "apply", "attempt", "tryCopper", "checkpoint", "changes", "brief", "inspect", "summary", "find", "connections", "item", "near",
      "documents", "items", "footprints", "footprint", "symbols", "nets", "layers", "properties", "pads", "drc", "drc.local", "rules", "review",
      "lib.create", "lib.resolve", "lib.find", "lib.symbol", "lib.footprint", "lib.pick", "lib.libraries", "measure", "measure.neck",
      "measure.coverage", "erc", "board.opens", "board.outline", "board.setOutline", "board.zonesAt", "board.stitchPlan", "board.pours",
      "panel.plan", "panel.write", "parts.search", "parts.import", "parts.datasheet", "parts.create", "datasheet", "export.fab", "export.ibom",
      "export.model", "export.render3d", "export.layers", "fab", "fab.check", "blender.open", "sim.run", "shape.setPoints", "selection",
      "plugins", "plugin", "commands", "help", "build", "setup"]
JS_EXCLUDED = ["mm", "mil", "toMm", "toMil", "log"]
JS_UNITS = {"pads", "footprints", "footprint", "symbols", "items", "find", "item", "properties", "near", "board.outline", "board.setOutline", "board.zonesAt", "board.stitchPlan", "panel.plan", "panel.write", "measure", "measure.neck", "measure.coverage", "rules", "drc", "drc.local", "erc", "lib.footprint"}
JS_LOOSE = {"summary", "item", "query", "changes", "plugin", "parts.import", "parts.create", "properties", "near", "apply"}
JS_NODOC = {"footprint", "symbols", "nets", "layers"}


def dts_doc(lines, leaf):
    for i, line in enumerate(lines):
        if re.match(r"\s*(?:function|const)\s+" + re.escape(leaf) + r"\b", line) or re.match(r"\s*" + re.escape(leaf) + r"\s*\(", line):
            block, j = [], i - 1
            if j >= 0 and lines[j].strip().endswith("*/"):
                while j >= 0:
                    block.append(lines[j])
                    if lines[j].strip().startswith("/**"):
                        break
                    j -= 1
            return i + 1, " ".join(reversed(block))
    return None, ""


def js_entries(repo, named):
    dts = (repo / "crates/plugins/kelvin.d.ts").read_text(encoding="utf-8").split("\n")
    for name in JS:
        picks = []
        if name in JS_UNITS:
            picks.append(("K-JS-01", "positions without a unit, or a unit that differs from the sibling read"))
        if name in JS_LOOSE:
            picks.append(("K-JS-02", "return type is any/object"))
        if name in JS_NODOC:
            picks.append(("K-JS-03", "no doc comment"))
        if name in ("lib.create", "lib.find", "lib.symbol", "lib.footprint", "lib.pick", "lib.libraries", "lib.resolve", "parts.search", "parts.import", "parts.create"):
            picks.append(("K-CLI-09", "kelvin.lib = local libraries, kelvin.parts and `kelvin lib` = LCSC"))
        if name in ("apply", "query", "commands"):
            picks.append(("K-OP-DTS", "untyped command/query names and args"))
        if name in ("fab.check", "sim.run", "export.fab"):
            picks.append(("K-MCP-07", "instructions route MCP agents to the shell form instead"))
        if name in ("drc", "drc.local", "erc", "review", "inspect"):
            picks.append(("K-AX-02", "a check that did not run (unread) must be impossible to read as clean"))
        if name in ("plugin", "plugins"):
            picks.append(("K-CLI-07", "plugin pass rule"))
        if name == "tryCopper":
            picks.append(("K-OP-DTS", "candidates are {command, args: object}; the three allowed commands' args are untyped"))
        if name in ("checkpoint", "attempt"):
            picks.append(("K-OP-UNDO", "rolling back to a checkpoint or after a failed attempt cannot undo a non-undoable op in between, and nothing marks those ops"))
        if name in ("export.fab", "export.ibom", "export.model", "export.render3d", "export.layers", "fab"):
            picks.append(("K-CLI-05", "kelvin.export lacks STEP/ODB/IPC-2581/schematic PDF; a job route would fill it"))
            picks.append(("K-MCP-09", "file outputs replace existing files of the same name; same rule as render save"))
        if name in ("datasheet", "parts.datasheet", "parts.create"):
            picks.append(("K-JS-06", "kelvin.datasheet reads a PDF, kelvin.parts.datasheet extracts a part spec, and parts.create points to a shell --help"))
        if name == "build":
            picks.append(("K-CLI-09", "build's pick reads local libraries (kelvin.lib.pick), while `kelvin lib` is LCSC"))
        picks.append(("K-JS-04", "kelvin.help returns no parameter list for script calls"))
        line, doc = dts_doc(dts, name.split(".")[-1])
        if not re.search(r"kelvin\.[\w.]+\(", doc):
            picks.append(("K-JS-07", f"kelvin.d.ts:{line} has no example call in its doc comment"))
        decl = dts[line - 1] if line else ""
        optional = re.findall(r"(\w+)\?:", decl)
        if optional and not re.search(r"default", doc, re.I):
            picks.append(("K-JS-09", f"kelvin.d.ts:{line} declares optional {', '.join(optional[:4])} but its comment states no default"))
        if name == "board.setOutline":
            picks.append(("K-JS-08", "radius is declared in the signature but the comment says it is not supported yet"))
        extra = {
            "rules": ("K-OP-UNIT", "rules() reads mm, while its write partner constraints.set takes the _mm names in mm and every other name in nm"),
            "lib.symbol": ("K-JS-10", "pins carry no position or length, so schematic wiring needs another read"),
            "lib.pick": ("K-JS-13", "one choice with a note; no runners-up when the need is ambiguous"),
            "fab.check": ("K-JS-11", "picture: true writes PNGs into <folder>/check inside the package it verifies"),
            "shape.setPoints": ("K-JS-12", "the shape is deleted and re-added, so its id changes on every call"),
            "setup": ("K-MCP-05", "do {setup} takes the same patch as an untyped object"),
        }
        if name in extra:
            picks.append(extra[name])
        if name in ("brief", "find"):
            picks.append(("K-MCP-05", "the do keys that read this result (job, select, from) or the shared find schema lack constraints"))
        if ("kelvin." + name) not in named:
            picks.append(("K-JS-05", "no search-need row names it"))
        seen, unique = set(), []
        for r, w in picks:
            if r not in seen:
                seen.add(r)
                unique.append((r, w))
        entry(f"JS.kelvin.{name}", "script-api", f"kelvin.{name}", "do {code}, execute, plugins", "crates/plugins/src/prelude.js:587-666; crates/plugins/kelvin.d.ts", unique[:3])


def ipc_entries(repo):
    handled = set()
    for path in (repo / "crates/api/src").rglob("*.rs"):
        handled |= set(re.findall(r'"(kiapi\.[a-z_.]+\.[A-Za-z]+)"', path.read_text(encoding="utf-8")))
    declared = set()
    for path in (repo / "crates/api/proto").rglob("*commands.proto"):
        text = path.read_text(encoding="utf-8")
        package = re.search(r"package\s+([\w.]+);", text).group(1)
        declared |= {package + "." + m for m in re.findall(r"^message\s+(\w+)\s*\{", text, re.M)}
    unhandled = sorted(m for m in declared - handled if m.rsplit(".", 1)[1] in ("UpdateBoardStackup", "RefreshEditor"))
    untested = {"KelvinExportSpecctraDsn", "KelvinFillZones", "KelvinImportSpecctraSession", "KelvinMergePrimitives", "KelvinSetItemSettings"}
    shim_backed = {"KelvinMoveItems", "KelvinRotateItems", "KelvinGetArcCenters"}
    kicad_faithful = []
    for message in sorted(handled):
        short = message.rsplit(".", 1)[1]
        if not short.startswith("Kelvin"):
            kicad_faithful.append(message)
            continue
        third = ("K-IPC-07", "no Rust test and no kipy script names it") if short in untested else \
            ("K-IPC-04", "the pcbnew shim calls it; the gaps table should say which pcbnew methods depend on it") if short in shim_backed else \
            ("K-OP-OUTPUT", "it returns engine command or query output whose shape is undocumented")
        entry(f"IPC.{message}", "ipc-api", message, "kelvin api serve FILE (nng socket), or kelvin-app", "crates/api/src/pcb/", [
            ("K-IPC-02", "Kelvin-only message; described only in the proto"), ("K-CLI-11", "served by kelvin api serve, which an agent cannot stop cleanly"), third])
    for message in unhandled:
        picks = [("K-IPC-01", "declared in proto, no handler")]
        picks += [("K-IPC-06", "a stackup update is a write that the save gate should cover")] if "Stackup" in message else [("K-IPC-02", "say what a headless server does with editor-only messages")]
        picks.append(("K-CLI-11", "served by kelvin api serve"))
        entry(f"IPC.{message}", "ipc-api", message, "kelvin api serve FILE", "crates/api/src/server.rs:170-199", picks)
    entry("IPC.transport", "ipc-api", "kelvin api serve (nng request socket, token)", "kelvin api serve FILE [--socket PATH] [--keep-nets]", "crates/ax/src/cli/api.rs, crates/api/src/server.rs", [
        ("K-IPC-06", "SaveDocument over this transport skips the gate"), ("K-CLI-11", "blocks forever, no idle exit"), ("K-IPC-02", "Kelvin extensions and headless behaviour undocumented")])
    entry("PY.pcbnew", "python", "pcbnew compatibility module", "Python action plugins run by the plugin host", "crates/api/python/pcbnew", [
        ("K-IPC-04", "NotImplementedError sites are discovered at run time"), ("K-IPC-02", "the shim calls Kelvin extensions that are documented only in the proto"), ("K-CLI-07", "Python plugins share the plugin test pass rule")])
    entry("PY.worker", "python", "Python plugin worker (worker.py)", "kelvin plugin run/test on a Python plugin, do {plugin}", "crates/plugins/src/worker.py, crates/plugins/src/python.rs", [
        ("K-CLI-07", "same pass rule"), ("K-IPC-04", "the worker exposes the shim's gaps"), ("K-IPC-06", "a Python plugin that saves through the API skips the gate")])
    return len(handled), unhandled, kicad_faithful


def guide_entries():
    rows = [
        ("GUIDE.skill", "SKILL.md (installed)", "crates/ax/src/ax/shell.rs START", [("K-JS-01", "the skill says 'Find and measure use mm. Board commands use integer nm' but never warns that kelvin.pads and kelvin.footprints are nm"), ("K-AX-04", "links kelvin.d.ts that --print does not emit"), ("K-MCP-07", "the skill's table sends simulation to the shell")]),
        ("GUIDE.workflows", "kelvin-workflows.md (installed)", "crates/ax/src/ax/shell.rs RECIPES", [("K-CLI-07", "tells agents to run plugin run when test shows none; exit codes cannot show it"), ("K-KCLI-REPORT", "text DRC/ERC report examples"), ("K-AX-01", "says render and diff write PNG files, not that they replace them")]),
        ("GUIDE.d.ts", "kelvin.d.ts", "crates/plugins/kelvin.d.ts", [("K-JS-01", "unitless positions"), ("K-JS-02", "any/object returns"), ("K-OP-DTS", "untyped apply/query")]),
        ("GUIDE.instructions.v2", "MCP initialize instructions (v2)", "crates/ax/src/do_tool/text.rs", [("K-MCP-07", "routes to shell commands"), ("K-JS-01", "'Board commands use nm, find and measure use mm' omits pads/footprints"), ("K-MCP-05", "schema constraints would let the instructions stay short")]),
        ("GUIDE.instructions.legacy", "MCP initialize instructions (legacy)", "crates/ax/src/codemode.rs:15-30", [("K-MCP-14", "only served by the legacy surface"), ("K-JS-01", "'find, summary and drc take mm; apply and query nm' omits pads"), ("K-OP-DTS", "names ops whose args the agent must guess")]),
        ("GUIDE.attach-brief", "Attached agent brief (BRIEF)", "crates/ax/src/attach.rs:4", [("K-MCP-12", "the brief says the person reviews; the digest does not show what they selected"), ("K-MCP-10", "approval notes missing in v2 tool text"), ("K-MCP-06", "the brief implies one design; open must refuse a path")]),
        ("DISC.search", "search corpus (codemode::docs)", "crates/ax/src/codemode.rs:86-102", [("K-CLI-03", "shell Docs without args"), ("K-OP-EXAMPLE", "642 ops without an example"), ("K-CLI-02", "Kelvin commands not indexed")]),
        ("DISC.help", "kelvin.help / kelvin.commands", "crates/plugins/src/host.rs (help, commands)", [("K-JS-04", "no args for script calls"), ("K-OP-OUTPUT", "no return description"), ("K-OP-EXAMPLE", "guide only for 13 ops")]),
        ("DISC.search-needs", "search needs tables", "crates/engine/src/ax/search_needs*.tsv", [("K-OP-NEED", "516 ops without a row"), ("K-JS-05", "script calls without a row"), ("K-CLI-02", "hidden commands cannot be pinned until indexed")]),
    ]
    for id, name, source, picks in rows:
        entry(id, "guide-discovery", name, "installed by kelvin ax setup, served at MCP initialize, or searched", source, picks)


def op_entries(sig_path):
    sig = json.loads(Path(sig_path).read_text())
    mapping = {s: v[0] for s, v in __import__("catalogue").OP_RECS.items()}
    for row in sig["ops"]:
        entry(f"OP.{row['entry'][3:]}", "engine-op-" + row["family"], row["entry"][3:],
              "do {plan}, kelvin.apply/kelvin.query, edit/query tools, kelvin ax query (reads), --full-tools", row["source"],
              [(mapping[i["rec"]], i["evidence"]) for i in row["improvements"]])
    return sig["signal_totals"]


def named_in_needs(repo):
    named = set()
    for tsv in (repo / "crates/engine/src/ax").glob("*.tsv"):
        named |= set(re.findall(r"kelvin\.[A-Za-z_.]+", tsv.read_text(encoding="utf-8")))
    return {n.rstrip(".") for n in named}


def read(repo, rel):
    path = repo / rel
    return path.read_text(encoding="utf-8") if path.exists() else ""


def function_body(text, signature):
    start = text.find(signature)
    if start < 0:
        return ""
    end = text.find("\n}\n", start)
    return text[start:end]


def probe(repo):
    status = {}
    help_rs = read(repo, "crates/cli/src/help.rs")
    if '["pcb", "place", ..]' in help_rs:
        status["K-CLI-01"] = "addressed in the working tree: crates/cli/src/help.rs (untracked, written during this audit) answers --help for every runner; not built or run here, so a worker only verifies with crates/cli/tests/help.rs and commits"
    if '("sch sim",' in read(repo, "crates/ax/src/cli/mod.rs"):
        status["K-CLI-02"] = "addressed in the working tree: KELVIN_COMMANDS lists the hidden commands and shell_docs indexes them (uncommitted, written during this audit); verify only"
    operation_types = read(repo, "crates/plugins/src/operation_types.rs")
    if "KelvinCommandArgs" in operation_types:
        status["K-OP-DTS"] = "partly addressed in the working tree: crates/plugins/src/operation_types.rs (untracked) generates kelvin-operations.d.ts with argument types for every command and query, installed beside kelvin.d.ts and printed by kelvin plugin api; apply/query keep untyped overloads and results stay untyped"
    if "Results are not typed here" in operation_types:
        status["K-OP-OUTPUT"] = "open: the new kelvin-operations.d.ts says 'Results are not typed here'"
    shell_docs = function_body(read(repo, "crates/ax/src/cli/mod.rs"), "pub fn shell_docs")
    if "args: Vec::new()" in shell_docs:
        status["K-CLI-03"] = "open: shell_docs still builds args: Vec::new()"
    session = read(repo, "crates/cli/src/session.rs")
    if "has_unsaved" not in function_body(session, "fn open(session"):
        status["K-MCP-03"] = "open: full-tools open has no unsaved check"
    if "Level::All" in function_body(session, "fn project(session"):
        status["K-MCP-02"] = "open: project() still requires Level::All"
    shell = read(repo, "crates/ax/src/ax/shell.rs")
    if "unread" not in shell:
        status["K-AX-02"] = "open: shell.rs never reads unread"
    if "DEFAULT_PICTURE" in shell and "exists()" not in function_body(shell, "fn write_picture"):
        status["K-AX-01"] = "open: write_picture overwrites"
    if "--force" not in read(repo, "crates/ax/src/update.rs"):
        status["K-CLI-06"] = "open: update.rs, autoroute.rs and stitch.rs save without a gate"
    if "code: i32::from(!tested.passed)" in read(repo, "crates/ax/src/plugin.rs"):
        status["K-CLI-07"] = "open: test exit code follows the script result only"
    if '"failed"' not in read(repo, "crates/ax/src/parts.rs"):
        status["K-CLI-08"] = "open: --json has no failed list"
    return status


def main():
    repo = Path(sys.argv[1])
    status = probe(repo)
    for rid, r in REC.items():
        r["status"] = status.get(rid, "open (read in source on 2026-12-16; no automatic probe)")
    mcp_entries()
    do_entries()
    ax_entries()
    cli_entries()
    kcli_entries()
    js_entries(repo, named_in_needs(repo))
    ipc_handled, unhandled, kicad_faithful = ipc_entries(repo)
    guide_entries()
    totals = op_entries(HERE / "ops_signals.json")
    problems = []
    for e in E:
        recs = [i["rec"] for i in e["improvements"]]
        if len(recs) != 3 or len(set(recs)) != 3:
            problems.append((e["id"], recs))
        for r in recs:
            if r not in REC:
                problems.append((e["id"], "unknown " + r))
    ids = [e["id"] for e in E]
    dup = {i for i in ids if ids.count(i) > 1}
    if problems or dup:
        raise SystemExit(f"invalid entries: {problems[:20]} dup={sorted(dup)[:10]}")
    for e in E:
        for imp in e["improvements"]:
            r = REC[imp["rec"]]
            imp.update(title=r["title"], value=r["value"], batch=r["batch"], status=r["status"].split(":")[0])
        e["improvements"].sort(key=lambda i: (i["status"].startswith("addressed"), -i["value"]))
        for n, imp in enumerate(e["improvements"], 1):
            imp["rank"] = n
    by_family = {}
    for e in E:
        by_family[e["family"]] = by_family.get(e["family"], 0) + 1
    used = {}
    for e in E:
        for imp in e["improvements"]:
            used[imp["rec"]] = used.get(imp["rec"], 0) + 1
    for rid, r in REC.items():
        r["entries"] = used.get(rid, 0)
    coverage = {"generated": __import__("datetime").datetime.now().isoformat(timespec="minutes"), "js_excluded_helpers": JS_EXCLUDED, "entries": len(E), "by_family": by_family, "recommendations": len(REC), "recommendations_unused": sorted(r for r in REC if r not in used),
                "ipc_messages_handled": ipc_handled, "ipc_requests_declared_unhandled": unhandled,
                "excluded": {"ipc_kicad_messages": {"count": len(kicad_faithful), "reason": "exact ports of KiCad 10.0.8 handlers, covered by the xtask kipy oracle (xtask/src/kipy.rs, xtask/src/api/*); the porting rule forbids per-message behaviour changes, so their improvements sit on the transport entry IPC.transport", "members": kicad_faithful},
                             "script_helpers": {"members": JS_EXCLUDED, "reason": "pure unit conversion and logging; no state, no I/O"}}, "op_signal_totals": totals}
    (HERE / "entries.json").write_text(json.dumps({"entries": E}, indent=1))
    (HERE / "recommendations.json").write_text(json.dumps({"recommendations": list(REC.values())}, indent=1))
    (HERE / "coverage.json").write_text(json.dumps(coverage, indent=1))
    print(json.dumps(coverage, indent=1))


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""Write batches/Bxx-*.md from recommendations.json and entries.json (run after build_entries.py)."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
BATCHES = {
    "B01": ("mcp-surfaces", "MCP surfaces and do keys", "crates/cli/src/{session,surface,mcp}.rs, crates/ax/src/ax/{surface,picture/save}.rs, crates/ax/src/do_tool/{parse,text}.rs",
            "Decide K-MCP-01 (full tools) and K-MCP-14 (legacy) with the orchestrator first: deleting a surface makes K-MCP-02, K-MCP-03 and K-MCP-04 moot. The rest is independent."),
    "B02": ("shell-ax", "kelvin ax shell", "crates/ax/src/ax/shell.rs, crates/cli/tests/help.rs", "Independent of other batches."),
    "B03": ("cli-runners", "Kelvin CLI runners and the KiCad CLI tree", "crates/ax/src/{exporters,update,plugin,parts,plot,studio,preview}.rs, crates/ax/src/cli/{mod,api}.rs, crates/cli/src/{main,help}.rs",
            "K-CLI-01 and K-CLI-02 already exist in the working tree (crates/cli/src/help.rs, KELVIN_COMMANDS): verify and commit, do not rewrite. K-CLI-05 is the largest item; give it its own worker."),
    "B04": ("script-api", "Script API (kelvin.d.ts, prelude.js, host)", "crates/plugins/kelvin.d.ts, crates/plugins/src/{prelude.js,reads.rs,host.rs,reference.rs,export/fab_check.rs}",
            "K-JS-01 first (units). Coordinate with whoever owns the new crates/plugins/src/operation_types.rs."),
    "B05": ("op-schema", "Engine operation schemas: enums, units, JSON shapes, undo", "the def files listed per operation below; crates/engine/src/core/args.rs",
            "Text and ArgDef changes only; each change must keep the KiCad port behaviour. Run op_signals.py before and after."),
    "B06": ("op-wording", "Engine operation wording: omitted arguments, dialog words", "the def files listed per operation below",
            "Text-only; any worker, any order."),
    "B07": ("op-discovery", "Discovery for every operation: examples, return shapes, search needs, typed calls", "crates/engine/src/ax/{reference.rs,search_needs_dev.tsv}, crates/plugins/src/operation_types.rs",
            "K-OP-DTS is partly done in the working tree (operation_types.rs). Generate, do not hand-write, for the 642 operations."),
    "B08": ("ipc-python", "KiCad IPC API and Python", "crates/api/{proto,src,python}, crates/ax/src/cli/api.rs",
            "K-IPC-01 needs KiCad 10.0.8 source on the PC (D:/kelvin/ref/kicad)."),
}
RULES = """## Rules for the worker

- Read AGENTS.md first. Porting rules: a change may not alter any file Kelvin writes or any number or order in a KiCad-compatible output. Kelvin-only commands (pcb update, plugin, lib, ax, mcp) are not under that rule.
- Tests: add one only if it pins a bug, checks logic no gate reaches, or guards a contract (MCP/CLI/plugin API, the user's files). Break the behaviour once and watch it fail before committing.
- Builds go to the PC seats per AGENTS.md (CARGO_TARGET_DIR per lane, stock library paths set, disk floor). Merge condition: cargo check --workspace --all-targets.
- The working tree was being edited while this audit ran. Before changing a file, re-read the cited lines; if the problem is gone, record that and move on.
- Report each recommendation as fixed, already fixed, or skipped with the reason, and rerun `python3 -I docs/audit/2026-12-16/opus/build_entries.py .` so status probes update.
"""


def main():
    recs = json.loads((HERE / "recommendations.json").read_text())["recommendations"]
    entries = json.loads((HERE / "entries.json").read_text())["entries"]
    out = HERE / "batches"
    out.mkdir(exist_ok=True)
    index = []
    for bid, (slug, title, files, note) in BATCHES.items():
        mine = sorted([r for r in recs if r["batch"] == bid], key=lambda r: (-r["value"], r["id"]))
        if not mine:
            continue
        lines = [f"# {bid}: {title}", "", f"Files: {files}", "", note, "", RULES, "## Recommendations, highest value first", ""]
        for r in mine:
            users = [e for e in entries if any(i["rec"] == r["id"] for i in e["improvements"])]
            lines += [f"### {r['id']} (value {r['value']}, {len(users)} entries): {r['title']}", "",
                      f"Status: {r['status']}", "", f"Problem. {r['problem']}", "", "Evidence:"]
            lines += [f"- {ev}" for ev in r["evidence"]]
            lines += ["", f"Fix. {r['fix']}", "", f"Verify. {r['verify']}", "", f"Risk. {r['risk']}", ""]
            if r["id"].startswith("K-OP-") and r["id"] not in ("K-OP-EXAMPLE", "K-OP-OUTPUT", "K-OP-NEED", "K-OP-DTS", "K-OP-FULLROW"):
                lines += ["Operations (entry, source, evidence):", ""]
                for e in users:
                    why = next(i["why_here"] for i in e["improvements"] if i["rec"] == r["id"])
                    lines.append(f"- `{e['name']}` {e['source']}: {why}")
                lines.append("")
            elif len(users) <= 60:
                lines += ["Entries: " + ", ".join(f"`{e['id']}`" for e in users), ""]
            else:
                lines += [f"Entries: {len(users)}; list with `jq '.entries[] | select(.improvements[].rec == \"{r['id']}\") | .id' entries.json`.", ""]
        path = out / f"{bid}-{slug}.md"
        path.write_text("\n".join(lines))
        index.append((bid, title, len(mine), max(r["value"] for r in mine), path.name))
    (out / "INDEX.md").write_text("# Batches\n\n| Batch | Scope | Recommendations | Top value | File |\n| --- | --- | --- | --- | --- |\n" +
                                  "\n".join(f"| {b} | {t} | {n} | {v} | [{f}]({f}) |" for b, t, n, v, f in index) + "\n")
    print("\n".join(f"{b} {n} {f}" for b, _, n, _, f in index))


if __name__ == "__main__":
    main()

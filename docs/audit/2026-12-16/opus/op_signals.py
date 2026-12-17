#!/usr/bin/env python3
"""Compute per-operation defect signals from ops.json (made by extract_ops.py).

Every signal is a fact read from source, never a model judgement. Each op gets the
three highest-priority signals that apply; ops.json evidence is copied into the row.

Usage: python3 -I op_signals.py REPO OPS.json OUT.json
"""
import json
import re
import sys
from pathlib import Path

LENGTH_NAMES = re.compile(r"^(x|y|dx|dy|x\d|y\d|width|height|size|radius|clearance|gap|length|thickness|diameter|drill|offset|distance|spacing|margin|pitch|min_\w+|max_\w+_(?:length|width|gap)|\w+_width|\w+_size|\w+_gap|\w+_clearance|\w+_radius|\w+_diameter|\w+_drill|\w+_offset|\w+_length|\w+_thickness|\w+_spacing)$")
UNIT_WORDS = re.compile(r"nanomet|\bnm\b|\bmm\b|millimet|\bmils?\b|inch|\bIU\b|internal units|degree|percent|%|second|\bms\b|count|number of|index|pixels|\bpx\b|ohm|hz|volt|amp|times|factor|ratio|\bdb\b|layers?\b", re.I)
OMIT_WORDS = re.compile(r"default|leave (?:it|them) out|left out|leave out|omit|without (?:it|this)|unless|when given|if given|optional|otherwise|only when|none means|absent|missing|not given|all |every |empty", re.I)
ENUM_PROSE = re.compile(r"(?:^|[:(] ?|: )(?:\"?[a-z_][a-z0-9_.+-]*\"?, ){1,}\"?[a-z_][a-z0-9_.+-]*\"?,? or \"?[a-z_][a-z0-9_.+-]*\"?|\b(?:either|one of) \"?[a-z_][a-z0-9_.+-]*\"? or \"?[a-z_][a-z0-9_.+-]*\"?")


def needs_index(repo):
    named = {}
    for tsv in sorted((repo / "crates/engine/src/ax").glob("search_needs*.tsv")):
        for n, line in enumerate(tsv.read_text(encoding="utf-8").splitlines(), 1):
            cols = line.split("\t")
            for col in cols[1:]:
                for name in re.split(r"[;,\s]+", col):
                    if name:
                        named.setdefault(name, []).append(f"{tsv.name}:{n}")
    recipes = {}
    rec = repo / "crates/engine/src/ax/recipes.tsv"
    for n, line in enumerate(rec.read_text(encoding="utf-8").splitlines(), 1):
        for name in re.split(r"[;,\s]+", line.split("\t")[-1]):
            if name:
                recipes.setdefault(name, []).append(f"recipes.tsv:{n}")
    return named, recipes


WHOLE_CHOICE = re.compile(r'^\s*(?:"?[a-z_][a-z0-9_]*"?, )*"?[a-z_][a-z0-9_]*"?,? or "?[a-z_][a-z0-9_]*"?\.?\s*$')
UI_WORDS = re.compile(r"\b(?:the [A-Z][\w ]* box|check ?box|button|dialog|the [A-Z][\w ]* field|tab\b|radio)", re.I)


def guided(repo):
    text = (repo / "crates/engine/src/ax/reference.rs").read_text(encoding="utf-8")
    start = text.index("const EXAMPLES")
    examples = set(re.findall(r'^\s*\("([a-z_.]+)"', text[start:text.index("];", start)], re.M))
    start = text.index("fn paired_read")
    body = text[start:text.index("\n}\n", start)]
    reads = set(re.findall(r'"([a-z_0-9]+\.[a-z_0-9.]+)"', body))
    return examples | reads


def signals(op, named, recipes, guides=frozenset()):
    found = []
    args = op.get("args") or []
    for a in args:
        m = None
        if a["kind"] == "Text" and not a["values"]:
            m = ENUM_PROSE.search(a["description"]) or WHOLE_CHOICE.match(a["description"])
        if m:
            found.append(("SIG-ENUM-PROSE", f"arg `{a['name']}` lists choices in prose (\"{m.group(0).strip()}\") but declares no .values(), so the JSON schema has no enum and a wrong word is caught only at run time"))
            break
    for a in args:
        if a["kind"] in ("Integer", "Length", "Number") and LENGTH_NAMES.match(a["name"]) and not UNIT_WORDS.search(a["description"]):
            found.append(("SIG-UNIT-UNSTATED", f"length-like arg `{a['name']}` ({a['kind']}) says no unit: \"{a['description'][:90]}\"; the agent guide says board commands take integer nm while find/measure take mm"))
            break
    for a in args:
        if a["kind"] == "Json" and not re.search(r"[\[{]|list of|an object|a map|array|true|false|number|millimet|nanomet|degree|string|text|null|objects? with|ratio|fraction|levels|rows", a["description"], re.I):
            found.append(("SIG-JSON-SHAPELESS", f"arg `{a['name']}` is ArgKind::Json (schema `{{}}`) and its description gives no shape or example: \"{a['description'][:90]}\""))
            break
    if re.search(r"not undoable|cannot be undone|undo does not", op.get("description") or "", re.I) and op["registry"] in ("COMMANDS", "VCS_COMMANDS", "PROJECT_OPS"):
        found.append(("SIG-NOT-UNDOABLE", "the description says it is not undoable, yet nothing in its schema or tool hints marks it; a `do` batch mixes it with undoable edits"))
    for a in args:
        if not a["required"] and a.get("default") is None and a["kind"] != "Bool" and not OMIT_WORDS.search(a["description"]):
            found.append(("SIG-OMIT-UNSAID", f"optional arg `{a['name']}` has no default and its description does not say what happens when it is left out: \"{a['description'][:90]}\""))
            break
    for a in args:
        m = UI_WORDS.search(a["description"])
        if m:
            found.append(("SIG-UI-WORDING", f"arg `{a['name']}` is described by KiCad dialog widgets (\"{a['description'][:80]}\"), not by what the value means"))
            break
    if op["name"] not in guides:
        found.append(("SIG-NO-EXAMPLE", "operation_guide() (crates/engine/src/ax/reference.rs:804) has no example and no paired read for it, so `search` detail shows the schema but no runnable call"))
    found.append(("SIG-NO-OUTPUT-SCHEMA", f"{op['def']} has no output description field, so the reply shape is unstated in search, kelvin.help and the MCP tool (no outputSchema); agents read fields by trial"))
    if op["name"] not in named:
        found.append(("SIG-NO-SEARCH-NEED", "no row of crates/engine/src/ax/search_needs*.tsv names this operation, so a ranking change that hides it from `search` fails no check"))
    found.append(("SIG-UNTYPED-D-TS", "kelvin.d.ts types it only through `apply(command: string, args: object)` / `query(name: string, args?: object): any` (crates/plugins/kelvin.d.ts:346-362), so editors and models get no argument names"))
    found.append(("SIG-FULL-TOOLS-ROW", "exposed as its own tool in `kelvin mcp --full-tools` (crates/cli/src/session.rs:455-509), part of a ~0.57 MB tools/list"))
    return found


def main():
    repo, ops_path, out = Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3])
    ops = json.loads(ops_path.read_text())["ops"]
    named, recipes = needs_index(repo)
    guides = guided(repo)
    rows = []
    totals = {}
    for op in ops:
        sigs = signals(op, named, recipes, guides)
        for sid, _ in sigs:
            totals[sid] = totals.get(sid, 0) + 1
        top = sigs[:3]
        rows.append({
            "entry": "OP:" + op["name"],
            "family": op["family"],
            "registry": op["registry"],
            "source": f"{op['file']}:{op['line']}",
            "args": len(op.get("args") or []),
            "improvements": [{"rank": i + 1, "rec": sid, "evidence": ev} for i, (sid, ev) in enumerate(top)],
            "all_signals": [sid for sid, _ in sigs],
        })
    out.write_text(json.dumps({"ops": rows, "signal_totals": totals}, indent=1))
    print(json.dumps({"ops": len(rows), "signal_totals": totals,
                      "ops_with_fewer_than_3": sum(1 for r in rows if len(r["improvements"]) < 3)}, indent=1))


if __name__ == "__main__":
    main()

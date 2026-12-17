#!/usr/bin/env python3
"""Read-only extractor for Kelvin's engine operation registries.

Parses crates/engine/src for CommandDef, QueryDef, ProjectOpDef, StepDef and
VcsCommandDef literals, resolves the static registries (COMMANDS, QUERIES,
VCS_QUERIES, VCS_COMMANDS, PROJECT_OPS, ROUTE_STEPS) and writes ops.json.

Usage: python3 -I extract_ops.py REPO OUT.json
"""
import json
import re
import sys
from pathlib import Path

DEF_KINDS = ("CommandDef", "QueryDef", "ProjectOpDef", "StepDef", "VcsCommandDef")
REGISTRIES = {
    "COMMANDS": ("core/commands.rs", "command"),
    "QUERIES": ("core/queries.rs", "query"),
    "VCS_QUERIES": ("core/vcs.rs", "vcs_query"),
    "VCS_COMMANDS": ("core/vcs.rs", "vcs_command"),
    "PROJECT_OPS": ("core/project.rs", "project_op"),
    "ROUTE_STEPS": ("core/route_steps.rs", "route_step"),
}


def strip_comments(text):
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i:j + 1])
            i = j + 1
        elif text.startswith("//", i):
            j = text.find("\n", i)
            i = n if j < 0 else j
        elif c == "'" and i + 2 < n and (text[i + 2] == "'" or text[i + 1] == "\\"):
            j = text.find("'", i + 2 if text[i + 1] == "\\" else i + 1)
            out.append(text[i:j + 1])
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


def match_brace(text, start, open_ch="{", close_ch="}"):
    depth, i, n = 0, start, len(text)
    while i < n:
        c = text[i]
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            continue
        if c == open_ch:
            depth += 1
        elif c == close_ch:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return -1


def rust_string(lit):
    body = lit[1:-1]
    body = re.sub(r"\\\n\s*", "", body)
    body = body.replace('\\"', '"').replace("\\n", "\n").replace("\\\\", "\\")
    return body


STR = r'"(?:[^"\\]|\\[\s\S])*"'


def field(block, name):
    m = re.search(r"\b" + name + r"\s*:\s*(" + STR + r"|[A-Za-z_:][A-Za-z_0-9:]*)", block)
    if not m:
        return None
    value = m.group(1)
    return rust_string(value) if value.startswith('"') else {"const": value}


def top_field_span(block, name):
    m = re.search(r"\b" + name + r"\s*:\s*", block)
    if not m:
        return None
    i = m.end()
    if block.startswith("&[", i):
        end = match_brace(block, i + 1, "[", "]")
        return block[i:end + 1]
    end = i
    while end < len(block) and block[end] not in ",\n}":
        end += 1
    return block[i:end].strip()


def parse_argdefs(span, consts):
    args = []
    if span is None:
        return args, None
    if span.startswith("&") and not span.startswith("&["):
        span = span[1:]
    if span.startswith("dialog_args!["):
        span = "&[" + span[len("dialog_args!["):]
    if not span.startswith("&["):
        name = span.split("::")[-1]
        if name in consts["argarrays"]:
            return consts["argarrays"][name], None
        return [], span
    for m in re.finditer(r"ArgDef::new\(\s*(" + STR + r")\s*,\s*ArgKind::(\w+)\s*,\s*(" + STR + r")\s*\)((?:\s*\.\w+\([^()]*(?:\([^()]*\))?[^()]*\))*)", span):
        mods = m.group(4)
        args.append({
            "name": rust_string(m.group(1)),
            "kind": m.group(2),
            "description": rust_string(m.group(3)),
            "required": ".required()" in mods,
            "default": (re.search(r"\.default\((" + STR + r")\)", mods) or [None, None])[1] and rust_string(re.search(r"\.default\((" + STR + r")\)", mods).group(1)),
            "values": bool(re.search(r"\.values\(", mods)),
            "file": bool(re.search(r"\.file\(", mods)),
        })
    for m in re.finditer(r"(?<![\w:])((?:[a-z_]+::)*[A-Z][A-Z_0-9]+)(?=\s*[,\]])", span):
        name = m.group(1).split("::")[-1]
        if name in consts["args"]:
            args.append(consts["args"][name])
    return args, None


def main():
    repo = Path(sys.argv[1])
    out = Path(sys.argv[2])
    src = repo / "crates/engine/src"
    files = {p: strip_comments(p.read_text(encoding="utf-8")) for p in src.rglob("*.rs") if "/tests" not in str(p) and not p.name.endswith("_tests.rs") and p.name != "tests.rs"}
    consts = {"args": {}, "argarrays": {}, "strings": {}}
    for path, text in files.items():
        for m in re.finditer(r"const\s+([A-Z][A-Z_0-9]*)\s*:\s*&str\s*=\s*(" + STR + r")", text):
            consts["strings"][m.group(1)] = rust_string(m.group(2))
        for m in re.finditer(r"const\s+([A-Z][A-Z_0-9]*)\s*:\s*ArgDef\s*=\s*", text):
            stmt = text[m.end():text.find(";", m.end())]
            parsed, _ = parse_argdefs("&[" + stmt + "]", consts)
            if parsed:
                consts["args"][m.group(1)] = parsed[0]
    for path, text in files.items():
        for m in re.finditer(r"(?:const|static)\s+([A-Z][A-Z_0-9]*)\s*:\s*&?(?:'static\s+)?\[ArgDef(?:;\s*\w+)?\]\s*=\s*&?\[", text):
            start = m.end() - 1
            end = match_brace(text, start, "[", "]")
            parsed, _ = parse_argdefs("&" + text[start:end + 1], consts)
            consts["argarrays"][m.group(1)] = parsed
    defs = []
    by_const = {}
    for path, text in files.items():
        rel = str(path.relative_to(repo))
        for m in re.finditer(r"\b(" + "|".join(DEF_KINDS) + r")\s*\{", text):
            kind = m.group(1)
            pre = text[max(0, m.start() - 160):m.start()]
            if re.search(r"(pub\s+)?struct\s+$", pre):
                continue
            cm = re.search(r"(?:const|static)\s+([A-Z][A-Z_0-9]*)\s*:\s*\w+\s*=\s*$", pre)
            start = m.end() - 1
            end = match_brace(text, start)
            block = text[start:end + 1]
            if not re.search(r"\bname\s*:", block):
                continue
            name = field(block, "name")
            if isinstance(name, dict):
                name = consts["strings"].get(name["const"].split("::")[-1], name["const"])
            args, unresolved = parse_argdefs(top_field_span(block, "args"), consts)
            effects = top_field_span(block, "effects") or ""
            actions = top_field_span(block, "kicad_actions") or ""
            scope = top_field_span(block, "scope")
            run = top_field_span(block, "run")
            line = text[:m.start()].count("\n") + 1
            entry = {
                "name": name,
                "def": kind,
                "title": field(block, "title"),
                "description": field(block, "description"),
                "args": args,
                "unresolved_args": unresolved,
                "effects": re.findall(r"Effect::(\w+)", effects),
                "kicad_actions": re.findall(STR, actions) and [rust_string(a) for a in re.findall(STR, actions)],
                "scope": scope,
                "run": run,
                "file": rel,
                "line": line,
                "const": cm.group(1) if cm else None,
                "start": m.start(),
            }
            defs.append(entry)
            if cm:
                by_const.setdefault(cm.group(1), []).append(entry)
    for path, text in files.items():
        for m in re.finditer(r"\b([A-Z][A-Z_0-9]*)\s+as\s+([A-Z][A-Z_0-9]*)", text):
            if m.group(1) in by_const and m.group(2) not in by_const:
                by_const[m.group(2)] = by_const[m.group(1)]
    registries = {}
    for reg, (fname, family) in REGISTRIES.items():
        path = src / fname
        text = files[path]
        m = re.search(r"static\s+" + reg + r"\s*:\s*&\[\w+\]\s*=\s*&\[", text)
        start = m.end() - 1
        end = match_brace(text, start, "[", "]")
        body_start, body = start, text[start:end + 1]
        members = []
        inline = [d for d in defs if d["file"] == str(path.relative_to(repo)) and body_start <= d["start"] <= end]
        for d in inline:
            members.append(d)
        depth, i = 0, 1
        tokens = []
        while i < len(body) - 1:
            c = body[i]
            if c in "{[(":
                depth += 1
            elif c in "}])":
                depth -= 1
            elif depth == 0:
                mm = re.match(r"\s*((?:[a-z_]+::)*[A-Z][A-Z_0-9]+)\s*,?", body[i:])
                if mm and (i == 1 or body[i - 1] in ",\n \t"):
                    tokens.append(mm.group(1))
                    i += mm.end()
                    continue
            i += 1
        for tok in tokens:
            name = tok.split("::")[-1]
            cands = by_const.get(name, [])
            if len(cands) == 1:
                members.append(cands[0])
            elif cands:
                hint = tok.split("::")[-2] if "::" in tok else None
                pick = [c for c in cands if hint and hint in c["file"]] or cands
                members.append(pick[0])
            else:
                members.append({"name": None, "unresolved_const": tok})
        for d in members:
            d.setdefault("registry", reg)
            d["family"] = family
        registries[reg] = members
    ops = []
    for reg, members in registries.items():
        for d in members:
            d = dict(d)
            d.pop("start", None)
            ops.append(d)
    unregistered = [
        {k: v for k, v in d.items() if k != "start"} for d in defs
        if not any(d is m for ms in registries.values() for m in ms)
    ]
    out.write_text(json.dumps({"ops": ops, "unregistered": unregistered}, indent=1))
    counts = {reg: len(ms) for reg, ms in registries.items()}
    print(json.dumps({"counts": counts, "total": sum(counts.values()), "unregistered_defs": len(unregistered),
                      "unresolved": [d for d in ops if d.get("unresolved_const")]}, indent=1))


if __name__ == "__main__":
    main()

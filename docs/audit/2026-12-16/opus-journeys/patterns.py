"""Classify each Kelvin call of a ledger (ledger.py output) by workflow phase and count repeated-decision patterns.

python3 -I patterns.py LEDGER_JSON > patterns.json

Heuristics are regexes over the script text and reply; they can misclassify a few calls.
A response is the unit of cost: calls issued in one response share one context read.
"""
import collections
import json
import re
import sys

PHASES = [
    ("export", r"kelvin\.(fab|export)\b|deliver|job\.run|fab\.check"),
    ("route", r"board\.autoroute|board\.route\b|tryCopper|board\.fanout|continue_id|stitch"),
    ("silk", r"tidy_silkscreen|tryLabels|silk|F\.SilkS|B\.SilkS|Reference.*(position|at)|board\.patch_fields"),
    ("zone", r"add_zone|zone\.fill|edit_zone|\bpour"),
    ("build", r"kelvin\.build|place_footprint|lib\.(resolve|pick|find|symbol|footprint)|lib\.create"),
    ("schematic", r"wire\.add|label\.add|symbol\.place|schematic\.|update_from_schematic|field\.set"),
    ("setup", r"kelvin\.setup|constraints\.set|net_classes|board_stackup|predefined_sizes"),
    ("check", r"kelvin\.(drc|erc|inspect|review)\b|drc\.local|board\.opens"),
    ("read", r"kelvin\.(find|summary|connections|footprints|pads|nets|query|properties|rules|measure)\b"),
]


def phase(row):
    if row["tool"] != "do":
        return row["tool"]
    a = row["input"]
    if a.get("undo"):
        return "undo"
    if a.get("job") and not a.get("code"):
        return "job"
    text = json.dumps(a)
    for name, pattern in PHASES:
        if re.search(pattern, text):
            return name
    return "other"


def main():
    every = json.load(open(sys.argv[1]))
    out = collections.defaultdict(collections.Counter)
    for session, rows in every.items():
        if "kicad-skill" in session:
            continue
        family = "route" if "route-" in session else "review" if "review-" in session else "design"
        responses = {}
        for row in rows:
            responses.setdefault(row["response"], []).append(row)
        out[family]["sessions"] += 1
        out[family]["responses"] += rows[0]["responses"] if rows else 0
        for i, row in enumerate(rows):
            p = phase(row)
            out[family]["calls:" + p] += 1
            out[family]["cache_read_weight:" + p] += row["cache_read"] // max(1, len(responses[row["response"]]))
            code = row["input"].get("code", "") if row["tool"] == "do" else ""
            if row["tool"] == "do" and code:
                if re.search(r"zone\.fill", code):
                    out[family]["boilerplate:zone.fill in script"] += 1
                if re.search(r"JSON\.stringify", code):
                    out[family]["boilerplate:JSON.stringify in script"] += 1
                if re.search(r"kelvin\.drc\(\)", code):
                    out[family]["repeat:full kelvin.drc() in script"] += 1
                if re.search(r"for\s*\(.*(opt|preset|cand|try)", code) and "autoroute" in code:
                    out[family]["model loop over router options"] += 1
                if re.search(r"(new Set|Map|graph|adj|union|find\(|visited|queue)", code) and re.search(r"kind:\s*'(track|via|pad)'|kind:\s*\"(track|via|pad)\"", code) and len(code) > 600:
                    out[family]["model-written geometry/connectivity logic (>600 B)"] += 1
                if re.search(r"Math\.(hypot|atan2|sqrt)", code):
                    out[family]["model-written geometry math"] += 1
            if row["tool"] == "do" and "autoroute" in json.dumps(row["input"]) and i + 1 < len(rows):
                after = rows[i + 1]
                if after["tool"] == "do" and after["input"].get("undo"):
                    out[family]["route attempt then undo"] += 1
            if row["tool"] == "Bash":
                cmd = row["input"].get("command", "")
                kind = "kicad file read" if re.search(r"\.kicad_(mod|pcb|sch|sym)|\.gbr|\.drl|\.gbo|\.gto|\.pos|\.csv", cmd) else "kelvin cli" if re.search(r"\bkelvin\b", cmd) else "skill/d.ts read" if re.search(r"\.d\.ts|SKILL|workflows", cmd) else "other"
                out[family]["bash:" + kind] += 1
            if row["tool"] == "render":
                a = row["input"]
                prev = rows[i - 1] if i else None
                out[family]["render:size>=1000"] += int((a.get("size") or 800) >= 1000)
                out[family]["render:schematic"] += int(a.get("view") == "schematic")
                if prev and prev["tool"] == "do" and prev["response"] < row["response"]:
                    out[family]["render:next response after do"] += 1
                if prev and prev["tool"] == "render" and prev["response"] == row["response"]:
                    out[family]["render:same response as another render"] += 1
            if row["error"]:
                out[family]["errors"] += 1
    print(json.dumps({k: dict(sorted(v.items())) for k, v in out.items()}, indent=1))


if __name__ == "__main__":
    main()

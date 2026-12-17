"""Check ranked audit rows against the independently collected access.py inventory."""

import argparse
import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def read(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def table(name):
    with (ROOT / "members" / name).open(encoding="utf-8") as source:
        yield from csv.DictReader(source, delimiter="\t", quoting=csv.QUOTE_NONE)


def require(condition, detail):
    if not condition:
        raise ValueError(detail)


def check_python(definitions, inherited):
    source = ROOT.parents[2] / "crates/ax/src/ax/ipc_docs/pcbnew_index.tsv"
    indexed = set()
    lineage = {}
    methods = {}
    for line in source.read_text(encoding="utf-8").splitlines():
        kind, owner, member, *_ = line.split("\t")
        if kind == "C":
            indexed.add(owner)
            lineage[owner] = member.split(",")
        elif kind == "F":
            indexed.add("pcbnew." + owner)
        else:
            require(kind == "M", line)
            indexed.add(f"{owner}.{member}")
            methods.setdefault(owner, set()).add(member)
    require(indexed == definitions.keys(), f"Index drift: {sorted(indexed ^ definitions.keys())}")
    expected = {}
    for name, ancestors in lineage.items():
        for owner in ancestors:
            for member in methods.get(owner, ()):
                key = f"{name}.{member}"
                if key not in definitions:
                    expected.setdefault(key, f"{owner}.{member}")
    require(expected == inherited, f"Wrong method owners: {sorted(expected.items() ^ inherited.items())[:10]}")


def check(live):
    recommendations = set()
    entries = {}
    for group in ("opus", "supplement", "members"):
        rows = read(f"{group}/recommendations.json")
        for item in rows if group == "members" else rows["recommendations"]:
            require(item["id"] not in recommendations, item["id"])
            recommendations.add(item["id"])
        for row in read("members/named.json") if group == "members" else read(f"{group}/entries.json")["entries"]:
            key = row["id"]
            if group == "members":
                key = ("JS." if key.startswith("kelvin.") else "OP.") + key
            require(key not in entries, f"Duplicate entry {key}")
            require([r["rank"] for r in row["improvements"]] == [1, 2, 3], f"Missing rank for {key}")
            entries[key] = [r["rec"] for r in row["improvements"]]

    definitions = {}
    for row in table("definitions.tsv"):
        key = row["id"]
        require(key not in definitions and None not in row, f"Duplicate or malformed Python entry {key}")
        definitions[key] = [(row[rank] or "").split("|")[0] for rank in ("first", "second", "third")]
    for collection in entries, definitions:
        for key, refs in collection.items():
            require(len(set(refs)) == 3 and set(refs) <= recommendations, f"Bad recommendations for {key}: {refs}")
    inherited = {}
    for row in table("inherited.tsv"):
        key = row["lookup"]
        require(key not in definitions and key not in inherited and row["resolves_to"] in definitions, key)
        inherited[key] = row["resolves_to"]
    check_python(definitions, inherited)

    expected = {"OP." + name for name, _ in live["ops"].values()}
    for namespace, names in [("JS.", live["methods"]), ("IPC.", live["ipc"])]:
        expected.update(namespace + name for name in names)
    for mode, prefix in [("default", "MCP.v2.local."), ("legacy", "MCP.legacy.local."), ("full", "MCP.full.")]:
        for tool in live["tools"][mode]:
            if mode != "full" or tool not in live["ops"]:
                expected.add(prefix + tool)
    for command in live["cli"]:
        path = command.removeprefix("kelvin ")
        if path == "ax":
            expected.add("AX.(root)")
        elif path == "ax setup":
            expected.update(["AX.setup --print", "AX.setup --install"])
        elif path.startswith("ax "):
            expected.add("AX." + path[3:])
        else:
            require(any(prefix + path in entries for prefix in ("CLI.", "CLI.group.", "KCLI.")), command)
    missing = expected - entries.keys()
    require(not missing, f"Unreviewed access points: {sorted(missing)}")
    print(f"{len(entries)} entry points, {len(recommendations)} recommendations, {len(definitions)} Python rows, {len(inherited)} inherited lookups")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inventory", type=Path)
    check(json.loads(parser.parse_args().inventory.read_text(encoding="utf-8")))

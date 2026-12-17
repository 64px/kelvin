"""Compare a frozen request per engine operation against two local MCP servers."""
import argparse
import collections
import hashlib
import json
import os
from pathlib import Path
import tempfile

from script_search import Session, search


def requests(registry):
    groups = {name: group for name, group in registry["ops"].values()}
    rows = {}
    for path in sorted(Path(__file__).with_name("needs").glob("*.tsv")):
        for line in path.read_text(encoding="utf-8").splitlines():
            name, query = line.split("\t")
            if name in rows or not query.strip() or ("." in name and name in query.split()):
                raise ValueError(line)
            rows[name] = query
    if set(groups) != set(rows):
        raise ValueError(sorted(set(groups) ^ set(rows)))
    return [{"operation": name, "group": groups[name], "request": rows[name]} for name in sorted(rows)]


def measure(executable, rows, arm):
    with tempfile.TemporaryDirectory() as tmp, Session(Path(tmp), graded=True, executable=executable) as session:
        for row in rows:
            top = search(session, row["request"], 5)[:5]
            wanted = row["operation"]
            row[arm] = dict(rank=top.index(wanted) + 1 if wanted in top else None, top=top)
    for group in ["all", *sorted(set(row["group"] for row in rows))]:
        counts = collections.Counter(row[arm]["rank"] for row in rows if group in ("all", row["group"]))
        print(arm, group, sum(counts.values()), *(sum(counts[n] for n in range(1, k + 1)) for k in (1, 3, 5)), flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for arg in ["baseline", "candidate", "registry", "results"]:
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    rows = requests(json.loads(args.registry.read_text(encoding="utf-8")))
    digest = hashlib.sha256(json.dumps(rows, sort_keys=True).encode()).hexdigest()
    print("sha256", digest, "arm group total top1 top3 top5", flush=True)
    os.environ["KELVIN_OFFLINE"] = "1"
    os.environ.pop("KELVIN_MCP_TOOLS", None)
    for arm in ("baseline", "candidate"):
        measure(getattr(args, arm).resolve(strict=True), rows, arm)
    args.results.write_text(json.dumps(dict(sha256=digest, rows=rows), indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

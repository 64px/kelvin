"""Score exact first-page matches on the frozen paraphrases, without reading per-query misses."""

import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
from operation_search import measure

DIGEST = "4906e706c88ed7572c2021fbdd0c78cd9df53ec6045b8196f68e40501136e27e"
COUNTS = dict(command=443, query=158, project=22, route=22, git_write=22, git_read=10, script=74)


def read(path):
    if hashlib.sha256(path.read_bytes()).hexdigest() != DIGEST:
        raise ValueError("The request list changed")
    rows = []
    for line in path.read_text(encoding="utf-8").splitlines():
        name, group, query = line.split("\t")
        if not query.strip() or ("." in name and name.lower() in query.lower()):
            raise ValueError("Missing request or exposed answer")
        rows.append(dict(operation=name, group=group, request=query))
    assert len({r["operation"] for r in rows}) == len({" ".join(r["request"].lower().split()) for r in rows}) == 751
    assert Counter(r["group"] for r in rows) == COUNTS
    return rows


def compare(rows, k):
    a = [0 < (r["baseline"]["rank"] or 0) <= k for r in rows]
    b = [0 < (r["candidate"]["rank"] or 0) <= k for r in rows]
    return dict(baseline=sum(a), candidate=sum(b), gained=sum(y and not x for x, y in zip(a, b)),
                lost=sum(x and not y for x, y in zip(a, b)))


def summarize(rows):
    result = {}
    groups = {"engine": set(COUNTS) - {"script"}, "all": set(COUNTS)}
    groups.update({key: {key} for key in COUNTS})
    for group, accepted in groups.items():
        cases = [row for row in rows if row["group"] in accepted]
        result[group] = dict(n=len(cases), **{f"top{k}": compare(cases, k) for k in (1, 3, 5)})
    commands = {r["operation"] for r in rows if r["group"] in ("command", "git_write", "route")}
    reads = [r for r in rows if r["group"] in ("query", "git_read")]
    result["command_first_on_query"] = dict(n=len(reads), **{
        arm: sum(1 for r in reads if r[arm]["top"] and r[arm]["top"][0] in commands)
        for arm in ("baseline", "candidate")
    })
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("--requests", type=Path, default=HERE / "sealed.tsv")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    os.environ["KELVIN_OFFLINE"] = "1"
    os.environ.pop("KELVIN_MCP_TOOLS", None)
    cases = read(args.requests)
    hashes = {}
    for arm in ("baseline", "candidate"):
        binary = getattr(args, arm).resolve(strict=True)
        with binary.open("rb") as f:
            hashes[arm] = hashlib.file_digest(f, "sha256").hexdigest()
        measure(binary, cases, arm)
    report = dict(requests_sha256=DIGEST, binaries=hashes, counts=summarize(cases))
    report["ranks"] = [[r["operation"], r["baseline"]["rank"], r["candidate"]["rank"]] for r in cases]
    args.output.write_text(json.dumps(report, separators=(",", ":")) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()

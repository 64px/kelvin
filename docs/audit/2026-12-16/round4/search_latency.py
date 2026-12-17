"""Compare local MCP search on the open development requests, including transport overhead."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import statistics
import sys
import tempfile
from time import perf_counter_ns

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE))
from script_search import Session, search


def digest(binary):
    with binary.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def measure(binary, prompts):
    times = []
    hits = []
    with tempfile.TemporaryDirectory() as home:
        with Session(Path(home), graded=True, executable=binary, config=Path(home) / "config") as client:
            search(client, "help", 5)
            for operation, text in prompts:
                start = perf_counter_ns()
                top = search(client, text, 5)
                times.append((perf_counter_ns() - start) / 1e6)
                hits.append(top.index(operation) + 1 if operation in top else 6)
    return times, hits


def compare(old, new):
    cases = sorted(tuple(line.split("\t")) for f in (HERE / "needs").glob("*.tsv")
                   for line in f.read_text(encoding="utf-8").splitlines())
    if not cases or len({op for op, _ in cases}) != len(cases):
        raise ValueError("Expected one request per operation")
    binaries = {"old": old, "new": new}
    rows = {arm: [] for arm in binaries}
    hits = {}
    order = ["old", "new", "new", "old", "new", "old", "old", "new"]
    for arm in order:
        times, ranks = measure(binaries[arm], cases)
        if hits.setdefault(arm, ranks) != ranks:
            raise RuntimeError(f"Non-repeatable rankings for {arm}")
        rows[arm].append(times)
    summary = {}
    for arm, scans in rows.items():
        times = [statistics.median(group) for group in zip(*scans)]
        summary[arm] = dict(sha256=digest(binaries[arm]), passes_ms=[sum(run) for run in scans],
                            p50_ms=statistics.median(times),
                            p95_ms=statistics.quantiles(times, n=20, method="inclusive")[-1],
                            top=[sum(rank <= n for rank in hits[arm]) for n in (1, 3, 5)])
    return dict(scope="Local development measurement. Includes MCP transport and Python. Excludes startup.",
                order=order, cases=len(cases), sha256=hashlib.sha256(json.dumps(cases).encode()).hexdigest(),
                method="One warmup per new process. Median per request across four passes then inclusive percentiles.",
                results=summary)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ("baseline", "candidate"):
        parser.add_argument(key, type=Path)
    args = parser.parse_args()
    os.environ["KELVIN_OFFLINE"] = "1"
    os.environ.pop("KELVIN_MCP_TOOLS", None)
    print(json.dumps(compare(args.baseline.resolve(strict=True), args.candidate.resolve(strict=True)), indent=2))

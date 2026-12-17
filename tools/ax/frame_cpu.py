"""Summarize Rune CPU times during pan and zoom, with the windows used by xtask frame-times."""
import argparse
import hashlib
import json
import math
from pathlib import Path
from statistics import median


def measured(path, windows):
    header, *frames = (json.loads(line) for line in path.read_text().splitlines())
    expected = dict(width=1440, height=900, scale=2, hz=60, clock="virtual")
    if any(header[k] != v for k, v in expected.items()):
        raise ValueError(f"Wrong trace dimensions or clock in {path}")
    if not frames or frames[-1]['t'] < max(stop for _, stop in windows):
        raise ValueError(f"Incomplete trace in {path}")
    times = [f['t'] for f in frames]
    if any(not 16 < b-a < 17 for a, b in zip(times, times[1:])) or not 0 <= times[0] < 17:
        raise ValueError(f"Trace skips frames in {path}")
    values = sorted(f['quality']['cpu_ms'] for f in frames if any(lo <= f['t'] <= hi for lo, hi in windows))
    if not values or not all(math.isfinite(x) and x > 0 for x in values):
        raise ValueError(f"Missing CPU times in {path}")
    return dict(file=path.name, sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                count=len(values), median_ms=median(values), p95_ms=values[round(.95 * (len(values)-1))])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("script", type=Path)
    parser.add_argument("traces", type=Path, nargs=3)
    args = parser.parse_args()
    windows = []
    for event in json.loads(args.script.read_text()):
        start = event['t'] * 1000
        if event['type'] == 'drag':
            windows.append((start, start + event['dur'] * 1000 + 100))
        if event['type'] == 'wheel':
            windows.append((start, start + 400))
    runs = [measured(trace, windows) for trace in args.traces]
    if len(set(row['sha256'] for row in runs)) != len(runs):
        raise ValueError("Repeated trace")
    print(json.dumps(dict(script=args.script.name, script_sha256=hashlib.sha256(args.script.read_bytes()).hexdigest(),
                          runs=runs, median_ms=median(row['median_ms'] for row in runs),
                          p95_ms=median(row['p95_ms'] for row in runs)), indent=2))


if __name__ == "__main__":
    main()

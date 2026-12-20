"""Render a scene and a scripted input at fixed times: a filmstrip PNG and the frame timing of the run.

The run is Rune's headless one: a virtual clock, so the same scene, script and window give the same
pixels. The timing is the CPU time of each frame, run through a model of a display that presents on
each vblank (default 120 Hz); real presentation intervals need a window (`kelvin-app --native`).
"""
import argparse
import hashlib
import json
import math
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def percentile(sorted_values, p):
    if not sorted_values:
        return 0.0
    return sorted_values[round(p * (len(sorted_values) - 1))]


def frames_in(trace, lo_ms, hi_ms):
    rows = [json.loads(line) for line in trace.read_text().splitlines()][1:]
    return [r for r in rows if "quality" in r and lo_ms - 1e-6 <= r["t"] <= hi_ms + 1e-6]


def present_times(frames, dt):
    """Frame k is drawn from the later of its vblank and the end of frame k-1, and shown on the first vblank after it is done."""
    presents, done, last = [], 0.0, -math.inf
    for f in frames:
        start = max(f["t"], done)
        done = start + f["quality"]["cpu_ms"]
        shown = max(math.ceil((done - 1e-9) / dt) * dt, last + dt)
        presents.append(shown)
        last = shown
    return presents


def timing(frames, hz):
    dt = 1000.0 / hz
    cpu = sorted(f["quality"]["cpu_ms"] for f in frames)
    animating = [f for f in frames if f["quality"]["animating"]]
    cpu_anim = sorted(f["quality"]["cpu_ms"] for f in animating)
    shown = present_times(frames, dt)
    gaps = [b - a for a, b in zip(shown, shown[1:])]
    return dict(
        hz=hz,
        deadline_ms=round(dt, 3),
        frames=len(frames),
        animating_frames=len(animating),
        cpu_p50_ms=round(percentile(cpu, .5), 3),
        cpu_p95_ms=round(percentile(cpu, .95), 3),
        cpu_max_ms=round(cpu[-1], 3) if cpu else 0.0,
        animating_cpu_p95_ms=round(percentile(cpu_anim, .95), 3),
        missed_deadlines=sum(1 for f in frames if f["quality"]["cpu_ms"] > dt),
        worst_gap_ms=round(max(gaps), 3) if gaps else 0.0,
        gaps_over_one_vblank=sum(1 for g in gaps if g > dt * 1.5),
        worst_frames=[dict(t_ms=round(f["t"], 3), cpu_ms=round(f["quality"]["cpu_ms"], 3))
                      for f in sorted(frames, key=lambda f: -f["quality"]["cpu_ms"])[:3]],
    )


def private_copy(project):
    root = Path(tempfile.mkdtemp(prefix="motion-capture-"))
    shutil.copytree(project.parent, root / project.parent.name)
    for path in [root, *root.rglob("*")]:
        path.chmod(path.stat().st_mode | 0o200)
    return root, root / project.parent.name / project.name


def render(args, project, script, label, out):
    strip = out / f"{label}.png"
    trace = out / f"{label}.jsonl"
    frames = round(args.duration * args.fps)
    every = max(1, frames // args.tiles)
    cmd = [str(args.app)]
    if project:
        cmd.append(str(project))
    cmd += ["--scene", args.scene, "--size", args.size, "--scale", str(args.scale), "--theme", args.theme,
            "--start", str(args.start), "--frames", str(frames), "--fps", str(args.fps), "--every", str(every),
            "--cols", str(args.cols), "--strip", str(strip), "--trace", str(trace)]
    if script:
        cmd += ["--script", str(script)]
    for crop in args.crop:
        cmd += ["--crop", crop]
    env = dict(os.environ, KELVIN_OFFLINE="1")
    done = subprocess.run(cmd, env=env, capture_output=True, text=True)
    (out / f"{label}.log").write_text(done.stdout + done.stderr)
    if done.returncode != 0 or not strip.exists():
        sys.exit(f"kelvin-app failed ({done.returncode}); see {out / (label + '.log')}")
    return strip, trace


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--app", type=Path, required=True)
    p.add_argument("--project", type=Path)
    p.add_argument("--scene", default="default")
    p.add_argument("--script", type=Path)
    p.add_argument("--start", type=float, required=True, help="seconds into the script where the strip starts")
    p.add_argument("--duration", type=float, required=True, help="seconds the strip covers")
    p.add_argument("--fps", type=float, default=120)
    p.add_argument("--tiles", type=int, default=12)
    p.add_argument("--cols", type=int, default=4)
    p.add_argument("--size", default="1440x900")
    p.add_argument("--scale", type=float, default=1)
    p.add_argument("--theme", default="light")
    p.add_argument("--crop", action="append", default=[], help="a key or x,y,w,h, repeatable")
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--label", default="motion")
    p.add_argument("--repeat", type=int, default=2, help="runs; the strips must be byte-identical")
    p.add_argument("--no-copy", action="store_true", help="open the project in place")
    args = p.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    scratch, project = (None, args.project) if args.no_copy or not args.project else private_copy(args.project)
    try:
        digests, last = [], None
        for run in range(args.repeat):
            strip, trace = render(args, project, args.script, f"{args.label}-run{run + 1}", args.out)
            digests.append(hashlib.sha256(strip.read_bytes()).hexdigest())
            last = (strip, trace)
        strip, trace = last
        final = args.out / f"{args.label}.png"
        shutil.copyfile(strip, final)
        frames = frames_in(trace, args.start * 1000, (args.start + args.duration) * 1000)
        report = dict(label=args.label, scene=args.scene, script=str(args.script) if args.script else None,
                      window_s=[args.start, args.start + args.duration], strip=str(final),
                      deterministic=len(set(digests)) == 1, strip_sha256=digests[-1],
                      timing=timing(frames, args.fps))
        (args.out / f"{args.label}.json").write_text(json.dumps(report, indent=2))
        print(json.dumps(report, indent=2))
        if not report["deterministic"]:
            sys.exit("the strips of the runs differ")
    finally:
        if scratch:
            shutil.rmtree(scratch, ignore_errors=True)


if __name__ == "__main__":
    main()

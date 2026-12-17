"""Check copies of submitted design work separately from the original grades."""
import argparse
from collections import Counter
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

FUNCTION = re.compile(rb"TF\.FileFunction,([^*\r\n]+)")
LAYERS = {"copper", "profile", "plated", "nonplated", "mixedplating"}


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def invoke(*args):
    result = subprocess.run(
        args, text=True, errors="replace", stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        env={**os.environ, "KELVIN_OFFLINE": "1"}, timeout=650,
    )
    return result.returncode, result.stdout


def drc(xtask, board, folder, variant):
    output = folder / (variant + ".json")
    code, _ = invoke(xtask, "journey-oracle", variant, board, output)
    if code or not output.exists():
        return {"failed": True}
    report = json.loads(output.read_bytes())
    levels = Counter(v["severity"] for v in report["violations"])
    return dict(errors=levels["error"], warnings=levels["warning"],
                warning_kinds=dict(sorted(Counter(v["type"] for v in report["violations"] if v["severity"] == "warning").items())),
                opens=len(report["unconnected_items"]), parity=len(report["schematic_parity"]))


def collect(sources, target):
    target.mkdir()
    counts = Counter()
    unknown = 0
    seen = set()
    repeats = Counter()
    for folder in sources:
        for path in sorted(folder.rglob("*")):
            if not path.is_file() or path.name.startswith("."):
                continue
            with path.open("rb") as f:
                header = f.read(65536)
            match = FUNCTION.search(header)
            if match is None:
                if b"M48" in header.splitlines() or b"%FS" in header or path.suffix.lower() in (".drl", ".gbr"):
                    unknown += 1
                continue
            layer = match[1].split(b",")[0].decode("ascii").lower()
            if layer not in LAYERS:
                continue
            key = digest(path)
            if key in seen:
                repeats[layer] += 1
                continue
            seen.add(key)
            counts[layer] += 1
            ext = ".drl" if b"M48" in header.splitlines() else ".gbr"
            shutil.copyfile(path, target / f"{layer}-{counts[layer]}{ext}")
    return dict(functions=dict(counts), byte_identical_repeats=dict(repeats), unclassified=unknown)


def compare(xtask, board, work, folder):
    if not (work / "fab").is_dir():
        return {"status": "missing_package"}
    a, b = folder / "submitted", folder / "fresh"
    submitted = collect([work / "fab"], a)
    functions = submitted["functions"]
    split = ("plated" in functions or "nonplated" in functions) and "mixedplating" not in functions
    exports = [folder / "gerbers", folder / ("drills-separate" if split else "drills")]
    for path in exports:
        if invoke(xtask, "journey-oracle", path.name, board, path)[0]:
            return {"status": "export_failed", "operation": path.name, "submitted": submitted}
    fresh = collect(exports, b)
    code, log = invoke(xtask, "fab-compare", b, a, "--pitch-um", "5", "--hole-tolerance-um", "0.5")
    header = re.search(r"paired (\d+), failing (\d+), unmatched (\d+)", log)
    row = dict(submitted=submitted, fresh=fresh, drill_mode="separate" if split else "combined")
    if not header:
        return dict(row, status="comparison_failed")
    paired, failing, unmatched = map(int, header.groups())
    row.update(paired=paired, failing=failing, unmatched=unmatched)
    row["different_pixels"] = sum(map(int, re.findall(r"diff_px=(\d+)", log)))
    row["missing_holes"] = sum(map(int, re.findall(r"missing_in_b=(\d+)", log)))
    row["extra_holes"] = sum(map(int, re.findall(r"extra_in_b=(\d+)", log)))
    row["parser_messages"] = sum(map(int, re.findall(r"messages a=(\d+)", log) + re.findall(r"messages a=\d+ b=(\d+)", log)))
    required = fresh["functions"]
    complete = (required.get("copper", 0) >= 2 and required.get("profile") == 1 and
                sum(required.get(kind, 0) for kind in LAYERS - {"profile", "copper"}) >= 1)
    if not complete or not paired or fresh["unclassified"] or submitted["unclassified"]:
        return dict(row, status="unconfirmed")
    if failing:
        return dict(row, status="geometry_differs")
    if unmatched or code or row['parser_messages']:
        return dict(row, status="unmatched")
    return dict(row, status="match")


def assess(xtask, job, tools):
    name = json.loads((job / "job.json").read_bytes())["name"]
    work = job / "work"
    if not work.is_dir() or work.is_symlink() or any(p.is_symlink() for p in work.rglob("*")):
        return dict(status="no_regular_worktree")
    if Path(name).name != name or not (work / (name + ".kicad_pcb")).is_file():
        return dict(status="no_board")
    with tempfile.TemporaryDirectory(prefix="plots-") as tmp:
        folder = Path(tmp)
        config = folder / "config"
        (config / "10.0").mkdir(parents=True)
        for table in ["sym-lib-table", "fp-lib-table"]:
            shutil.copyfile(tools[table], config / "10.0" / table)
        os.environ.update(KICAD_CONFIG_HOME=str(config), KELVIN_KICAD_CONFIG=str(config), KICAD_CACHE_HOME=str(folder / "cache"))
        local = folder / "work"
        shutil.copytree(work, local)
        board = local / (name + ".kicad_pcb")
        before = digest(board)
        saved = drc(xtask, board, folder, "drc-saved")
        filled = drc(xtask, board, folder, "drc")
        geometry = compare(xtask, board, local, folder)
        if digest(board) != before:
            raise RuntimeError("an oracle changed the copied board")
        return dict(saved=saved, refilled=filled, **geometry)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("xtask", type=Path)
    args = parser.parse_args()
    lock = args.root / "plan.lock.json"
    plan = json.loads(lock.read_bytes())
    tools = json.loads(subprocess.check_output([args.xtask, "bench-agent", "tool-paths"]))
    pins = {name: digest(Path(value)) for name, value in tools.items()}
    assert pins == plan["pins"]["tools"], "tool or library table changed"
    rows = []
    for case in plan["cases"]:
        if case["family"] != "design":
            continue
        for arm in [*case["order"], *(["reference"] if "reference" in case else [])]:
            build = "kelvin" if arm == "reference" else arm
            base = args.root / "reference" if arm == "reference" else args.root
            job = base / "runs" / (case["id"] + "-" + build) / build / f"design-sealed-{case['seed']}"
            row = assess(args.xtask, job, tools)
            rows.append(dict(id=case["id"], arm=arm, **row))
    print(json.dumps(dict(plan=digest(lock), tools=pins, xtask=digest(args.xtask), script=digest(Path(__file__)),
                          pitch_um=5, hole_tolerance_um=0.5, rows=rows), indent=2))


if __name__ == "__main__":
    main()

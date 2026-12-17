"""Continue an interrupted draw using the frozen launcher for every trial."""
import argparse
import fcntl
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "tools/ax"))
import paired as launch
from paired import digest, read, require


def batches(root, plan):
    for case, arm, old in launch.schedule(plan):
        dest = root / "reference" if old else root
        label = case["id"] + "-" + arm
        yield case, arm, old, dest, label


def completed(root, plan, count):
    steps = list(batches(root, plan))
    require(0 < count < len(steps), "Unexpected completed count.")
    found = {p for base in (root, root / "reference") for p in (base / "runs").iterdir()}
    require(found == {dest / "runs" / label for _, _, _, dest, label in steps[:count]},
            "A partial trial or unexpected record exists. Do not retry.")
    for case, arm, old, dest, label in steps[:count]:
        require(launch.result(dest, case, arm) is not None, "Incomplete record. Do not retry.")
        job = dest / "runs" / label / arm / f"{case['family']}-sealed-{case['seed']}"
        fingerprints = [launch.tree(job / "client/.claude/skills"), digest(job / "prompt.txt"),
                        launch.fingerprint(read(job / "mcp.json")["mcpServers"])]
        require(fingerprints == plan["reference_checks" if old else "checks"][label], "Input drift.")
    print(f"Validated {count} previous attempts. {len(steps) - count} unstarted.", flush=True)
    return steps[count:]


def run(root, approved, count, spend):
    lock = root / "plan.lock.json"
    require(sys.platform == "darwin" and Path(launch.paired_client.SANDBOX).is_file(), "No isolation.")
    plan = read(lock)

    def verify():
        require(digest(lock) == approved and digest(root / "reference/plan.lock.json") == approved,
                "Approval does not match this draw.")
        require(launch.pins(plan, root) == plan["pins"], "Changed executable, runner or task.")

    verify()
    remaining = completed(root, plan, count)
    if not spend:
        return
    dry = launch.preflight(plan, root)
    require(all(plan.get(key) == value for key, value in dry.items()), "Changed guide or prompt.")
    auth = subprocess.run([os.environ["BENCH_AX_CLAUDE"], "auth", "status", "--json"],
                          capture_output=True, timeout=30)
    require(auth.returncode == 0 and json.loads(auth.stdout).get("loggedIn"), "Client unavailable.")
    for i, (case, arm, old, dest, label) in enumerate(remaining, count + 1):
        verify()
        output = dest / "runs" / label
        require(not output.exists(), "Already started.")
        marker = root / f"launch-{i:02d}"
        marker.touch(exist_ok=False)
        print("Starting attempt", i, flush=True)
        scratch = Path(tempfile.mkdtemp(prefix="paired-"))
        try:
            actual = launch.trial(launch.build_for(plan, old), root, case, arm, scratch, False)
        finally:
            shutil.move(scratch, output)
        require(actual == plan["reference_checks" if old else "checks"][label], "Runtime inputs changed.")
        require(launch.result(dest, case, arm) is not None, "No receipt. Do not retry.")
        print("Recorded attempt", i, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--completed", type=int, required=True)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--verify")
    mode.add_argument("--approve-paid")
    args = parser.parse_args()
    with (args.root / "plan.lock.json").open() as src:
        fcntl.flock(src, fcntl.LOCK_EX | fcntl.LOCK_NB)
        run(args.root.resolve(), args.approve_paid or args.verify, args.completed, bool(args.approve_paid))

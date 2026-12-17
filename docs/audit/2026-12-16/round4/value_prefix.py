"""Post hoc sensitivity check for a value written with the device class first."""
from pathlib import Path
import copy
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile


def grade(xtask, src, spec):
    with tempfile.TemporaryDirectory(prefix="secondary-grade-") as tmp:
        folder = Path(tmp)
        tables = folder / 'settings' / '10.0'
        tables.mkdir(parents=True)
        paths = json.loads(subprocess.check_output([xtask, 'bench-agent', 'tool-paths'], stderr=subprocess.PIPE))
        for table in ('sym-lib-table', 'fp-lib-table'):
            shutil.copyfile(paths[table], tables / table)
        for name in ["work", "seed"]:
            shutil.copytree(src / name, folder / name)
        (folder / "job.json").write_text(json.dumps(spec))
        result = subprocess.run(
            [xtask, "bench-agent", "grade", folder],
            env={**os.environ, "KELVIN_KICAD_CONFIG": str(folder / "settings"), "KICAD_CACHE_HOME": str(folder / "cache")},
            stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=300,
        )
        verdict = json.loads(result.stdout)
        return {key: verdict[key] for key in ("pass", "clean_strict")}


def check(root, xtask, number, part):
    rows = {}
    lock = root / "plan.lock.json"
    plan = json.loads(lock.read_bytes())
    assert hashlib.sha256(xtask.read_bytes()).hexdigest() == plan["pins"]["xtask"]
    case = next(c for c in plan["cases"] if c["id"] == number)
    assert case["family"] == "design" and "reference" not in case
    for arm in case["order"]:
        src = root / "runs" / (number + "-" + arm) / arm / f"design-sealed-{case['seed']}"
        spec = json.loads((src / "job.json").read_bytes())
        original = grade(xtask, src, spec)
        stored = json.loads((src / "run.json").read_bytes())["grade"]
        assert original == {key: stored[key] for key in original}
        changed = copy.deepcopy(spec)
        rule, = (r for r in changed["expect"]["design"]["parts"] if r["class"] == part)
        values = rule["values"]
        assert values and all(v[0].isdigit() for v in values)
        rule["values"] = values + [part.upper() + " " + value for value in values]
        expanded = grade(xtask, src, changed)
        rule["values"] = ["9" + v for v in values] + [part.upper() + " 9" + value for value in values]
        invalid = grade(xtask, src, changed)
        assert not invalid["pass"]
        rows[arm] = dict(original=original, with_class_prefix=expanded, wrong_resistance=invalid)
    print(json.dumps(dict(plan=hashlib.sha256(lock.read_bytes()).hexdigest(), case=number, rows=rows), indent=2))


if __name__ == "__main__":
    check(Path(sys.argv[1]), Path(sys.argv[2]), *sys.argv[3:])

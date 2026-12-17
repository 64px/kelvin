"""Copy the round-2 run outputs into compact evidence files: long reply texts are cut, every number is kept.

python3 -I -B compact.py RUN_DIR EVIDENCE_DIR
"""
import json
from pathlib import Path
import re
import sys

CUT = 1800


RUN = ""


def cut(value):
    if isinstance(value, str) and RUN:
        value = re.sub(re.escape(RUN[:24]) + r"[^\s\"',]*", lambda m: m.group(0).replace(RUN, "$RUN") if m.group(0).startswith(RUN) else "$RUN/...", value.replace(RUN, "$RUN"))
    if isinstance(value, str):
        return value if len(value) <= CUT else value[:CUT] + f"... [{len(value) - CUT} more chars]"
    if isinstance(value, list):
        return [cut(v) for v in value]
    if isinstance(value, dict):
        return {k: cut(v) for k, v in value.items()}
    return value


def main():
    global RUN
    run, dest = Path(sys.argv[1]), Path(sys.argv[2])
    RUN = str(run.resolve())
    dest.mkdir(parents=True, exist_ok=True)
    for source, name in ((run / "design2" / "design.json", "design.json"), (run / "fam1" / "families.json", "families.json"), (run / "hints1" / "hints.json", "hints.json"),
                         (run / "change" / "change.json", "change.json"), (run / "ev" / "startup.json", "startup.json"), (run / "ev" / "tokens.json", "tokens.json"),
                         (run / "receipts" / "receipts.json", "receipts.json"), (run / "route2" / "route2-interf_u.json", "route2-interf_u.json"),
                         (run / "titleblock" / "titleblock.json", "titleblock.json")):
        if source.exists():
            (dest / name).write_text(json.dumps(cut(json.loads(source.read_text())), indent=1))
    wave = run / "wave1" / "out" / "findings.json"
    if wave.exists():
        data = json.loads(wave.read_text())
        slim = dict(binary_sha256=data["sha256"], checks={k: dict(reproduces=v["reproduces"], calls=v["calls"], evidence=cut(v["evidence"])) for k, v in data["checks"].items()})
        (dest / "wave1-recheck.json").write_text(json.dumps(slim, indent=1))


if __name__ == "__main__":
    main()

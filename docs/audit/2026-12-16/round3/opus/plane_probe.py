"""Is the router's plane_split refusal needed on pic_programmer?

1. Strip the demo and autoroute it with the shell (`kelvin pcb autoroute --force`), zones in place: the router refuses some nets as plane_split.
2. Take the zones out, route only the refused nets, and put the original zones back.
3. KiCad refills every zone and checks DRC, unconnected items and parity.
If KiCad finds 0 unconnected and no new error, the refusal blocked a valid board.

python3 -I -B plane_probe.py KELVIN OUT
"""
import json, re, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import dump, fresh, kicad_check  # noqa: E402

STRIP = Path(__file__).resolve().parents[2] / "opus-journeys" / "strip.py"


def blocks(text, head):
    out, i = [], 0
    pat = re.compile(r"\n\t\(" + head + r"\s")
    while (m := pat.search(text, i)):
        depth, j = 0, m.start() + 1
        while True:
            c = text[j]
            if c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0:
                    break
            elif c == '"':
                j += 1
                while text[j] != '"':
                    j += 2 if text[j] == "\\" else 1
            j += 1
        out.append((m.start(), j + 1))
        i = j + 1
    return out


def route(exe, env, cwd, pcb, nets=()):
    argv = [str(exe), "pcb", "autoroute", str(pcb), "--json", "--force", "--max-seconds", "240", *[a for n in nets for a in ("--net", n)]]
    got = subprocess.run(argv, cwd=cwd, env=env, capture_output=True, text=True, timeout=900)
    try:
        return json.loads(got.stdout), got.returncode
    except json.JSONDecodeError:
        return dict(raw=(got.stdout + got.stderr)[-1500:]), got.returncode


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    name, stem = "pic_programmer", "pic_programmer"
    root, env, log = fresh(out, f"plane-{name}")
    work = root / "work"
    subprocess.run([sys.executable, "-I", str(STRIP), name, stem, str(work / name)], capture_output=True, text=True, env=env).check_returncode()
    pcb = work / name / f"{stem}.kicad_pcb"
    first, code1 = route(exe, env, work / name, pcb)
    failed = [f for f in json.dumps(first) and _failed(first)]
    refused = sorted({f["net"] for f in failed if f.get("kind") == "plane_split"})
    after_first = kicad_check(env, work / name, stem)
    text = pcb.read_text()
    zones = blocks(text, "zone")
    kept = [text[a:b] for a, b in zones]
    for a, b in reversed(zones):
        text = text[:a] + text[b:]
    pcb.write_text(text)
    second, code2 = route(exe, env, work / name, pcb, refused)
    text = pcb.read_text()
    end = text.rstrip().rfind(")")
    pcb.write_text(text[:end] + "".join(kept) + "\n" + text[end:])
    after = kicad_check(env, work / name, stem)
    data = dict(first=dict(exit=code1, routed=_get(first, "routed"), of=_get(first, "of"), failed=[{k: f.get(k) for k in ("net", "kind", "why")} for f in failed]),
                kicad_after_first=after_first, refused=refused, zones=len(kept),
                second=dict(exit=code2, routed=_get(second, "routed"), of=_get(second, "of"), vias=_get(second, "vias"), raw=second.get("raw")),
                kicad_zones_restored_and_refilled=after)
    dump(out, "plane_probe.json", data)
    print(json.dumps(data, indent=1))


def _find(obj, key):
    if isinstance(obj, dict):
        if key in obj:
            yield obj[key]
        for v in obj.values():
            yield from _find(v, key)
    elif isinstance(obj, list):
        for v in obj:
            yield from _find(v, key)


def _get(obj, key):
    return next(_find(obj, key), None)


def _failed(obj):
    return next((v for v in _find(obj, "failed") if isinstance(v, list)), [])


if __name__ == "__main__":
    main()

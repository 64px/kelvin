"""Route a stripped demo (every track, arc and via removed) through the guide's call, follow the offered continuation once, and check with KiCad.

python3 -I -B route_mid.py KELVIN OUT [DEMO:STEM ...]   default pic_programmer:pic_programmer
Policy: C1 autoroute with retry and save (guide form); if a job is returned, one long wait; if the reply offers a continue call, send it once with save.
"""
import json, re, subprocess, sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from r3 import Mcp, dump, fresh, holds, kicad_check, row  # noqa: E402

STRIP = Path(__file__).resolve().parents[2] / "opus-journeys" / "strip.py"


def one(exe, out, name, stem):
    root, env, log = fresh(out, f"route-{name}")
    work = root / "work"
    run = subprocess.run([sys.executable, "-I", str(STRIP), name, stem, str(work / name)], capture_output=True, text=True, env=env)
    run.check_returncode()
    steps, texts = [], []
    with Mcp(exe, work, env, log) as s:
        def call(step, **a):
            r = s.call("do", **a)
            steps.append(row(step, r)); texts.append(r.text)
            return r
        r = call("autoroute+save", path=f"{name}/{stem}.kicad_pro", save=True, limit=300,
                 code="return kelvin.apply('board.autoroute',{max_seconds:240,retry:true}).output[0]")
        job = re.search(r"^job: (j\d+)", r.text, re.M)
        if job and "state: running" in r.text:
            r = call("wait", job=job.group(1), wait=300)
        cont = re.search(r"continue_id: (\S+)", r.text)
        if "persisted: true" not in r.text and cont:
            r = call("continue+save", save=True, limit=300, code=f"return kelvin.apply('board.autoroute',{{continue_id:'{cont.group(1)}',max_seconds:240}}).output[0]")
            job = re.search(r"^job: (j\d+)", r.text, re.M)
            if job and "state: running" in r.text:
                r = call("wait", job=job.group(1), wait=300)
    saved = "persisted: true" in texts[-1]
    after = kicad_check(env, work / name, stem) if saved else {}
    routed = [re.findall(r"^\s+(routed|of|status|stopped|board_opens): (.*)$", t, re.M)[:8] for t in texts]
    return dict(demo=name, stripped=run.stdout.strip(), steps=steps, routed=routed, saved=saved, kicad_after=after, last=texts[-1][:4000])


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    runs = []
    for item in sys.argv[3:] or ["pic_programmer:pic_programmer"]:
        name, stem = item.split(":")
        runs.append(one(exe, out, name, stem))
        r = runs[-1]
        print(name, r["stripped"], [(x["step"], x["bytes"], x["holds"], x["persisted"], x["seconds"]) for x in r["steps"]], r["routed"], r["kicad_after"], flush=True)
        dump(out, "route_mid.json", runs)


if __name__ == "__main__":
    main()

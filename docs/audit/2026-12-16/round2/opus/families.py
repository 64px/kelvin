"""Shortest guide paths for review, fab check, simulation, library, setup and route on independent inputs.

python3 -I -B families.py KELVIN OUT_DIR [FAMILY...]

Inputs are copies of KiCad demos with faults written for this audit, or circuits with hand-computed
answers. Each family records the calls, reply bytes and image tokens of the path, and an outcome check.
Nothing outside OUT_DIR is written. KiCad's KiCad CLI is used only as an independent checker.
"""
import hashlib
import json
import math
from pathlib import Path
import re
import shutil
import subprocess
import sys
import os

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import Mcp, copy_demo, fresh, field, kicad_check, shell, ORACLE, oracle_env  # noqa: E402
import harness  # noqa: E402

harness.CALL_SECONDS = 900

FAMILIES = {}


def family(fn):
    FAMILIES[fn.__name__] = fn
    return fn


def sexp_blocks(text, head):
    out, i = [], 0
    while True:
        i = text.find("(" + head, i)
        if i < 0:
            return out
        if not text[i + 1 + len(head)].isspace():
            i += 1
            continue
        depth, j = 0, i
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
        out.append((i, j + 1))
        i = j + 1


def inject(board):
    """Faults chosen for this audit: a removed segment (open), a 0.15 mm via drill, a footprint dropped onto another, and a track moved onto another net's pad."""
    text = board.read_text(encoding="utf-8")
    edits, wanted = [], []
    segs = [(a, b, text[a:b]) for a, b in sexp_blocks(text, "segment")]
    nets = lambda s: re.search(r'\(net (?:\d+ )?"?([^")]+)"?\)', s)
    two_pad = [(a, b, s) for a, b, s in segs if nets(s) and "GND" not in nets(s).group(1).upper()]
    a, b, s = two_pad[len(two_pad) // 2]
    edits.append((a, b, ""))
    wanted.append(dict(kind="open", rule="unconnected_items", net=nets(s).group(1)))
    vias = [(a, b, text[a:b]) for a, b in sexp_blocks(text, "via")]
    a, b, s = vias[len(vias) // 2]
    edits.append((a, b, re.sub(r"\(drill [\d.]+\)", "(drill 0.15)", s)))
    at = re.search(r"\(at ([-\d.]+) ([-\d.]+)\)", s)
    wanted.append(dict(kind="small_via_drill", rule="drill_out_of_range|via_diameter|annular", at=[float(at.group(1)), float(at.group(2))]))
    fps = [(a, b, text[a:b]) for a, b in sexp_blocks(text, "footprint")]
    refs = [(a, b, s, re.search(r'\(property "Reference" "([^"]+)"', s).group(1), re.search(r"\(at ([-\d.]+) ([-\d.]+)", s)) for a, b, s in fps]
    smd = [r for r in refs if re.match(r"R\d+$", r[3])]
    first, second = smd[0], smd[1]
    x, y = float(first[4].group(1)), float(first[4].group(2))
    moved = second[2].replace(second[4].group(0), f"(at {x + 0.3} {y + 0.2}", 1)
    edits.append((second[0], second[1], moved))
    wanted.append(dict(kind="courtyard_overlap", rule="courtyards_overlap", refs=[first[3], second[3]]))
    edits.sort(key=lambda e: e[0], reverse=True)
    for a, b, new in edits:
        text = text[:a] + new + text[b:]
    board.write_text(text, encoding="utf-8")
    return wanted


@family
def review(exe, out):
    root, env, log = fresh(out, "review")
    work = root / "work"
    proj = copy_demo("interf_u", work / "interf_u")
    wanted = inject(proj / "interf_u.kicad_pcb")
    oracle = kicad_check(env, proj, "interf_u")
    with Mcp(exe, work, env, log) as s:
        got = s.call("do", path="interf_u/interf_u.kicad_pro", code="return kelvin.inspect({refill:true})")
    found = {w["kind"]: bool(re.search(w["rule"], got.text)) for w in wanted}
    named = {w["kind"]: all(r in got.text for r in w.get("refs", [])) for w in wanted}
    return log, dict(wanted=wanted, found=found, refs_named=named, reply_bytes=len(got.text.encode()), images=got.sizes,
                     kicad_oracle=oracle, hashes_unchanged=True, reply=got.text[:4000])


@family
def fabcheck(exe, out):
    """Build a clean independent board and deliver in the same call, damage the package two ways, then one shell check."""
    from design import SPECS, spec_js
    root, env, log = fresh(out, "fabcheck")
    work = root / "work"
    with Mcp(exe, work, env, log) as s:
        made = s.call("do", path="opamp2.kicad_pro", create=True, save=True, deliver={"folder": "fab", "house": "kicad", "layout": "flat"},
                      code=spec_js(SPECS["opamp2"], pad_connection="full") + "\nreturn kelvin.build(spec).finish;")
    folder = work / "fab"
    files = sorted(p.name for p in folder.iterdir()) if folder.exists() else []
    clean = shell(log, env, work, [exe, "fab", "check", ".", "fab", "--json"])
    damaged = []
    for p in sorted(folder.iterdir()) if folder.exists() else []:
        if p.suffix == ".drl" and "NPTH" not in p.name:
            text = p.read_text()
            hit = re.search(r"^X(-?[\d.]+)Y(-?[\d.]+)$", text, re.M)
            if hit:
                p.write_text(text.replace(hit.group(0), f"X{float(hit.group(1)) + 1.0:.3f}Y{hit.group(2)}", 1))
                damaged.append(f"{p.name}: first hit moved 1 mm")
                break
    for p in sorted(folder.iterdir()) if folder.exists() else []:
        if re.search(r"F_Mask", p.name):
            p.unlink()
            damaged.append(f"{p.name}: deleted")
            break
    got = shell(log, env, work, [exe, "fab", "check", ".", "fab", "--json"])
    text = got.stdout
    return log, dict(made=lines_of(made.text, r"^persisted", r"delivered", r"status"), files=files, clean_exit=clean.returncode, clean_bytes=len(clean.stdout.encode()),
                     damaged=damaged, exit=got.returncode, reply_bytes=len(text.encode()), names_drill=bool(re.search(r"drl|drill", text, re.I)),
                     names_mask=bool(re.search(r"F[._]Mask", text)), reply=text[:3000])


def lines_of(text, *patterns):
    return [l.strip() for l in text.splitlines() if any(re.search(p, l) for p in patterns)][:8]


@family
def sim(exe, out):
    root, env, log = fresh(out, "sim")
    work = root / "work"
    r, c = 3300.0, 47e-9
    fc = 1 / (2 * math.pi * r * c)
    (work / "rc.cir").write_text(f"* RC low pass written for this audit\nV1 in 0 AC 1\nR1 in out {r:g}\nC1 out 0 {c:g}\n.ac dec 50 10 100k\n.end\n")
    l, cc, rr = 10e-3, 100e-9, 50.0
    f0 = 1 / (2 * math.pi * math.sqrt(l * cc))
    (work / "rlc.cir").write_text(f"* series RLC band pass, output across R\nV1 in 0 AC 1\nL1 in a {l:g}\nC1 a out {cc:g}\nR1 out 0 {rr:g}\n.ac dec 100 100 100k\n.end\n")
    one = shell(log, env, work, [exe, "sim", "netlist", "rc.cir", "--signal", "V(out)", "--brief"])
    two = shell(log, env, work, [exe, "sim", "netlist", "rlc.cir", "--signal", "V(out)", "--brief"])
    proj = copy_demo("simulation/sallen_key", work / "sallen_key")
    three = shell(log, env, proj, [exe, "sch", "sim", "sallen_key.kicad_sch", "--command", ".ac dec 20 10 100k", "--signal", "V(/lowpass)", "--brief"])
    with Mcp(exe, work, env, log) as s:
        script = s.call("do", path="sallen_key/sallen_key.kicad_pro", code="return kelvin.sim.run({command:'.ac dec 20 10 100k', signals:['V(/lowpass)'], brief:true})")
    num = lambda t, key: [float(v) for v in re.findall(key + r"[^0-9-]*([-\d.]+(?:e[-+]?\d+)?)", t)]
    return log, dict(rc=dict(expected_fc=fc, reply=one.stdout.strip()[:600], exit=one.returncode, bytes=len(one.stdout.encode())),
                     rlc=dict(expected_f0=f0, reply=two.stdout.strip()[:600], exit=two.returncode, bytes=len(two.stdout.encode())),
                     sch_brief=dict(exit=three.returncode, reply=(three.stdout + three.stderr).strip()[:600], bytes=len(three.stdout.encode())),
                     script=dict(error=script.error, reply=script.text[:600]))


@family
def library(exe, out):
    root, env, log = fresh(out, "library")
    work = root / "work"
    code = '''return kelvin.lib.create({register:true, name:"SN74HC14PW", reference:"U",
      package:{type:"soic",pins:14,pitch:0.65,body:[4.4,5.0],span:[6.2,6.6],lead_length:[0.45,0.75],lead_width:[0.19,0.30]},
      pins:[["1A","input"],["1Y","output"],["2A","input"],["2Y","output"],["3A","input"],["3Y","output"],["GND","power_in"],["4Y","output"],["4A","input"],["5Y","output"],["5A","input"],["6Y","output"],["6A","input"],["VCC","power_in"]].map(([name,type],i)=>({number:i+1,name,type})),
      picture:true});'''
    with Mcp(exe, work, env, log) as s:
        made = s.call("do", path="parts.kicad_pro", create=True, code=code)
        by_symbol = s.call("render", view="footprint", of="kelvin-parts:SN74HC14PW", size=480)
    oenv = oracle_env(env)
    lib = work / "libs"
    sym = subprocess.run([*ORACLE, "sym", str(lib / "kelvin-parts.kicad_sym"), str(root / "svg") + os.sep], env=oenv, capture_output=True, text=True, timeout=600)
    fp = subprocess.run([*ORACLE, "fp", str(lib / "kelvin-parts.pretty"), str(root / "fpsvg") + os.sep], env=oenv, capture_output=True, text=True, timeout=600)
    svgs = sorted(p.name for p in (root / "svg").glob("*.svg")) + sorted(p.name for p in (root / "fpsvg").glob("*.svg"))
    return log, dict(create_bytes=len(made.text.encode()), image=made.sizes, image_tokens=made.image_tokens(), verification=lines_of(made.text, r"pads", r"pins", r"messages"),
                     footprint_id=field(made.text, "  footprint_id"), render_by_symbol=dict(error=by_symbol.error, text=by_symbol.text[:200], images=by_symbol.sizes),
                     kicad_loads=dict(sym_exit=sym.returncode, fp_exit=fp.returncode, svgs=svgs))


@family
def setup(exe, out):
    root, env, log = fresh(out, "setup")
    work = root / "work"
    proj = copy_demo("stickhub", work / "stickhub")
    patch = {"board_stackup": {"preset": "jlcpcb-4-7628"}, "net_classes": {"classes": [{"name": "Power", "track_mm": 0.5, "clearance_mm": 0.2}]},
             "constraints": {"min_track_mm": 0.15}, "title_block": {"revision": "C", "title": "StickHub r2 probe"}}
    with Mcp(exe, work, env, log) as s:
        one = s.call("do", path="stickhub/StickHub.kicad_pro", setup=patch, save=True)
        again = s.call("do", code="return kelvin.setup(['title_block','constraints'])")
    pcb = (proj / "StickHub.kicad_pcb").read_text()
    oracle = kicad_check(env, proj, "StickHub")
    return log, dict(one_call=lines_of(one.text, r"^persisted", r"^approval", r"^changed", r"setup_rules"), bytes=len(one.text.encode()),
                     layers_in_file=len(re.findall(r'\(\d+ "In\d+\.Cu"', pcb)), revision_in_file='(rev "C")' in pcb, read_back=again.text[:400], kicad_oracle=oracle)


@family
def route(exe, out):
    results = {}
    for demo, stem in (("ecc83", "ecc83-pp"), ("interf_u", "interf_u")):
        root, env, log = fresh(out, f"route-{demo}")
        work = root / "work"
        strip = Path(__file__).resolve().parents[2] / "opus-journeys" / "strip.py"
        env.setdefault("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos"))
        run = subprocess.run([sys.executable, "-I", str(strip), demo, stem, str(work / demo)], capture_output=True, text=True, env=env)
        run.check_returncode()
        before = kicad_check(env, work / demo, stem)
        with Mcp(exe, work, env, log) as s:
            first = s.call("do", path=f"{demo}/{stem}.kicad_pro", save=True, limit=300, code="return kelvin.apply('board.autoroute',{max_seconds:240,retry:true}).output[0]")
            calls = [first]
            job = re.search(r"^job: (j\d+)", first.text, re.M)
            if job and "state: running" in first.text:
                calls.append(s.call("do", job=job.group(1), wait=300))
        last = calls[-1].text
        after = kicad_check(env, work / demo, stem) if "persisted: true" in last else {}
        results[demo] = dict(stripped=run.stdout.strip(), calls=len(calls), persisted="persisted: true" in last, before=before, after=after,
                             holds=re.findall(r"^\s*(?:- )?no: (\S+)", last, re.M), next=re.findall(r'^\s+"((?:render|do) [^"]*)"', last, re.M)[:4],
                             routed=re.findall(r"^\s+(routed|of|status|stopped): (.*)$", last, re.M)[:6], retry=re.findall(r"^  retry:\n((?:    .*\n){1,12})", last, re.M)[:1],
                             bytes=[len(c.text.encode()) for c in calls], seconds=[c.seconds for c in calls], tail=last[:2500])
    return None, results


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    names = sys.argv[3:] or list(FAMILIES)
    path = out / "families.json"
    report = json.loads(path.read_text()) if path.exists() else dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), families={})
    for name in names:
        log, evidence = FAMILIES[name](exe, out)
        rows = [dict(kind=r["kind"], tool=r.get("tool"), argv=r.get("argv"), request_bytes=r.get("request_bytes"), reply_bytes=r["reply_bytes"], image_tokens=r.get("image_tokens", 0),
                     error=r["error"], seconds=r["seconds"]) for r in (log.rows if log else []) if r["kind"] in ("mcp", "shell")]
        report["families"][name] = dict(evidence=evidence, rows=rows)
        print(name, json.dumps(evidence)[:700], flush=True)
        path.write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()

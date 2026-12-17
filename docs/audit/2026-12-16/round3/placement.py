"""Development cases for route and placement changes. Never use as held-out results."""

import argparse
import hashlib
import json
import os
import re
import sys
import time
from contextlib import contextmanager
from pathlib import Path

here = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(here / "round2/opus"), str(here / "round3/opus")]
import design
import design_mid
from r2 import Mcp, fresh, kicad_check


@contextmanager
def oracle_lock():
    path = os.getenv("KELVIN_JOURNEY_LOCK")
    if path:
        import fcntl

        with open(path, "a") as handle:
            fcntl.flock(handle, fcntl.LOCK_EX)
            yield
    else:
        yield


def connector(i, n):
    return dict(
        ref="J" + str(i),
        symbol=f"Connector_Generic:Conn_01x{n:02}",
        footprint=f"Connector_PinHeader_2.54mm:PinHeader_1x{n:02}_P2.54mm_Vertical",
    )


def bank(n, kind):
    headers = 1 if kind == "lamp" else 2
    parts = [connector(i + 1, n + 1) for i in range(headers)]
    nets = {"GND": [f"J{i + 1}.{n + 1}" for i in range(headers)]}
    for i in range(1, n + 1):
        parts.append(dict(ref=f"R{i}", pick="res 1k 0603"))
        nets[f"IN{i}"] = [f"J1.{i}", f"R{i}.1"]
        out = [f"R{i}.2"]
        if kind == "lamp":
            parts.append(dict(ref=f"D{i}", pick="led 0603"))
            out.append(f"D{i}.A")
            nets["GND"].append(f"D{i}.K")
        else:
            parts.append(dict(ref=f"C{i}", pick="cap 10nF 0603"))
            out.extend([f"C{i}.1", f"J2.{i}"])
            nets["GND"].append(f"C{i}.2")
        nets[f"OUT{i}"] = out
    return dict(
        parts=parts,
        nets=nets,
        board=dict(place="auto", size_mm=[32, max(25, 3 * n + 10)], holes=2),
    )


def cases():
    out = {
        name: design.spec_js(design.SPECS[name])
        for name in ["opamp2", "rs485", "ldo_usb", "blink555"]
    }
    more = {"m328": design_mid.spec("names"), "compact328": design_mid.spec("noholes")}
    more["compact328"]["board"]["size_mm"] = [42, 34]
    for kind in ["lamp", "filter"]:
        for n in [4, 8, 12]:
            more[f"{kind}{n}"] = bank(n, kind)
    for name, spec in more.items():
        spec["finish"] = {"pour": dict(net="GND", layers=["F.Cu", "B.Cu"])}
        out[name] = "const spec=" + json.dumps(spec) + ";"
    return out


def run(args):
    out = Path(args.output)
    out.mkdir(exist_ok=False, parents=True)
    with Path(args.k).open("rb") as binary:
        sha = hashlib.file_digest(binary, "sha256").hexdigest()
    print("Kelvin", sha, flush=True)
    code2 = """const x=kelvin.find({kind:"track",fields:["length"],limit:100000}); const v=kelvin.find({kind:"via",limit:1}).matches; const o=kelvin.board.opens({limit:0}); return [x.length,Math.round(x.reduce((a,b)=>a+b.length,0)*10)/10,v,o.total,Object.keys(o.nets).length]"""
    for name, decl in cases().items():
        if args.case and name not in args.case:
            continue
        stem = "board"
        root, env, log = fresh(out, name)
        code = decl + "return kelvin.build(spec)"
        with Mcp(Path(args.k), root / "work", env, log) as s:
            then = time.monotonic()
            r = s.call(
                "do",
                path=stem + ".kicad_pro",
                create=True,
                save=True,
                limit=300,
                wait=300,
                code=code,
            )
            seconds = round(time.monotonic() - then, 2)
            (root / "reply").write_text(r.text)
            q = s.call("do", code=code2)
            (root / "metrics").write_text(q.text)
        ok = bool(re.search("^persisted: true$", r.text, re.M)) and not r.error
        result = {
            "kelvin": sha,
            "case": name,
            "ok": ok,
            "seconds": seconds,
            "bytes": len(r.text.encode()),
            "error": r.error,
        }
        row = re.search(r"^result\[5\]: (.+)", q.text, re.M)
        if row:
            result.update(
                zip(
                    ["tracks", "length", "vias", "opens", "nets"],
                    [float(v) for v in row.group(1).split(",")],
                )
            )
        else:
            result["issue"] = q.text[:120]
        if args.oracle and ok:
            with oracle_lock():
                result["check"] = kicad_check(env, root / "work", stem)
        if r.error:
            result["issue"] = r.text[:180]
        with (out / "results.jsonl").open("a") as f:
            f.write(json.dumps(result) + "\n")
        print(
            name,
            seconds,
            "ok" if ok else "held",
            *[result.get(k) for k in ("length", "vias", "opens")],
            result.get("issue", "")[:96],
            flush=True,
        )


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("k")
    p.add_argument("output")
    p.add_argument("case", nargs="*")
    p.add_argument("--oracle", action="store_true")
    run(p.parse_args())

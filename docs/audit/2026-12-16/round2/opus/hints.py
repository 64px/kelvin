"""Does a hold's first hint clear it? Follow each reply's next hints verbatim on independent designs.

python3 -I -B hints.py KELVIN OUT_DIR

For every held reply, run its first `next` call exactly as written (unquoted keys are quoted, nothing else),
then send save again. A hint passes when the save after it persists or the hold narrows. The check is the
regression test proposed for rule 1 of the Opus journey audit: a hold names the call that clears it.
"""
import hashlib
import json
from pathlib import Path
import re
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import Mcp, fresh  # noqa: E402
from design import SPECS, spec_js  # noqa: E402


def parse_hint(text):
    tool, _, body = text.partition(" ")
    body = re.sub(r'([{,]\s*)([A-Za-z_]+):', r'\1"\2":', body)
    body = body.replace("'", "\\u0027")
    return tool, json.loads(body)


def holds(text):
    return re.findall(r"^\s*(?:- )?no: (\S+)", text, re.M)


def hints(text):
    block = re.search(r"^next\[\d+\]\{call,why\}:\n((?:  .*\n?)+)", text, re.M)
    rows = []
    for line in (block.group(1).splitlines() if block else []):
        m = re.match(r'\s+"((?:[^"\\]|\\.)*)",(.*)$', line)
        if m:
            rows.append((json.loads('"' + m.group(1) + '"'), m.group(2)))
    return rows


def follow(exe, out, name, code_extra=""):
    root, env, log = fresh(out, name)
    steps = []
    with Mcp(exe, root / "work", env, log) as s:
        reply = s.call("do", path=f"{name}.kicad_pro", create=True, save=True, code=spec_js(SPECS[name]) + "\nreturn kelvin.build(spec).finish;")
        first_holds = holds(reply.text)
        steps.append(dict(call="build+finish+save", holds=first_holds, persisted="persisted: true" in reply.text))
        for _ in range(3):
            if "persisted: true" in reply.text:
                break
            listed = hints(reply.text)
            if not listed:
                steps.append(dict(call=None, note="no next hint"))
                break
            call, why = listed[0]
            tool, args = parse_hint(call)
            got = s.call(tool, **args)
            saved = s.call("do", save=True)
            steps.append(dict(call=call, why=why, error=got.error, image=got.sizes, after_save_holds=holds(saved.text), persisted="persisted: true" in saved.text,
                              removed=re.findall(r"^removed: (\d+)", got.text, re.M)))
            reply = saved
    return dict(spec=name, first_holds=first_holds, steps=steps, saved="persisted: true" in reply.text)


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    out.mkdir(parents=True, exist_ok=True)
    report = dict(binary=str(exe), sha256=hashlib.sha256(exe.read_bytes()).hexdigest(), runs=[])
    for name in ("blink555", "rs485", "opamp2", "ldo_usb"):
        run = follow(exe, out, name)
        report["runs"].append(run)
        print(json.dumps(run)[:900], flush=True)
        (out / "hints.json").write_text(json.dumps(report, indent=1))


if __name__ == "__main__":
    main()

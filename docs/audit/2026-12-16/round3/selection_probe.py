"""Replay selection_steps.json through a live `kelvin mcp` server and grade each reply.
Usage: python3 selection_probe.py KELVIN_BINARY [--show]
Scratch layout (never the repository, never the user's settings): ROOT holds home/, tmp/, kicad/ and a private copy of a corpus board in proj/.
ROOT defaults to $HOME/kelvin-build/tmp-tokens16/nested-review; override with SELECTION_ROOT."""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

root = Path(os.environ.get("SELECTION_ROOT", Path.home() / "kelvin-build/tmp-tokens16/nested-review"))
steps = json.loads(Path(__file__).with_name("selection_steps.json").read_text(encoding="utf-8"))
env = dict(os.environ, KELVIN_OFFLINE="1", HOME=str(root / "home"), TMPDIR=str(root / "tmp"), TMP=str(root / "tmp"), TEMP=str(root / "tmp"),
           KICAD_CONFIG_HOME=str(root / "kicad"), KICAD_CACHE_HOME=str(root / "kicad"))
process = subprocess.Popen([sys.argv[1], "mcp", "--level", "read"], cwd=root / "proj", env=env, text=True, stdin=subprocess.PIPE,
                           stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)
count = 0


def send(message):
    print(json.dumps(message), file=process.stdin, flush=True)


def rpc(method, params):
    global count
    count += 1
    send(dict(jsonrpc="2.0", id=count, method=method, params=params))
    for line in process.stdout:
        reply = json.loads(line)
        if reply.get("id") == count:
            return reply
    raise RuntimeError("server exited")


def call(tool, **arguments):
    reply = rpc("tools/call", dict(name=tool, arguments=arguments))
    return "".join(part.get("text", "") for part in reply.get("result", reply).get("content", [])) or json.dumps(reply)


rpc("initialize", dict(protocolVersion="2025-06-18", capabilities={}, clientInfo=dict(name="selection", version="1")))
send(dict(jsonrpc="2.0", method="notifications/initialized", params={}))
call("open", path=str(root / "proj/pic_programmer/pic_programmer.kicad_pro"))
failed = 0
last = None
for step in steps:
    arguments = dict(step["call"])
    if arguments.get("job") == "LAST":
        arguments["job"] = last
    text = call("do", **arguments)
    found = re.search(r"result_id: (r\d+)", text)
    if found and "job" not in arguments:
        last = found[1]
    missing = [word for word in step.get("has", []) if word not in text]
    present = [word for word in step.get("not", []) if word in text]
    failed += bool(missing or present)
    print("PASS" if not (missing or present) else "FAIL", step["say"], "" if not (missing or present) else f"missing={missing} unexpected={present}")
    if "--show" in sys.argv or missing or present:
        print("    " + text[:600].replace("\n", "\n    "))
process.stdin.close()
process.wait(timeout=60)
print(f"{len(steps) - failed}/{len(steps)} steps pass")
sys.exit(1 if failed else 0)

#!/usr/bin/env python3
"""Run an installed `kelvin mcp` with the MCP instructions and `do` description of this checkout.

Measures what a cold agent does with new agent text before a Mac build exists. Everything else (tools, replies)
is the installed server's. Env: KELVIN_REAL (installed binary), KELVIN_REPO (checkout, default: this one).
"""
import json, os, re, subprocess, sys, threading

REAL = os.environ.get("KELVIN_REAL", "/Applications/Kelvin.app/Contents/MacOS/kelvin")
REPO = os.environ.get("KELVIN_REPO") or os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))


def const(source, name):
    match = re.search(r'const %s: &str = (r#)?"(.*?)"(#)?;' % name, source, re.S)
    text = match.group(2)
    return text if match.group(1) else text.replace('\\"', '"').replace("\\\\", "\\")


def texts():
    text = open(os.path.join(REPO, "crates/ax/src/do_tool/text.rs")).read()
    surface = open(os.path.join(REPO, "crates/cli/src/surface.rs")).read()
    body = const(text, "BODY")
    instructions = const(text, "START_LOCAL") + " " + body
    description = const(surface, "DO_HEAD") + const(surface, "DO_PATH") + const(surface, "DO_TAIL")
    description = description.replace("(code), board lines (dsl) or a plan", "(code) or a plan")
    description = re.sub(r"dsl: one line each.*?lock\|unlock U1,J1\. ", "", description)
    return instructions, description


instructions, description = texts()
child = subprocess.Popen([REAL] + sys.argv[1:], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)


def pump():
    for line in sys.stdin:
        child.stdin.write(line)
        child.stdin.flush()
    child.stdin.close()


threading.Thread(target=pump, daemon=True).start()
for line in child.stdout:
    try:
        message = json.loads(line)
        result = message.get("result") or {}
        if "instructions" in result:
            result["instructions"] = instructions
        for tool in result.get("tools") or []:
            if tool.get("name") == "do":
                tool["description"] = description
        line = json.dumps(message) + "\n"
    except (ValueError, AttributeError):
        pass
    sys.stdout.write(line)
    sys.stdout.flush()
sys.exit(child.wait())

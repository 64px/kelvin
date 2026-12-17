"""Small stdio MCP server. Only run inside the trial's OS sandbox."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile


def tool(name, description, *fields):
    return dict(name=name, description=description, inputSchema=dict(type="object",
                properties={k: dict(type="string") for k in fields}, required=fields, additionalProperties=False))


TOOLS = [
    tool("Skill", "Read the installed project tool guide. Its directory is $GUIDE.",),
    tool("Bash", "Run a bash command in the working directory, up to 600 seconds. Use $TMPDIR for scratch files.", "command"),
    tool("Read", "Read a UTF-8 file. For long files use sed or grep in Bash.", "path"),
    tool("Write", "Create or replace a UTF-8 file.", "path", "content"),
    tool("Edit", "Replace one unique literal string in a UTF-8 file.", "path", "old", "new"),
]


def shell(command):
    with tempfile.TemporaryFile() as out:
        with subprocess.Popen(["/bin/bash", "--noprofile", "--norc", "-c", command],
                              stdin=subprocess.DEVNULL, stdout=out, stderr=out, start_new_session=True) as child:
            try:
                code = child.wait(timeout=600)
            finally:
                try:
                    os.killpg(child.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
        out.seek(0)
        text = out.read(32001).decode(errors="replace")
        return (f"Exit {code}\n" if code else "") + text, bool(code)


def call(name, args):
    if name == "Bash":
        return shell(args["command"])
    if name == "Skill":
        return (Path(os.environ["GUIDE"]) / "SKILL.md").read_text(), False
    path = Path(args["path"])
    if name == "Read":
        with path.open(encoding="utf-8") as src:
            return src.read(32001), False
    if name == "Edit":
        text = path.read_text()
        if not args["old"] or text.count(args["old"]) != 1:
            raise ValueError("Expected exactly one match. No edit made.")
        path.write_text(text.replace(args["old"], args["new"]))
    elif name == "Write":
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(args["content"])
    else:
        raise ValueError("Unknown tool")
    return f"Wrote {path}", False


def respond(request):
    method = request["method"]
    params = request.get("params", {})
    if method == "initialize":
        return dict(protocolVersion=params["protocolVersion"], capabilities={"tools": {}},
                    serverInfo=dict(name="trial", version="1"))
    if method == "tools/list":
        return {"tools": TOOLS}
    if method == "tools/call":
        try:
            text, failed = call(params["name"], params.get("arguments", {}))
        except (KeyError, OSError, ValueError, subprocess.TimeoutExpired) as error:
            text, failed = str(error), True
        if len(text) > 32000:
            text = text[:32000] + "\nOutput truncated. Use Bash to select a range."
        return dict(content=[dict(type="text", text=text)], isError=failed)
    return {}


if __name__ == "__main__":
    for line in sys.stdin:
        message = json.loads(line)
        if "id" in message:
            print(json.dumps(dict(jsonrpc="2.0", id=message["id"], result=respond(message))), flush=True)

"""MCP startup bytes per tool and the instructions, from a live `kelvin mcp` with isolated settings.

python3 -I -B startup.py KELVIN OUT_DIR > startup.json
"""
import json
from pathlib import Path
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from r2 import fresh  # noqa: E402


def main():
    exe, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
    root, env, _ = fresh(out, "startup")
    p = subprocess.Popen([str(exe), "mcp"], cwd=root / "work", env=env, text=True, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL)

    def rpc(i, method, params):
        p.stdin.write(json.dumps(dict(jsonrpc="2.0", id=i, method=method, params=params)) + "\n")
        p.stdin.flush()
        for line in p.stdout:
            message = json.loads(line)
            if message.get("id") == i:
                return message["result"]

    init = rpc(1, "initialize", dict(protocolVersion="2025-06-18", capabilities={}, clientInfo=dict(name="r2", version="1")))
    p.stdin.write(json.dumps(dict(jsonrpc="2.0", method="notifications/initialized", params={})) + "\n")
    p.stdin.flush()
    tools = rpc(2, "tools/list", {})
    p.stdin.close()
    p.wait()
    size = lambda value: len(json.dumps(value, separators=(",", ":")).encode())
    print(json.dumps(dict(capabilities=init.get("capabilities"), instructions=init.get("instructions", ""), instructions_bytes=len(init.get("instructions", "").encode()),
                          tools_list_bytes=size(tools), tools={t["name"]: dict(bytes=size(t), description=len(t.get("description", "").encode()), schema=size(t.get("inputSchema", {}))) for t in tools["tools"]}), indent=1))


if __name__ == "__main__":
    main()

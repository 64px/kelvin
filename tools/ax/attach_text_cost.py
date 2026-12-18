#!/usr/bin/env python3
import argparse
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import threading

PROTOCOL = "2025-06-18"


class Client:
    def __init__(self, command, env):
        self.process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1, env=env)
        self.next_id = 0

    def rpc(self, method, params=None):
        self.next_id += 1
        message = {"jsonrpc": "2.0", "id": self.next_id, "method": method}
        if params is not None:
            message["params"] = params
        self.process.stdin.write(json.dumps(message) + "\n")
        self.process.stdin.flush()
        while True:
            line = self.process.stdout.readline()
            if not line:
                raise RuntimeError(f"the server closed on {method}")
            reply = json.loads(line)
            if reply.get("id") == self.next_id:
                return line, reply

    def initialize(self):
        line, reply = self.rpc("initialize", {"protocolVersion": PROTOCOL, "capabilities": {}, "clientInfo": {"name": "attach_text_cost", "version": "1"}})
        self.process.stdin.write(json.dumps({"jsonrpc": "2.0", "method": "notifications/initialized"}) + "\n")
        self.process.stdin.flush()
        return reply["result"]

    def list_tools(self):
        line, reply = self.rpc("tools/list")
        return len(line.rstrip("\n").encode()), reply["result"]["tools"]

    def call(self, name, arguments):
        _, reply = self.rpc("tools/call", {"name": name, "arguments": arguments})
        result = reply.get("result", {})
        text = "".join(block["text"] for block in result.get("content", []) if block["type"] == "text")
        if "error" in reply:
            text = json.dumps(reply["error"])
        return text, bool(result.get("isError") or "error" in reply)

    def close(self):
        try:
            self.process.stdin.close()
            self.process.wait(timeout=30)
        except Exception:
            self.process.kill()


def attached_startup(kelvin, env):
    server = socket.socket()
    server.bind(("127.0.0.1", 0))
    server.listen(4)
    port = server.getsockname()[1]
    held = []

    def accept():
        while True:
            try:
                connection, _ = server.accept()
            except OSError:
                return
            held.append(connection)

    threading.Thread(target=accept, daemon=True).start()
    env = dict(env, KELVIN_ATTACH_TOKEN="0" * 64)
    client = Client([kelvin, "mcp", "--attach", str(port)], env)
    try:
        init = client.initialize()
        size, tools = client.list_tools()
    finally:
        client.close()
        server.close()
    return len((init.get("instructions") or "").encode()), size, tools


def pick(project):
    folder = os.path.dirname(project)
    scratch = tempfile.mkdtemp(prefix="attach-text-")
    target = os.path.join(scratch, "board")
    shutil.copytree(folder, target)
    return os.path.join(target, os.path.basename(project)), scratch


def sequence(project):
    wide = 'const ids = kelvin.find({kind:"track"}).slice(0, 20).map(t => t.id); kelvin.apply("board_item.set_track_via_properties", {selection: ids, width: mm(0.4)}); return {n: ids.length}'
    classes = 'const net = kelvin.find({kind:"track"})[0].net; kelvin.apply("net_classes.set", {preserve: true, classes: [{name: "Power", track_width: mm(0.4), clearance: mm(0.2)}], patterns: [{pattern: net, netclass: "Power"}]}); return net'
    return [
        ("open", "open", {"path": project}),
        ("search exact track props", "search", {"query": "board_item.set_track_via_properties", "detail": True, "limit": 1}),
        ("search exact edit_zone", "search", {"query": "board.edit_zone", "detail": True, "limit": 1}),
        ("search exact autoroute", "search", {"query": "board.autoroute", "detail": True, "limit": 1}),
        ("search exact net_classes.set", "search", {"query": "net_classes.set", "detail": True, "limit": 1}),
        ("search layout verbs", "search", {"query": "align distribute place footprints"}),
        ("search ripup", "search", {"query": "ripup tracks; assign net to net class; pour ground", "detail": True}),
        ("search guide:design", "search", {"query": "guide:design"}),
        ("search guide:settings", "search", {"query": "guide:settings"}),
        ("do widen tracks", "do", {"code": wide}),
        ("do net_classes.set preserve", "do", {"code": classes}),
        ("do save", "do", {"save": True}),
        ("do save + deliver", "do", {"save": True, "deliver": {"folder": "fab"}}),
    ]


def main():
    parser = argparse.ArgumentParser(description="Measure what Kelvin's agent text costs, deterministically (bytes; tokens are bytes/4 as tools/ax/mcp_session.py counts them).")
    parser.add_argument("--kelvin", required=True)
    parser.add_argument("--project", required=True, help="a .kicad_pro with a routed board; copied before use")
    parser.add_argument("--json", help="write the numbers to this file")
    parser.add_argument("--show", action="store_true", help="print each reply")
    parser.add_argument("--surface", help="write the local instructions and tool entries to this file")
    options = parser.parse_args()
    env = dict(os.environ, KELVIN_OFFLINE="1")
    env.pop("KELVIN_MCP_TOOLS", None)
    rows = {}
    client = Client([options.kelvin, "mcp"], env)
    init = client.initialize()
    instructions = len((init.get("instructions") or "").encode())
    size, tools = client.list_tools()
    if options.surface:
        json.dump({"instructions": init.get("instructions"), "tools": tools}, open(options.surface, "w"), indent=1)
    rows["local instructions"] = instructions
    rows["local tools/list"] = size
    for tool in tools:
        rows[f"local tool {tool['name']}"] = len(json.dumps(tool, separators=(",", ":")).encode())
    attached_instructions, attached_size, _ = attached_startup(options.kelvin, env)
    rows["attached instructions"] = attached_instructions
    rows["attached tools/list"] = attached_size
    project, scratch = pick(options.project)
    try:
        for label, name, arguments in sequence(project):
            text, failed = client.call(name, arguments)
            rows[f"reply {label}"] = len(text.encode())
            if failed:
                rows[f"reply {label}"] = -len(text.encode())
            if options.show:
                print(f"--- {label} ({len(text.encode())} B){' ERROR' if failed else ''}\n{text}\n")
    finally:
        client.close()
        shutil.rmtree(scratch, ignore_errors=True)
    width = max(len(name) for name in rows)
    for name, value in rows.items():
        mark = " (error reply)" if value < 0 else ""
        print(f"{name:<{width}}  {abs(value):>7} B  ~{abs(value) // 4:>6} tok{mark}")
    local = rows["local instructions"] + rows["local tools/list"]
    attached = rows["attached instructions"] + rows["attached tools/list"]
    print(f"{'startup local (instructions + tools/list)':<{width}}  {local:>7} B  ~{local // 4:>6} tok")
    print(f"{'startup attached (instructions + tools/list)':<{width}}  {attached:>7} B  ~{attached // 4:>6} tok")
    if options.json:
        with open(options.json, "w") as out:
            json.dump(rows, out, indent=1)


if __name__ == "__main__":
    sys.exit(main())

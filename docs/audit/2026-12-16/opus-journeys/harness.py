"""Drive a Kelvin binary over MCP stdio and the shell with isolated settings, and log every call.

No model runs. Each journey is a scripted agent that follows the installed guide. The log records
what each call sent and returned, so a forced extra call shows up as a separate row.
"""
import base64
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import time
from threading import Timer

CALL_SECONDS = 300


def isolated_env(root):
    root = Path(root)
    home = root / "home"
    for sub in ["", ".config", ".cache", ".local/share", "kelvin", "kicad-config", "kicad-cache", ".claude", "tmp"]:
        (home / sub).mkdir(parents=True, exist_ok=True)
    env = {k: v for k, v in os.environ.items() if not k.startswith(("KELVIN_", "KICAD"))}
    env.update(HOME=str(home), USERPROFILE=str(home), XDG_CONFIG_HOME=str(home / ".config"), XDG_CACHE_HOME=str(home / ".cache"),
               XDG_DATA_HOME=str(home / ".local/share"), KELVIN_CONFIG_HOME=str(home / "kelvin"), KICAD_CONFIG_HOME=str(home / "kicad-config"),
               KICAD_CACHE_HOME=str(home / "kicad-cache"), TMPDIR=str(home / "tmp"), KELVIN_OFFLINE="1", CLAUDE_CONFIG_DIR=str(home / ".claude"),
               KICAD_STOCK_DATA_HOME=os.environ.get("JOURNEY_STOCK", "/Applications/KiCad/KiCad.app/Contents/SharedSupport"))
    return env


def png_size(b64):
    raw = base64.b64decode(b64[:64] + "=" * (-len(b64[:64]) % 4))
    if raw[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    w, h = struct.unpack(">II", raw[16:24])
    return [w, h]


class Log:
    def __init__(self, name):
        self.name, self.rows = name, []

    def add(self, **row):
        row["n"] = len(self.rows)
        self.rows.append(row)
        return row

    def turn_breaks(self):
        return sum(1 for r in self.rows if r.get("turn", True))


class Reply:
    def __init__(self, result, seconds):
        content = result.get("content", [])
        self.text = "\n".join(b["text"] for b in content if b["type"] == "text")
        self.sizes = [png_size(b["data"]) for b in content if b["type"] == "image"]
        self.image_b64 = sum(len(b.get("data", "")) for b in content if b["type"] == "image")
        self.error = bool(result.get("isError"))
        self.seconds = seconds
        self.raw = result
        self.pngs = [b["data"] for b in content if b["type"] == "image"]

    def image_tokens(self):
        return sum((w * h + 749) // 750 for w, h in (s for s in self.sizes if s))


class Mcp:
    def __init__(self, exe, cwd, env, log, flags=(), extra_env=None):
        self.exe, self.cwd, self.env, self.log, self.flags = str(exe), str(cwd), dict(env), log, list(flags)
        if extra_env:
            self.env.update(extra_env)
        self.ids = 0

    def __enter__(self):
        self.process = subprocess.Popen([self.exe, "mcp", *self.flags], cwd=self.cwd, env=self.env, text=True, encoding="utf-8",
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        init = self.rpc("initialize", dict(protocolVersion="2025-06-18", capabilities={}, clientInfo=dict(name="journeys", version="1")))
        self.instructions = init.get("instructions", "")
        self.send(dict(jsonrpc="2.0", method="notifications/initialized", params={}))
        listed = self.rpc("tools/list", {})
        self.tools_bytes = len(json.dumps(listed, ensure_ascii=False, separators=(",", ":")).encode())
        self.tools = [t["name"] for t in listed["tools"]]
        self.next_cursor = listed.get("nextCursor")
        self.log.add(kind="startup", flags=self.flags, instructions_bytes=len(self.instructions.encode()), tools_bytes=self.tools_bytes, tools=len(self.tools), turn=False)
        return self

    def __exit__(self, *_):
        try:
            self.process.stdin.close()
            self.process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            self.process.kill()
            self.process.wait()

    def send(self, message):
        print(json.dumps(message), file=self.process.stdin, flush=True)

    def rpc(self, method, params):
        self.ids += 1
        timer = Timer(CALL_SECONDS, self.process.kill)
        timer.start()
        try:
            self.send(dict(jsonrpc="2.0", id=self.ids, method=method, params=params))
            for line in self.process.stdout:
                message = json.loads(line)
                if message.get("id") == self.ids:
                    if "error" in message:
                        return dict(content=[dict(type="text", text="RPC " + json.dumps(message["error"]))], isError=True)
                    return message["result"]
            raise RuntimeError("server exited before replying to " + method)
        finally:
            timer.cancel()

    def call(self, tool, why="", forced=None, turn=True, **arguments):
        start = time.monotonic()
        reply = Reply(self.rpc("tools/call", dict(name=tool, arguments=arguments)), time.monotonic() - start)
        for i, data in enumerate(reply.pngs):
            (Path(self.cwd).parent / f"img-{len(self.log.rows):02}-{i}.png").write_bytes(base64.b64decode(data))
        self.log.add(kind="mcp", tool=tool, args=arguments, request_bytes=len(json.dumps(arguments, ensure_ascii=False).encode()), text=reply.text,
                     reply_bytes=len(reply.text.encode()), images=reply.sizes, image_tokens=reply.image_tokens(), error=reply.error,
                     seconds=round(reply.seconds, 2), why=why, forced=forced, turn=turn)
        return reply


def shell(log, env, cwd, argv, why="", forced=None, turn=True, timeout=300, stdin=None):
    start = time.monotonic()
    got = subprocess.run([str(a) for a in argv], cwd=str(cwd), env=env, capture_output=True, text=True, timeout=timeout, input=stdin)
    text = got.stdout + (("\n[stderr]\n" + got.stderr) if got.stderr.strip() else "")
    log.add(kind="shell", argv=[str(a) for a in argv], text=text, reply_bytes=len(text.encode()), exit=got.returncode, error=got.returncode != 0,
            seconds=round(time.monotonic() - start, 2), why=why, forced=forced, turn=turn)
    return got


def copy_demo(name, dest):
    source = Path(os.environ.get("JOURNEY_DEMOS", str(Path.home() / "kelvin-ref/kicad/demos"))) / name
    shutil.copytree(source, dest, ignore=shutil.ignore_patterns("*-backups", "*.kicad_prl", "fp-info-cache"))
    for path in [Path(dest), *Path(dest).rglob("*")]:
        path.chmod(path.stat().st_mode | 0o200)
    return Path(dest)


def summarize(log):
    calls = [r for r in log.rows if r["kind"] in ("mcp", "shell")]
    return dict(journey=log.name, calls=len(calls), turns=sum(1 for r in calls if r.get("turn", True)), errors=sum(1 for r in calls if r["error"]),
                forced=[dict(n=r["n"], forced=r["forced"]) for r in calls if r.get("forced")], reply_bytes=sum(r["reply_bytes"] for r in calls),
                image_tokens=sum(r.get("image_tokens", 0) for r in calls))

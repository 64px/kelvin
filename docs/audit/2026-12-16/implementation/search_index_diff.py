"""Compare `search` replies of two `kelvin` binaries and time one warmed repeated search."""
import argparse
import json
from pathlib import Path
import subprocess
import time

AX = Path(__file__).resolve().parents[4] / "crates/engine/src/ax"
NEEDS = {"search_needs.tsv": 0, "search_needs_dev.tsv": 1,"search_needs_compound.tsv": 0, "search_needs_controls.tsv": 0, "search_needs_script_dev.tsv": 2}
TIMED = "refill zones; move footprint field text; set track width"


def queries():
    for name, column in NEEDS.items():
        for line in (AX / name).read_text(encoding="utf-8").splitlines():
            yield line.split("\t")[column]


class Server:
    def __init__(self, binary):
        self.process = subprocess.Popen([binary, "mcp"], text=True, encoding="utf-8", stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.ids = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "search-diff", "version": "1"}})

    def rpc(self, method, params):
        self.ids += 1
        print(json.dumps({"jsonrpc": "2.0", "id": self.ids, "method": method, "params": params}), file=self.process.stdin, flush=True)
        while True:
            reply = json.loads(self.process.stdout.readline())
            if reply.get("id") == self.ids:
                return reply.get("result", reply.get("error"))

    def search(self, query, detail=False):
        return self.rpc("tools/call", {"name": "search", "arguments": {"query": query, "detail": detail}})


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before")
    parser.add_argument("after")
    parser.add_argument("--repeats", type=int, default=200)
    args = parser.parse_args()
    before, after = Server(args.before), Server(args.after)
    asked = [(query, detail) for query in queries() for detail in (False, True)]
    differing = [(query, detail) for query, detail in asked if before.search(query, detail) != after.search(query, detail)]
    print(f"replies compared: {len(asked)}, differing: {len(differing)}")
    for query, detail in differing[:20]:
        print(f"  differs: detail={detail} {query}")
    for label, server in (("before", before), ("after", after)):
        server.search(TIMED)
        started = time.perf_counter()
        for _ in range(args.repeats):
            server.search(TIMED)
        print(f"{label}: {(time.perf_counter() - started) * 1000 / args.repeats:.2f} ms per warmed search, {args.repeats} calls")
    for server in (before, after):
        server.process.stdin.close()
        server.process.wait(timeout=60)
    raise SystemExit(1 if differing else 0)


if __name__ == "__main__":
    main()

"""Read the compiled Kelvin registry, discover live methods and check public help without doing design work."""
import argparse
from collections import Counter
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "2026-12-14"))
from workflows import Session

REPO = Path(__file__).resolve().parents[3]


def run(exe, root, *args):
    return subprocess.run([exe, *args], cwd=root, capture_output=True, encoding="utf-8", timeout=45)


def recovery(api, names):
    sizes, missed = [], []
    for name in sorted(names):
        middle = len(name) // 2
        unknown = name[:middle] + name[middle] + name[middle:]
        if unknown in names:
            unknown = name + "_"
        assert unknown not in names
        failure = api.call(unknown)
        assert failure.error, (unknown, failure.text[:200])
        sizes.append(failure.bytes)
        if name not in re.findall(r"[\w-]+", failure.text[:512]):
            missed.append(name)
    return dict(attempts=len(sizes), total_bytes=sum(sizes), max_bytes=max(sizes), missed=missed)


def script_help(api, docs, methods, ops):
    gaps = {}
    for start in range(0, len(docs), 20):
        names = [doc["name"] for doc in docs[start:start+20]]
        code = """
          return JSON.stringify(NAMES.map(key => {
            try {
              const found = kelvin.help(/^[A-Z]/.test(key) ? 'type:' + key : key);
              if (found.name !== key || !(found.about || found.description)) return found.name || "undocumented";
              if (METHODS.includes(key) && !found.signature?.startsWith(key+"(")) return "missing signature";
              if (OPS.includes(key)) {
                if (!found.guide?.returns) return "missing reply";
                if (!found.guide.example && !found.guide.call) return "missing invocation";
              }
              return null;
            } catch (error) { return error.reason || String(error); }
          }));
        """.replace("NAMES", json.dumps(names))
        code = code.replace("METHODS", json.dumps(sorted(set(names) & set(methods))))
        code = code.replace("OPS", json.dumps(sorted(set(names) & set(ops))))
        answers = api.call(code=code).value()
        gaps.update({n: a for n, a in zip(names, answers, strict=True) if a is not None})
    return gaps


def exact_search(api, operations):
    faults = {}
    for key, _ in operations.values():
        reply = api.call("search", query=key, detail=True)
        text = reply.text
        # TOON uses a table if the result has no nested fields.
        table = "results[1]{" in text
        exact = ("  " + key + ",") in text if table else ("- name: " + key + "\n") in text
        def shows(field):
            return field in text.split("}:", 1)[0].split("{")[-1].split(",") if table else ("    " + field + ": ") in text
        if reply.error or not exact or not shows("returns") or not (shows("call") or shows("example")):
            faults[key] = text[:180]
    return faults


def pages(api, listed):
    params = {"_meta": {"dev.trykelvin/tools": {"limit": 31}}}
    seen = []
    cursors = set()
    while True:
        reply = api.rpc("tools/list", params)
        assert 1 <= len(reply["tools"]) <= 31
        seen.extend(reply["tools"])
        if "nextCursor" not in reply:
            break
        cursor = reply["nextCursor"]
        assert cursor not in cursors
        cursors.add(cursor)
        params = {"cursor": cursor}
    assert seen == listed


def inspect_cli(exe, work, registry):
    root = run(exe, work, "--help")
    assert root.returncode == 0, root.stderr
    paths = set(registry["cli"])
    custom = (REPO / "crates/ax/src/cli/mod.rs").read_text(encoding="utf-8")
    paths.update("kelvin " + s for s in re.findall(r'^    \("([\w -]+)", "', custom, re.M))
    groups = {parent: {p.split()[len(parent.split())] for p in paths if p.startswith(parent + " ")}
              for parent in registry["cli"]}
    paths.update(["kelvin pcb render --studio", "kelvin pcb export glb --studio", "kelvin pcb export pcb3d",
                  "kelvin mcp --attach", "kelvin api serve", "kelvin fab", "kelvin sim", "kelvin sch sim"])
    commands = json.loads(run(exe, work, "ax", "--help", "--json").stdout)["commands"]
    paths.update(" ".join(row["command"].split()[:3]) for row in commands)
    plugin = (REPO / "crates/ax/src/plugin.rs").read_text(encoding="utf-8")
    paths.update("kelvin plugin " + s for s in re.findall(r'^        "([\w-]+)" => ', plugin, re.M))
    lib = run(exe, work, "lib", "--help")
    paths.update("kelvin lib " + s for s in re.findall(r"kelvin lib ([\w-]+)", lib.stdout + lib.stderr))
    results = {}
    for path in sorted(paths):
        words = path.split()[1:]
        help_run = run(exe, work, *words, "--help")
        output = (help_run.stdout + help_run.stderr).strip()
        missing = sorted(child for child in groups.get(path, ()) if not re.search(
            r"(?m)^\s+(?:(?:" + re.escape(path[7:]) + r"|"+re.escape(path)+r") )?" + re.escape(child) + r"(?:\s|$)", output))
        if missing:
            print("missing from", path, missing)
        results[path] = dict(missing=missing, exit=help_run.returncode, size=len(output.encode()), usage=output.split("\n")[0][:140],
                             branded=bool(re.search(r"\bkicad[- ]cli\b", output)))
    return results


def surfaces(exe, work, registry):
    tools, mistakes = {}, {}
    for mode in ("default", "legacy", "full"):
        session = Session(work, graded=True, executable=exe)
        session.env = dict(os.environ, KELVIN_MCP_TOOLS=mode if mode == "legacy" else "")
        if mode == "full":
            session.flags = ["--full-tools"]
        with session as api:
            listed = api.rpc("tools/list", {})["tools"]
            if mode == "full":
                pages(api, listed)
            table = tools[mode] = {}
            for tool in listed:
                name, schema = tool["name"], tool["inputSchema"]
                assert name not in table and tool.get("description"), name
                fields = schema.get("properties", {})
                required = schema.get("required", [])
                assert not set(required).difference(fields), name
                table[name] = {"fields": sorted(fields), "required": sorted(required),
                               "closed": schema.get("additionalProperties") is False,
                               "hints": sorted(tool.get("annotations", {}))}
            mistakes[mode] = recovery(api, table)
            if mode == "default":
                reply = api.call(path="proof", create=True, code="""
                    const found = [];
                    function walk(obj, base) {
                      for (const key of Object.keys(obj)) {
                        const fn = obj[key], name = base + "." + key;
                        if (typeof fn === "function") found.push(name);
                        if (fn && ["function", "object"].includes(typeof fn)) walk(fn, name);
                      }
                    }
                    walk(kelvin, "kelvin");
                    return JSON.stringify(found.sort());
                """)
                methods = reply.value()
                assert len(set(methods)) == len(methods)
                gaps = script_help(api, registry["docs"], methods, [name for name, _ in registry["ops"].values()])
                faults = exact_search(api, registry["ops"])
    assert not set(registry["ops"]).difference(tools["full"])
    return tools, methods, mistakes, gaps, faults


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kelvin", type=Path)
    parser.add_argument("registry", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    exe = args.kelvin.resolve(strict=True)
    registry = json.loads(args.registry.read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        os.environ.update({key:tmp for key in ("HOME", "USERPROFILE", "APPDATA", "LOCALAPPDATA",
                                             "XDG_CONFIG_HOME", "KELVIN_CONFIG_HOME")})
        os.environ["KELVIN_OFFLINE"] = "1"
        tools, methods, mistakes, gaps, faults = surfaces(exe, work, registry)
        cli = inspect_cli(exe, work, registry)
    docs = {doc["name"]: doc["via"] for doc in registry["docs"]}
    assert len(docs) == len(registry["docs"])
    assert set(methods).issubset(docs), set(methods).difference(docs)
    ipc = {}
    for source in sorted((REPO / "crates/api/src").rglob("*.rs")):
        for name in re.findall(r'"(kiapi\.[\w.]+)"\s*=>', source.read_text(encoding="utf-8")):
            ipc.setdefault(name, []).append(source.relative_to(REPO).as_posix())
    inventory = dict(tools=tools, methods=methods, cli=cli, docs=docs, ops=registry["ops"], ipc=ipc,
                     mistakes=mistakes, help_gaps=gaps, search_gaps=faults)
    print("Exact engine lookup failures", len(faults), list(faults)[:5])
    print("missing script help by calling convention", Counter(docs[name] for name in gaps))
    args.output.write_text(json.dumps(inventory, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print("MCP", {m: len(t) for m,t in tools.items()}, "methods", len(methods), "IPC",len(ipc))
    print("registry", Counter(docs.values()), "engine", Counter(kind for _,kind in registry["ops"].values()))
    print("help",len(cli), "wrong executable", sum(row["branded"] for row in cli.values()))
    print("nonzero help exits", [k for k,v in cli.items() if v["exit"]])
    print("full MCP beyond engine", sorted(set(tools["full"]).difference(registry["ops"])))
    for mode, row in mistakes.items():
        print(mode, "correction in first 512 characters", row["attempts"]-len(row["missed"]), "of",
              row["attempts"], "max bytes", row["max_bytes"], "total bytes", row["total_bytes"])


    if faults or gaps or any(row["exit"] or row["branded"] or row["missing"] for row in cli.values()) or any(row["missed"] or row["max_bytes"] > 512 for row in mistakes.values()):
        raise SystemExit(1)


if __name__ == "__main__":
    main()

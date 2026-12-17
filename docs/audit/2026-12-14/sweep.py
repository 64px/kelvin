"""Check how agents discover, project and reuse a design through the shell and MCP."""
import argparse
import json
import os
from pathlib import Path
import shutil
from statistics import median
import subprocess
import tempfile

from inspection import files, snapshot
from workflows import BOARD, PROJECT, Session


NAMES = ["kelvin.footprints", "kelvin.connections", "kelvin.symbols"]


def catalogue(session, expected):
    tools = session.rpc("tools/list", {})["tools"]
    names = {tool["name"] for tool in tools}
    assert len(names) == len(tools) and expected <= names, names
    for tool in tools:
        schema = tool["inputSchema"]
        assert set(schema.get("required", [])) <= schema.get("properties", {}).keys(), tool
    return len(names)


def script_catalogue(api):
    script = """
      const names = [], lost = [];
      function walk(obj, prefix) {
        for (const key of Object.keys(obj)) {
          const name = prefix + "." + key;
          const item = obj[key];
          if (typeof item === "function") {
            names.push(name);
            try {
              const doc = kelvin.help(name);
              if (doc.name !== name || !doc.about) lost.push(name);
            } catch (_) { lost.push(name); }
          }
          if (typeof item === "function" || (item && typeof item === "object")) walk(item, name);
        }
      }
      walk(kelvin, "kelvin");
      return JSON.stringify({names,lost});
    """
    result = api.call(code=script).value()
    assert not result["lost"], result
    units = api.call(code="return JSON.stringify([kelvin.mm(2.54),kelvin.mil(100),kelvin.toMm(2540000),kelvin.toMil(2540000)])")
    assert units.value() == [2540000,2540000,2.54,100]
    names = result["names"]
    assert len(names) >= 72 and len(set(names)) == len(names)
    for start in range(0,len(names),8):
        group = names[start:start+8]
        cursor = 0
        while cursor < len(group):
            batch = api.call("search", query="; ".join(group), format="json", **{"from":cursor})
            data = json.loads(batch.text)
            got = [row["name"] for row in data["results"]]
            assert got and got == group[cursor:cursor+len(got)], data
            cursor += len(got)
            assert data.get("next_from", len(group)) == cursor, data
    print("help and batched search match", len(names), "runtime methods")


def library_pages(api, root):
    expected = {f"footprints:{file.stem}" for file in (root / "footprints.pretty").glob("*.kicad_mod")}
    assert len(expected) > 4
    directory = api.call(code="""
      const list = kelvin.lib.libraries;
      const names = [];
      let from = 0, total;
      for (;;) {
        const p = list({kind:"footprint", from, limit:13, counts:false});
        if (p.libraries.length > 13 || p.libraries.some(r => r.kind !== "footprint" || "count" in r))
          throw Error("wrong metadata page");
        names.push(...p.libraries.map(r => r.name));
        if (!from) total = names.length + (p.more || 0);
        if (total !== names.length + (p.more || 0)) throw Error("lost rows");
        if (!p.more) {
          if (p.next_from !== undefined) throw Error("extra page");
          break;
        }
        if (p.next_from !== names.length || p.next_from <= from) throw Error("bad cursor");
        from = p.next_from;
      }
      const local = list({kind:"footprint", match:"FOOTPRINTS"}).libraries.find(r => r.name === "footprints");
      return JSON.stringify({total, distinct:new Set(names).size, project:names.includes("footprints"), count:local?.count});
    """)
    assert not directory.error, directory.text
    summary = directory.value()
    assert summary["project"] and summary["count"] == len(expected), summary
    assert summary["total"] == summary["distinct"], summary
    assert api.call(code="return kelvin.lib.libraries({limit:0})").error
    print("visible footprint libraries", summary["total"], "project count", summary["count"])
    ids = []
    candidates = []
    while True:
        options = dict(kind="footprint", library="footprints", limit=4)
        script = f"""
          const options = {json.dumps(options)};
          const start = {len(ids)};
          const cards = kelvin.lib.find("", {{...options, from:start}});
          const raw = kelvin.query("library.search", {{...options, offset:start}});
          if (raw.offset !== start || raw.total !== cards.total || raw.next_offset !== cards.next_from ||
              JSON.stringify(raw.hits.map(h => h.lib_id)) !== JSON.stringify(cards.hits.map(h => h.id)))
            throw Error("different ranked pages");
          const page = kelvin.query("footprint.candidates", {{library:options.library, by_library:true, offset:start, limit:options.limit}});
          return JSON.stringify({{
            ids:cards.hits.map(h => h.id), total:cards.total, next:cards.next_from,
            project:cards.hits.every(h => h.project), page:page.footprints.map(h => h.id),
            offset:page.offset, more:page.next_offset, count:page.total
          }});
        """
        result = api.call(code=script).value()
        assert result["project"] and result["offset"] == len(ids), result
        assert result["total"] == result["count"] == len(expected), result
        assert result["ids"] and len(result["ids"]) <= options["limit"], result
        ids.extend(result["ids"])
        candidates.extend(result["page"])
        if len(ids) == len(expected):
            assert "next" not in result and "more" not in result, result
            break
        assert len(ids) == result["next"] == result["more"] < len(expected), result
    assert len(ids) == len(set(ids)) and set(ids) == expected
    assert len(candidates) == len(expected) and set(candidates) == expected
    script = """
      const symbol = kelvin.lib.find("+1V8", {library:"RobotProtos",kind:"symbol"});
      const missing = kelvin.lib.find("+1V8", {library:"MissingLibrary",kind:"symbol"});
      const hit = kelvin.query("library.search", {kind:"footprint",library:"footprints",text:"1005_C",limit:1});
      return JSON.stringify([symbol.hits[0].id,hit.hits[0].lib_id,missing.total,missing.unread]);
    """
    result = api.call(code=script).value()
    assert result[:3] == ["RobotProtos:+1V8","footprints:1005_C",0], result
    assert any("MissingLibrary" in problem for problem in result[3]), result
    print("scoped search, missing library and", len(ids), "project footprints passed")


def compare_candidates(baseline, current, root):
    filters = [
        dict(library="Resistor_SMD"),
        dict(library="Resistor_SMD", offset=3),
        dict(library="bad-library-name"),
        dict(library="Capacitor_SMD", text="0603"),
        dict(library="Resistor_SMD", reference="R1", by_pin_count=True),
    ]
    times = [[], []]
    reference = None
    for order in [(0, 1), (1, 0), (0, 1)]:
        for index in order:
            with Session(root, graded=True, executable=(baseline, current)[index]) as api:
                api.open()
                pages, elapsed = [], []
                for scope in filters:
                    options = json.dumps(dict(by_library=True, limit=3, **scope))
                    reply = api.call(wait=230, limit=245,
                                     code=f'return JSON.stringify(kelvin.query("footprint.candidates",{options}))')
                    assert not reply.error, reply.text
                    pages.append(reply.value())
                    elapsed.append(reply.seconds * 1000)
                if reference is None:
                    reference = pages
                    assert [page["total"] > 0 for page in pages] == [True, True, False, True, True]
                assert pages == reference, "candidate identities, order, counts or cursor changed"
                times[index].append(elapsed)
    for scope, before, after in zip(filters, zip(*times[0]), zip(*times[1])):
        print(scope, "median ms", round(median(before), 2), "->", round(median(after), 2))


def broken_library(exe, root):
    source = root / "footprints.pretty"
    unavailable = root / "unavailable.pretty"
    source.rename(unavailable)
    try:
        with Session(root, graded=True, executable=exe) as api:
            api.open()
            result = api.call(code="""
              const row = kelvin.lib.libraries({match:"footprints", kind:"footprint"})
                .libraries.find(r => r.name === "footprints");
              return JSON.stringify(row);
            """).value()
            assert "count" not in result and "footprints.pretty" in result["unread"], result
    finally:
        unavailable.rename(source)
    print("unreadable library distinguished from an empty catalog")


def mcp(exe, root):
    with Session(root, graded=True, executable=exe) as api:
        assert catalogue(api, {"open", "do", "render", "search"}) == 4
        batch = api.call("search", query="; ".join(NAMES), format="json")
        answer = json.loads(batch.text)
        assert answer["matches"] == 3 and [r["name"] for r in answer["results"]] == NAMES, answer
        assert all("function " in r["about"] for r in answer["results"]), answer
        first = api.call(path=PROJECT, code="return kelvin.footprints()", select="/*/reference")
        key = snapshot(first)
        script_catalogue(api)
        names = api.call(job=key, select="/*/reference").value()
        assert len(names) == 94 and set(names) >= {"D4", "J7", "U1", "R1"}
        assert first.has("result[94]: " + ",".join(names)), first.text
        assert api.call(job=key, select="/0/value").value() == "TVS"
        miss = api.call(code="return kelvin.footprints()", select="/*/unknown")
        assert "selection_error:" in miss.text and api.call(job=snapshot(miss), select="/*/reference").value() == names
        check = api.call(code='return JSON.stringify(["Footprint","type:Footprint","kelvin.footprints()"].map(x=>kelvin.help(x).name))')
        assert check.value() == ["Footprint","Footprint","kelvin.footprints"]
        error = api.call(code='try {kelvin.query("board.tracks",{net:"GND"})} catch(e) {return JSON.stringify([e.reason,e.effects.memory,e.next])}')
        assert error.value() == ["unknown_name", "unchanged", 'kelvin.find({kind: "track", net: "GND"})'], error.text
        tracks = api.call(code='return kelvin.find({kind: "track", net: "GND"}).length')
        assert tracks.value() == 219, tracks.text
        page = api.call(code='return kelvin.query("items",{kind:"segment",document:"StickHub.kicad_pcb",limit:1,offset:1111})')
        assert page.has("next_offset: 1112", "total: 1113"), page.text
        library_pages(api, root)
        print("default MCP", len(names), "references in", first.bytes, "bytes, three contracts in", batch.bytes, "bytes")
    for mode in ("legacy", "full"):
        session = Session(root, graded=True, executable=exe)
        if mode == "legacy":
            session.env = dict(os.environ, KELVIN_MCP_TOOLS="legacy")
        else:
            session.flags = ["--full-tools"]
        with session as api:
            count = catalogue(api, {"open", "summary", "execute", "render"})
            api.open()
            summary = api.call("summary")
            assert not summary.error and "94" in summary.text, summary.text[:400]
            rows = dict(kind="segment", document=BOARD, offset=1111, limit=1)
            page = api.call("execute", code=f'return kelvin.query("items",{json.dumps(rows)})')
            assert page.has("next_offset: 1112", "total: 1113"), page.text
            if mode == "full":
                raw = json.loads(api.call("items", **rows).text)
                assert raw["next_offset"] == 1112 and raw["total"] == 1113
                rows["offset"] = raw["next_offset"]
                last = json.loads(api.call("items", **rows).text)
                assert "next_offset" not in last and last["items"][0]["id"] != raw["items"][0]["id"]
            print(mode, count, "tools, opened and read StickHub")


def shell(exe, root):
    def ax(*args, fail=False):
        proc = subprocess.run([exe, "ax", *args, "--json"], cwd=root, capture_output=True,
                              encoding="utf-8", timeout=90)
        assert proc.returncode == int(fail), (proc.stdout, proc.stderr)
        return json.loads(proc.stderr if fail else proc.stdout)

    assert ax("search", ";".join(NAMES))["matches"] == len(NAMES)
    assert ax("query","setup","--args",'{"page":"constraints"}',"--project",PROJECT)["min_clearance"] == 150000
    contract = ax("search", "items")["results"][0]["args"]
    assert any(row.startswith("offset?: int.") for row in contract), contract
    for kind, total in [("footprint",94), ("segment",1113)]:
        params = dict(kind=kind, document=BOARD, limit=89)
        rows = []
        while True:
            page = ax("query", "items", "--args", json.dumps(params), "--project", PROJECT)
            assert page["offset"] == len(rows) and page["total"] == total
            rows.extend(page["items"])
            if "next" not in page:
                assert "next_offset" not in page
                break
            params = page["next"][0]["args"]["args"]
            assert page["items"] and params == dict(kind=kind, document=BOARD, offset=len(rows), limit=89)
            assert len(rows) == page["next_offset"] < total
        assert len(rows) == len({r["id"] for r in rows}) == total
    error = ax("query", "board.tracks", "--args", '{"net":"GND"}', "--project", PROJECT, fail=True)
    hint = error["next"][0]
    assert hint["tool"] == "find" and hint["args"] == {"kind":"track","net":"GND"}
    assert ax("find","--kind","track","--net","GND","--project",PROJECT)["matches"] == 219
    final = ax("review","--from","1","--box","130,70,175,133","--project",PROJECT)
    assert not any(row["tool"] == "check" for row in final.get("next", [])), final
    found = ax("find","--kind","field","--text","D4","--project",PROJECT)
    assert {row["on"] for row in found["fields"]} == {"schematic", "board"}
    for op in ["item.move", "vcs.log"]:
        assert ax("query",op,"--project",PROJECT,fail=True)["error"] == "refused"
    print("shell setup, fields, paging and access refusals passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("exe", type=Path)
    parser.add_argument("stickhub", type=Path)
    parser.add_argument("--baseline", type=Path, help="compare footprint candidates with this earlier executable")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        os.environ.update({key:tmp for key in ("HOME","USERPROFILE","APPDATA","LOCALAPPDATA","XDG_CONFIG_HOME","KELVIN_CONFIG_HOME")})
        os.environ["KELVIN_OFFLINE"] = "1"
        os.environ.pop("KELVIN_MCP_TOOLS", None)
        root = Path(tmp)/"copy"
        shutil.copytree(args.stickhub, root)
        before = files(root)
        if args.baseline:
            compare_candidates(args.baseline.resolve(), args.exe.resolve(), root)
            assert files(root) == before, "candidate comparison changed the project"
        for step in (mcp, shell, broken_library):
            step(args.exe.resolve(), root)
            assert files(root) == before, f"{step.__name__} changed the project"

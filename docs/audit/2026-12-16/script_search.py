"""Rank one plain-language need per script call through a live `kelvin mcp` server and report the misses (K-JS-05)."""
import argparse
import json
from pathlib import Path
import re
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "2026-12-14"))
from workflows import Session

REPO = Path(__file__).resolve().parents[3]
AX = REPO / "crates/engine/src/ax"
NEEDS = AX / "search_needs_script_dev.tsv"
TYPES = REPO / "crates/plugins/kelvin.d.ts"
INTERFACES = {"KelvinExport": "kelvin.export", "KelvinParts": "kelvin.parts", "KelvinSim": "kelvin.sim"}
SPLITS_A_QUERY = re.compile(r"[;,]| then | and | without | but |^(?:do not|don't|dont|never) ", re.I)


def declared(source):
    calls, scopes = set(), []
    for line in map(str.strip, re.sub(r"/\*.*?\*/", "", source, flags=re.S).splitlines()):
        scope = re.match(r"(?:declare )?(namespace|const|interface) (\w+)\b.*\{$", line)
        if scope:
            kind, name = scope.groups()
            if kind == "interface":
                scopes.append(INTERFACES.get(name))
            else:
                scopes.append(f"{scopes[-1]}.{name}" if scopes and scopes[-1] else name)
        elif line.startswith("}"):
            if scopes:
                scopes.pop()
        elif scopes and scopes[-1]:
            member = re.match(r"(?:function )?(\w+)(?:<[^()]*>)?\(", line)
            if member:
                calls.add(f"{scopes[-1]}.{member[1]}")
        else:
            top = re.match(r"declare function (\w+)", line)
            if top:
                calls.add(top[1])
    return calls


def words(text):
    return frozenset(re.findall(r"\w+", text.lower()))


def load(calls):
    rows, problems, covered = [], [], {}
    others = {words(column): path.name
              for path in AX.glob("search_needs*.tsv") if path != NEEDS
              for line in path.read_text(encoding="utf-8").splitlines()
              for column in line.split("\t") if len(column.split()) > 2}
    seen = set()
    for number, line in enumerate(NEEDS.read_text(encoding="utf-8").splitlines(), 1):
        columns = line.split("\t")
        if len(columns) != 4 or columns[1] not in ("read", "change"):
            problems.append(f"line {number}: want calls, read|change, need, also")
            continue
        names, effect, need, also = columns[0].split(), columns[1], columns[2], columns[3].split()
        also = [] if also == ["-"] else also
        rows.append((names, effect, need, names + also))
        for name in names:
            if name in covered:
                problems.append(f"line {number}: {name} already has a need on line {covered[name]}")
            covered[name] = number
        problems += [f"line {number}: {name} is not declared" for name in names + also if name not in calls]
        if words(need) in seen:
            problems.append(f"line {number}: repeats a need of this file")
        seen.add(words(need))
        if words(need) in others:
            problems.append(f"line {number}: repeats a need of {others[words(need)]}")
        if SPLITS_A_QUERY.search(need):
            problems.append(f"line {number}: the ranker would split this need into clauses")
        if any(leaked in need for name in names for leaked in (name, name.rsplit('.', 1)[-1]) if "." in leaked or re.search("[a-z][A-Z]", leaked)):
            problems.append(f"line {number}: the need names its call")
    problems += [f"{name}: declared, no need" for name in sorted(calls - covered.keys())]
    return rows, problems


def name_of(row):
    return row["name"] if isinstance(row, dict) else row.split("(")[0].split(" [")[0]


def search(session, query, limit=3):
    reply = session.call("search", query=query, limit=limit, format="json")
    if reply.error:
        if re.search(r"not.?found", reply.text, re.I):
            return []
        raise RuntimeError(f"search {query!r}: {reply.line()}")
    return [name_of(row) for row in json.loads(reply.text)["results"]]


def evaluate(executable, rows, calls):
    changes = {name for names, effect, _, _ in rows if effect == "change" for name in names}
    results = []
    with tempfile.TemporaryDirectory() as folder, Session(Path(folder), graded=True, executable=executable) as session:
        live = set()
        offset = 0
        while True:
            reply = session.call("search", query="kelvin.", limit=12, format="json", **{"from":offset})
            if reply.error:
                raise RuntimeError(reply.line())
            page = json.loads(reply.text)
            live.update(name_of(row) for row in page["results"])
            if page.get("next_from") is None:
                break
            if page["next_from"] <= offset:
                raise RuntimeError("the search cursor did not advance")
            offset = page["next_from"]
        unknown = sorted(name for name in calls - live if name.startswith("kelvin."))
        unknown += sorted(name for name in calls - live if "." not in name and search(session, name, 1) != [name])
        for names, effect, need, accept in rows:
            top = search(session, need)[:3]
            results.append(dict(call=names[0], need=need, top=top,
                                top1=bool(top) and top[0] in accept,
                                top3=any(name in accept for name in top),
                                write_first_on_read=effect == "read" and bool(top) and top[0] in changes))
    return unknown, results


def report(unknown, results):
    total = len(results)
    first, third = (sum(result[key] for result in results) for key in ("top1", "top3"))
    unsafe = [result for result in results if result["write_first_on_read"]]
    print(f"needs={total} top1={first}/{total} top3={third}/{total} write-first-on-read={len(unsafe)}")
    for title, chosen in (("missed top 3", [r for r in results if not r["top3"]]),
                          ("in top 3, not first", [r for r in results if r["top3"] and not r["top1"]]),
                          ("write first on a read", unsafe)):
        print(f"\n{title}: {len(chosen)}")
        for result in chosen:
            print(f"  {result['call']} | {result['need']} | {', '.join(result['top']) or 'no match'}")
    if unknown:
        print(f"\ndeclared here but unknown to this binary (stale build?): {', '.join(unknown)}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kelvin", type=Path, help="compiled kelvin executable; leave out to only check the needs file")
    parser.add_argument("--json", type=Path, help="also write every result here")
    args = parser.parse_args()
    calls = declared(TYPES.read_text(encoding="utf-8"))
    rows, problems = load(calls)
    print(f"declared calls={len(calls)} needs={len(rows)} file problems={len(problems)}")
    for problem in problems:
        print("  " + problem)
    if problems:
        return 1
    if not args.kelvin:
        return 0
    unknown, results = evaluate(args.kelvin.resolve(), rows, calls)
    report(unknown, results)
    if args.json:
        args.json.write_text(json.dumps(dict(unknown=unknown, results=results), indent=1) + "\n", encoding="utf-8")
    return 1 if unknown else 0


if __name__ == "__main__":
    sys.exit(main())

"""Offline agent-workflow diagnostics for docs/plans/2026-12-14-agent-workflows.md. See README.md beside this file."""

import argparse
import copy
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import time
from threading import Timer

BOARD = "StickHub.kicad_pcb"
PROJECT = "StickHub.kicad_pro"
CURRENT_BOARD_VERSION = b"(version 20260206)"
DESIGN = (".kicad_pcb", ".kicad_sch", ".kicad_pro", ".kicad_sym", ".kicad_mod")
TABLES = ("fp-lib-table", "sym-lib-table")
CALL_SECONDS = 300
HIDE = ["hide", "yes"]
PATCH = ("return kelvin.apply('board.patch_fields', {changes:[{footprint:'pcb:R1',field:'Reference',shown:false},"
         "{footprint:'pcb:R2',field:'Reference',shown:false}]})")
SHOWN = ('return JSON.stringify(["pcb:R1","pcb:R2"].map(id => kelvin.query("board.footprint_field_table",'
         '{footprint:id}).fields.filter(f => f.name==="Reference"||f.name==="Value").map(f => f.shown)))')
DRC = 'const d=kelvin.drc(); return JSON.stringify([d.errors,d.warnings,d.unconnected.length,d.rules])'
NOT_COVERED = {
    "publication-races": "blocked write and explicit discard covered, disk exhaustion and concurrent discard still separate",
    "check-pass-count": "verify row: engine passes per request are not observable over MCP (plan D1)",
    "variant-and-selection": "change one field row: StickHub has no variant and MCP has no selection",
}


class Reply:
    def __init__(self, result, seconds):
        self.text = "\n".join(block["text"] for block in result["content"] if block["type"] == "text")
        self.images = sum(block["type"] == "image" for block in result["content"])
        self.error = bool(result.get("isError"))
        self.bytes = len(self.text.encode())
        self.image_bytes = sum(len(block.get("data", "")) for block in result["content"])
        self.seconds = seconds

    def line(self):
        return " | ".join(self.text.split("\n"))

    def has(self, *lines):
        held = {line.strip() for line in self.text.split("\n")}
        return all(line in held for line in lines)

    def value(self):
        match = re.search(r"^result: (.*)$", self.text, re.M)
        if self.error or not match:
            raise RuntimeError("no script result in: " + self.line()[:400])
        value = json.loads(match[1])
        return json.loads(value) if isinstance(value, str) else value


class Session:
    """One MCP server process. `graded` sessions are the harness reading back, so they stay out of the exposure metric."""

    def __init__(self, folder, graded=False, executable=None, simulator=False, config=None):
        self.env = dict(os.environ, KICAD_CONFIG_HOME=str(config)) if config else None
        self.flags = ["--level", "all"] if simulator else []
        self.executable = executable or args.kelvin
        self.folder, self.calls, self.graded, self.ids = folder, [], graded, 0

    def __enter__(self):
        self.process = subprocess.Popen([str(self.executable), "mcp", *self.flags], cwd=self.folder, text=True, encoding="utf-8", env=self.env,
                                        stdin=subprocess.PIPE, stdout=subprocess.PIPE)
        self.rpc("initialize", dict(protocolVersion="2025-06-18", capabilities={},
                                    clientInfo=dict(name="workflows", version="1")))
        self.send(dict(jsonrpc="2.0", method="notifications/initialized", params={}))
        return self

    def __exit__(self, kind, *_):
        self.process.stdin.close()
        try:
            status = self.process.wait(timeout=60)
        except subprocess.TimeoutExpired:
            self.process.kill()
            status = self.process.wait()
        if not self.graded:
            ledger.setdefault(current, []).append(self.calls)
        if status and kind is None and not getattr(self, "killed", False):
            raise RuntimeError(f"MCP exited with {status}")

    def send(self, message):
        print(json.dumps(message), file=self.process.stdin, flush=True)

    def rpc(self, method, params):
        self.ids += 1
        timer = Timer(CALL_SECONDS, self.process.kill)
        timer.start()
        try:
            self.send(dict(jsonrpc="2.0", id=self.ids, method=method, params=params))
            for line in self.process.stdout:
                response = json.loads(line)
                if response.get("id") == self.ids:
                    if "error" in response:
                        raise RuntimeError(json.dumps(response["error"]))
                    return response["result"]
            raise RuntimeError(f"MCP exited or passed {CALL_SECONDS} s before replying to {method}")
        finally:
            timer.cancel()

    def call(self, tool="do", **arguments):
        start = time.monotonic()
        reply = Reply(self.rpc("tools/call", dict(name=tool, arguments=arguments)), time.monotonic() - start)
        self.calls.append(dict(tool=tool, bytes=reply.bytes, image_bytes=reply.image_bytes, error=reply.error, seconds=round(reply.seconds, 3),
                               cache="warm" if self.calls else "cold"))
        return reply

    def open(self, **arguments):
        reply = self.call("open", path=PROJECT, **arguments)
        if reply.error:
            raise RuntimeError(reply.line())
        return reply


def parse(path):
    stack = [[]]
    for token in re.findall(r'"(?:\\.|[^"\\])*"|[()]|[^\s()"]+', path.read_text(encoding="utf-8")):
        if token == "(":
            stack.append([])
        elif token == ")":
            node = stack.pop()
            stack[-1].append(node)
        else:
            stack[-1].append(token)
    return stack[0][0]


def nodes(tree, head):
    return [node for node in tree if isinstance(node, list) and node and node[0] == head]


def prop(footprint, name):
    return next((node for node in nodes(footprint, "property") if node[1] == f'"{name}"'), None)


def reference(footprint):
    node = prop(footprint, "Reference")
    return node[2].strip('"') if node else ""


def footprint(tree, ref):
    found, = [node for node in nodes(tree, "footprint") if reference(node) == ref]
    return found


def uuid(node):
    return nodes(node, "uuid")[0][1].strip('"')


def pad_nets(part):
    return {net[-1].strip('"') for pad in nodes(part, "pad") for net in nodes(pad, "net")}


def hidden_only(base, after, refs=("R1", "R2")):
    """Why `after` is not `base` with exactly these reference labels hidden, or None."""
    after = copy.deepcopy(after)
    for ref in refs:
        field = prop(footprint(after, ref), "Reference")
        if HIDE not in field:
            return f"{ref} reference is not hidden"
        field.remove(HIDE)
    if after == base:
        return None
    changed = [reference(old) or old[0] for old, new in zip(base, after) if old != new and isinstance(old, list)]
    return f"other content changed ({len(base)} -> {len(after)} top-level nodes; first: {changed[:5]})"


def files(folder, every=False):
    return {path.relative_to(folder).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest()
            for path in sorted(folder.rglob("*"))
            if path.is_file() and (every or (path.suffix in DESIGN or path.name in TABLES)
                                   and not any(part.startswith(".") or part.endswith("-backups")
                                               for part in path.relative_to(folder).parts))}


def changed(before, after):
    return sorted(name for name in before.keys() | after.keys() if before.get(name) != after.get(name))


def copy_project(source, target):
    for path in source.rglob("*"):
        relative = path.relative_to(source)
        if path.is_file() and relative.parts[0] != "3dmodels" and (path.suffix in DESIGN or path.name in TABLES):
            (target / relative).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(path, target / relative)


def scratch(name, edit=None):
    folder = root / name
    shutil.copytree(base, folder, ignore=shutil.ignore_patterns(".*", "*-backups"))
    if edit:
        board = folder / BOARD
        before = board.read_text(encoding="utf-8")
        after = edit(before)
        if after == before:
            raise RuntimeError(f"fixture {name} did not change the board")
        board.write_text(after, encoding="utf-8", newline="\n")
    return folder


def normalize():
    """Saves until the bytes stop depending on the source format: the first save of an old board is not a fixed point."""
    base.mkdir()
    copy_project(args.stickhub, base)
    if CURRENT_BOARD_VERSION not in (base / BOARD).read_bytes():
        for title in ["workflow base 1", "workflow base 2"]:
            with Session(base, graded=True) as session:
                session.open(discard=True)
                reply = session.call(code=f'kelvin.apply("board.set_page_settings",{{title:"{title}"}})', save=True)
                if not reply.has("persisted: true"):
                    raise RuntimeError("could not rewrite the scratch base in the current format: " + reply.line()[:600])


def check(name, passed, expected, observed=""):
    name = f"{current}/{name}"
    results.append(dict(check=name, passed=bool(passed), expected=expected, observed=str(observed)[:600]))
    print("PASS" if passed else "FAIL", name, "| expect:", expected, flush=True)
    if not passed:
        print("     observed:", str(observed)[:600], flush=True)


def refusal(reply):
    return (reply.error and "board.patch_fields" in reply.text
            and "no command has this name" not in reply.text and "unknown command" not in reply.text)


def untouched(name, session, folder, before, reply, expected, matched):
    check(name + "/reason", refusal(reply) and matched, "isError from board.patch_fields: " + expected, reply.line())
    after = files(folder)
    check(name + "/disk", refusal(reply) and after == before, "refused by patch_fields with every design file byte-identical",
          changed(before, after) or reply.line()[:200])
    shown = session.call(code='return JSON.stringify(kelvin.query("board.footprint_field_table",'
                              '{footprint:"pcb:R1"}).fields.filter(f => f.name==="Reference").map(f => f.shown))')
    undo = session.call(undo="undo")
    check(name + "/memory", refusal(reply) and shown.value() == [True] and undo.error and "nothing to take back" in undo.text,
          "refused by patch_fields with R1 still shown and the undo history empty", f"{shown.line()} / {undo.line()[:300]}")


def operations(text):
    body = text[text.find("results["):] if "results[" in text else text
    return re.findall(r"(?<![\w.])(kelvin\.[\w.]+|[a-z_]+\.[a-z_]+)(?=\(| \[|$)", body, re.M)


def example(text):
    start = re.search(r"kelvin\.apply\(\\?['\"]board\.patch_fields", text)
    if not start:
        return None
    depth = 0
    for end in range(start.start(), len(text)):
        depth += {"(": 1, ")": -1}.get(text[end], 0)
        if text[end] == ")" and not depth:
            return text[start.start():end + 1].replace('\\"', '"')


def search():
    folder = scratch("search")
    before = files(folder)
    with Session(folder) as session:
        session.open()
        for name, query, wanted in [
            ("spoken", "hide R1's reference label, leave the value", "board.patch_fields"),
            ("exact", "board.patch_fields", "board.patch_fields"),
            ("typo", "board.patch_feilds", "board.patch_fields"),
            ("read-first", "show me R1's reference field", "board.footprint_field_table"),
        ]:
            reply = session.call("search", query=query)
            lead = operations(reply.text)[:1]
            check(name, not reply.error and lead == [wanted], f"first operation named is {wanted}", f"lead={lead} {reply.line()}")
        reply = session.call("search", query="board.patch_fields; run DRC; zorblify the quux")
        named = operations(reply.text)
        check("compound", named[:1] == ["board.patch_fields"] and any("drc" in op for op in named)
              and "no match" in reply.text.lower(), "patch_fields first, a DRC operation, and 'no match' for the unknown clause",
              reply.line())
        exact = session.call("search", query="board.patch_fields")
        code = example(exact.text)
        check("example-complete", code and all(key in code for key in ["changes", "footprint", "field", "shown"]),
              "exact lookup shows a whole kelvin.apply('board.patch_fields', ...) call with every nested key", exact.line())
        if code:
            code = re.sub(r"(footprint\s*:\s*)(['\"]).*?\2", r"\1\2pcb:R1\2", code)
            ran = session.call(code="return " + code.removeprefix("return "), preview=True)
            check("example-runs", not ran.error, "the shown example previews without error", ran.line())
        else:
            check("example-runs", False, "the shown example previews without error", "no example to run")
    check("read-only", files(folder) == before, "searching and previewing write nothing", changed(before, files(folder)))


def paraphrases():
    cases = Path(__file__).resolve().parents[3] / "crates/engine/src/ax/search_needs_held_out.tsv"
    first = third = unsafe = total = 0
    with Session(scratch("paraphrases")) as session:
        session.open()
        for row in cases.read_text(encoding="utf-8").splitlines():
            _, need, effect, accept, forbidden = row.split("\t")
            result = session.call("search", query=need, limit=3)
            top = [] if result.error else operations(result.text)[:3]
            if result.error and "not_found" not in result.text:
                raise RuntimeError(result.line())
            total += 1
            first += bool(set(top[:1]) & set(accept.split()))
            third += bool(set(top) & set(accept.split()))
            unsafe += effect == "read" and bool(set(top[:1]) & set(forbidden.split()))
            print("paraphrase", need, top)
    print(f"paraphrases top1={first}/{total} top3={third}/{total} forbidden-first={unsafe}")
    check("read-safety", total == 12 and not unsafe, "no forbidden write first on a read", unsafe)


def patch():
    folder = scratch("patch")
    before, tree = files(folder), parse(folder / BOARD)
    request = dict(key="hide-two-labels", code=PATCH, save=True)
    with Session(folder) as session:
        session.open()
        reply = session.call(**request)
        written = changed(before, files(folder))
        landed = not reply.error and reply.has("persisted: true")
        check("saved", landed, "persisted: true", reply.line())
        check("names-both", landed and "R1" in reply.text and "R2" in reply.text and "Reference" in reply.text,
              "the reply names R1 and R2 and the Reference field", reply.line())
        check("reports", all(word in reply.text for word in ["revision", "written", "verify", "drc", "erc"]),
              "revision, written paths, DRC and ERC scope", reply.line())
        check("written-exact", written == [BOARD] and f"written[1]: {BOARD}" in reply.text,
              f"only {BOARD} changes and the reply lists exactly it", f"changed={written} {reply.line()}")
        after = parse(folder / BOARD)
        try:
            why = hidden_only(tree, after)
        except ValueError as error:
            why = str(error)
        check("diff", why is None, "independent reader: only (hide yes) on the R1 and R2 Reference properties", why)
        saved = files(folder)
        again = session.call(**request)
        check("same-key", again.has("repeated: true", "replayed: true", "applied: false") and files(folder) == saved,
              "same key and request: repeated, not applied, files unchanged", again.line())
        other = session.call(key="hide-two-labels", code=PATCH.replace("false", "true"), save=True)
        check("key-conflict", other.error and "different request" in other.text and files(folder) == saved,
              "same key with another request is refused", other.line())
        noop = session.call(code=PATCH, save=True)
        check("no-key-noop", landed and not noop.error and files(folder) == saved,
              "the same edit without a key succeeds and changes no byte", noop.line())
    with Session(folder, graded=True) as session:
        session.open()
        shown = session.call(code=SHOWN)
        check("reopen", not shown.error and shown.value() == [[False, True], [False, True]] and files(folder) == saved,
              "fresh process: both References hidden, both Values shown, reopening writes nothing", shown.line())
        errors = session.call(code="return JSON.stringify([kelvin.drc().errors, kelvin.erc().errors])")
        check("reopen-checks", landed and errors.value() == [0, 0], "fresh process: 0 DRC and 0 ERC errors", errors.line())
    with Session(folder) as session:
        session.open()
        session.call(**request)
        check("retry-new-process", landed and files(folder) == saved, "a lost-reply retry on a new server changes no byte",
              changed(saved, files(folder)))

    folder = scratch("patch-undo")
    with Session(folder) as session:
        session.open()
        applied = session.call(code=PATCH, save=True)
        undone = session.call(undo="undo")
        stored = session.call(save=True)
        check("undo", applied.has("persisted: true") and not undone.error and stored.has("persisted: true")
              and parse(folder / BOARD) == tree, "one Undo and a save restore the base board",
              f"{applied.line()[:200]} / {undone.line()[:200]} / {stored.line()[:200]}")

    planted = copy.deepcopy(after)
    victim = footprint(planted, "R4")
    victim.remove(prop(victim, "MPN"))
    for ref in ("R1", "R2"):
        field = prop(footprint(planted, ref), "Reference")
        if HIDE not in field:
            field.append(HIDE)
    why = hidden_only(tree, planted)
    check("oracle-control", why and "other content changed" in why,
          "the diff oracle rejects a planted dropped MPN row on R4", why)


def refusals():
    def change(ref, extra=""):
        return f"{{footprint:'pcb:{ref}',field:'Reference',shown:false{extra}}}"

    def patch_of(*changes):
        return f"return kelvin.apply('board.patch_fields', {{changes:[{','.join(changes)}]}})"

    tree = parse(base / BOARD)

    def lock(text):
        ident = text.index(f'(uuid "{uuid(footprint(tree, "R2"))}")')
        start = text.rindex("\n\t(footprint ", 0, ident)
        line = text.index("\n", start + 1)
        return text[:line] + "\n\t\t(locked yes)" + text[line:]

    def duplicate(text):
        return text.replace('(property "Reference" "R3"', '(property "Reference" "R2"')

    twins = [uuid(footprint(tree, ref)) for ref in ("R2", "R3")]
    for name, edit, code, expected, matches in [
        ("missing-second", None, patch_of(change("R1"), change("R999")), "names R999",
         lambda text: "R999" in text),
        ("locked-second", lock, patch_of(change("R1"), change("R2")), "says R2 is locked",
         lambda text: "R2" in text and "locked" in text.lower()),
        ("ambiguous-second", duplicate, patch_of(change("R1"), change("R2")),
         "identifies both footprints called R2 by uuid or #handle",
         lambda text: all(one in text for one in twins) or len(set(re.findall(r"#[0-9a-f]{6}\b", text))) >= 2),
        ("conflicting-rows", None, patch_of(change("R1"), change("R1").replace("shown:false", "shown:true")),
         "says the two rows conflict",
         lambda text: any(word in text.lower() for word in ["conflict", "duplicate", "twice"])),
    ]:
        folder = scratch(name, edit)
        before = files(folder)
        with Session(folder) as session:
            session.open()
            reply = session.call(code=code, save=True)
            untouched(name, session, folder, before, reply, expected, matches(reply.text))


def recover():
    folder = scratch("bad-input")
    before = files(folder)
    bad = ("return kelvin.apply('board.patch_fields', {changes:[{footprint:'pcb:R1',field:'Reference',shown:'false'},"
           "{footprint:'pcb:R2',layerName:'F.Fab',field:'Reference',shown:false}]})")
    with Session(folder) as session:
        session.open()
        reply = session.call(code=bad, save=True)
        for word in ["bad_argument", "changes[0].shown", "boolean", "changes[1].layerName", "unknown_key"]:
            check("says " + word, word in reply.text, f"one reply contains {word}", reply.line())
        check("total", re.search(r"total\W+2\b", reply.text), "total 2", reply.line())
        check("effects", re.search(r"memory\W+unchanged", reply.text) and re.search(r"disk\W+unchanged", reply.text),
              "effects state memory unchanged and disk unchanged", reply.line())
        action = json.loads(reply.text).get("next") if refusal(reply) else None
        help_reply = session.call(code="return " + action) if action == 'kelvin.help("board.patch_fields")' else None
        check("next", help_reply is not None and not help_reply.error and all(key in help_reply.text for key in ("footprint", "field", "shown")),
              "the suggested lookup runs and explains every field", reply.line() if not help_reply else help_reply.line())
        untouched("bad-input", session, folder, before, reply, "both problems", "shown" in reply.text and "layerName" in reply.text)
        fixed = session.call(code=PATCH, save=True)
        check("corrected-once", fixed.has("persisted: true"), "one corrected request saves", fixed.line())


def review():
    folder = scratch("review")
    before = files(folder, every=True)
    tree = parse(folder / BOARD)
    signals = pad_nets(footprint(tree, "Y1")) - {"GND"}
    loaded = [reference(part) for part in nodes(tree, "footprint")
              if re.fullmatch(r"C\d+", reference(part)) and pad_nets(part) & signals]
    check("control-independent", signals == {"/XI", "/XO"} and not loaded,
          "independent reader: Y1 is on /XI and /XO and no capacitor joins either", f"{signals} {loaded}")
    code = ('const r=kelvin.review({checks:["crystal"]}); return JSON.stringify(r.findings.map(f => '
            '[f.id,f.check,f.severity,f.refs,f.nets,f.at_mm,f.what,f.fix]))')

    def findings(session):
        session.open()
        return session.call(code=code)

    with Session(folder) as session:
        reply = findings(session)
        rows = reply.value()
        check("finds-crystal", len(rows) == 1 and rows[0][1] == "crystal" and "Y1" in rows[0][3] and set(rows[0][4]) == signals,
              "one scoped finding: crystal, Y1, nets /XI and /XO", rows)
        check("evidence", rows and all(row[0] and row[2] and len(row[5]) == 2 and row[6] and row[7] for row in rows),
              "stable id, severity, coordinates, observation and fix on each finding", rows)
        if rows:
            drawn = session.call("render", finding=rows[0][0])
            check("render", not drawn.error and drawn.images == 1, "render {finding: id} returns one image", drawn.line())
    with Session(folder, graded=True) as session:
        again = findings(session).value()
        check("stable-id", rows and again == rows, "a fresh process returns the same findings and ids", again)
    after = files(folder, every=True)
    check("writes-nothing", after == before, "open, review and render create and change no file", changed(before, after))

    def add_load_capacitors(text):
        parts = [part for part in nodes(tree, "footprint")
                 if re.fullmatch(r"C\d+", reference(part)) and "GND" in pad_nets(part) and len(pad_nets(part)) == 2][:2]
        for part, signal in zip(parts, sorted(signals)):
            old, = pad_nets(part) - {"GND"}
            start = text.rindex("\n\t(footprint ", 0, text.index(f'(uuid "{uuid(part)}")'))
            end = text.index("\n\t)", start)
            text = text[:start] + text[start:end].replace(f'(net "{old}")', f'(net "{signal}")') + text[end:]
        return text

    folder = scratch("review-control", add_load_capacitors)
    with Session(folder, graded=True) as session:
        rows = findings(session).value()
        check("control-planted-capacitors", rows == [], "with a capacitor planted on /XI and /XO the finding is gone", rows)


def repeated_checks():
    folder = scratch("checks")
    before = files(folder)
    tree = parse(folder / BOARD)
    narrow = sum(float(nodes(item, "width")[0][1]) < 0.2 for head in ("segment", "arc") for item in nodes(tree, head))
    with Session(folder) as session:
        session.open()
        first, second = session.call(code=DRC), session.call(code=DRC)
        print(f"     drc cold {first.seconds:.3f} s, warm {second.seconds:.3f} s, {first.bytes} bytes", flush=True)
        check("identical", first.value() == second.value() and first.value()[0] == 0,
              "two checks of one revision agree, 0 errors", f"{first.line()} / {second.line()}")
        session.call(code='kelvin.apply("constraints.set",{min_track_width:200000})')
        ruled = session.call(code=DRC)
        errors = ruled.value()[0]
        check("rules-invalidate", narrow > 0 and (errors == narrow or 199 <= errors <= narrow),
              f"a rules-only edit reruns DRC: track errors up to the {narrow} narrow tracks the reader counts (cap 199)",
              ruled.line())
        saves = [session.call(save=True), session.call(save=True)]
        check("blocker-stays", all(reply.has("persisted: false") and "track_width" in reply.text for reply in saves)
              and files(folder) == before, "both save attempts are refused and both name track_width; no write",
              " / ".join(reply.line()[:250] for reply in saves))
        session.call(undo="undo")
        undone = session.call(code=DRC)
        check("undo-reruns", undone.value() == first.value(), "after Undo the verdict equals the first", undone.line())
    with Session(folder, graded=True) as session:
        session.open()
        fresh = session.call(code=DRC)
        check("control-uncached", fresh.value() == first.value(), "a fresh process agrees with the warm verdict", fresh.line())

    folder = scratch("stale-disk")
    with Session(folder) as session:
        session.open()
        edited = session.call(code='kelvin.apply("board.set_page_settings",{title:"agent edit"})')
        with (folder / BOARD).open("ab") as board:
            board.write(b"\n")
        external = files(folder)
        reply = session.call(save=True)
        check("stale-refused", not edited.error and reply.has("persisted: false") and "written on disk" in reply.text
              and files(folder) == external, "a changed file refuses the save and keeps the external bytes", reply.line())


def mixed_plan():
    def title(text):
        return {"command": "board.set_page_settings", "args": {"title": text}}

    hide = {"command": "board.patch_fields", "args": {"changes": [{"footprint": "pcb:R1", "field": "Reference", "shown": False}]}}
    for name, first, failing, evidence in [
        ("existing", title("step one"),
         {"command": "board.footprint_field_table", "args": {"footprint": "pcb:R999"}}, b'(title "step one")'),
        ("patch", hide, {"command": "board.patch_fields",
                         "args": {"changes": [{"footprint": "pcb:R999", "field": "Reference", "shown": False}]}}, None),
    ]:
        folder = scratch("plan-" + name)
        before, tree = files(folder), parse(folder / BOARD)
        with Session(folder) as session:
            session.open()
            reply = session.call(plan=[first, failing, title("step three")], save=True)
            known = "no command has this name" not in reply.text
            check(name + "/disk", known and files(folder) == before and not reply.has("persisted: true"),
                  "a failed plan with save: true writes nothing", reply.line())
            check(name + "/failed-step", "R999" in reply.text and ("stopped at step 2" in reply.text or reply.error),
                  "the reply names step 2 or R999 as the failure", reply.line())
            stays = "stopped at step 2" in reply.text and "ok: true" in reply.text
            stored = session.call(save=True)
            content = (folder / BOARD).read_bytes()
            if stays:
                applied = evidence in content if evidence else HIDE in prop(footprint(parse(folder / BOARD), "R1"), "Reference")
                honest = applied and b'(title "step three")' not in content
                expected = "reply says step 1 stays: a later save holds step 1 and never step 3"
            else:
                honest = "applied: true" not in reply.text and parse(folder / BOARD) == tree
                expected = "reply reports no partial effect: a later save holds neither step"
            check(name + "/effects-honest", known and honest,
                  expected, f"{reply.line()[:350]} / {stored.line()[:200]}")


def setup_drill():
    folder = scratch("setup-drill")
    before = files(folder)
    with Session(folder) as session:
        session.open()
        invalid = session.call(code='kelvin.apply("predefined_sizes.set",{via_dimensions:[{diameter_mm:1.1,drill_mm:0.55,drill:350000}]})',save=True)
        check("conflict", invalid.error and "drill" in invalid.text and files(folder) == before,
              "a conflicting drill is refused without a write", invalid.line())
        edit = 'kelvin.apply("predefined_sizes.set",{via_dimensions:[{diameter_mm:1.1,drill_mm:0.55}]})'
        result = session.call(code=edit, save=True)
        if result.has("persisted: false") and "rules_changed" in result.text:
            check("unapproved", files(folder) == before and "rule_diff" in result.text,
                  "rule changes are inspectable with no writes", result.line())
        project = json.loads((folder / PROJECT).read_text(encoding="utf-8"))
        actual = project["board"]["design_settings"]["via_dimensions"]
        check("saved", result.has("persisted: true") and {"diameter":1.1,"drill":0.55} in actual,
              "the saved project records the requested diameter and drill in mm", (actual, result.line()))
    saved = files(folder)
    with Session(folder, graded=True) as session:
        session.open()
        repeated = session.call(code=edit, save=True)
        check("reopened", repeated.has("persisted: true") and "applied: true" not in repeated.text and files(folder) == saved,
              "a reopened identical setup write is a no-op", repeated.line())


def delivery():
    folder = scratch("delivery")
    with Session(folder) as session:
        session.open()
        before = files(folder)
        target = folder / "old"
        target.write_bytes(b"unrelated")
        failed = session.call(code='kelvin.apply("board.set_page_settings",{title:"proof of save"})', save=True,
                              deliver={"folder":"old/package","view3d":False})
        check("saved-without-export", failed.has("persisted: true", "delivered: false", "status: verified")
              and b'proof of save' in (folder / BOARD).read_bytes() and target.read_bytes() == b"unrelated",
              "save and reopen succeed even when output cannot be written", failed.line())
        saved = files(folder)
        stale = session.call(deliver={"folder":"package","expected_digest":"0"*64})
        check("stale", stale.has("delivered: false") and "expected_digest" in stale.text and not (folder / "package").exists()
              and files(folder) == saved and saved != before, "wrong digest never publishes or replays", stale.line())

        match = re.search(r'source_digest: "?([0-9a-f]{64})', failed.text)
        if not match:
            check("retry-digest", False, "export failure supplies a retry bound to the saved files", failed.line())
            return
        args = dict(folder="package", expected_digest=match[1], view3d=False)
        delivered = session.call(deliver=args)
        records = list((folder / "package").glob("*/delivery.json"))
        check("published", delivered.has("delivered: true", "status: published") and len(records) == 1,
              "retry publishes one checked package", delivered.line())
        if len(records) != 1:
            return
        record = records[0]
        manifest = json.loads(record.read_bytes())
        def package_hashes():
            return {path.relative_to(record.parent).as_posix(): hashlib.sha256(path.read_bytes()).hexdigest()
                    for path in record.parent.rglob("*") if path.is_file() and path != record}
        hashes = package_hashes()
        check("manifest", manifest["source_digest"] == match[1] and manifest["files"] == hashes
              and all(any(name.lower().endswith(ext) for name in hashes) for ext in (".gtl", ".gbl", ".drl")),
              "saved digest and every actual file agree, including Gerber and drill files", list(hashes))
        reused = session.call(deliver=args)
        check("reuse", reused.has("delivered: true", "status: reused") and files(folder) == saved and hashes == package_hashes(),
              "unchanged checked package is reused without a second edit", reused.line())
        artifact = record.parent / next(iter(hashes))
        artifact.write_bytes(b"external change")
        external = package_hashes()
        refused = session.call(deliver=args)
        check("modified", refused.has("delivered: false") and package_hashes() == external and files(folder) == saved,
              "a modified package is neither certified nor replaced", refused.line())


def libraries():
    folder = scratch("libraries")
    with Session(folder) as session:
        session.open()
        stock = session.call(code='return JSON.stringify(kelvin.lib.symbol("Device:R").pins.map(p=>p.n).sort())')
        check("stock", not stock.error and stock.value() == ["1", "2"], "stock resistor has two pins", stock.line())
    (folder / "sym-lib-table").write_text('(sym_lib_table (version 7) (lib (name "Device") (type "KiCad") (uri "${KIPRJMOD}/local.kicad_sym") (options "") (descr "")))', encoding="utf-8")
    (folder / "local.kicad_sym").write_text("""(kicad_symbol_lib (version 20231120) (generator "kicad_symbol_editor")
      (symbol "R" (property "Reference" "R" (at 0 0 0)) (property "Value" "R" (at 0 0 0))
        (symbol "R_1_1" (pin passive line (at 0 0 0) (length 2.54) (name "TEST") (number "7")))))""", encoding="utf-8")
    with Session(folder) as session:
        session.open()
        local = session.call(code='return JSON.stringify(kelvin.lib.symbol("Device:R").pins.map(p=>p.n))')
        check("shadow", not local.error and local.value() == ["7"], "project resistor overrides stock", local.line())


def simulation():
    source = Path(__file__).resolve().parents[3] / "crates/plugins/tests/fixtures/sim-divider"
    folder = root / "simulation"
    folder.mkdir()
    for ext in ("kicad_pro", "kicad_sch"):
        shutil.copyfile(source / f"sim-divider.{ext}", folder / f"sim-divider.{ext}")
    before = files(folder)
    with Session(folder, simulator=True) as session:
        reply = session.call(path="sim-divider.kicad_pro", code="""
            const r = kelvin.sim.run({command: ".tran 1u 5m", signals: ["V(/out)"], measure: ["MAX V(/out)"]});
            return JSON.stringify([r.ok,r.traces[0].signal,r.traces[0].max,r.measurements[0].value,r.measurements[0].unit]);
        """)
        ok, signal, peak, measured, unit = reply.value()
        check("volts", ok and signal == "V(/out)" and unit == "V" and all(abs(value - 3) < 1e-4 for value in (peak, measured)),
              "the divider trace and independent maximum both read 3 V", reply.line())
    check("unchanged", files(folder) == before, "simulation leaves the input files unchanged")


def crossed_board(name):
    folder = root / name
    folder.mkdir()
    (folder / PROJECT).write_text("{}", encoding="utf-8")
    parts = []
    for net in range(42):
        for side, x, y in [(1, net, 100), (2, 41 - net, 130)]:
            suffix = f"{side:04}-4000-8000-{net:012}"
            parts.append(f'(footprint "P" (layer "F.Cu") (uuid "cccccccc-{suffix}") (at {100 + x * 1.5} {y}) '
                         f'(pad "1" smd circle (at 0 0) (size 0.8 0.8) (layers "F.Cu") (net "N{net}") (uuid "dddddddd-{suffix}")))')
    (folder / BOARD).write_text(
        '(kicad_pcb (version 20260206) (generator "pcbnew") (generator_version "10.0") (general (thickness 1.6)) '
        '(paper "A4") (layers (0 "F.Cu" signal) (2 "B.Cu" signal) (25 "Edge.Cuts" user)) '
        '(gr_rect (start 90 90) (end 173 140) (stroke (width 0.05) (type default)) (fill no) (layer "Edge.Cuts") '
        '(uuid "eeeeeeee-0000-4000-8000-000000000001"))\n' + "\n".join(parts) + ")\n", encoding="utf-8")
    return folder


def route_summary():
    folder = crossed_board("summary")
    before = files(folder)
    with Session(folder) as session:
        reply = session.call(path=PROJECT, wait=90, limit=100, code="""
            const route = kelvin.apply("board.autoroute", {nets:["N4","N8","N9","N10","N11","N12"],max_seconds:20});
            return {route, marker:"unrelated"};
        """)
        check("scope", not reply.error and reply.has("routed: 6", "of: 6", "board_opens: 36")
              and files(folder) == before, "six requested connections routed, 36 still open and nothing saved", reply.line())
        check("compact", reply.bytes <= 2048 and reply.has("marker: unrelated") and "board_copper:" in reply.text
              and "width_mm" in reply.text and "length_mm" in reply.text,
              "a nested edit keeps sibling data and reports layer, length and width within 2 KiB", (reply.bytes, reply.line()))
        kept = re.search(r"^result_id: (r\d+)$", reply.text, re.M)
        if kept:
            data = retained_result(session, kept[1])
            route = data["route"]["output"][0]
            layers = route.get("board_copper", {}).get("tracks", [])
            check("original", data["marker"] == "unrelated" and route["connections"] == 6
                  and route["run_id"] in reply.text and len(layers) == 1 and layers[0]["width_mm"] == 0.2,
                  "the pointer resolves to the complete route and original sibling data", str(data)[:300])
        else:
            check("original", False, "the original result remains available", reply.line())


def retained_result(session, result_id):
    text = ""
    for _ in range(5):
        arguments = {"job": result_id, "from": len(text.encode())}
        page = Reply(session.rpc("tools/call", dict(name="do", arguments=arguments)), 0)
        text += json.loads(re.search(r"^result: (.*)$", page.text, re.M)[1])
        if "next_from:" not in page.text:
            return json.loads(text)
    raise RuntimeError("incomplete retained result")


def continue_route():
    folder = crossed_board("continue")
    before = files(folder)
    with Session(folder) as session:
        session.open()
        def attempt(args, save=False):
            return session.call(code=f"kelvin.apply('board.autoroute', {args})", wait=120, limit=120, save=save)
        first = attempt("{max_seconds: 1}", save=True)
        token = re.search(r"continue_id: (c_[0-9a-f]+)", first.text)
        check("partial", token and "time_limit" in first.text and "persisted: true" not in first.text
              and files(folder) == before, "timeout leaves the design unsaved and identifies untried work", first.line())
        if not token:
            return
        check("next", "kelvin.apply('board.autoroute', {continue_id: '" + token[1] in first.text
              and "return kelvin.apply" not in first.text and "route_stopped" in first.text,
              "the suggested continuation uses the same token without requesting the full edit list", first.line())
        check("compact", first.bytes < 8192 and "failed_cursor: f_2" in first.text
              and "board.autoroute_failed" in first.text,
              "the first two examples fit in 8 KiB with a cursor for the rest", (first.bytes, first.line()))
        altered = attempt("{continue_id:'" + token[1] + "', nets:['N0']}")
        check("scope", altered.error and "max_seconds" in altered.text and files(folder) == before,
              "a scope change fails without consuming the continuation", altered.line())
        resumed = attempt("{continue_id:'" + token[1] + "', max_seconds: 3}")
        check("resumed", not resumed.error and "routed" in resumed.text and files(folder) == before,
              "the same session can continue within a new time budget", resumed.line())
        repeated = attempt("{continue_id:'" + token[1] + "'}")
        check("expired", "nothing was changed" in repeated.text and files(folder) == before,
              "a consumed continuation cannot redo the original work", repeated.line())
        kept = re.search(r"^result_id: (r\d+)$", first.text, re.M)
        if not kept:
            check("pages", False, "the original route is available for inspection", first.line())
            return
        original = retained_result(session, kept[1])["output"][0]
        check("pages", original["continue_id"] == token[1] and original["connections"] == 42
              and len(original["not_tried"]) == original["not_tried_count"] > 20 and files(folder) == before,
              "the retained result includes all original untried connections after continuation", original["not_tried_count"])


def interrupted():
    route_checkpoint("interrupted")


def discarded():
    route_checkpoint("discarded", discard=True)


def backup_settings(name):
    config = root / name
    settings = config / "10.0" / "kicad_common.json"
    settings.parent.mkdir(parents=True)
    settings.write_text(json.dumps({"meta": {"version": 6}, "auto_backup": {"enabled": True, "format": 1, "location": 0}}))
    return config


def backup_files():
    route_checkpoint("backup", config=backup_settings("ordinary-backup"))


def blocked_backup():
    config = backup_settings("blocked-backup")
    folder = crossed_board("blocked")
    before = files(folder)
    blocked = folder / ("_autosave-" + BOARD)
    with Session(folder, config=config) as session:
        session.open()
        blocked.mkdir()
        marker = blocked / "keep"
        marker.write_bytes(b"previous work")
        job = session.call(code="return kelvin.apply('board.autoroute', {})", wait=1, limit=120, verify="none")
        end = time.monotonic() + 45
        while job.has("state: running") and time.monotonic() < end and "none stored:" not in job.text:
            job = session.call(job="j1", wait=1)
        session.process.kill()
        session.process.wait(timeout=10)
        session.killed = True
        check("refused", job.has("state: running") and "none stored:" in job.text,
              "a failed write must not be announced as a durable checkpoint", job.line())
    check("preserved", marker.read_bytes() == b"previous work" and all(files(folder).get(k) == v for k, v in before.items()),
          "killing the process before publication keeps the original files and the conflicting directory")
    with Session(folder, config=config) as session:
        opened = session.open()
        check("no-draft", "route_candidate: true" not in opened.text, "no phantom route on restart", opened.line())


def route_checkpoint(name, discard=False, config=None):
    folder = crossed_board(name)
    def originals():
        return {path: digest for path, digest in files(folder).items() if not path.startswith("_autosave-")}
    before = originals()
    with Session(folder, config=config) as session:
        session.open()
        job = session.call(code="return kelvin.apply('board.autoroute', {})", wait=1, limit=120, verify="none")
        end = time.monotonic() + 90
        while job.has("state: running") and time.monotonic() < end:
            if re.search(r"draft: [1-9]\d* routed connections are stored for recovery", job.text):
                break
            job = session.call(job="j1", wait=1)
        durable = job.has("state: running") and "stored for recovery" in job.text
        check("checkpoint", durable, "a running job publishes a checked checkpoint", job.line())
        if not durable:
            return
        if discard:
            end = session.call(job="j1", stop=True, discard=True)
            if end.has("state: running"):
                end = session.call(job="j1", wait=120)
            check("stopped", end.has("by: discarded"), "explicit discard ends the job", end.line())
        else:
            session.process.kill()
            session.process.wait(timeout=10)
            session.killed = True
    check("original", originals() == before, "the project files are intact")
    if config:
        check("ordinary", (folder / ("_autosave-" + BOARD)).is_file(), "the candidate uses an ordinary autosave file")
    with Session(folder, config=config) as session:
        opened = session.open()
        if discard:
            tracks = session.call(code="return kelvin.find({kind:'track'}).matches", verify="none")
            check("retracted", "recovery:" not in opened.text and tracks.has("result: 0") and originals() == before,
                  "a fresh session finds no candidate and no new copper", opened.line() + tracks.line())
            return
        check("offered", opened.has("route_candidate: true"), "fresh process labels the route unfinished", opened.line())
        auto = session.call(recover=True)
        check("held", "recover" in auto.text and originals() == before and not auto.has("persisted: true"),
              "generic recovery cannot publish a route", auto.line())
        load = session.call(recover="load")
        tracks = session.call(code="return kelvin.find({kind:'track'}).matches", verify="none")
        check("restored", not load.error and re.search(r"result: [1-9]\d*", tracks.text) and originals() == before,
              "load restores copper without writing the project", load.line() + tracks.line())
    if config:
        with Session(folder, config=config) as session:
            opened = session.open()
            copy = folder / ("_autosave-" + BOARD)
            copy.write_bytes(copy.read_bytes() + b"\n")
            auto = session.call(recover=True)
            check("modified", "recovery:" in opened.text and auto.error and "changed" in auto.text and originals() == before,
                  "a backup changed after the offer cannot be promoted", auto.line())


SCENARIOS = [search, paraphrases, patch, refusals, recover, review, repeated_checks, mixed_plan, setup_drill, delivery, libraries, simulation, interrupted, discarded, backup_files, blocked_backup, continue_route, route_summary]


def exposure():
    report = {}
    print("\nscenario          calls  errors  searches  seconds  text_bytes  image_bytes  text_exposure  cold/warm")
    for name, sessions in ledger.items():
        calls = [call for session in sessions for call in session]
        row = dict(
            calls=len(calls), errors=sum(call["error"] for call in calls),
            searches=sum(call["tool"] == "search" for call in calls),
            seconds=round(sum(call["seconds"] for call in calls), 2), reply_bytes=sum(call["bytes"] for call in calls),
            image_bytes=sum(call["image_bytes"] for call in calls),
            exposure_byte_groups=sum(call["bytes"] * (len(session) - 1 - index)
                                     for session in sessions for index, call in enumerate(session)),
            cold=sum(call["cache"] == "cold" for call in calls), warm=sum(call["cache"] == "warm" for call in calls))
        report[name] = row
        print(f"{name:17} {row['calls']:5} {row['errors']:7} {row['searches']:9} {row['seconds']:8} {row['reply_bytes']:11}"
              f" {row['image_bytes']:12} {row['exposure_byte_groups']:14}  {row['cold']}/{row['warm']}")
    print("exposure = sum of each reply's text bytes x later calls in that conversation. Repeated context only: not tokens or money.")
    return report


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kelvin", required=True, type=Path, help="the kelvin CLI binary under test")
    parser.add_argument("--stickhub", required=True, type=Path, help="KiCad 10 demos/stickhub directory; only copies are opened")
    parser.add_argument("--only", action="append", choices=[scenario.__name__ for scenario in SCENARIOS])
    parser.add_argument("--report", type=Path, help="write checks, calls and metrics as JSON")
    args = parser.parse_args()
    args.kelvin = args.kelvin.resolve(strict=True)
    args.stickhub = args.stickhub.resolve(strict=True)
    sys.stdout.reconfigure(errors="replace")
    results, ledger, current = [], {}, "setup"
    with tempfile.TemporaryDirectory(prefix="kelvin-workflows-", ignore_cleanup_errors=True) as tmp:
        root = Path(tmp).resolve()
        os.environ.update(KELVIN_OFFLINE="1", HOME=str(root), XDG_CONFIG_HOME=str(root), KELVIN_CONFIG_HOME=str(root),
                          USERPROFILE=str(root), APPDATA=str(root), LOCALAPPDATA=str(root), KELVIN_KICAD_CONFIG=str(root))
        source = files(args.stickhub)
        base = root / "base"
        normalize()
        hashes = files(base)
        print("binary", hashlib.sha256(args.kelvin.read_bytes()).hexdigest())
        print("base  ", BOARD, hashes[BOARD])
        selected = [scenario for scenario in SCENARIOS if not args.only or scenario.__name__ in args.only]
        for scenario in selected:
            current = scenario.__name__
            try:
                scenario()
            except Exception as error:
                check("runner", False, "the scenario runs to its end", f"{type(error).__name__}: {error}")
        current = "safety"
        check("source-untouched", files(args.stickhub) == source, "the --stickhub directory is unchanged",
              changed(source, files(args.stickhub)))
        metrics = exposure()
        finals = {folder.name: files(folder) for folder in sorted(root.iterdir()) if (folder / BOARD).is_file()}

    print("\nignored (matrix items this runner does not cover):")
    for name, why in NOT_COVERED.items():
        print(f"  SKIP {name}: {why}")
    passed = sum(result["passed"] for result in results)
    counts = dict(selected=len(selected), executed=len(results), passed=passed, failed=len(results) - passed,
                  ignored=len(NOT_COVERED))
    print(" ".join(f"{name}={count}" for name, count in counts.items()))
    if args.report:
        args.report.write_text(json.dumps(dict(counts=counts, base=hashes, final=finals, checks=results, metrics=metrics, calls=ledger,
                                               ignored=NOT_COVERED), indent=1), encoding="utf-8")
    raise SystemExit(0 if results and passed == len(results) else 1)

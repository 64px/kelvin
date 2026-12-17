"""Map every definition of the pcbnew package to three ranked improvements.

Run from the repository root:  python -B docs/audit/2026-12-16/members/build.py
Reads:   crates/api/python/pcbnew/*.py (ast only, never imported),
         crates/ax/src/ax/ipc_docs/pcbnew_index.tsv (the compiled list: rows and lineage),
         docs/ax/ipc.md (the gap table), members/recommendations.json.
Writes:  members/definitions.tsv, members/inherited.tsv, members/summary.json.
"""
import ast
import collections
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[4]
HERE = pathlib.Path(__file__).resolve().parent
PACKAGE = ROOT / "crates/api/python/pcbnew"
INDEX = ROOT / "crates/ax/src/ax/ipc_docs/pcbnew_index.tsv"
GUIDE = ROOT / "docs/ax/ipc.md"

WRITE_MODES = set("wax+")
FS_CALLS = {("os", "replace"), ("os", "rename"), ("os", "remove"), ("os", "unlink"), ("os", "makedirs"), ("os", "mkdir"), ("os", "rmdir"),
            ("shutil", "copy"), ("shutil", "copy2"), ("shutil", "copyfile"), ("shutil", "move"), ("shutil", "rmtree"), ("shutil", "copytree")}
TRACKED = {"write", "copy", "move", "remove", "make_folder", "remove_folder", "record_written", "record_removed", "tracking"}
SUBPROCESS = {"run", "Popen", "call", "check_call", "check_output"}
SERVER_WRITE = {"update_items", "create_items", "delete_items", "set_title_block", "set_item_settings", "_commit"}
SERVER_READ = {"_item_query", "_ask", "ask", "_query_board"}
MUTATE = {"_touch", "_mark_changed", "_edit", "_sync_child"}
EDITOR_WORDS = ("Focus", "Selection", "IsActionRunning", "Refresh", "UpdateUserInterface", "Invoke", "ShowBoard", "Frame", "Editor")


def dotted(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        inner = dotted(node.value)
        return f"{inner}.{node.attr}" if inner else node.attr
    return ""


def walk_own(node):
    stack = list(ast.iter_child_nodes(node))
    while stack:
        child = stack.pop()
        if isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef, ast.ClassDef, ast.Lambda)):
            continue
        yield child
        stack.extend(ast.iter_child_nodes(child))


def body_of(function):
    body = list(function.body)
    if body and isinstance(body[0], ast.Expr) and isinstance(getattr(body[0], "value", None), ast.Constant) and isinstance(body[0].value.value, str):
        body = body[1:]
    return body


class Module:
    def __init__(self, path):
        self.path = path
        self.name = path.name
        self.tree = ast.parse(path.read_text(encoding="utf-8"), filename=str(path))
        self.functions = {}
        self.classes = {}
        self.imports = {}
        self.assigned = {}
        self._index(self.tree, [])

    def _index(self, node, scope):
        for child in ast.iter_child_nodes(node):
            if isinstance(child, ast.ClassDef):
                qualname = ".".join(scope + [child.name])
                self.classes[qualname] = child
                for statement in child.body:
                    if isinstance(statement, ast.Assign) and isinstance(statement.value, (ast.Call, ast.Lambda)):
                        for target in statement.targets:
                            if isinstance(target, ast.Name):
                                self.assigned[f"{qualname}.{target.id}"] = statement
                self._index(child, scope + [child.name])
            elif isinstance(child, (ast.FunctionDef, ast.AsyncFunctionDef)):
                qualname = ".".join(scope + [child.name])
                self.functions.setdefault(qualname, child)
                self._index(child, scope + [child.name, "<locals>"])
            elif isinstance(child, ast.ImportFrom) and not scope:
                for alias in child.names:
                    self.imports[alias.asname or alias.name] = ((child.module or "").lstrip("."), alias.name)
            elif not isinstance(child, (ast.expr, ast.stmt)):
                continue
            elif isinstance(child, (ast.If, ast.Try, ast.With, ast.For)):
                self._index(child, scope)


def parameters(function):
    names = [a.arg for a in function.args.posonlyargs + function.args.args + function.args.kwonlyargs]
    if function.args.vararg:
        names.append(function.args.vararg.arg)
    return [n for n in names if n not in ("self", "cls")]


def direct_signals(function, module):
    s = collections.defaultdict(list)
    params = set(parameters(function))
    checked = set()
    referenced = set()
    serves = any(isinstance(n, ast.Constant) and n.value == "serve" for n in walk_own(function))
    waits = any(isinstance(n, ast.Call) and dotted(n.func).endswith(".wait") and n.args for n in walk_own(function))
    for node in walk_own(function):
        line = getattr(node, "lineno", function.lineno)
        if isinstance(node, ast.Name):
            referenced.add(node.id)
        if isinstance(node, ast.Attribute):
            referenced.add(node.attr)
        if isinstance(node, ast.Raise) and node.exc is not None:
            target = node.exc.func if isinstance(node.exc, ast.Call) else node.exc
            if dotted(target).endswith("NotImplementedError"):
                s["nie"].append(line)
        if isinstance(node, ast.ExceptHandler):
            broad = node.type is None or dotted(node.type) in ("Exception", "BaseException")
            quiet = all(isinstance(b, (ast.Pass, ast.Continue)) or (isinstance(b, ast.Return) and (b.value is None or isinstance(b.value, ast.Constant))) for b in node.body)
            if broad and quiet:
                s["swallow"].append(line)
        if not isinstance(node, ast.Call):
            continue
        name = dotted(node.func)
        head, _, tail = name.rpartition(".")
        last = tail or name
        if name == "isinstance" and node.args and isinstance(node.args[0], ast.Name):
            checked.add(node.args[0].id)
        if name in ("suppress", "contextlib.suppress") and any(dotted(a) in ("Exception", "BaseException") for a in node.args):
            s["swallow"].append(line)
        if name == "open" and len(node.args) >= 2 and isinstance(node.args[1], ast.Constant) and isinstance(node.args[1].value, str) and WRITE_MODES & set(node.args[1].value):
            s["raw_write"].append(line)
            s["raw_open"].append(line)
        if name == "open":
            for keyword in node.keywords:
                if keyword.arg == "mode" and isinstance(keyword.value, ast.Constant) and WRITE_MODES & set(str(keyword.value.value)):
                    s["raw_write"].append(line)
                    s["raw_open"].append(line)
        if (head.split(".")[-1], last) in FS_CALLS or last in ("write_text", "write_bytes"):
            s["raw_write"].append(line)
        if head.endswith("_files") and last in TRACKED:
            s["tracked_write"].append(line)
        if head.endswith("subprocess") and last == "Popen" and serves:
            s["spawn_server"].append(line)
        elif head.endswith("subprocess") and last == "Popen":
            s["subprocess"].append(line)
            if not waits:
                s["no_timeout"].append(line)
        elif head.endswith("subprocess") and last in SUBPROCESS:
            keywords = {k.arg: k.value for k in node.keywords}
            s["subprocess"].append(line)
            if "timeout" not in keywords:
                s["no_timeout"].append(line)
            if dotted(keywords.get("stderr", ast.Constant(None))).endswith("DEVNULL"):
                s["stderr_dropped"].append(line)
            check = keywords.get("check")
            if not (isinstance(check, ast.Constant) and check.value is True):
                s["exit_unchecked"].append(line)
        if last == "mkdtemp":
            s["mkdtemp"].append(line)
        if last in SERVER_WRITE:
            s["server_write"].append(line)
        if last == "query" and "session" in head.lower():
            s["server_read"].append(line)
        if last in SERVER_READ:
            s["server_read"].append(line)
        if last in ("_item_query", "query", "_ask", "ask", "call") and node.args:
            for argument in node.args[:2]:
                if isinstance(argument, ast.Constant) and isinstance(argument.value, str) and "." in argument.value or isinstance(argument, ast.Constant) and last == "call":
                    s["target"].append(str(argument.value))
                    break
        if last == "_flush":
            s["flush"].append(line)
        if last in MUTATE:
            s["mutate"].append(line)
        if last in ("save", "save_as") and head.endswith("board"):
            s["server_file"].append(line)
        if last == "attach" and head.endswith("Session") or name == "KiCad":
            s["server_read"].append(line)
        if last == "_editor_only":
            s["editor_only"].append(line)
        if name == "int" and len(node.args) == 1 and isinstance(node.args[0], ast.Name) and node.args[0].id in params:
            s["int_cast"].append((line, node.args[0].id))
        if "KELVIN_BINARY" in ast.unparse(node):
            s["needs_binary"].append(line)
    if "returncode" in referenced:
        s.pop("exit_unchecked", None)
    if referenced & {"_folders", "mkdtemp", "gettempdir", "NamedTemporaryFile", "TemporaryFile", "socket_folder"} or module.name == "_offline.py":
        if "raw_write" in s:
            s["temp_write"] = s.pop("raw_write")
    if module.name == "_files.py" and "raw_write" in s:
        s["tracked_write"] = s.pop("raw_write")
    if "warn_once" in referenced or "warn" in referenced and module.name != "_host.py":
        s["warns"].append(function.lineno)
    if referenced & {"_folders", "rmtree", "TemporaryDirectory"}:
        s.pop("mkdtemp", None)
    s["int_cast"] = [(line, p) for line, p in s.get("int_cast", []) if p not in checked]
    if not s["int_cast"]:
        del s["int_cast"]
    for node in walk_own(function):
        if isinstance(node, (ast.Assign, ast.AugAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            for target in targets:
                if dotted(target).startswith("self.") and function.name != "__init__":
                    s["self_assign"].append(node.lineno)
        if isinstance(node, ast.Constant) and node.value == "KELVIN_BINARY":
            s["needs_binary"].append(node.lineno)
    for node in walk_own(function):
        if isinstance(node, ast.Attribute) and dotted(node).startswith("self._proto.") and isinstance(node.ctx, ast.Load):
            s["field"].append(dotted(node)[len("self._proto."):])
    body = body_of(function)
    raised = [n for n in walk_own(function) if isinstance(n, ast.Raise) and n.exc is not None]
    if raised and all(dotted(n.exc.func if isinstance(n.exc, ast.Call) else n.exc).split(".")[-1] in ("TypeError", "SystemError", "_wrong", "_type_error") for n in raised):
        s["refusal_only"].append(function.lineno)
    returns = [n for n in walk_own(function) if isinstance(n, ast.Return)]
    if body and isinstance(body[-1], ast.Raise) and not returns:
        s["always_raises"].append(body[-1].lineno)
    if len(body) == 1 and isinstance(body[0], ast.Return) and (body[0].value is None or isinstance(body[0].value, (ast.Constant, ast.List, ast.Tuple))):
        value = body[0].value
        if value is None or (isinstance(value, ast.Constant) and value.value in (None, False)) or (isinstance(value, (ast.List, ast.Tuple)) and not value.elts):
            s["constant"].append(body[0].lineno)
    if len(body) == 1 and isinstance(body[0], (ast.Return, ast.Expr)) and isinstance(getattr(body[0], "value", None), ast.Call):
        s["delegates"].append(body[0].lineno)
    if not ast.get_docstring(function):
        s["no_doc"].append(function.lineno)
    return {k: v for k, v in s.items() if v}


def callees(function, module, modules):
    found = []
    imports = dict(module.imports)
    for node in walk_own(function):
        if isinstance(node, ast.ImportFrom):
            for alias in node.names:
                imports[alias.asname or alias.name] = ((node.module or "").lstrip("."), alias.name)
    for node in walk_own(function):
        if not isinstance(node, ast.Call):
            continue
        if isinstance(node.func, ast.Name):
            name = node.func.id
            if name in module.functions:
                found.append(("fn", module.name, name))
            elif name in imports:
                source, original = imports[name]
                target = modules.get(f"{source}.py")
                if target and original in target.functions:
                    found.append(("fn", target.name, original))
        elif isinstance(node.func, ast.Attribute) and dotted(node.func.value) in ("self", "cls", "type(self)"):
            found.append(("self", node.func.attr))
        elif isinstance(node.func, ast.Attribute) and isinstance(node.func.value, ast.Call):
            found.append(("any", node.func.attr))
        elif isinstance(node.func, ast.Attribute) and dotted(node.func.value) in imports:
            source, original = imports[dotted(node.func.value)]
            target = modules.get(f"{original}.py") or modules.get(f"{source}.py")
            if target and node.func.attr in target.functions:
                found.append(("fn", target.name, node.func.attr))
            elif target and f"{original}.{node.func.attr}" in target.functions:
                found.append(("fn", target.name, f"{original}.{node.func.attr}"))
    return found


def read_index():
    functions, classes, methods = [], {}, collections.defaultdict(dict)
    for line in INDEX.read_text(encoding="utf-8").splitlines():
        cells = line.split("\t")
        if cells[0] == "F":
            functions.append(dict(name=cells[1], signature=cells[2], module=cells[3], origin=cells[4], effects=cells[6] if len(cells) > 6 else None))
        elif cells[0] == "C":
            classes[cells[1]] = cells[2].split(",")
        elif cells[0] == "M":
            methods[cells[1]][cells[2]] = dict(kind=cells[3], signature=cells[4], module=cells[5], origin=cells[6], effects=cells[8] if len(cells) > 8 else None)
    return functions, classes, methods


def read_gaps():
    text = GUIDE.read_text(encoding="utf-8")
    body = text.split("<!-- pcbnew-gaps:start -->")[1].split("<!-- pcbnew-gaps:end -->")[0]
    gaps = {}
    for line in body.splitlines():
        if line.startswith("| `"):
            module, method, why = [c.strip().strip("`") for c in line.strip("|").split("|")]
            gaps[(module, method)] = why
    return gaps


def c3(name, bases_of, memo):
    if name in memo:
        return memo[name]
    sequences = [list(c3(b, bases_of, memo)) for b in bases_of.get(name, [])] + [list(bases_of.get(name, []))]
    result = [name]
    while any(sequences):
        for sequence in sequences:
            if not sequence:
                continue
            head = sequence[0]
            if not any(head in s[1:] for s in sequences):
                break
        else:
            memo[name] = None
            return None
        result.append(head)
        sequences = [s[1:] if s and s[0] == head else s for s in sequences]
    memo[name] = result
    return result


def ast_lineage(modules, classes):
    keys = {}
    for module in modules.values():
        for qualname, node in module.classes.items():
            keys[(module.name, qualname)] = node
    exported = {name for name in classes if "." not in name}
    def key_of(module_name, qualname):
        return qualname if qualname in exported else f"{module_name[:-3]}.{qualname}"
    by_simple = collections.defaultdict(list)
    for (module_name, qualname) in keys:
        by_simple[qualname.split(".")[-1]].append(key_of(module_name, qualname))
    bases_of = {}
    for (module_name, qualname), node in keys.items():
        module = modules[module_name]
        resolved = []
        for base in node.bases:
            name = dotted(base).split(".")[-1]
            if name in module.imports:
                name = module.imports[name][1]
            candidates = by_simple.get(name, [])
            local = [c for c in candidates if c in (key_of(module_name, name),)]
            pick = local or (candidates if len(candidates) == 1 else [c for c in candidates if "." not in c])
            if pick:
                resolved.append(pick[0])
        bases_of[key_of(module_name, qualname)] = resolved
    memo = {}
    agree = sum(1 for name, lineage in classes.items() if c3(name, bases_of, memo) == lineage)
    return agree, bases_of


def main():
    recs = {r["id"]: r for r in json.loads((HERE / "recommendations.json").read_text(encoding="utf-8"))}
    for folder in ("opus", "supplement"):
        data = json.loads((HERE.parent / folder / "recommendations.json").read_text(encoding="utf-8"))
        for r in (data if isinstance(data, list) else next(iter(data.values()))):
            recs.setdefault(r["id"], r)
    modules = {p.name: Module(p) for p in sorted(PACKAGE.glob("*.py"))}
    functions, classes, methods = read_index()
    gaps = read_gaps()
    effects_column = any(f["effects"] is not None for f in functions)
    session_text = "".join(p.read_text(encoding="utf-8") for p in sorted(PACKAGE.glob("*.py")))

    nodes = {}
    for module in modules.values():
        for qualname, node in module.functions.items():
            nodes[(module.name, qualname)] = node
    direct = {key: direct_signals(node, modules[key[0]]) for key, node in nodes.items()}
    installer = ("_shape_engine.py", "method.<locals>.function")
    for module in modules.values():
        tables = {t.id: n.value for n in module.tree.body if isinstance(n, ast.Assign) and isinstance(n.value, ast.Dict) for t in n.targets if isinstance(t, ast.Name)}
        for n in module.tree.body:
            call = getattr(n, "value", None)
            if not (isinstance(n, ast.Expr) and isinstance(call, ast.Call) and dotted(call.func) == "install" and len(call.args) == 4):
                continue
            owner, table = call.args[1].value, tables.get(dotted(call.args[3]))
            for k, spec in zip(table.keys, table.values):
                mutates = any(kw.arg == "mutates" and isinstance(kw.value, ast.Constant) and kw.value.value for kw in getattr(spec, "keywords", []))
                key = ("_shape_engine.py", f"{owner}.{k.value}")
                nodes[key] = spec
                spec.name, spec.args = k.value, ast.arguments(posonlyargs=[], args=[], kwonlyargs=[], kw_defaults=[], defaults=[], vararg=ast.arg(arg="arguments"))
                spec.body = [ast.Return(value=spec)]
                direct[key] = {"server_read": [spec.lineno], "engine_table": [f"{module.name}:{spec.lineno}"]} | ({"self_assign": [spec.lineno]} if mutates else {})
    exported = {name for name in classes if "." not in name}
    class_place = {}
    for module in modules.values():
        for qualname in module.classes:
            class_place.setdefault(qualname if qualname in exported else f"{module.name[:-3]}.{qualname}", (module.name, qualname))
    owner_of = {}
    for owner, members in methods.items():
        for name, row in members.items():
            owner_of.setdefault((row["module"], row["origin"]), owner)

    def resolve_self(key, attr):
        owner = owner_of.get(key)
        if owner is not None:
            for held in classes.get(owner, [owner]):
                place = class_place.get(held)
                if place and (place[0], f"{place[1]}.{attr}") in nodes:
                    return [(place[0], f"{place[1]}.{attr}")]
        if owner is None:
            module = modules[key[0]]
            prefix = key[1].rsplit(".", 1)[0]
            candidate = (key[0], f"{prefix}.{attr}")
            return [candidate] if candidate in nodes else []
        for held in classes.get(owner, [owner]):
            row = methods.get(held, {}).get(attr)
            if row:
                return [(row["module"], row["origin"])]
        return []

    by_method = collections.defaultdict(list)
    for owner, members in methods.items():
        for member, row in members.items():
            if (row["module"], row["origin"]) not in by_method[member]:
                by_method[member].append((row["module"], row["origin"]))
    edges = {}
    for key, node in nodes.items():
        out = []
        for call in callees(node, modules[key[0]], modules):
            if call[0] == "fn":
                out.append((call[1], call[2]))
            elif call[0] == "any":
                candidates = by_method.get(call[1], [])
                out.extend(candidates if len(candidates) <= 4 else [])
            else:
                resolved = resolve_self(key, call[1])
                if not resolved and owner_of.get(key):
                    owner = owner_of[key]
                    resolved = [(methods[c][call[1]]["module"], methods[c][call[1]]["origin"]) for c, lineage in classes.items() if owner in lineage and call[1] in methods.get(c, {})]
                out.extend(resolved[:4])
        edges[key] = [t for t in out if t in nodes and t != key]

    carried = ("server_file", "raw_write", "tracked_write", "subprocess", "no_timeout", "stderr_dropped", "server_write", "server_read", "flush", "mutate", "needs_binary", "mkdtemp", "spawn_server")
    reach = {key: {s for s in carried if s in direct[key]} for key in nodes}
    for key in nodes:
        if "always_raises" in direct[key] and "nie" in direct[key]:
            reach[key].add("raises_nie_always")
    changed = True
    while changed:
        changed = False
        for key, targets in edges.items():
            for target in targets:
                extra = reach[target] - reach[key]
                if extra:
                    reach[key] |= extra
                    changed = True
    for key in nodes:
        if "flush" in reach[key]:
            reach[key].add("server_write")

    def always_unsupported(key):
        d = direct[key]
        if "always_raises" in d:
            return True
        body = body_of(nodes[key])
        if len(body) == 1 and isinstance(body[0], (ast.Return, ast.Expr)) and isinstance(getattr(body[0], "value", None), ast.Call):
            return any("raises_nie_always" in reach.get(t, ()) and "always_raises" in direct.get(t, {}) for t in edges[key][:1])
        return False

    def category(key, name, kind, is_function):
        d, r = direct[key], reach[key]
        if always_unsupported(key):
            return "unsupported"
        last = body_of(nodes[key])[-1:] if hasattr(nodes[key], "body") else []
        if "warns" in d and last and isinstance(last[0], ast.Return) and (last[0].value is None or isinstance(last[0].value, ast.Constant)) and not r - {"needs_binary"}:
            return "unsupported"
        if r & {"raw_write", "tracked_write", "server_file"} and not (name.startswith(("Get", "Is")) and "subprocess" in r):
            return "file_effects"
        if r & {"server_write", "mutate"} or "self_assign" in d or kind == "method" and name.startswith(("Set", "Add", "Remove", "Delete", "Clear", "Append")) and "delegates" in d:
            return "state_mutation"
        if r & {"server_read", "spawn_server", "subprocess"} or name.startswith("Cast_to_") or "delegates" in d and kind != "property":
            return "adapter"
        if is_function or kind == "static":
            return "pure_helper"
        return "accessor"

    present = lambda text: text in session_text

    def status(rec_id, key):
        d = direct[key]
        if rec_id == "S-PY-03":
            return "addressed-in-tree" if present("shutil.which") else "open"
        if rec_id == "S-PY-04":
            return "addressed-in-tree" if present("weakref.finalize") else "open"
        if rec_id == "M-PY-04":
            return "partly-in-tree" if effects_column else "open"
        if rec_id == "M-PY-01":
            text = ast.unparse(nodes[("_eda_text_set.py", "EDA_TEXT_SET._text_box")])
            return "open" if "rotated text" in text and "PCB_TEXT" not in text else ("partly-in-tree" if "rotated text" in text else "addressed-in-tree")
        if rec_id == "S-PY-02":
            return "addressed-in-tree" if present("stderr.log") else "open"
        if rec_id == "M-PY-02":
            source = ast.unparse(nodes[key]) if key in nodes else ""
            return "addressed-in-tree" if "_files.write" in source or "_pending" in source else "open"
        return "open"

    def improvements(key, entry, cat, gap_reason):
        d, r = direct[key], reach[key]
        name, owner = entry["name"], entry.get("owner")
        lines = lambda sig: ",".join(str(x if isinstance(x, int) else x[0]) for x in sorted(set(d.get(sig, []))))[:40]
        items = []
        add = lambda rec, value, why, specific=True: items.append(dict(rec=rec, value=value, why=why, specific=specific, status=status(rec, key)))
        origin = key[1]
        if origin in ("EDA_TEXT_SET._text_box", "EDA_TEXT_SET.GetTextBox"):
            add("M-PY-01", 4, "raises for any rotated text, but KiCad's GetTextBox never rotates; item.text_line_box already returns KiCad's box for line -1 too; line -1 returns GetBoundingBox, which adds the knockout margin")
        if origin == "EDA_TEXT_SET.TextHitTest":
            add("M-PY-03", 3, "tests the axis-aligned GetBoundingBox; KiCad rotates the point into the text frame and tests GetTextBox, so corners of rotated or knockout text answer a false hit")
        if origin.startswith("FILE_OUTPUTFORMATTER") or origin.startswith("_PendingFile"):
            add("M-PY-02", 3, "file formatter: writes through _files.write (temp file, fsync, mode kept, recorded) once Finish runs")
        if origin == "PCB_TABLE.Autosize":
            add("M-PY-07", 3, "gap reason 'Needs text metrics' is stale: the engine has text_extents and item.text_line_box")
        if origin == "BOARD._flush":
            add("M-PY-05", 4, "sends title block, one KelvinSetItemSettings per item, an UpdateItems commit, a CreateItems commit and an uncommitted DeleteItems: a failure midway leaves the earlier parts applied")
        if "engine_table" in d:
            add("M-PY-13", 3, f"declared in a table ({d['engine_table'][0]}) and computed by the engine: with no board loaded the first call starts a hidden kelvin api serve on an empty board; every call is one IPC round trip")
        if "spawn_server" in d:
            add("S-PY-04", 2, f"starts kelvin api serve (line {lines('spawn_server')}); it lives until the interpreter exits")
        if "raw_write" in d and "raw_open" in d:
            add("S-PY-01", 3, f"truncating open() at line {lines('raw_open')}, outside _files.write")
        if "server_file" in r and cat == "file_effects":
            add("S-PY-08", 2, "the board file is written by the server (SaveDocument), so the Python run report does not see it", specific=True)
        if "raw_write" in d:
            add("S-PY-08", 2, f"file operation at line {lines('raw_write')} bypasses _files, so the run report cannot list it")
        if "no_timeout" in d:
            add("S-PY-09", 2, f"{len(d['no_timeout'])} child process(es) with no timeout (lines {lines('no_timeout')})")
        if "stderr_dropped" in d:
            add("S-PY-02", 2, f"stderr sent to DEVNULL at line {lines('stderr_dropped')}: the cause of a failed start is lost")
        if "exit_unchecked" in d:
            add("S-PY-07", 2, f"exit code of the child at line {lines('exit_unchecked')} is not read")
        if "mkdtemp" in d:
            add("S-PY-07", 1, f"mkdtemp at line {lines('mkdtemp')} is not registered for removal")
        if "server_write" in r and cat in ("state_mutation", "file_effects"):
            via = "directly" if "server_write" in d else "through BOARD._flush"
            add("S-IPC-09", 3, f"edits reach the board {via}; the server records them as the person's edits, not the plugin's")
            if origin != "BOARD._flush" and "flush" in r:
                add("M-PY-05", 2, "its edits land through BOARD._flush, which splits one save into several commits and an uncommitted delete")
        if "int_cast" in d:
            names = sorted({p for _, p in d["int_cast"]})
            add("M-PY-06", 2, f"int() truncates a float {', '.join(names)} where KiCad's SWIG wrapper raises TypeError (lines {lines('int_cast')})")
        if "swallow" in d:
            add("M-PY-09", 2, f"broad except that drops the error at line {lines('swallow')}")
        if cat == "unsupported" and "warns" in d and "always_raises" not in d:
            add("S-PY-05", 2, "does nothing and returns KiCad's empty answer; one warning line goes to stderr, the run reply has no field for it")
            items[-1]["status"] = "addressed-in-tree"
            add("M-PY-08", 2, "a plugin that relies on it gets no error; kelvin plugin test does not flag the call")
        elif cat == "unsupported" and "nie" not in d and not any("nie" in direct.get(t, {}) for t in edges.get(key, [])[:1]):
            add("M-PY-08", 1, "always raises TypeError or SystemError, as KiCad's SWIG wrapper does for these call forms; exact port, keep it and warn at test time")
            add("S-PY-11", 1, "pin the refusal text against KiCad's module", specific=False)
        elif cat == "unsupported":
            if gap_reason is None and "nie" in d:
                add("K-IPC-04", 3, "raises NotImplementedError but has no row in the gap table of docs/ax/ipc.md")
            add("M-PY-08", 3 if name[:1].isupper() else 1, f"always raises NotImplementedError ({gap_reason or 'see line ' + lines('nie')}); kelvin plugin test does not warn a plugin that calls it")
        elif "nie" in d:
            add("M-PY-08", 2, f"raises NotImplementedError on some inputs ({gap_reason or 'see line ' + lines('nie')}); kelvin plugin test does not flag the call")
        if cat == "unsupported" and "warns" in d:
            pass
        elif "editor_only" in d or ("constant" in d and entry["kind_row"] == "F" and any(w in name for w in EDITOR_WORDS)):
            add("S-PY-05", 2, "returns KiCad's empty answer with no word on why: there is no editor")
        if "needs_binary" in r and entry["kind_row"] == "F":
            add("S-PY-03", 2, "needs the kelvin program; KELVIN_BINARY or PATH")
        if name in ("LoadBoard", "NewBoard", "CreateEmptyBoard"):
            add("S-PY-04", 2, "starts one kelvin api serve per board; nothing stops it before the interpreter exits")
        if "FootprintWizard" in origin:
            add("S-PY-10", 2, "wizard hook: Kelvin loads the class and never calls it")
        if cat == "adapter" and "subprocess" in r:
            add("M-PY-04", 2, "starts a kelvin child process and reads its output (needs the program, one process per call); help prints only the signature")
        if cat == "adapter" and "server_read" in r and entry.get("kind") in ("method", "property"):
            add("M-PY-10", 1, "one IPC round trip per call with no cache keyed to the board's edit count; a loop over N items makes N requests")
        if cat in ("file_effects", "state_mutation") and "no_doc" in d:
            effect = "writes files" if cat == "file_effects" else ("edits the served board" if "server_write" in r else "changes the proxy, sent at the next flush")
            add("M-PY-04", 2 if cat == "file_effects" else 1, f"{effect}; kelvin plugin api --python prints only the signature")
        if cat == "pure_helper":
            add("S-PY-11", 2, f"pure rewrite of SWIG C++; compare {name}{entry.get('signature', '')} with KiCad's module on generated inputs", specific=False)
        target = (d.get("target") or [None])[0]
        field = (d.get("field") or [None])[0]
        source = f"engine query {target}" if target else (f"proto field {field}" if field else "proxy state")
        fills = {
            "unsupported": [("K-IPC-04", 1, "keep the gap row and its reason in step with the code"), ("S-PY-11", 1, "pin which call forms KiCad's module accepts here")],
            "file_effects": [("M-PY-04", 1, "state which files it writes in the help line"), ("S-PY-08", 1, "check that the run report lists each file it writes")],
            "state_mutation": [("S-IPC-02", 1, f"writes {source}; no check compares the saved board with KiCad's after the same call"), ("M-PY-04", 1, "help does not say the change waits for the next flush or save")],
            "adapter": [("S-IPC-02", 1, f"answers from {source}; no check compares it with KiCad's"), ("S-PY-11", 1, "pin the argument forms it accepts against KiCad's module")],
            "accessor": [("S-PY-11", 1, f"reads {source}; no check compares the value with KiCad's module on corpus boards"), ("S-IPC-02", 1, "the served value it mirrors has no KiCad comparison")],
            "pure_helper": [("M-PY-06", 1, "no check that non-int arguments raise TypeError as SWIG does")],
        }[cat] + [("S-PY-12", 1, "no docstring; help shows the signature only")]
        for rec, value, why in fills:
            if len({i["rec"] for i in items}) >= 3:
                break
            add(rec, value, why, specific=False)
        seen, ranked = set(), []
        order = lambda i: (i["status"] not in ("open", "partly-in-tree"), -i["value"], not i["specific"])
        for item in sorted(items, key=order):
            if item["rec"] not in seen:
                seen.add(item["rec"])
                ranked.append(item)
        while len(ranked) < 3:
            ranked.append(dict(rec="S-PY-12", value=0, why="placeholder", specific=False, status="open"))
        return ranked[:3]

    rows, inherited, missing = [], [], []
    summary = collections.Counter()
    per_rec = collections.Counter()
    gap_keys = {(m, o) for m, o in gaps}
    defs_by_key = {}
    nie_keys = set()
    cross, cross_examples = collections.Counter(), []

    def emit(entry_id, kind_row, kind, key, name, signature, owner=None, effects=None):
        if key[0] not in modules:
            found = [(m, key[1]) for m in modules if (m, key[1]) in nodes]
            key = found[0] if found else key
            if key[0] not in modules:
                missing.append(entry_id)
                return
        if key not in nodes and owner and f"{owner}.{name}" in modules[key[0]].assigned:
            statement = modules[key[0]].assigned[f"{owner}.{name}"]
            key = (key[0], f"{owner}.{name}")
            nodes[key] = statement
            statement.name, statement.body = name, [statement]
            direct[key] = {"assigned": [statement.lineno]} | ({"self_assign": [statement.lineno]} if name.startswith("Set") else {})
            reach[key], edges[key] = set(), []
        if key not in nodes and "<locals>" in key[1] and (key[0], key[1].split(".<locals>")[0]) in nodes:
            factory = nodes[(key[0], key[1].split(".<locals>")[0])]
            key = (key[0], f"{owner}.{name}" if owner else name)
            nodes[key] = factory
            direct[key] = {"factory": [factory.lineno]} | ({"self_assign": [factory.lineno]} if name.startswith("Set") else {})
            reach[key], edges[key] = set(), []
        if key not in nodes:
            missing.append(entry_id)
            return
        gap = gaps.get((key[0], key[1])) or gaps.get((key[0], key[1].split(".")[-1]))
        cat = category(key, name, kind, kind_row == "F")
        entry = dict(name=name, owner=owner, kind=kind, kind_row=kind_row, signature=signature)
        top = improvements(key, entry, cat, gap)
        shown = {"nie", "raw_write", "tracked_write", "subprocess", "no_timeout", "server_write", "server_read", "mutate", "int_cast", "swallow", "mkdtemp", "stderr_dropped", "editor_only"}
        via = {f"~{s}" for s in reach[key] - set(direct[key]) if s in ("raw_write", "tracked_write", "subprocess", "server_write")}
        signals = sorted((set(direct[key]) & shown) | via)
        node = nodes[key]
        if effects is not None:
            theirs = set() if effects == "-" else set(effects.split(","))
            mine = {"files"} if cat == "file_effects" else set()
            cross["files_agree" if ("files" in theirs) == bool(mine) else "files_differ"] += 1
            if ("files" in theirs) != bool(mine):
                cross_examples.append(f"{entry_id}:{effects}/{cat}")
            cross["raises_tagged"] += "raises" in theirs
            cross["raises_tagged_and_unsupported"] += "raises" in theirs and cat == "unsupported"
        rows.append([entry_id, kind, cat, f"{key[0]}:{node.lineno}", ",".join(signals) or "-"] + [f"{i['rec']}|{i['value']}|{'s' if i['specific'] else 'f'}|{i['status']}|{i['why']}" for i in top])
        defs_by_key[(owner, name)] = cat
        if "nie" in direct[key] or any("nie" in direct.get(t, {}) for t in edges.get(key, [])[:1]):
            nie_keys.add((owner, name))
        summary[cat] += 1
        summary["specific_3" if all(i["specific"] for i in top) else ("specific_" + str(sum(i["specific"] for i in top)))] += 1
        for i in top:
            per_rec[i["rec"]] += 1

    for f in functions:
        emit(f"pcbnew.{f['name']}", "F", "function", (f["module"], f["origin"]), f["name"], f["signature"], effects=f["effects"])
    for owner in sorted(methods):
        for name, row in sorted(methods[owner].items()):
            emit(f"{owner}.{name}", "M", row["kind"], (row["module"], row["origin"]), name, row["signature"], owner, effects=row["effects"])

    unsupported_owned = {(o, n) for (o, n), c in defs_by_key.items() if c == "unsupported" and o}
    nie_owned = {(o, n) for (o, n) in unsupported_owned if (o, n) in nie_keys}
    class_rows = []
    shadow_defs = {}
    total_members = shadowed = inherited_unsupported = 0
    for name, lineage in sorted(classes.items()):
        resolved = {}
        for held in lineage:
            for member in methods.get(held, {}):
                resolved.setdefault(member, held)
        total_members += len(resolved)
        own = sum(1 for m, o in resolved.items() if o == name)
        raising = [m for m, o in resolved.items() if (o, m) in nie_owned]
        lost = []
        for member, owner in resolved.items():
            if owner != name:
                inherited.append([f"{name}.{member}", f"{owner}.{member}", defs_by_key.get((owner, member), "?")])
            if (owner, member) in nie_owned:
                later = [h for h in lineage[lineage.index(owner) + 1:] if member in methods.get(h, {}) and (h, member) not in unsupported_owned]
                if later:
                    lost.append(f"{member}<{later[0]}")
                    shadow_defs[f"{owner}.{member}"] = later[0]
        inherited_raising = [m for m in raising if resolved[m] != name]
        shadowed += len(lost)
        inherited_unsupported += len(inherited_raising)
        top = []
        if lost:
            top.append(f"M-PY-11|3|s|open|{len(lost)} member(s) resolve to a raising owner although a later base implements them: {' '.join(sorted(lost))[:160]}")
        if inherited_raising and not name.startswith("_") and "." not in name:
            top.append(f"M-PY-12|2|s|open|{len(inherited_raising)} inherited member(s) always raise here: {' '.join(sorted(inherited_raising)[:8])}{' ...' if len(inherited_raising) > 8 else ''}")
        counts = collections.Counter(c for (o, m), c in defs_by_key.items() if o == name)
        if counts.get("file_effects"):
            top.append(f"M-PY-04|2|s|open|{counts['file_effects']} own member(s) write files; class help names none")
        if counts.get("state_mutation"):
            top.append(f"S-IPC-09|2|s|open|{counts['state_mutation']} own member(s) change the board or the proxy")
        if counts.get("unsupported"):
            top.append(f"M-PY-08|2|s|open|{counts['unsupported']} own member(s) always raise")
        top += [
            f"S-PY-12|1|f|open|check that help separates {own} own and {len(resolved) - own} inherited members",
            f"S-IPC-02|1|f|open|compare values and exception types for {name} calls with KiCad",
            f"K-IPC-04|1|f|open|compare the {len(resolved)} indexed names with KiCad's {name} and document missing members",
        ]
        class_rows.append([name, "class", "class", "-", f"members={len(resolved)},own={own}"] + top[:3])

    for row in rows:
        if row[0] in shadow_defs:
            row[5:8] = [f"M-PY-11|3|s|open|shadows the working {row[0].split('.')[-1]} of {shadow_defs[row[0]]}, which every other item class inherits"] + row[5:7]
    agree, _ = ast_lineage(modules, classes)
    gap_unmatched = sorted(f"{m}:{o}" for (m, o) in gaps if (m, o) not in nodes and not any(k[0] == m and k[1].split(".")[-1] == o for k in nodes))
    nie_without_gap = sorted(f"{k[0]}:{k[1]}" for k, d in direct.items() if "nie" in d and gaps.get(k) is None and gaps.get((k[0], k[1].split(".")[-1])) is None and not k[1].split(".")[-1].startswith("__"))

    stale_rows = sorted(f"{m}:{o}" for (m, o) in gaps if (m, o) in nodes and "nie" not in direct[(m, o)] and not any("nie" in direct.get(t, {}) for t in edges.get((m, o), [])))
    header = ["id", "kind", "category", "where", "signals", "first", "second", "third"]
    with open(HERE / "definitions.tsv", "w", encoding="utf-8", newline="\n") as out:
        out.write("\t".join(header) + "\n")
        for row in rows + class_rows:
            if len(row) != len(header) or len({cell.split("|")[0] for cell in row[5:]}) != 3:
                raise ValueError(f"{row[0]} needs three distinct recommendations")
            out.write("\t".join(row) + "\n")
    with open(HERE / "inherited.tsv", "w", encoding="utf-8", newline="\n") as out:
        out.write("lookup\tresolves_to\tcategory\n")
        for row in inherited:
            out.write("\t".join(row) + "\n")
    result = dict(
        index=dict(functions=len(functions), classes=len(classes), methods=sum(len(m) for m in methods.values()), members_after_inheritance=total_members, inherited_lookups=len(inherited)),
        ast=dict(modules=len(modules), function_nodes=len(nodes), index_rows_without_node=missing, lineage_agrees=agree),
        categories={k: summary[k] for k in ("unsupported", "file_effects", "state_mutation", "adapter", "accessor", "pure_helper")},
        concrete_items=dict(all_three=summary["specific_3"], two=summary["specific_2"], one=summary["specific_1"], none=summary["specific_0"]),
        classes=dict(shadowed_implementations=shadowed, inherited_always_raising=inherited_unsupported),
        gaps=dict(rows=len(gaps), nie_sites_without_row=nie_without_gap, rows_without_definition=gap_unmatched, rows_whose_definition_no_longer_raises=stale_rows),
        recommendation_use=dict(per_rec.most_common()),
        index_effects_column=dict(present=bool(cross), **cross, file_disagreements=sorted(cross_examples)[:40]),
    )
    (HERE / "summary.json").write_text(json.dumps(result, indent=1) + "\n", encoding="utf-8")
    print(json.dumps({k: result[k] for k in ("index", "categories", "concrete_items", "classes")}, separators=(",", ":")))
    unknown = set(per_rec) - set(recs)
    if unknown:
        sys.exit(f"unknown recommendation ids: {sorted(unknown)}")


if __name__ == "__main__":
    main()

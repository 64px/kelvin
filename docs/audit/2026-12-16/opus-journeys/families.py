"""Map every agent entry point to a workflow family and mark which families a journey exercised.

python3 -I families.py KELVIN ACCESS_JSON OUT_JSON

KELVIN is a built binary. Its --full-tools catalogue is read live with cursors, in a scratch
folder with isolated settings. ACCESS_JSON is an inventory written by ../access.py (CLI paths,
script methods, IPC requests). Rules are prefix and keyword matches; the first match wins.
"""
import json
from pathlib import Path
import re
import sys
import tempfile

sys.path.insert(0, str(Path(__file__).resolve().parent))
from harness import Log, Mcp, isolated_env

RULES = [
    ("plugins and scripting", r"^(do|edit|execute|apply_batch|preview_batch|kelvin api|kelvin api serve|begin_commit|end_commit|.*selection|ping|get_version|get_kicad_binary_path|get_plugin_settings_path|run_action|kelvin_(command|query|get_arc_centers|set_item_settings))$"),
    ("project lifecycle", r"(upgrade|^kelvin (fp|sch|sym|pcb|sim|lib)$|kelvin version|kelvin pcb import|get_kicad_binary_path|get_board_enabled_layers|kelvin pcb import|get_open_documents|save_document|save_copy_of_document|revert_document|close_document|open_document|embedded_files|embedded_file)"),
    ("simulation", r"(^kelvin sim |sim netlist)"),
    ("library", r"(^part_(search|import)|^kelvin lib )"),
    ("review and checks", r"(kelvin pcb render|get_items_by_net|get_connected_items|get_nets|get_pad_shape|get_text_extents|get_bounding_box|hit_test|get_title_block|get_board_origin|get_board_layer|get_visible_layers|get_active_layer|get_graphics_defaults|appearance)"),
    ("schematic edit", r"(^net_(rename|color_set)$|kelvin pcb update)"),
    ("board layout edit", r"(^kelvin_(move|rotate|merge|fill)|refill_zones|interactive_move|flip_items|set_board_origin|set_active_layer|set_visible_layers|set_board_enabled_layers|set_board_editor|create_items|update_items|delete_items|get_items|get_item)"),
    ("git", r"^(vcs[._]|kelvin ax diff|pcb diff|sch diff)"),
    ("project lifecycle", r"^(project[._]|open|save|undo|redo|history|pcm[._]|kelvin api$|kelvin ax setup|recover)"),
    ("simulation", r"^(sim[._]|kelvin\.sim|kelvin sim|sch sim|kelvin sch sim)"),
    ("fabrication", r"(fab|gerber|drill|jobfile|ibom|place\b|pos\b|bom|ipc2581|odb|step|vrml|idf|hyperlynx|export|plot|kelvin\.export|panel|render3d|pcb3d|glb|blender|job\.run|jobset|models|stackup --list)"),
    ("routing and repair", r"(route|autoroute|fanout|stitch|tryCopper|teardrop|tuning|unroute|track|via\b|board_step_sizes|board\.opens|ratsnest|expand_connection|grab_unconnected|cleanup_tracks|specctra)"),
    ("review and checks", r"(drc|erc|check|inspect|review|audit|parity|markers|measure|clearance|constraints\b|statistics|net_inspector|courtyard|annotation_check|kelvin\.(drc|erc|inspect|review|connections)|kelvin ax (check|review|inspect|summary|find|query|render)|^summary|^items?$)"),
    ("setup and rules", r"(setup|constraints_set|constraints\.set|net_class|netclass|stackup|layers?_set|board_layers|predefined_sizes|severit|custom_rules|drc_rules_set|rules|text_variables|title_block|page_settings|defaults_set|finish_set|formatting|mask_paste|plot_settings|layer_presets|viewports|bom_presets|field_name_templates|component_classes|teardrops_set|variants?|variant_|kelvin\.setup|kelvin\.rules)"),
    ("library", r"(^lib[._]|library|footprint[._](?!field)|symbol_library|kelvin\.lib|kelvin\.parts|parts\b|kelvin parts|kelvin lib|kelvin render|footprint_wizard|design_block|kelvin\.datasheet|pin_helper|calc_)"),
    ("schematic edit", r"(^schematic|^sch[._]|wire|label|junction|no_connect|bus|sheet|symbol[._]|field[._]|pin_|annotat|text_|table_|ds_|line_add|image_|graphics_import|circuit_|clipboard|item_move_to_sheet|update_from_board|kelvin pcb update)"),
    ("board layout edit", r"(^board[._]|^item[._]|^zone[._]|^shape[._]|^rule_area|^layers$|^nets$|^components$|grid_snap|pad_polygon|text_extents|terminal_point|item_bounding_box|kelvin\.(build|apply|find|footprints?|pads|nets|items?|properties|near|selection|shape|board|summary|query|changes|checkpoint|attempt|brief|layers|symbols|tryLabels|documents|commands|help|log|mm|mil|toMm|toMil|plugin|plugins|panel)|kelvin pcb (autoplace|place))"),
    ("plugins and scripting", r"(plugin|execute|apply_batch|preview_batch|kelvin ax$|kelvin ax search|kelvin mcp|^search|^render$)"),
]


def family(name):
    for label, pattern in RULES:
        if re.search(pattern, name):
            return label
    return "other"


def live_tools(exe):
    with tempfile.TemporaryDirectory() as root:
        root = Path(root)
        (root / "work").mkdir()
        log = Log("catalogue")
        env = isolated_env(root)
        names = {}
        for flags, extra, label in [([], None, "default"), ([], {"KELVIN_MCP_TOOLS": "legacy"}, "legacy"), (["--full-tools"], None, "full")]:
            with Mcp(exe, root / "work", env, log, flags=flags, extra_env=extra) as s:
                page = s.rpc("tools/list", {})
                got = []
                while True:
                    got.extend(t["name"] for t in page["tools"])
                    if "nextCursor" not in page:
                        break
                    page = s.rpc("tools/list", dict(cursor=page["nextCursor"]))
                names[label] = got
        return names


def main():
    exe, access, out = Path(sys.argv[1]), json.load(open(sys.argv[2])), Path(sys.argv[3])
    tools = live_tools(exe)
    rows = []
    for surface, names in tools.items():
        for name in names:
            rows.append(dict(kind="mcp:" + surface, name=name, family=family(name)))
    for name in access["cli"]:
        raw = family(name)
        rows.append(dict(kind="cli", name=name, family=raw if raw != "other" else family(name.replace("kelvin ", "", 1))))
    for name in access["methods"]:
        rows.append(dict(kind="script", name=name, family=family(name)))
    for name in access["ipc"]:
        short = name.split(".")[-1]
        snake = re.sub(r"(?<!^)(?=[A-Z])", "_", short).lower()
        rows.append(dict(kind="ipc", name=name, family=family(snake)))
    summary = {}
    for row in rows:
        summary.setdefault(row["family"], {}).setdefault(row["kind"], 0)
        summary[row["family"]][row["kind"]] += 1
    full_ops = {n for n in tools["full"]}
    known_ops = set(access["ops"])
    out.write_text(json.dumps(dict(summary=summary, counts={k: len(v) for k, v in tools.items()}, full_not_in_snapshot=sorted(full_ops - known_ops - set(tools["legacy"]) - {"open", "save", "undo", "redo", "apply_batch", "preview_batch", "render", "execute", "plugin", "summary"}),
                                   snapshot_not_in_full=sorted(known_ops - full_ops), rows=rows), indent=1))
    width = max(len(f) for f in summary)
    kinds = sorted({r["kind"] for r in rows})
    print("family".ljust(width), *[k.rjust(12) for k in kinds])
    for fam in sorted(summary, key=lambda f: -sum(summary[f].values())):
        print(fam.ljust(width), *[str(summary[fam].get(k, 0)).rjust(12) for k in kinds])
    print("live tool counts", {k: len(v) for k, v in tools.items()})


if __name__ == "__main__":
    main()

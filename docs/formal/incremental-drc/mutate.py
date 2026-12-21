#!/usr/bin/env python3
"""One-line breaks of the incremental DRC code, each one a claim that a check must catch.

    mutate.py list
    mutate.py apply NAME [ROOT]    edits the files under ROOT (default: the repo of this script); every anchor must match once
    mutate.py revert [ROOT]        git checkout of the files a mutation can touch

Run it on a scratch worktree, never on the branch you commit from.
"""
import subprocess
import sys
from pathlib import Path

DRC = "crates/engine/src/pcb/drc/incremental/"

MUTATIONS = {
    "reach-without-slack": [
        (DRC + "mod.rs", "const EXACT_REACH: i32 = 1_000_000;", "const EXACT_REACH: i32 = 0;"),
        (DRC + "mod.rs", "        .saturating_add(EXACT_REACH)\n", "        .saturating_sub(600)\n"),
    ],
    "renets-not-in-nets": [
        (DRC + "merge.rs", "            nets.insert(renet.was);\n            nets.insert(renet.now);\n", ""),
    ],
    "renets-not-in-boxes": [
        (DRC + "merge.rs", "            boxes.push(renet.bbox);\n", ""),
    ],
    "merge-not-sorted": [
        (DRC + "merge.rs", "        merged.sort_by_key(|noted| noted.violation.provider);\n", ""),
    ],
    "near-takes-everything": [
        (DRC + "merge.rs", "scope(noted.violation.provider) != Scope::Near || self.affected(&noted.violation)", "true"),
    ],
    "old-near-findings-not-reexamined": [
        (DRC + "merge.rs", "        near.extend(near_found.iter().map(|violation| Box2I::by_corners(violation.position, violation.position).inflated_by(reach)));\n", ""),
    ],
    "refill-does-not-spread": [
        (DRC + "fills.rs", "        wanted.extend(spread);\n", ""),
    ],
    "refill-reach-without-reach": [
        (DRC + "fills.rs", "boxes.iter().map(|(bbox, layers)| (bbox.inflated_by(reach), *layers)).collect();", "boxes.iter().map(|(bbox, layers)| (*bbox, *layers)).collect();"),
    ],
    "reach-growth-not-a-fallback": [
        (DRC + "mod.rs", "    if ran.reach > base.reach {\n        return Ok(None);\n    }\n", ""),
    ],
}


def root_of(args):
    return Path(args[0]) if args else Path(__file__).resolve().parents[3]


def files_of():
    return sorted({file for edits in MUTATIONS.values() for file, _, _ in edits})


def apply(name, root):
    edits = MUTATIONS[name]
    texts = {}
    for file, old, new in edits:
        text = texts.get(file) or (root / file).read_text()
        if text.count(old) != 1:
            sys.exit(f"{name}: {file}: the anchor matches {text.count(old)} times, not once:\n{old}")
        texts[file] = text.replace(old, new)
    for file, text in texts.items():
        (root / file).write_text(text)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    command, rest = sys.argv[1], sys.argv[2:]
    if command == "list":
        print("\n".join(MUTATIONS))
    elif command == "apply":
        apply(rest[0], root_of(rest[1:]))
    elif command == "revert":
        root = root_of(rest)
        subprocess.run(["git", "checkout", "--"] + files_of(), cwd=root, check=True)
    else:
        sys.exit(__doc__)


main()

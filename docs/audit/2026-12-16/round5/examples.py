"""Exercise the public examples on throwaway designs, independently of the paid trial."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "2026-12-14"))
from workflows import Session


def cli(binary, folder, *args, status=0):
    result = subprocess.run([binary, *args, "--json"], cwd=folder, capture_output=True, timeout=60)
    assert result.returncode == status, (args, result.returncode, result.stderr[:120])
    return json.loads(result.stdout)


def linked_examples(binary, directory):
    skill = cli(binary, directory, "ax", "setup", "--print")["skill"]
    names = re.findall(r"\]\(kelvin-([a-z]+)\.md\)", skill)
    assert len(set(names)) == len(names) == 11
    examples = {}
    with Session(directory, graded=True, executable=binary) as s:
        for name in names:
            file = s.call("search", query=f"kelvin-{name}.md")
            guide = s.call("search", query=f"guide:{name}")
            assert not file.error and not guide.error and file.text == guide.text and file.text.startswith("##")
            examples[name] = re.findall(r"```js\n([\s\S]*?)\n```", guide.text)
    return examples


def library(binary, directory, snippets):
    pair, manual = [part for part in snippets if part.startswith("return kelvin.lib.create(")]
    files = ["libs/Local.kicad_sym", "libs/Local.pretty/Header3.kicad_mod"]
    paths = [directory / name for name in [*files, "sym-lib-table", "fp-lib-table"]]
    with Session(directory, graded=True, executable=binary) as s:
        bad_package = pair.replace('pins:["GND","SDA",', 'pins:[{name:"GND",at_mm:[0,0]},{name:"SDA",drill_mm:0.9},')
        mixed = s.call("do", path=str(directory / "parts.kicad_pro"), create=True, code=bad_package)
        assert mixed.error and "pins[0].at_mm" in mixed.text and "pins[1].drill_mm" in mixed.text
        typos = s.call("do", code=manual.replace("at_mm:", "typo_mm: 2, at_mm:"))
        assert typos.error and all(f"pins[{i}].typo_mm" in typos.text for i in range(3))
        assert not any(directory.rglob("*.kicad_mod")) and not any(directory.rglob("*.kicad_sym"))
        assert not s.call("do", code=pair).error
        assert not s.call("do", code=manual).error
        before = [path.read_bytes() for path in paths]
        result = cli(binary, directory, "parts", "check", *files, "--symbol", "Header3")
        assert result["ok"] and result["compared_numbers"] and result["link"] == "Local:Header3"
        assert result["checks"]["pins"] == result["checks"]["pads"] == 3
        refused = s.call("do", code=manual)
        assert refused.error and "already exists" in refused.text
        assert before == [path.read_bytes() for path in paths]
        return dict(pins=result["checks"]["pins"], pads=result["checks"]["pads"], unchanged_on_duplicate=len(paths),
                    errors_in_one_reply=[2, 3])


def swapped_masks(binary, directory):
    loose = directory / "supplier"
    loose.mkdir()
    for path in (directory / "fab").rglob("*"):
        if path.suffix in {".drl", ".gbl", ".gbp", ".gbs", ".gbo", ".gtl", ".gtp", ".gts", ".gto", ".gm1"}:
            (loose / path.name).write_bytes(path.read_bytes())
    args = ("fab", "check", ".", loose.name)
    assert cli(binary, directory, *args)["ok"]
    front, back = loose / "lamp-F_Mask.gts", loose / "lamp-B_Mask.gbs"
    a, b = front.read_bytes(), back.read_bytes()
    front.write_bytes(b)
    back.write_bytes(a)
    bad = cli(binary, directory, *args, status=5)
    issue, = bad["problems"]
    assert not bad["ok"] and issue["check"] == "layer_side_differs"
    assert set(issue["files"]) == {front.name, back.name}
    front.write_bytes(a)
    back.write_bytes(b)
    assert cli(binary, directory, *args)["ok"]
    return issue["check"]


def design(binary, directory, snippet):
    with Session(directory, graded=True, executable=binary) as s:
        created = s.call("do", path=str(directory / "lamp.kicad_pro"), create=True,
                         code=snippet, save=True, deliver={"folder": "fab"})
        assert not created.error and "persisted: true" in created.text
        board = directory / "lamp.kicad_pcb"
        before = board.read_bytes()
        review = s.call("do", code="return kelvin.inspect({layout:true,refill:true})")
        assert not review.error and board.read_bytes() == before
        nets = ["GND,D1.1,J1.2", "/LED_A,D1.2,R1.2", "+5V,J1.1,R1.1"]
        assert "parts_mm[5]:" in review.text and all(net in review.text for net in nets)
        report = s.call("do", code='return kelvin.fab.check({folder:"fab"})')
        assert not report.error and "board_preflight: passed" in report.text
        args = ("fab", "check", ".", "fab")
        clean = cli(binary, directory, *args)
        assert clean["ok"] and clean["board_preflight"] == "passed"
        masks = swapped_masks(binary, directory)
        drills = sorted((directory / "fab").rglob("*.drl"))
        assert drills
        drills[0].rename(directory / "removed.drl")
        broken = cli(binary, directory, *args, status=5)
        assert not broken["ok"] and drills[0].name in json.dumps(broken["problems"])
        change = {"title_block": {"revision": "B"}, "constraints": {"min_track_width_mm": 0.1}}
        saved = s.call("do", setup=change, save=True)
        assert not saved.error and "approval: exact_setup" in saved.text and "persisted: true" in saved.text
        return dict(delivery_calls=1, check=clean["board_preflight"], missing_drill=[p["check"] for p in broken["problems"]],
                    swapped_masks=masks, setup="exact_setup", reviewed_nets=nets,
                    tombstone_advisory="tombstone" in review.text)


def divider(binary, directory):
    circuit = directory / "divider.cir"
    circuit.write_text("Divider\nV1 in 0 DC 0\nR1 in out 1k\nR2 out 0 1k\n.dc V1 0 5 1\n.end\n")
    args = ("sim", "netlist", circuit, "--signal", "V(out)", "--at", "2.5V", "--cross", "1V")
    measured = cli(binary, directory, *args)
    trace = measured["signals"][0]
    assert measured["ok"] and trace["at"][0]["value"] == 1.25
    assert trace["at"][0]["source"] == "interpolated" and trace["crossings"][0]["rising"] == [2.0]
    outside = cli(binary, directory, *args, "--at", "7V", status=2)
    last = outside["signals"][0]["at"][-1]
    assert not outside["ok"] and last == {"status": "outside_sampled_range", "x": 7, "sampled_range": [0, 5]}
    return dict(interpolated_volts=trace["at"][0]["value"], rising_at_volts=trace["crossings"][0]["rising"][0],
                refused_at_volts=last["x"])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled.")
    executable = Path(sys.argv[1]).resolve(strict=True)
    with TemporaryDirectory() as temp:
        root = Path(temp)
        os.environ.update(KELVIN_OFFLINE="1", HOME=temp, KICAD_CONFIG_HOME=str(root / "config"),
                          KICAD_CACHE_HOME=str(root / "cache"))
        for folder in ["parts", "design", "sim"]:
            (root / folder).mkdir()
        examples = linked_examples(executable, root)
        with executable.open("rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        print(json.dumps(dict(binary=digest, guides=len(examples),
                              library=library(executable, root / "parts", examples["parts"]),
                              design=design(executable, root / "design", examples["design"][0]),
                              divider=divider(executable, root / "sim")), indent=2))

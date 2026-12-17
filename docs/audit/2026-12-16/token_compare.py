"""Compare two token_replay.py JSON files. --estimate adds an optional tokenizer proxy."""
import json
from pathlib import Path
import re
import sys


def reply(record):
    text = re.sub(r"(?m)^  project: .*probe.kicad_pro.*$", "  project: probe.kicad_pro", record["text"])
    return re.sub(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", "12345678-abcd-44da-921a-fcb12a004201", text)


def compare(old, new, encoder=None):
    if old["tools"] != new["tools"]:
        raise RuntimeError("the ordered catalogue changed")
    for side in (old, new):
        labels = ["label0", "label1", "label2"]
        print("startup", side["startup"], "tools", len(side["tools"]), "first page", side["first_page"])
        print("refusals", [name for name in old.keys() & new.keys() if isinstance(side[name], dict) and side[name].get("failed")])
        for name, keys in [("edits", ["outline", "rules", *labels]), ("labels", labels), ("bad input", ["invalid"])]:
            texts = [reply(side[k]) for k in keys]
            if name != "bad input" and any(side[k]["failed"] or "applied: true" not in side[k]["text"] for k in keys):
                raise RuntimeError("an edit failed")
            print(name, sum(len(text.encode()) for text in texts), "bytes", end="")
            if encoder:
                print("", sum(len(encoder.encode(text)) for text in texts), "proxy tokens", end="")
            print()


if __name__ == "__main__":
    encoder = None
    if "--estimate" in sys.argv:
        import tiktoken
        encoder = tiktoken.get_encoding("cl100k_base")
    compare(*(json.loads(Path(path).read_text(encoding="utf-8")) for path in sys.argv[1:3]), encoder)

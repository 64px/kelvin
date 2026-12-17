"""Turn each Claude Code stream-json transcript into a call ledger. Reads files only.

python3 -I ledger.py OUT_DIR TRANSCRIPT...

Writes OUT_DIR/ledger.json (one row per tool call, grouped by model response) and
OUT_DIR/ledger.txt (one line per call) for grepping. A response's cache reads are the
provider's figure for that response; rows of one response share it.
"""
import json
import os
import re
import sys
from pathlib import Path


def text_of(content):
    if isinstance(content, str):
        return content, 0, []
    out, images, sizes = [], 0, []
    for block in content or []:
        if block.get("type") == "text":
            out.append(block.get("text", ""))
        elif block.get("type") == "image":
            images += 1
            sizes.append(len(block.get("source", {}).get("data", "")))
    return "\n".join(out), images, sizes


def failed(text, flagged):
    head = text.lstrip()[:200]
    return bool(flagged) or head.startswith(("{\"error", "error", "do:", "do has", "search:", "render:", "Error")) or "\nerror: " in text[:400]


def session(path):
    rows = [json.loads(line) for line in open(path, encoding="utf-8")]
    order, usage, calls, results = {}, {}, [], {}
    for row in rows:
        if row.get("type") != "assistant":
            continue
        message = row["message"]
        mid = message.get("id")
        if mid not in order:
            order[mid] = len(order)
        u = message.get("usage") or {}
        usage[mid] = dict(cache_read=u.get("cache_read_input_tokens", 0), cache_write=u.get("cache_creation_input_tokens", 0), output=u.get("output_tokens", 0))
        for block in message.get("content", []):
            if block.get("type") == "tool_use":
                calls.append(dict(response=order[mid], id=block["id"], tool=block["name"].split("__")[-1], input=block["input"]))
    for row in rows:
        if row.get("type") != "user" or not isinstance(row["message"].get("content"), list):
            continue
        for block in row["message"]["content"]:
            if block.get("type") == "tool_result":
                text, images, sizes = text_of(block.get("content"))
                results[block["tool_use_id"]] = dict(text=text, images=images, image_b64=sum(sizes), error=failed(text, block.get("is_error")))
    total = len(order)
    reads = {order[m]: usage[m]["cache_read"] for m in order}
    ledger = []
    for call in calls:
        r = results.get(call["id"], dict(text="", images=0, image_b64=0, error=False))
        ledger.append(dict(response=call["response"], responses=total, later=total - call["response"] - 1, cache_read=reads.get(call["response"], 0), tool=call["tool"],
                           input=call["input"], request_bytes=len(json.dumps(call["input"], ensure_ascii=False).encode()), reply=r["text"], reply_bytes=len(r["text"].encode()),
                           images=r["images"], image_b64=r["image_b64"], error=r["error"]))
    return ledger


def brief(value, width):
    return re.sub(r"\s+", " ", value)[:width]


def main():
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    every, lines = {}, []
    for path in sys.argv[2:]:
        name = Path(path).parent.name
        family = Path(path).parent.parent.parent.name + "/" + Path(path).parent.parent.name
        rows = session(path)
        every[family + "/" + name] = rows
        for i, row in enumerate(rows):
            arg = row["input"]
            if row["tool"] == "do":
                keys = ",".join(k for k in arg if k != "code")
                shown = keys + " | " + brief(arg.get("code", ""), 220)
            elif row["tool"] == "Bash":
                shown = brief(arg.get("command", ""), 220)
            else:
                shown = brief(json.dumps(arg, ensure_ascii=False), 220)
            lines.append(f"{family}/{name}\t{i:03}\tR{row['response']:02}/{row['responses']}\t{row['tool']}\t{'ERR' if row['error'] else 'ok'}\t{row['reply_bytes']}\t{row['images']}\t{shown}\t=> {brief(row['reply'], 260)}")
    (out / "ledger.json").write_text(json.dumps(every, ensure_ascii=False))
    (out / "ledger.txt").write_text("\n".join(lines) + "\n")
    print(len(every), "sessions,", sum(len(v) for v in every.values()), "calls")


if __name__ == "__main__":
    main()

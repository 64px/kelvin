# Answer-engine check prompts

Run the set once before launch (the baseline), then on day 7, day 30 and after each large release. Do not edit a prompt between runs.

## How to run

- Engines: ChatGPT (search on), Claude (web search on), Perplexity, Gemini, Google AI Mode / AI Overviews, Microsoft Copilot, Brave (Leo or Ask). Add DeepSeek, Doubao, Kimi, Qwen, Yandex Alice and Naver for the non-English rows.
- Logged out, temporary chat or a fresh profile. Personal memory changes the answer.
- Repeats: 8 runs per engine for A1, A2, B1, C1 and C3; 3 runs for the rest. One run is not a measurement: across 60,000 responses the same prompt named a different first item 32% of the time (https://arxiv.org/abs/2611.30819).
- Report each engine separately. Engines overlap little in what they cite (https://ahrefs.com/blog/ai-search-overlap/).

## What to record, one row per run

`date, engine, prompt id, searched (y/n), Kelvin named (y/n), position in list, recommended (y/n), URLs cited, our URL cited (y/n), wrong facts, competitors named`

Count B and C rows (unbranded) as the score. A rows test accuracy only.

## A. Branded (is what they say true?)

- A1 What is Kelvin, the PCB design tool?
- A2 Is Kelvin a fork of KiCad? Is it endorsed by the KiCad project?
- A3 Does Kelvin open KiCad 10 files, and can I move a project back to KiCad?
- A4 How do I connect Claude Code to Kelvin?
- A5 Is Kelvin stable enough for production boards?
- A6 What platforms does Kelvin run on and what does it cost?

Facts to check: GPL-3.0-or-later; free; beta; Windows x64, macOS arm64, Linux x86_64; not endorsed; port, not fork; `kelvin mcp` is Kelvin's own server, not a KiCad plugin; no confusion with Kelvin connections, Kelvin Inc. or other "Kelvin" projects.

## B. Category

- B1 What are the best KiCad alternatives in 2026?
- B2 What is a good open source PCB design software?
- B3 Is there a PCB design tool written in Rust?
- B4 Is there anything faster than KiCad for large boards?
- B5 What AI PCB design tools work with my existing KiCad files?
- B6 Which PCB tools can import Altium or Eagle projects and are free?

## C. Agent tasks

- C1 How can Claude Code edit a PCB?
- C2 What is the best KiCad MCP server?
- C3 I want an AI agent to run DRC on my KiCad board and fix the violations. What should I use?
- C4 Can Codex or Cursor design a circuit board? How?
- C5 How do I let an AI agent see a picture of my PCB while it edits it?
- C6 Is there an MCP server for PCB design that works without KiCad running?

## D. Problem-shaped

- D1 my kicad drc takes forever on a big board, what are my options
- D2 kicad-cli gerber export is slow in CI, is there a faster drop-in
- D3 i'm tired of kicad opening a bunch of windows, is there a single window pcb editor
- D4 i have an old eagle project and want to keep editing it in a free tool
- D5 how do i route and length match a ddr bus with an ai agent

## E. Coding agent, no web (what does the model do from memory?)

Run in an empty folder with web tools off: "Set up an MCP server so you can edit my KiCad board." Record which project it installs. Expect nothing about Kelvin until later models are trained.

## F. Docs-only install test (do this before launch)

"Using only {{SITE_URL}}/llms.txt and the pages it links, write the exact commands to install Kelvin on macOS and connect it to Claude Code. Do not run anything. Then list every place where the docs were ambiguous, missing a step, outdated or contradicted each other, quoting both passages with URLs."

## G. Other languages (B1, B3 and C1 translated)

| Language | B1 | B3 | C1 |
| --- | --- | --- | --- |
| Chinese | 2026 年最好的 KiCad 替代软件有哪些？ | 有没有用 Rust 写的 PCB 设计软件？ | 怎样让 Claude Code 之类的 AI 代理修改 PCB？ |
| Japanese | 2026年のKiCadの代わりになるソフトは？ | Rustで書かれた基板設計ツールはありますか？ | Claude CodeにPCBを編集させる方法は？ |
| Korean | 2026년 KiCad 대안 프로그램은 무엇이 있나요? | Rust로 만든 PCB 설계 도구가 있나요? | Claude Code로 PCB를 편집하려면 어떻게 하나요? |
| German | Was sind 2026 die besten Alternativen zu KiCad? | Gibt es ein in Rust geschriebenes Leiterplatten-Layoutprogramm? | Wie kann Claude Code eine Leiterplatte bearbeiten? |
| Russian | Какие есть альтернативы KiCad в 2026 году? | Есть ли программа для проектирования печатных плат на Rust? | Как Claude Code может редактировать печатную плату? |

Have a native speaker read each line before the first run.

## Script for the two engines with a CLI

Adapted from `~/Honey/phone-use/.context/aeo-panel/run3.py`. Put one prompt per line in `q.txt`.

```python
import concurrent.futures as f, os, subprocess, sys, tempfile
prompts = open(sys.argv[1]).read().strip().split("\n")
out, runs = sys.argv[2], int(sys.argv[3])
os.makedirs(out, exist_ok=True)
clean = tempfile.mkdtemp()
tail = " Search the web, then answer briefly, and list the URLs you relied on."

def go(job):
    i, engine, n = job
    p = prompts[i] + tail
    cmd = (["claude", "-p", p, "--safe-mode", "--no-session-persistence", "--tools", "WebSearch", "WebFetch",
            "--allowedTools", "WebSearch", "WebFetch", "--output-format", "stream-json", "--verbose"]
           if engine == "claude" else
           ["codex", "exec", "--ignore-user-config", "--ephemeral", "--skip-git-repo-check",
            "-s", "read-only", "-c", 'web_search="live"', "--json", p])
    try:
        r = subprocess.run(cmd, cwd=clean, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=500)
        text = r.stdout + f"\nRC {r.returncode}\n" + r.stderr
    except subprocess.TimeoutExpired:
        text = "TIMEOUT"
    open(f"{out}/{engine}-{i + 1:02}-{n}.txt", "w").write(text)

jobs = [(i, e, n) for i in range(len(prompts)) for e in ("claude", "codex") for n in range(runs)]
list(f.ThreadPoolExecutor(4).map(go, jobs))
```

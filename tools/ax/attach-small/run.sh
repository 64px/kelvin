#!/usr/bin/env bash
# usage: run.sh A|B   (A = Codex + Kelvin MCP, B = Codex + plain KiCad). CAP_SECONDS=1200 by default.
# Output goes to ~/kelvin-bench/small/<A|B>/ ; an earlier folder is kept as <A|B>.old-<timestamp>.
exec python3 "$(cd "$(dirname "$0")" && pwd)/harness.py" "$@"

#!/bin/sh
# Reproduce every round-2 measurement on one Kelvin binary, offline, with isolated settings.
# Usage: sh run.sh KELVIN_BINARY OUT_DIR   (about 30 minutes; OUT_DIR must not exist)
set -eu
K=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
OUT=$2
HERE=$(cd "$(dirname "$0")" && pwd)
export JOURNEY_DEMOS="${JOURNEY_DEMOS:-$HOME/kelvin-ref/kicad/demos}"
mkdir "$OUT"
OUT=$(cd "$OUT" && pwd)
python3 -I -B "$HERE/../../opus-journeys/findings.py" "$K" "$OUT/wave1/out" > "$OUT/wave1.log"
python3 -I -B "$HERE/design.py" "$K" "$OUT/design2"
python3 -I -B "$HERE/families.py" "$K" "$OUT/fam1"
python3 -I -B "$HERE/hints.py" "$K" "$OUT/hints1"
python3 -I -B "$HERE/change.py" "$K" "$OUT/change"
python3 -I -B "$HERE/receipts.py" "$K" "$OUT/receipts"
python3 -I -B "$HERE/route2.py" "$K" "$OUT/route2"
python3 -I -B "$HERE/titleblock.py" "$K" "$OUT/titleblock"
mkdir "$OUT/ev"
python3 -I -B "$HERE/startup.py" "$K" "$OUT/startup-run" > "$OUT/ev/startup.json"
cp "$OUT/design2/design.json" "$OUT/fam1/families.json" "$OUT/route2/route2-interf_u.json" "$OUT/ev/"
python3 -I -B "$HERE/tokens.py" "$OUT/ev" > "$OUT/ev/tokens.json"
python3 -I -B "$HERE/compact.py" "$OUT" "$OUT/evidence"
echo "evidence in $OUT/evidence"

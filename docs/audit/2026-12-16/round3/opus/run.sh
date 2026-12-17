#!/bin/sh
# Reproduce the round-3 Opus measurements on one Kelvin binary, offline, with isolated settings and KiCad through xtask.
# Usage: sh run.sh KELVIN_BINARY OUT_DIR    (about 10 minutes on a quiet Mac; OUT_DIR must not exist)
# Needs: ~/kelvin-ref/kicad/demos (or JOURNEY_DEMOS), KiCad.app stock data (or JOURNEY_STOCK),
#        an xtask binary (JOURNEY_XTASK) with the journey oracle configured as in README.md.
set -eu
K=$(cd "$(dirname "$1")" && pwd)/$(basename "$1")
OUT=$2
HERE=$(cd "$(dirname "$0")" && pwd)
export JOURNEY_DEMOS="${JOURNEY_DEMOS:-$HOME/kelvin-ref/kicad/demos}"
export JOURNEY_XTASK="${JOURNEY_XTASK:-$HOME/kelvin-build/target-tokens16/perf/xtask}"
mkdir "$OUT"
OUT=$(cd "$OUT" && pwd)
export TMPDIR="$OUT/tmp"
mkdir "$TMPDIR"
R2="$HERE/../../round2/opus"
python3 -I -B "$R2/startup.py" "$K" "$OUT/startup-run" > "$OUT/startup.json"
python3 -I -B "$HERE/baseline.py" "$K" "$OUT/base1"
python3 -I -B "$HERE/design_mid.py" "$K" "$OUT/mid" guide names noholes solid       # case 1
python3 -I -B "$HERE/review_fix.py" "$K" "$OUT/rf1"                                  # case 2
python3 -I -B "$HERE/route_mid.py" "$K" "$OUT/rt1" pic_programmer:pic_programmer complex_hierarchy:complex_hierarchy   # case 3
python3 -I -B "$HERE/plane_probe.py" "$K" "$OUT/pl1"                                 # case 3, refusal check
python3 -I -B "$HERE/order_probe.py" "$K" "$OUT/ord1" 'Net-(R8-Pad1)'               # case 3, failed net first
python3 -I -B "$HERE/order_probe.py" "$K" "$OUT/ord2" '/VPP{slash}MCLR' 'Net-(R8-Pad1)'   # case 3, control: order is not a cure-all
python3 -I -B "$HERE/rollback.py" "$K" "$OUT/rb1"
python3 -I -B "$R2/design.py" "$K" "$OUT/r2design" blink555 rs485 opamp2 ldo_usb rs485_badfp blink555_tight
python3 -I -B "$R2/hints.py" "$K" "$OUT/r2hints"
python3 -I -B "$R2/change.py" "$K" "$OUT/r2change"
python3 -I -B "$R2/families.py" "$K" "$OUT/fam" review fabcheck sim library setup route
bash -c 'for d in blink555 rs485 opamp2 ldo_usb; do for v in guide solid; do printf "%s\n" "$1/r2design/$d-$v/work:$d"; done; done' _ "$OUT" | xargs python3 -I -B "$HERE/oracle_dirs.py" > "$OUT/r2design-oracle.jsonl"
python3 -I -B "$HERE/tokens3.py" "$OUT" > "$OUT/tokens3.json"
echo "outputs in $OUT; python3 -I -B $HERE/compact3.py $OUT refreshes evidence/"

#!/bin/sh
# Usage: mutation-sweep.sh <scratch worktree> <lane name of that worktree> [mutation ...]
# For each mutation (default: all, after a control without one): apply it in the scratch worktree, run the corpus sweep on the PC,
# revert. A mutation is caught when the sweep prints MISMATCH or fails. Output: $OUT/mutation-<name>.log and $OUT/mutation-summary.txt.
tree=$1; lane=$2; shift 2
here=$(cd "$(dirname "$0")" && pwd)
out=${OUT:-$HOME/kelvin-build/022/drc-formal}
boards=${BOARDS:-zone_filler,notched_zones,pic_programmer,multinetclasses_drc}
names=${*:-$(python3 "$here/mutate.py" list)}
: > "$out/mutation-summary.txt"
run() {
  name=$1
  (cd "$tree" && PC_SEAT=${PC_SEAT:-seat-eng2} "$HOME/kelvin-build/pc-sh" "$lane" "cargo te incremental_formal_tests -- --ignored --nocapture --test-threads=1; KELVIN_SWEEP_ONLY=$boards KELVIN_SWEEP_CAP=${CAP:-6} KELVIN_SWEEP_ANCHORS=2 KELVIN_SWEEP_SECONDS=${SECONDS_PER:-40} cargo te every_corpus_board_gives_the_same_findings_after_single_edits_and_boundary_probes -- --ignored --nocapture") > "$out/mutation-$name.log" 2>&1
  status=$?
  mismatches=$(grep -c '^MISMATCH' "$out/mutation-$name.log")
  failed=$(grep -E '^test .* \.\.\. FAILED' "$out/mutation-$name.log" | sed 's/^test pcb::drc:://; s/ \.\.\. FAILED//' | tr '\n' ' ')
  echo "$name: $mismatches MISMATCH lines, failed tests: ${failed:-none}" >> "$out/mutation-summary.txt"
}
python3 "$here/mutate.py" revert "$tree"
run control
for name in $names; do
  python3 "$here/mutate.py" apply "$name" "$tree" || { echo "$name: anchor does not match" >> "$out/mutation-summary.txt"; continue; }
  run "$name"
  python3 "$here/mutate.py" revert "$tree"
done

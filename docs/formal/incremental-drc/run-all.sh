#!/bin/sh
# Every deliberate break of IncrementalDrc.tla must give a counterexample; the clean runs must not. One line per run in $OUT/summary.txt.
# Breaks first (they stop at the first counterexample), then the clean runs (they cover the whole bounded space).
here=$(cd "$(dirname "$0")" && pwd)
out=${OUT:-$HOME/kelvin-build/022/drc-formal/tlc}
edits=${EDITS:-3}
mkdir -p "$out"
: > "$out/summary.txt"
line() {
  name=$1; shift
  r=$("$here/run.sh" "$name" "MaxEdits=$edits" "$@" | grep -E "Invariant .* is violated|Model checking completed|^[0-9,]+ states generated" | tr '\n' ' ')
  echo "$name: $r" >> "$out/summary.txt"
}
for plan in FALSE TRUE; do
  if [ $plan = FALSE ]; then breaks="nets zones order spread rules renets carry ranreach copperskip anchor reexamine"; else breaks="nets zones spread rules renets carry ranreach copperskip anchor comps dupkey"; fi
  for b in $breaks; do
    line "break-$b-plan$plan" "Break=\"$b\"" "Plan2=$plan" AlwaysTwo=TRUE
  done
  line "break-radius-minus-1-plan$plan" "Plan2=$plan" AlwaysTwo=TRUE Exact=0 ReachDelta=-1
done
for plan in FALSE TRUE; do
  for two in FALSE TRUE; do
    line "clean-plan$plan-two$two" "Plan2=$plan" "AlwaysTwo=$two"
  done
done

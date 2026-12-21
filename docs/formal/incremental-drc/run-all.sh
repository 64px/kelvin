#!/bin/sh
# One run for each deliberate break, then the two clean runs. Output: $OUT/<name>.out and a one-line summary in $OUT/summary.txt
here=$(cd "$(dirname "$0")" && pwd)
out=${OUT:-$HOME/kelvin-build/022/drc-formal/tlc}
: > "$out/summary.txt"
for plan in FALSE TRUE; do
  for b in nets zones order spread rules renets carry ranreach copperskip anchor reexamine comps dupkey; do
    name=break-$b-plan$plan
    r=$("$here/run.sh" "$name" "Break=\"$b\"" "Plan2=$plan" "MaxEdits=${EDITS:-3}" | grep -E "violated|No error" | head -1)
    echo "$name: $r" >> "$out/summary.txt"
  done
  name=clean-plan$plan
  r=$("$here/run.sh" "$name" "Plan2=$plan" "MaxEdits=${EDITS:-3}" | grep -E "violated|No error|states generated" | tr '\n' ' ')
  echo "$name: $r" >> "$out/summary.txt"
done

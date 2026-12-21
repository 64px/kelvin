#!/bin/sh
# Runs every line of matrix.txt and writes $OUT/summary.txt with one line per run: "name: violated|holds|missing (distinct states)".
# A row named clean* or orphan* checks all its invariants in one run; any other row runs once per invariant, each with its own counterexample.
# ONLY=<row name> runs one row. TLC runs on the Mac; read each counterexample with the statechart skill, by name.
here=$(cd "$(dirname "$0")" && pwd)
out=${OUT:-$HOME/kelvin-build/022/fv-update/tlc}
mkdir -p "$out"
[ -z "$ONLY" ] && : > "$out/summary.txt"
grep -v '^#' "$here/matrix.txt" | grep -v '^[[:space:]]*$' | while IFS='|' read -r name spec consts invs note; do
  name=$(echo $name); spec=$(echo $spec); invs=$(echo $invs | tr -d ' ')
  [ -n "$ONLY" ] && [ "$name" != "$ONLY" ] && continue
  case "$name" in clean*|orphan*) groups="$invs" ;; *) groups=$(echo "$invs" | tr ',' ' ') ;; esac
  for group in $groups; do
    tag="$name"; [ "$group" != "$invs" ] && tag="$name-$group"
    # shellcheck disable=SC2086
    OUT="$out" INVS="$group" "$here/run.sh" "$spec" "$tag" $consts > /dev/null 2>&1
    line=$(grep -E "Invariant .* is violated|Model checking completed|Error:" "$out/$tag.out" | head -1)
    distinct=$(grep -E "distinct states found" "$out/$tag.out" | tail -1 | sed -E 's/.* ([0-9,]+) distinct states found.*/\1/')
    case "$line" in
      *violated*) got=violated ;;
      *"No error"*|*completed*) got=holds ;;
      *) got=missing ;;
    esac
    echo "$tag: $got ($distinct distinct)" >> "$out/summary.txt"
  done
done
cat "$out/summary.txt"

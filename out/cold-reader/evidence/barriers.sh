#!/usr/bin/env bash
# Cold reader, evidence for item 1: how many committed barriers of each named fixture are clean.
# Uses the release binary the coordinator built from wt/card-year at 71529fc. Writes only under scratch.
BIN=/home/claude/nc/target/release/card-year
S=/home/claude/nc/scratch/cold-reader
mkdir -p "$S"
for fx in golden hostile hostile-payments short dense payments; do
  echo "=== fixture $fx ==="
  rm -rf "$S/run-$fx"
  timeout 120 "$BIN" run --fixture "$fx" --dir "$S/run-$fx" > "$S/run-$fx.out" 2>&1; echo "run rc=$?"
  grep -E '^(rules|stream|responses|flags|world|dlq|digest)' "$S/run-$fx.out" | cut -c1-200
  timeout 60 "$BIN" check "$S/run-$fx" 2>&1 | grep -E '^(epoch|evaluated|skipped|barriers|violations)' | cut -c1-260
done

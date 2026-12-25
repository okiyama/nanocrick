#!/usr/bin/env bash
# Usage: run-plants.sh <worktree built with plants.py> <log dir>. One line per plant: the tests that fail under it.
cd "$1/gym/card-year" || exit 2; L=$2; mkdir -p "$L"
core=$(ls -t ../../target/debug/deps/proof_core-* | grep -v '\.d$' | head -1); check=$(ls -t ../../target/debug/deps/proof_check-* | grep -v '\.d$' | head -1)
plants="none control line-unchecked line-id-only line-no-root line-skipped read-once foreign-ignored foreign-older-ignored root-only whole-word damaged-unnamed dir-alone resolved-only above-dir-too nearest-only others-export dir-links-only-on-path links-ignored kill-links-ignored inner-links-ignored one-level links-walked one-hop any-kill-name no-kill-at default-judged"
for p in ${PLANTS:-$plants}; do
  NC_PLANT=$p timeout 400 "$core" export a_link_ a_line_ a_command_beside_a_run report_check_and_compare_refuse > "$L/$p.core.log" 2>&1; a=$?
  NC_PLANT=$p timeout 400 "$check" check_and_report_refuse_an_image > "$L/$p.check.log" 2>&1; b=$?
  echo "$p | exit $a $b | $(grep -h '\.\.\. FAILED' "$L/$p".*.log | sed 's/^test //; s/ \.\.\. FAILED//' | tr '\n' ' ')"
done
echo DONE

#!/usr/bin/env bash
# The plants in export_cmd.rs and `damaged-unnamed`: only the tests of proof-core/files.rs on export. Usage as run-plants.sh.
cd "$1/gym/card-year" || exit 2; L=$2; mkdir -p "$L"
core=$(ls -t ../../target/debug/deps/proof_core-* | grep -v '\.d$' | head -1)
for p in ${PLANTS:-damaged-unnamed dir-alone resolved-only above-dir-too nearest-only others-export dir-links-only-on-path links-ignored kill-links-ignored inner-links-ignored one-level links-walked one-hop any-kill-name no-kill-at default-judged}; do
  NC_PLANT=$p timeout 300 "$core" files::export files::a_link > "$L/$p.core.log" 2>&1; a=$?
  echo "$p | exit $a | $(grep -h '\.\.\. FAILED' "$L/$p.core.log" | sed 's/^test //; s/ \.\.\. FAILED//' | tr '\n' ' ')"
done
echo DONE

#!/bin/bash
# Usage: run-plants.sh SCRATCH-CLONE LOGDIR. Resets the clone's tracked files, plants, builds without the lock, runs under it.
T=$1; L=$2; O=$(cd "$(dirname "$0")" && pwd); R=$O/plants-result.txt; mkdir -p "$L"
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6; cd "$T" || exit 1
git checkout -q -- . && python3 "$O/plants-round3.py" "$T" || exit 1
cargo test -p nc-gym-card --test proof-core --test proof-check --no-run > "$L/build.log" 2>&1 || { grep -A12 '^error' "$L/build.log"; exit 1; }
bin() { echo "$T/$(grep -ao "target/debug/[^ )]*/$1-[0-9a-f]*" "$L/build.log" | tail -1)"; }
A=$(bin proof_core); B=$(bin proof_check); [ -x "$A" ] && [ -x "$B" ] || exit 1
exec 9> /home/julian/Projects/machine.lock; flock 9
cd gym/card-year; echo "at $(git rev-parse --short HEAD), $(date -Is); proof-core and proof-check, whole" > "$R"
for p in none I2a I2b I4 I5 I6 asked-before-twice epochs-read-for-an-epoch previous-first sinks-before-the-image sinks-before-previous kept-before-previous \
  not-earlier-before-sinks kept-slot-count-refused older-kept-instead report-passes-foreign; do
  : > "$L/$p.log"; for b in "$A" "$B"; do NC_PLANT=$p timeout 900 "$b" >> "$L/$p.log" 2>&1; done
  echo "$p: $(grep -a '^test result' "$L/$p.log" | sed 's/test result: //; s/; 0 ignored.*//' | tr '\n' ' ')| $(grep -aE '^test .* \.\.\. FAILED' "$L/$p.log" | sed 's/^test //; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')" | tee -a "$R"
done
date -Is >> "$R"

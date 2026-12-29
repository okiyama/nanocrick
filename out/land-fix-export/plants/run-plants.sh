#!/bin/bash
# Usage: run-plants.sh SCRATCH-TREE. Plants the lane's 22 defects and those of the landing in a clone, builds once, runs each on proof-core's tests.
# The build needs no lock; the runs are made under one.
T=$1; O=$(cd "$(dirname "$0")" && pwd); R=$O/result.txt; L=$T/target/plants; mkdir -p "$L"
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6; cd "$T" || exit 1
git checkout -q -- . ; python3 "$O/plants6-landed.py" "$T" && python3 "$O/plants-land.py" "$T" || exit 1
cargo test -p nc-gym-card --test proof-core --no-run > "$L/build.log" 2>&1 || { tail -30 "$L/build.log"; exit 1; }
B=$T/$(grep -ao 'target/debug/[^ )]*/proof_core-[0-9a-f]*' "$L/build.log" | tail -1); test -x "$B" || exit 1
export B L R; exec 9> /home/julian/Projects/machine.lock; flock 9
cd gym/card-year; echo "at $(git rev-parse --short HEAD), $(date -Is)" > "$R"
for p in none without-{digest.txt.tmp,export.bin.tmp,sp.a.tmp,sp.b.tmp,ingress.bin.tmp,ingress.manifest.tmp,life.lock,command.lock,lock,ingress.bin,ingress.manifest,sp.a,sp.b,egress.bin,dlq.bin,digest.txt,epochs.tsv} \
  changed-ignored changed-malformed evidence-first \
  spared-by-name spared-own-directories spared-kill-directories dir-spared never-spared spared-by-link manifest-ignored \
  up-ignored by-path links-8 links-41 kill-to-come resolved-only links-not-listed ends-only fails-open lookup-fails-open dir-way-ignored control own-file-missing default-judged spared-always; do
  NC_PLANT=$p timeout 300 "$B" export_ link changed > "$L/$p.log" 2>&1; c=$?
  echo "$p: exit $c; $(grep -aE '^test .* \.\.\. FAILED' "$L/$p.log" | sed 's/^test [a-z]*:://; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')" | tee -a "$R"
done

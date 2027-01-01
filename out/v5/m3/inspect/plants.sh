#!/bin/bash
# Each plant in a clone of its own head: apply, build outside any lock, run in a slot (proof-evidence, proof-measure: alone), take back.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=2
cd /home/julian/projects/cy-scratch/tmp.7V6zn3jZ9F/plants || exit 1; L=/home/julian/projects/nanocrick-notes/out/v5/m3/inspect/logs
one() { p=$1; shift; git checkout -q -- . ; [ -z "$(git status --short)" ] || { echo dirty; exit 1; }
  git apply /home/julian/projects/nanocrick-notes/out/v5/m3/inspect/plants/$p*.patch || { echo "$p no apply"; return; }; : > $L/plant-$p.log
  for a in "$@"; do cargo test -p nc-gym-card --no-run ${a%% -- *} >> $L/plant-$p.log 2>&1 || { echo "$p BUILD FAILED"; git checkout -q -- .; return; }
    case "$a" in *evidence*|*proof-measure*) G="flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock";; *) G=$HOME/projects/slot.sh;; esac
    $G timeout 1h cargo test -p nc-gym-card --no-fail-fast $a >> $L/plant-$p.log 2>&1
    echo "$p [$a] exit $? $(grep '^test result' $L/plant-$p.log | tail -1 | cut -c14-70)"; done
  grep -E '^test .* FAILED' $L/plant-$p.log | sed 's/^/     /' | head -12; git checkout -q -- . ; }
git rev-parse HEAD
one p01 "--lib proof::measure"; one p02 "--lib proof::measure"
one p03 "--test settle" "--test proof-matrix" "--test proof-compare"
one p04 "--test settle" "--test proof-matrix" "--test proof-compare"
one p05 "--test ops" "--test proof-matrix"
for p in p06 p07 p08 p09; do one $p "--test proof-matrix" "--test proof-evidence"; done
one p10 "--lib proof::kills"
one p11 "--test proof-evidence"; one p12 "--test proof-evidence"; one p13 "--test proof-evidence" "--test proof-measure"
one p14 "--test proof-matrix" "--test proof-compare"
echo done; date

#!/bin/bash
# proof-evidence, with the machine alone: the list of mutants, BREAKS.md, RESULTS.md.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"; I=/home/julian/projects/nanocrick-notes/out/v5/m3/inspect; D=/home/julian/projects/cy-scratch/tmp.7V6zn3jZ9F
r() { cd $D/$2; timeout 20m cargo test --no-fail-fast -p nc-gym-card --test proof-evidence > $I/logs/$1.log 2>&1; echo "$1 exit $? $(grep '^test result' $I/logs/$1.log)"; grep -E '^test .* FAILED$' $I/logs/$1.log | head -6; }
r p11-evidence A
for p in p12 p13; do git -C $D/F apply $I/plants/$p*.patch; r $p-evidence F; git -C $D/F checkout -q -- .; done; r control-evidence F
tail -1 ~/projects/clock.log; echo alone-done

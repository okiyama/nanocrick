#!/bin/bash
W=/home/julian/Projects/nanocrick-fix-export-inspect; O=$W/target/insp; R=$O/myplants-result.txt; mkdir -p $O/pl; : > $R
export PATH="$HOME/.cargo/bin:$PATH"; cd $W || exit 1
[ -z "$(git status --short)" ] || { echo not clean; exit 1; }
trap 'git -C $W checkout -- gym/card-year/src' EXIT
N=$(python3 $O/myplants.py names); python3 $O/myplants.py go || exit 1
cargo test -p nc-gym-card --test proof-core --test proof-check --test sync-calls --test proof-compare --no-run > $O/pl/build.log 2>&1 || { tail -40 $O/pl/build.log; exit 1; }
b() { echo $W/$(grep -ao "target/debug/[^ )]*/$1-[0-9a-f]*" $O/pl/build.log | tail -1); }
cd gym/card-year
run() { NC_PLANT=$1 flock /home/julian/Projects/machine.lock timeout 400 $(b $2) $3 > $O/pl/$1.$2.log 2>&1; c=$?
  bad="$bad [$2 $c: $(grep -aE '^test .* \.\.\. FAILED' $O/pl/$1.$2.log | sed 's/^test //; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')]"; }
for p in $N; do bad=; run $p proof_core files::
 case $p in none|*ok|*ignored|root-only|last-line|unfinished*|read-once|six*|kept*|abort*|line-any) run $p proof_core pipeline::; run $p proof_check;; esac
 case $p in none|no-*sync|no-read-back) run $p sync_calls;; esac
 echo "$p:$bad" | tee -a $R; done

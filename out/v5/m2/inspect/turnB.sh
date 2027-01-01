#!/bin/bash
W=/tmp/claude-1000/s/932045526554/scratchpad/m2-inspect; cd $W/repo; export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
s() { echo "$1 $(date -Is) suspends $(journalctl -b 2>/dev/null | grep -c 'PM: suspend') load $(cut -d' ' -f1 /proc/loadavg)"; }
now=$(date +%H%M); if [ $((10#$now)) -ge 750 ]; then echo "skipped at $now: would not end by 08:15"; echo endB; exit 0; fi
s startB; git rev-parse --short=8 HEAD; git status --short | wc -l
timeout 3600 cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast > ../logs/leg.log 2>&1; echo leg $?
timeout 1200 cargo test --release -p nc-gym-card --test settle > ../logs/settle.log 2>&1; echo settle $?
for l in leg settle; do awk -v n=$l '/^test result/{p+=$4;f+=$6;i+=$8} END{print n,p,f,i}' ../logs/$l.log; done
s endB

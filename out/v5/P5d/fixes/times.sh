#!/bin/bash
# times.sh: the whole program `proof-change` with the machine alone: 78a4db83, 78a4db83 with fixes/cost-only.diff, and the
# head, in turn and twice. Seconds from /proc/uptime.
S=~/projects/cy-scratch/fixchange.QBJc; F=~/projects/nanocrick-notes/out/v5/P5d/fixes
go() {
  for n in 1 2; do for c in before cost run; do
    cd $S/$c/gym/card-year; B=$(ls -t $S/$c/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
    l=$(cut -d' ' -f1 /proc/loadavg); s=$(cut -d' ' -f1 /proc/uptime); timeout 400 $B > $S/out-$c 2>&1; r=$?
    echo "$c $(git rev-parse --short=8 HEAD) dirty $(git status --short | wc -l): exit $r, $(echo "$(cut -d' ' -f1 /proc/uptime) - $s" | bc) s, $(grep -a '^test result' $S/out-$c | cut -c1-40), load $l to $(cut -d' ' -f1 /proc/loadavg); clock $(tail -n 1 ~/projects/clock.log)"
    grep -a '^test ' $S/out-$c | grep -v result | sort > $F/names-$c.txt
  done; done
}
export -f go; export S F
flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c go > $F/times.log 2>&1

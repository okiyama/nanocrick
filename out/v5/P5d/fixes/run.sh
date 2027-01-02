#!/bin/bash
# run.sh TREE LABEL SLOT|ALONE LIMIT [PLANT[,PLANT...]] -- FILTER... : the built test program `proof-change` of a scratch
# clone (run or plant), its log in fixes/LABEL.log with the head and the clock. PLANT "none" switches nothing on.
S=~/projects/cy-scratch/fixchange.QBJc; F=~/projects/nanocrick-notes/out/v5/P5d/fixes
tree=$1 label=$2 mode=$3 limit=$4 plant=$5; shift 5; [ "$1" = -- ] && shift
cd $S/$tree/gym/card-year || exit 1
BIN=$(ls -t $S/$tree/target/debug/deps/proof_change-* | grep -v '\.d$' | head -n 1)
export PLANT=$([ "$plant" = none ] || echo $plant) BIN
go() { s=$(cut -d' ' -f1 /proc/uptime); timeout $LIMIT $BIN "$@"; echo "exit $? after $(echo "$(cut -d' ' -f1 /proc/uptime) - $s" | bc) s"; }
export -f go; export LIMIT=$limit
{ echo "head $(git rev-parse HEAD), status lines $(git status --short | wc -l), plants $plant, filters $*, $BIN"; echo "clock $(tail -n 1 ~/projects/clock.log)"; } > $F/$label.log
if [ $mode = ALONE ]; then pre="flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock"; else pre=$HOME/projects/slot.sh; fi
$pre bash -c 'go "$@"' _ "$@" >> $F/$label.log 2>&1
echo "clock $(tail -n 1 ~/projects/clock.log)" >> $F/$label.log
echo "$label: $(grep -aE '^test result' $F/$label.log | cut -c1-80) $(grep -a '^exit' $F/$label.log) RED: $(grep -aE '^test .*FAILED' $F/$label.log | sed 's/^test //;s/ \.\.\. FAILED//' | tr '\n' ' ')"

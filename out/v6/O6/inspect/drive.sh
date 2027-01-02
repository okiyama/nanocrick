#!/bin/bash
# drive.sh: feeds the inspector's pieces to the shared slots, one slot request at a time, each piece
# through once.sh, so that a piece the turn with the machine alone has run is not run again.
# Started with setsid; its process group is in driver.pgid, and the turn ends it when it begins.
S=~/projects/cy-scratch/insp-o6-U3rnVZ; I=~/projects/nanocrick-notes/out/v6/O6/inspect
todo() { [ ! -d $S/done/$1 ]; }
slot() { ~/projects/slot.sh timeout 590 "$@"; }
todo hand && slot $I/once.sh hand $I/run-hand.sh
ids=(); for d in $S/plants/I* $S/plants/M01; do id=$(basename $d); todo plant-$id && ids+=($id); done
for ((i=0; i<${#ids[@]}; i+=6)); do
  slot bash -c 'for id in "$@"; do '$I'/once.sh plant-$id '$I'/plants-run.sh '$S'/plants $id; done' _ "${ids[@]:i:6}"
done
todo e0 && slot $I/once.sh e0 $S/run-e.sh $S/plants E0
todo e1 && slot $I/once.sh e1 $S/run-e.sh $S/plants E1
todo names-base && slot $I/once.sh names-base $S/list.sh $S/base $S/logs/names-base.txt
todo names-head && [ -d $S/g/target ] && slot $I/once.sh names-head $S/list.sh $S/g $S/logs/names-head.txt
todo c1 && slot $I/once.sh c1 $S/run-c1.sh
for d in $S/plants/X*; do id=$(basename $d); todo plant-$id && slot $I/once.sh plant-$id $I/plants-run-whole.sh $S/plants $id; done
echo "drive done"

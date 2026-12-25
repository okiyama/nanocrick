#!/bin/bash
# Traces the file calls of every command over the fixture `short`.
S=/dev/shm/rt-meddler; CY=/home/claude/nc/target/release/card-year; L=/home/claude/nc/scratch/rt-meddler/meddle.so
cd /dev/shm/rt-meddler || exit 1
nice -n 15 $CY run --fixture short --dir $S/ref | tail -1
mkdir -p $S/w; cp $S/ref/ingress.* $S/w/
tr(){ n=$1; shift; : >$S/$n.log; LD_PRELOAD=$L MEDDLE_DIR=$S/w MEDDLE_LOG=$S/$n.log timeout 60 nice -n 15 $CY "$@" >$S/$n.out 2>&1; echo "$n exit $? calls $(wc -l <$S/$n.log)"; }
tr runfresh run --dir $S/w; tr runagain run --dir $S/w; tr check check $S/w; tr compare compare $S/w; tr compareall compare $S/w --epochs all; tr export export $S/w; tr report report summary $S/w

#!/bin/bash
# The outputs the README shows, from the release program in the clone.
B=$PWD/target/release/card-year; O=/home/julian/Projects/nanocrick-notes/out/v4/step4/logs/demo; rm -rf $O; mkdir -p $O
D=target/card-year; rm -rf $D; mkdir -p $D
n=0; r() { n=$((n+1)); f=$(printf "$O/%02d.txt" $n); echo "\$ card-year $*" > $f; "$B" "$@" >> $f 2>&1; echo "[exit $?]" >> $f; }
r run --world expiry --dir $D/demo-expiry
r run --world expiry --kill-seed 7 --dir $D/demo-expiry
r check $D/demo-expiry
r compare $D/demo-expiry --epochs all
for a in $(seq 0 23); do "$B" report decisions $D/demo-expiry --account $a; done > $O/all-decisions.txt 2>&1
r run --rules-version 4 --dir $D/jan-4
r compare $D/jan-4 --epochs all
r run --world expiry --hold-days 30 --dir $D/e30
r run --rules-version 3 --hold-days 7 --dir $D/no1
r run --rules-version 4 --hold-days 0 --dir $D/no2
r run --rules-version 4 --hold-days 3661 --dir $D/no3
r generate --fixture hostile-expiry-clearing_after_expiry --dir $D/late
r run --dir $D/late
r compare $D/late --epochs all
for a in $(seq 0 23); do "$B" report decisions $D/late --account $a; done > $O/late-decisions.txt 2>&1
r report summary $D/demo-expiry
rm -rf $D; grep -H "^\[exit" $O/*.txt

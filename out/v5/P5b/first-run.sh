#!/bin/bash
# first-run.sh : from the command line, release build: attack oracle at fast and release; the seven fixtures of one kind, their digests and every barrier against the oracle. Under the machine lock.
cd /home/julian/Projects/nanocrick-v5/gym/card-year || exit 1
B=../../target/release/card-year; D=$(mktemp -d /tmp/claude-1000/s/932045526554/scratchpad/p5b-run.XXXX)
echo "$(git log --oneline -1) start $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend') load $(cut -d' ' -f1-3 /proc/loadavg)"
git status --short
for s in fast release; do timeout 1800 $B attack oracle --scale $s > $D/$s.txt 2>&1; echo "attack oracle --scale $s: exit $?"; grep -vE ' epochs compared$' $D/$s.txt | tail -60; grep -E '^ *(note )?.*(limits|versions-4-5|^K1:|Y1:).* epochs compared$' $D/$s.txt; done
for f in limits hostile-limits hostile-limits-{limit_repeated,limit_changed,limit_out_of_range,limit_bad_timestamp,limit_payload_nonzero,limit_before_opening,request_repeated_after_limit} expiry hostile-expiry hostile-expiry-clearing_after_expiry hostile-fees; do
  timeout 600 $B run --fixture $f --dir $D/run --keep-images all > $D/run.txt 2>&1; r=$?; timeout 600 $B compare $D/run --epochs all > $D/cmp.txt 2>&1; c=$?
  echo "$f: run exit $r, compare exit $c | $(grep ^digest $D/run.txt) | $(grep '^dead' $D/run.txt) | $(tail -1 $D/cmp.txt)"; rm -rf $D/run
done
rm -rf $D; echo "end $(date '+%F %T') suspends $(journalctl -k | grep -c 'PM: suspend')"

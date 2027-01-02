#!/bin/bash
# effect.sh: that plants which left every test green do change what the program does. The planted debug program of
# repoC: (1) the suite at `fast` with three plants on, its report compared with the clean one (suite-fast.log);
# (2) `life --raw --life-record F`: the exit code and whether F is there afterwards.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
BIN=$S/repoC/target/debug/card-year
run() {
  rm -rf $S/effect; mkdir -p $S/effect/raw; cd $S/effect || exit 1
  echo "== suite at fast, PLANT=REPORT-SWAPS-SINKS,REPORT-NO-RULES,REACHED-ONE-MORE"
  PLANT=REPORT-SWAPS-SINKS,REPORT-NO-RULES,REACHED-ONE-MORE timeout 500 $BIN attack change --scale fast > $S/effect/report.txt 2>&1; echo "exit $?"
  head -n 3 $S/effect/report.txt
  for run in 'run Y1-T0 last table' 'run Y1-T0 life 0' 'run Y1-T2-after life 1'; do
    echo "-- clean:   $(grep -m1 "$run" $I/suite-fast.log | sed -E "s/.*\`//" | cut -c1-330)"
    echo "-- planted: $(grep -m1 "$run" $S/effect/report.txt | sed -E "s/.*\`//" | cut -c1-330)"
  done
  echo "== life --raw --life-record, PLANT=RAW-RECORD-TOUCHES, then without"
  cp $S/effect/target/tmp/attack-change/Y1-stream/ingress.* $S/effect/raw/ 2>/dev/null || cp $(find $S/effect -name ingress.bin | head -n 1) $(find $S/effect -name ingress.manifest | head -n 1) $S/effect/raw/
  for p in RAW-RECORD-TOUCHES none; do
    rm -f $S/effect/record.txt
    PLANT=$p $BIN life $S/effect/raw --plan 'finish@3/b1/r1/v0+0,0,0x0000000000000000' --apply-rules 4 --unchecked-change --raw --life-record $S/effect/record.txt > $S/effect/raw.out 2>&1
    echo "$p: exit $?, record file $([ -e $S/effect/record.txt ] && echo there || echo not there); $(head -c 200 $S/effect/raw.out | tr '\n' ' ')"
  done
}
export -f run; export S I BIN
{ echo "program $BIN, sha256 $(sha256sum $BIN | cut -c1-16), clock: $(tail -n 1 ~/projects/clock.log)"; flock ~/projects/turnstile.lock flock ~/projects/machine.lock bash -c run; } > $I/effect.log 2>&1
rm -rf $S/effect/target

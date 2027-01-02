#!/bin/bash
# run-c1.sh: every test program built at 29191cc1 (the commit with the tests alone), once.
S=~/projects/cy-scratch/insp-o6-U3rnVZ; : > $S/logs/tests-alone-29191cc1.log
for b in $S/c1bin/*.bin; do
  echo "### $(basename "$b")" >> $S/logs/tests-alone-29191cc1.log
  ( cd $S/c1bin && prlimit --core=1:1 timeout 200 "$b" >> $S/logs/tests-alone-29191cc1.log 2>&1; echo "### exit $?" >> $S/logs/tests-alone-29191cc1.log )
done
grep '^test result' $S/logs/tests-alone-29191cc1.log | awk '{p+=$4; f+=$6} END{print "29191cc1: passed", p, "failed", f}'

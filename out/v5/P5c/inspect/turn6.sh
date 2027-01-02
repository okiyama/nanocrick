#!/bin/bash
# the plants of PROOF-1315 again, without a switch in any operator; debug and release. First: the old clone p with a name that is no plant.
I=~/projects/nanocrick-notes/out/v5/P5c/inspect; W=~/projects/cy-scratch/insp-suites.PurY
AL=each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row; ALL5=nothing_allocates_in_a_run_of_version_5_through_the_engine
(cd $W/p; PLANT=NO-SUCH-PLANT cargo test -p nc-gym-card --test alloc -- --exact $AL > $I/logs/alloc-no-such-plant.log 2>&1)
cd $W/a
for mode in "" --release; do for p in "" NO-SUCH-PLANT ISSUER-NOT-JUDGED RECORDS-NOT-JUDGED LENGTH-NOT-JUDGED D35-ONE-PARTITION D35-SECOND-RECORD TOO-MANY-THREADS-PASS; do
  for t in $AL $ALL5; do f=$I/logs/alloc-$p$mode-${t:0:12}.log; PLANT=$p timeout 15m cargo test $mode -p nc-gym-card --test alloc -- --exact $t > $f 2>&1; echo "${mode:-debug} | $p | $t | $(grep '^test result' $f | cut -c1-60) | $(grep -A4 'panicked at' $f | tr '\n' ' ' | cut -c1-420)"; done; done; done > $I/logs/alloc-plants.log

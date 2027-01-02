#!/bin/bash
# plants.sh CLONE: each new test without a plant and under the plant it is for. Each run takes a slot by itself.
# The clone is the branch with plants.diff applied; the floors are constants, so floors-1.diff of the inspector goes in last.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4
N=~/projects/nanocrick-notes/out/v5/P5c; cd $1 || exit 1; L=$N/logs/main-pc/fixes/plants; mkdir -p $L
K=proof::kills::tests; M=proof::matrix::tests
run() { # PLANT TARGET TEST
  local f=$L/${1:-none}-${3##*::}.log
  PLANT=$1 ~/projects/slot.sh timeout 10m cargo test -p nc-gym-card $2 -- --exact $3 > $f 2>&1
  echo "${1:-no plant} | $3 | $(grep '^test result' $f | cut -c1-40) | $(grep -A7 'panicked at' $f | tr '\n' ' ' | cut -c1-700)"; }
P1=$M::a_process_with_another_egress_than_the_expected_run_is_a_failed_case_also_when_every_process_has_it
P2=limits::processes_over_limits_that_agree_with_each_other_and_not_with_the_separate_run_fail
D=limits::two_processes_over_limits_with_different_digests_or_different_epoch_lines_fail
Q=$K::a_killed_run_of_y1_with_a_dead_letter_fails
F=$K::the_floors_of_every_scale_are_half_of_what_the_suite_evaluates_there
A=$K::the_aimed_kills_of_y1_run_the_first_three_operators_in_one_stage_and_the_last_in_another
S=each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row
~/projects/slot.sh true; cargo test --no-run -p nc-gym-card > $L/build.log 2>&1 || exit 1
for p in "" PROCESS-FAILURE-IGNORED; do run "$p" --lib $P1; done
for p in "" PROCESS-FAILURE-IGNORED PROCESS-AGAINST-ITSELF; do run "$p" "--test proof-matrix" $P2; done
for p in "" DET-AGAINST-ITSELF; do run "$p" "--test proof-matrix" $D; done
for p in "" Y1-DLQ-BLIND Y1-DLQ-BLIND-AS-WRITTEN; do run "$p" --lib $Q; done
for p in "" AIMED-ONE-STAGE; do run "$p" --lib $A; done
for p in "" D35-ONE-PARTITION ISSUER-NOT-JUDGED RECORDS-NOT-JUDGED LENGTH-NOT-JUDGED ISSUER-NOT-JUDGED-AT-THREE RECORDS-NOT-JUDGED-AT-THREE LENGTH-NOT-JUDGED-AT-THREE; do run "$p" "--test alloc" $S; done
run "" --lib $F
git apply $N/inspect/floors-1.diff && cargo test --no-run -p nc-gym-card --lib >> $L/build.log 2>&1 && run FLOORS-1 --lib $F; git apply -R $N/inspect/floors-1.diff

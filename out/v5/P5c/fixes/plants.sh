#!/bin/bash
# plants.sh DIR 1|2|3: new tests without a plant and under the plant each is for; each piece is short enough for one shared slot.
# DIR/c is a clone of the branch with plants.diff applied and built (cargo test --no-run -p nc-gym-card, debug); DIR/bin/lib-floors-1
# is its library test program built with the inspector's floors-1.diff on top (the floors are constants).
# The two tests of the matrix (piece 0) ran before, one cargo run for each: plants-first.log.
N=~/projects/nanocrick-notes/out/v5/P5c; cd $1/c/gym/card-year || exit 1; L=$N/logs/main-pc/fixes/plants; mkdir -p $L; B=../../target/debug/deps
K=proof::kills::tests; LIB=$B/nc_gym_card-1923926283a9704f
run() { # PLANT PROGRAM TEST
  local f=$L/${1:-none}-${3##*::}.log
  PLANT=$1 timeout 9m $2 --exact $3 > $f 2>&1
  echo "${1:-no plant} | $3 | $(grep '^test result' $f | cut -c1-40) | $(grep -A7 'panicked at' $f | tr '\n' ' ' | cut -c1-900)"; }
S=each_defective_subject_of_a_case_gives_exactly_the_findings_of_its_row
case $2 in
1) D=limits::two_processes_over_limits_with_different_digests_or_different_epoch_lines_fail
   for p in "" DET-AGAINST-ITSELF; do run "$p" $B/proof_matrix-20f7a08df4568505 $D; done
   for p in "" Y1-DLQ-BLIND Y1-DLQ-BLIND-AS-WRITTEN; do run "$p" $LIB $K::a_killed_run_of_y1_with_a_dead_letter_fails; done
   for p in "" AIMED-ONE-STAGE; do run "$p" $LIB $K::the_aimed_kills_of_y1_run_the_first_three_operators_in_one_stage_and_the_last_in_another; done
   F=$K::the_floors_of_every_scale_are_half_of_what_the_suite_evaluates_there
   run "" $LIB $F; run FLOORS-1 $1/bin/lib-floors-1 $F ;;
2) for p in "" D35-ONE-PARTITION ISSUER-NOT-JUDGED RECORDS-NOT-JUDGED; do run "$p" $B/alloc-dfa0b375cfb9d6ff $S; done ;;
3) for p in LENGTH-NOT-JUDGED ISSUER-NOT-JUDGED-AT-THREE RECORDS-NOT-JUDGED-AT-THREE LENGTH-NOT-JUDGED-AT-THREE; do run "$p" $B/alloc-dfa0b375cfb9d6ff $S; done ;;
esac

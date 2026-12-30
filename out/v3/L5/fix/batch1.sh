#!/bin/bash
# the reproduction, the clean runs, the plants, then the whole leg at the head
S=/tmp/claude-1000/s/932045526554/scratchpad/v3fix.QvRK; R=/home/julian/Projects/nanocrick-v3-attacks; cd $S/p || exit 1
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4 CARGO_MANIFEST_DIR=$S/p/gym/card-year
n() { journalctl -k 2>/dev/null | grep -c 'PM: suspend'; }
L=$S/plants.log
t() { # name exe filter...
  n=$1 e=$2; shift 2; s=$SECONDS; (cd gym/card-year; timeout 900 ../../exe/$e "$@") > $S/out-$n.log 2>&1; r=$?
  { echo "== $n exit $r $((SECONDS-s)) s load $(cut -d' ' -f1 /proc/loadavg)"; grep -E '^test result' $S/out-$n.log; grep -E '^test .*FAILED' $S/out-$n.log; grep -A1 "panicked at" $S/out-$n.log | grep -v '^--' | cut -c1-260 | head -6; grep -m2 -E '^ +left:' $S/out-$n.log | cut -c1-200; } >> $L; }
ign() { python3 - "$1" "$2" <<'P'
import re,sys
p,n=sys.argv[1:]; s=open(p).read(); k=len(re.findall(r'#\[test\]\nfn '+n,s)); assert k==1,(n,k)
open(p,'w').write(re.sub(r'#\[test\]\nfn '+n,lambda m:'#[test]\n#[ignore = "slow"]\nfn '+n,s))
P
}
{ echo "batch 1 $(date -Is) suspends $(n)"; git log --oneline -1; } >> $L
T=gym/card-year/tests
git checkout -q 96abff4b; ign $T/proof-matrix.rs determinism_passes_at_the_fast_scale; t reproduce old.proof_evidence; git checkout -q -- gym; git checkout -q e1e45c60
t clean-evidence clean.proof_evidence
t clean-sim269 clean.proof_sim assemble under_any_name
t clean-check clean.proof_check within_five
t clean-matrix clean.proof_matrix determinism_passes added_stream
t clean-lib clean.nc_gym_card proof::kills
while read -r suite file name; do ign $T/$file $name; t "412-$suite" clean.proof_evidence cargo_test_runs_each; git checkout -q -- gym; done <<'P'
kills proof-kill.rs the_suite_kills_passes_at_scale_fast_with_every_class_commit_kind_and_survivor_0_reached
barriers proof-barriers.rs the_suite_barriers_passes_at_scale_fast_and_every_planned_kill_landed
sim proof-sim.rs the_report_of_attack_sim_passes_and_prints_how_each_stall_ended
power proof-sim/power.rs the_report_of_attack_power_passes_and_prints_the_cuts_of_its_controls_apart
errors proof-errors.rs the_suite_passes_at_the_scale_fast_and_makes_every_assertion
matrix proof-matrix.rs the_matrix_passes_at_the_fast_scale_in_memory_and_through_the_binary
invariants proof-check.rs the_suite_invariants_holds_at_every_barrier_of_its_streams
oracle proof-compare.rs the_oracle_agrees_with_the_engine_at_every_barrier_of_the_fast_tier
determinism proof-matrix.rs determinism_passes_at_the_fast_scale
engine proof-attacks.rs the_suite_engine_passes_with_every_case_and_every_assertion_evaluated_as_often_as_its_floor_says
P
ign $T/proof-matrix.rs determinism_passes_at_the_fast_scale; t 412-determinism-whole-program clean.proof_evidence; git checkout -q -- gym
printf '\n#[allow(dead_code)]\nfn other() {\n    use nanocrick::Pipeline as Line;\n    let _ = Line::builder;\n}\n' >> gym/card-year/src/proof/errors.rs; t E6 clean.proof_sim assemble under_any_name; git checkout -q -- gym
printf '\npub fn other() {\n    use nanocrick::Pipeline as Line;\n    let _ = Line::builder;\n}\n' >> gym/card-year/src/proof/memory/../suite.rs; t E6-elsewhere clean.proof_sim assemble; git checkout -q -- gym
for x in A8b A8c A8d; do t $x $x.proof_check within_five; done
t B9 B9.nc_gym_card proof::kills
for x in C4 C4golden C4payments C4staged; do t $x $x.proof_matrix determinism_passes added_stream; done
echo "plants done $(date -Is) suspends $(n)" >> $L
cd $R; { echo "start $(date -Is) head $(git rev-parse --short=8 HEAD) dirty $(git status --porcelain | wc -l) suspends $(n) load $(cut -d' ' -f1 /proc/loadavg)"
s=$SECONDS; env -u CARGO_MANIFEST_DIR cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast > target/leg.log 2>&1; echo "leg exit $? $((SECONDS-s)) s"
s=$SECONDS; env -u CARGO_MANIFEST_DIR cargo test --release -p nc-gym-card --test settle > target/settle-release.log 2>&1; echo "settle release exit $? $((SECONDS-s)) s"
echo "end $(date -Is) head $(git rev-parse --short=8 HEAD) suspends $(n) load $(cut -d' ' -f1 /proc/loadavg)"; } >> target/fin.log 2>&1
cd $S/p; echo "after the leg $(date -Is) suspends $(n)" >> $L
P='\npub fn other() {\n    use nanocrick::Pipeline as Line;\n    let _ = Line::builder;\n}\n'
printf "$P" > $S/tail.rs
python3 - $S/tail.rs <<'Q'
import sys; p='gym/card-year/src/proof/suite.rs'; s=open(p).read(); t=open(sys.argv[1]).read(); k=s.find('#[cfg(test)]')
open(p,'w').write(s[:k]+t+'\n'+s[k:] if k>=0 else s+t)
Q
git diff --stat >> $L; t E6-elsewhere-2 clean.proof_sim assemble; git checkout -q -- gym
printf "$P" >> gym/card-year/src/proof/power/model.rs; git diff --stat >> $L; t E6-power clean.proof_sim assemble; git checkout -q -- gym
printf "$P" >> gym/card-year/src/proof/sim/cases.rs; git diff --stat >> $L; t E6-sim clean.proof_sim assemble; git checkout -q -- gym
echo "extra plants done $(date -Is) suspends $(n)" >> $L

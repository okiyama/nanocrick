#!/bin/bash
# join-tests.sh: at the inspector's trial join (m3, then suites with its mutants.rs, then change; uncommitted in a scratch
# clone), the test programs that hold lists and counts of suites. proof-evidence and proof-core with the machine alone.
S=~/projects/cy-scratch/insp-change.yEgI; I=~/projects/nanocrick-notes/out/v5/P5d/inspect
cd $S/repoM/gym/card-year || exit 1
D=$S/repoM/target/debug/deps
bin() { ls -t $D/$1-* | grep -v '\.d$' | head -n 1; }
{
echo "join of e09a6038, f316ee4d, 78a4db83; tree $(git -C $S/repoM write-tree 2>/dev/null); clock: $(tail -n 1 ~/projects/clock.log)"
echo "== lib: scale, suite, mutants, attack_cmd (shared slot)"
~/projects/slot.sh timeout 590 $(bin nc_gym_card) proof::scale proof::suite proof::mutants proof::attack_cmd 2>&1 | grep -E '^test result|FAILED|panicked' | head -20
echo "== proof-evidence (machine alone)"
flock ~/projects/turnstile.lock flock ~/projects/machine.lock timeout 600 $(bin proof_evidence) 2>&1 | grep -E '^test result|FAILED|panicked' | head -20
echo "== proof-core (machine alone)"
flock ~/projects/turnstile.lock flock ~/projects/machine.lock timeout 600 $(bin proof_core) 2>&1 | grep -E '^test result|FAILED|panicked' | head -20
echo "== proof-change (shared slot)"
~/projects/slot.sh timeout 590 $(bin proof_change) 2>&1 | grep -E '^test result|FAILED|panicked' | head -20
echo "clock: $(tail -n 1 ~/projects/clock.log)"
} > $I/join-tests.log 2>&1

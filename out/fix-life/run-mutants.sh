#!/usr/bin/env bash
# run-mutants.sh TREE: runs each planted defect (plant.py) against the test that must catch it, on binaries built with
#   cd TREE && nc-cargo test -p nc-gym-card --lib --test proof-core --no-run
T=$1; cd "$T/gym/card-year" || exit 1
export CARGO_MANIFEST_DIR=$PWD
newest() { ls -t "$T"/target/debug/deps/$1-* | grep -v '\.' | head -1; }
LIB=$(newest nc_gym_card); CORE=$(newest proof_core)
one() { # mutant binary test
  out=$(MUT=$1 timeout 300 "$2" "$3" 2>&1); code=$?
  ran=$(grep -oE '[0-9]+ passed; [0-9]+ failed' <<<"$out" | head -1)
  why=$(grep -A1 'panicked at' <<<"$out" | tail -1)
  case "$ran" in "0 passed; 0 failed"|"") verdict="NOT RUN";; *) [ $code = 0 ] && verdict=PASSED || verdict=FAILED;; esac
  echo "$1 | $3 | $verdict | $ran | $why"
}
while read -r mutant bin test; do
  [ "$bin" = lib ] && b=$LIB || b=$CORE
  one none "$b" "$test"; one "$mutant" "$b" "$test"
done <<'L'
drop-locks-before-removal lib the_locks_are_still_held
no-rubbish-name lib a_replay_stopped
look-without-size lib the_quiet_limit
look-without-mtime lib the_quiet_limit
look-without-inode lib the_quiet_limit
look-ignores-lost-files lib the_quiet_limit
look-ignores-new-files lib the_quiet_limit
limit-by-clock lib the_quiet_limit
lock-after-start lib a_life_is_not_even_started
any-file-counts lib a_lock_file_that_was_made_again
any-file-counts lib a_life_gets_the_lock
limit-read-late core a_variable_that_cannot_be_read
L
# The scan reads the source at run time, so its defect is a file that is there while it runs.
one none "$LIB" no_suite_starts
echo 'fn f() { std::process::Command::new("x").spawn().unwrap(); }' > src/proof/zz_planted.rs
one a-new-file-that-spawns "$LIB" no_suite_starts; rm src/proof/zz_planted.rs

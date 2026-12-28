#!/usr/bin/env bash
# Does by hand what the test `mutants::the_real_cargo_builds_each_mutant_and_none_answers_for_another` does
# through run_mutants and ProcessCargo (gym/card-year/src/proof/mutants.rs at f37b083), over the same tiny
# two-package workspace, without the repository.
#
#   mutants-repro.sh TOOLCHAIN [FORGET] [CLOCK] [DIR]
#     TOOLCHAIN  a rustup toolchain: 1.99.1, 1.100.0, 1.101.0
#     FORGET     code    what forget_builds does: remove target/*/.fingerprint/nc-gym-card-*   (default)
#                both    also remove target/*/build/nc-gym-card and .../nc-gym-card-oracle
#                clean   `cargo clean -p` of the two packages
#                none    remove nothing
#     CLOCK      ahead   after each cargo call date every file under target/ one hour ahead     (default)
#                true    leave the times alone
#                step    date them ahead once only, after the first mutant's compile (one step of the clock back),
#                        over a list of two mutants: M-KILLED, then M-HARMLESS, which its named test cannot see
#     BUILD_DIR (environment) value for CARGO_BUILD_BUILD_DIR, to imitate a `build.build-dir` of the user's
#     DIR        scratch directory, removed and made again (default /home/julian/Projects/scratch-mutants/repro)
set -u
export PATH="$HOME/.cargo/bin:$PATH"
export RUSTUP_TOOLCHAIN=${1:?toolchain} CARGO_BUILD_JOBS=1
forget=${2:-code} clock=${3:-ahead} dir=${4:-/home/julian/Projects/scratch-mutants/repro}
unset CARGO CARGO_BUILD_BUILD_DIR
if [ -n "${BUILD_DIR:-}" ]; then export CARGO_BUILD_BUILD_DIR="$BUILD_DIR"; rm -rf "$BUILD_DIR"; fi
rm -rf "$dir"; mkdir -p "$dir/copy"; cd "$dir/copy" || exit 1
export CARGO_TARGET_DIR="$dir/copy/target"

# tiny()
mkdir -p card/src card/tests oracle/src
printf '[workspace]\nresolver = "2"\nmembers = ["card", "oracle"]\n' > Cargo.toml
for p in card:nc-gym-card oracle:nc-gym-card-oracle; do
    printf '[package]\nname = "%s"\nversion = "0.0.0"\nedition = "2021"\n' "${p#*:}" > "${p%:*}/Cargo.toml"
done
printf '#[test]\nfn oracle_runs() {}\n' > oracle/src/lib.rs
printf 'pub fn one() -> u8 {\n    1\n}\npub fn two() -> u8 {\n    2\n}\npub fn three() -> u8 {\n    3\n}\n' > card/src/lib.rs
printf 'use nc_gym_card::*;\n#[test]\nfn first() {\n    assert_eq!(one(), 1);\n}\n#[test]\nfn second() {\n    assert_eq!(two(), 2);\n}\n#[test]\nfn blind() {}\n' > card/tests/guards.rs

date_ahead() {
    for d in target ${CARGO_BUILD_BUILD_DIR:-}; do [ -d "$d" ] && find "$d" -type f -exec touch -d '+1 hour' {} +; done
}
# The wrapper of the test: cargo, then (CLOCK=ahead) every file under target/ dated one hour ahead.
run() {
    cargo "$@" > "$dir/out" 2> "$dir/err"; end=$?
    if [ "$clock" = ahead ]; then date_ahead; fi
    return $end
}
tier=(test -p nc-gym-card -p nc-gym-card-oracle)
# test_end() for one named test: Passed, Failed or NothingRan.
named() {
    if run test -p nc-gym-card --test guards -- --exact "$1"; then
        grep -q '^test result: ok\. [1-9]' "$dir/out" && echo Passed || echo NothingRan
    else echo Failed; fi
}
forget_builds() {
    [ "$forget" = none ] && return
    if [ "$forget" = clean ]; then cargo clean -q -p nc-gym-card -p nc-gym-card-oracle 2>> "$dir/clean.log"; return; fi
    rm -rf target/*/.fingerprint/nc-gym-card-*
    if [ "$forget" = both ]; then rm -rf target/*/build/nc-gym-card target/*/build/nc-gym-card-oracle; fi
}

echo "== $(cargo -V), forget=$forget, clock=$clock"
# baseline()
run "${tier[@]}" --no-run || { echo "baseline: does not compile"; cat "$dir/err"; exit 1; }
run "${tier[@]}" --no-fail-fast || { echo "baseline: tier fails"; cat "$dir/out"; exit 1; }
for t in blind first nobody second; do [ "$(named $t)" = Failed ] && { echo "baseline: $t fails"; exit 1; }; done
echo "layout: $(cd target/debug && ls -d .fingerprint build/nc-gym-card*/*/fingerprint 2>/dev/null | tr '\n' ' ')"

# try_mutant()
cp card/src/lib.rs "$dir/source"
list='M-KILLED|1|10|first
M-SECOND|2|20|second
M-ELSEWHERE|1|11|blind
M-SURVIVES|3|30|blind
M-NO-RUST|3|"3"|blind
M-NO-TEST|3|31|nobody
M-LAST|2|21|second'
[ "$clock" = step ] && list='M-KILLED|1|10|first
M-HARMLESS|3|30|first'
stepped=no
while IFS='|' read -r id find replace test; do
    echo "$id" > MUTANT
    sed "s/^    $find\$/    $replace/" "$dir/source" > card/src/lib.rs
    forget_builds
    run "${tier[@]}" --no-run; compiled=$?
    if [ "$clock" = step ] && [ $stepped = no ]; then date_ahead; stepped=yes; fi
    if [ $compiled != 0 ]; then
        fate="Broken: $(grep -m1 '^error' "$dir/err")"
    else
        case $(named "$test") in
            Failed) fate=Killed ;;
            NothingRan) fate="Broken: its test $test did not run" ;;
            Passed) if run "${tier[@]}" --no-fail-fast; then fate=Survived; else fate=KilledElsewhere; fi ;;
        esac
    fi
    printf '%-12s %s\n' "$id" "$fate"
    cat "$dir/source" > card/src/lib.rs
    forget_builds
    rm -f MUTANT
done <<< "$list"

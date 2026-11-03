#!/usr/bin/env bash
# museum/handshake/verify_handshake.sh -- the NC-MUSEUM-HS cross-runtime handshake.
#
# For each golden fixture G1, G2, G3 (in that order) it runs three reference runs of nc-rust with the C
# operators (partition 3; stop at epoch 1, stop at epoch 2, run to END_OF_STREAM), checks the full run
# against the digests committed in libraries/conformance/fixtures/, and then relays one pipeline over a single
# savepoint base: nc-elixir (partition 3, stop at epoch 1) -> nc-go (2,1, stop at epoch 2) -> nc-rust + C
# (1,1,1, to END_OF_STREAM). After every leg the base is exported and the leg's export, egress and DLQ are
# compared with the matching reference run by SHA-256.
#
# Design: docs/intent/museum/museum-design.md (Handshake). Specs: docs/intent/museum/museum-specs.md.
# Needs bash 4+, coreutils (sha256sum, timeout, mktemp, od, cut, head, tail, wc, cp, rm, realpath), cmp, sed and,
# to build into NC_BUILD_DIR, flock.
#
# Configuration (environment only; this script takes no arguments):
#   NC_RUST_BIN, NC_GO_BIN, NC_ELIXIR_BIN, NC_DATAGEN_BIN
#                            prebuilt nc-rust, nc-go, nc-elixir and nc-datagen executables. When one is unset
#                            the script builds it from its source directory into the build directory.
#   NC_BUILD_DIR             the build directory (never deleted; resolved fully and refused inside this
#                            repository; locked with flock while a run builds into it or runs from it).
#                            Default: a new mktemp -d directory, deleted on success.
#   NC_HANDSHAKE_TIMEOUT_S   per-run timeout, a positive whole number of seconds (default 300).
#   TMPDIR                   where scratch and default build directories are created (default /tmp).
#   CARGO                    the cargo to build nc-rust and nc-datagen with (default: cargo).
#
# Exit codes: 0 every comparison matched; 1 mismatch (hash, golden, stop line, records_in, missing B.a/B.b);
# 2 build failure (build, unavailable runtime, unusable fixture stream, invalid configuration, build directory in
# use); 3 a run or leg exited non-zero; 4 savepoint export failed; 5 a run or leg exceeded its timeout.
#
# @spec NC-MUSEUM-HS-001, NC-MUSEUM-HS-050, NC-MUSEUM-HS-051, NC-MUSEUM-HS-052, NC-MUSEUM-HS-053
# @spec NC-MUSEUM-HS-054, NC-MUSEUM-HS-055, NC-MUSEUM-HS-056, NC-MUSEUM-HS-057, NC-MUSEUM-HS-058
# @spec NC-MUSEUM-HS-059, NC-MUSEUM-HS-060, NC-MUSEUM-HS-016

if [ "${BASH_VERSINFO[0]:-0}" -lt 4 ]; then
    echo "handshake: FAIL build: toolchain missing: bash 4 or newer" >&2
    exit 2
fi

set -u

EX_MISMATCH=1
EX_BUILD=2
EX_RUN=3
EX_EXPORT=4
EX_TIMEOUT=5

SELF_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)
REPO=$(cd "$SELF_DIR/../.." && pwd -P)
GOLDEN_DIR=$REPO/libraries/conformance/fixtures
FIXTURES=(g1 g2 g3)

# The chain every run executes (NC-MUSEUM-HS-002). No --batch or --ring is ever passed (NC-MUSEUM-HS-003).
CHAIN=fraud.spend,fraud.velocity,fraud.geo

SCRATCH=()            # every directory this run created: kept on failure, deleted on success
CHILD=''              # pid of the run in flight, so that an interrupt can end it
BUILD_DIR=''          # set by prepare_build_dir, when something has to be built
NC_RUST='' NC_DATAGEN='' NC_ELIXIR='' NC_GO=''
RELAY_RESOLVED=0
UNAVAILABLE=()
UNAVAILABLE_LOGS=()
MISMATCHES=0
declare -A REF_DIR=()

# ---------------------------------------------------------------------------------------------------------------
# Output, failure and cleanup
# ---------------------------------------------------------------------------------------------------------------

say() { printf 'handshake: %s\n' "$*"; }
warn() { printf 'handshake: %s\n' "$*" >&2; }

# fail CODE TEXT... -- prints "handshake: FAIL TEXT" and exits with CODE (NC-MUSEUM-HS-057).
fail() {
    local code=$1
    shift
    warn "FAIL $*"
    exit "$code"
}

# tail_of FILE [N] -- the last lines of FILE, indented, on stderr.
tail_of() {
    [ -s "$1" ] && tail -n "${2:-5}" -- "$1" | sed 's/^/handshake:   | /' >&2
    return 0
}

# On exit: delete the scratch directories after success (NC-MUSEUM-HS-060); keep them and print their paths
# after any failure (NC-MUSEUM-HS-059).
on_exit() {
    local rc=$? d
    trap - EXIT
    if [ "$rc" -eq 0 ]; then
        for d in ${SCRATCH[@]+"${SCRATCH[@]}"}; do rm -rf -- "$d"; done
    else
        for d in ${SCRATCH[@]+"${SCRATCH[@]}"}; do warn "scratch directory kept: $d"; done
    fi
    exit "$rc"
}
trap on_exit EXIT

# An interrupt ends the run in flight and exits non-zero, which keeps the scratch directories.
on_signal() {
    trap - INT TERM
    if [ -n "$CHILD" ]; then
        kill -TERM "$CHILD" 2>/dev/null
        wait "$CHILD" 2>/dev/null
    fi
    exit "$1"
}
trap 'on_signal 130' INT
trap 'on_signal 143' TERM

usage() {
    echo "usage: verify_handshake.sh   (no arguments; configured by environment variables, see README.md)"
}

# new_scratch NAME -- creates a new directory nc-handshake.NAME.XXXXXX under $TMPDIR; sets NEW_DIR.
new_scratch() {
    local d
    d=$(mktemp -d "${TMPDIR:-/tmp}/nc-handshake.$1.XXXXXX") || fail $EX_BUILD "build: cannot create a scratch directory under ${TMPDIR:-/tmp}"
    d=$(cd "$d" && pwd -P)
    SCRATCH+=("$d")
    NEW_DIR=$d
}

# ---------------------------------------------------------------------------------------------------------------
# Small helpers
# ---------------------------------------------------------------------------------------------------------------

# abs PATH -- PATH made absolute against the current directory.
abs() {
    case $1 in
        /*) printf '%s\n' "$1" ;;
        *) printf '%s\n' "$PWD/$1" ;;
    esac
}

# canon PATH -- absolute path with symlinks resolved in its existing part; PATH itself need not exist.
canon() {
    local p tail='' d
    p=$(abs "$1")
    while [ "$p" != / ] && [ "${p%/}" != "$p" ]; do p=${p%/}; done
    while [ ! -d "$p" ]; do
        tail=/${p##*/}$tail
        p=${p%/*}
        [ -n "$p" ] || p=/
    done
    d=$(cd "$p" && pwd -P) || return 1
    printf '%s%s\n' "${d%/}" "$tail"
}

# resolve PATH -- PATH fully resolved: symlinks and .. components, also through directories that do not exist yet
# (realpath -m); canon is the fallback where realpath -m fails.
resolve() {
    realpath -m -- "$1" 2>/dev/null || canon "$1"
}

# inside_repo PATH -- true when the resolved PATH is the repository or lies inside it.
inside_repo() {
    case "$1/" in
        "$REPO"/*) return 0 ;;
    esac
    return 1
}

# is_executable_file PATH
is_executable_file() { [ -f "$1" ] && [ -x "$1" ]; }

# le64 FILE OFFSET -- sets LE to the little-endian u64 at byte OFFSET of FILE; fails when the file is too short.
le64() {
    local bytes b i
    bytes=$(od -An -v -tu1 -j"$2" -N8 -- "$1" 2>/dev/null) || return 1
    read -r -a b <<<"$bytes"
    [ "${#b[@]}" -eq 8 ] || return 1
    LE=0
    for ((i = 7; i >= 0; i--)); do LE=$(((LE << 8) | b[i])); done
}

# digest FILE -- sets DIGEST to the SHA-256 of FILE as 64 hex digits, or to "missing" when FILE is not a file.
digest() {
    local out
    if [ -f "$1" ] && out=$(sha256sum -- "$1" 2>/dev/null); then
        DIGEST=${out%% *}
    else
        DIGEST=missing
    fi
}

# first_diff A B -- sets DIFF_AT to the zero-based offset of the first byte at which the files differ, or of the
# shorter length when one is a strict prefix of the other; leaves it empty when they are identical.
first_diff() {
    local line first sa sb
    DIFF_AT=''
    line=$(LC_ALL=C cmp -l -- "$1" "$2" 2>/dev/null | head -n 1)
    if [ -n "$line" ]; then
        read -r first _ <<<"$line"
        DIFF_AT=$((first - 1))
        return 0
    fi
    sa=$(wc -c <"$1")
    sb=$(wc -c <"$2")
    if [ $((sa)) -ne $((sb)) ]; then
        DIFF_AT=$((sa < sb ? sa : sb))
    fi
}

# read_stop_line FILE -- sets STOP_LINE to the last line of FILE that, with trailing whitespace and carriage returns
# removed, is a JSON object with a "code" key: it begins with {, ends with } and has "code" followed by a colon
# ("" when there is none). An Erlang term such as {:ok, ...} has the braces but no "code" key.
read_stop_line() {
    local line re='"code"[[:space:]]*:'
    STOP_LINE=''
    [ -f "$1" ] || return 0
    while IFS= read -r line || [ -n "$line" ]; do
        line=${line%"${line##*[![:space:]]}"}
        if [[ $line == '{'*'}' && $line =~ $re ]]; then
            STOP_LINE=$line
        fi
    done <"$1"
}

# json_str LINE KEY / json_num LINE KEY -- set JV to the string or integer value of KEY in a one-line JSON object.
json_str() {
    JV=$(printf '%s\n' "$1" | LC_ALL=C sed -n 's/.*"'"$2"'"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)
}
json_num() {
    JV=$(printf '%s\n' "$1" | LC_ALL=C sed -n 's/.*"'"$2"'"[[:space:]]*:[[:space:]]*\(-\{0,1\}[0-9][0-9]*\).*/\1/p' | head -n 1)
}

# run_timed ERR OUT CMD... -- runs CMD under the per-run timeout with stderr to ERR and stdout to OUT; sets RC and
# TIMED_OUT. timeout sends TERM at the timeout and KILL 5 s later to a command still alive. A run timed out when
# timeout says so: exit status 124, or its --verbose report (ERR with .stderr replaced by .timeout) naming a signal it
# sent; it exits 137 when it had to KILL the command, the same status as a KILL from another process, which is a
# run that exited non-zero.
run_timed() {
    local errf=$1 outf=$2 report
    shift 2
    report=${errf%.stderr}.timeout
    # timeout's own stderr carries its report; the command's stderr is redirected to ERR inside the monitored process,
    # which then execs the command. In the background and waited for, so that a trapped signal is handled at once.
    timeout --verbose --kill-after=5 "$TIMEOUT_S" bash -c 'exec 2>"$1"; shift; exec "$@"' nc-handshake-run "$errf" "$@" \
        </dev/null >"$outf" 2>"$report" &
    CHILD=$!
    wait "$CHILD"
    RC=$?
    CHILD=''
    TIMED_OUT=0
    if [ "$RC" -eq 124 ]; then
        TIMED_OUT=1
    elif [ "$RC" -ne 0 ] && LC_ALL=C grep -qE '(^|[^A-Z])(TERM|KILL)([^A-Z]|$)' -- "$report" 2>/dev/null; then
        TIMED_OUT=1
    fi
    [ -s "$report" ] || rm -f -- "$report"
}

# ---------------------------------------------------------------------------------------------------------------
# Building and resolving the executables (NC-MUSEUM-HS-052, NC-MUSEUM-HS-058)
# ---------------------------------------------------------------------------------------------------------------

# check_build_dir -- resolves NC_BUILD_DIR fully and refuses it inside the repository (NC-MUSEUM-HS-058); sets
# NAMED_BUILD_DIR.
NAMED_BUILD_DIR=''
check_build_dir() {
    [ -n "${NC_BUILD_DIR:-}" ] || return 0
    NAMED_BUILD_DIR=$(resolve "$NC_BUILD_DIR") || fail $EX_BUILD "build: cannot resolve NC_BUILD_DIR=$NC_BUILD_DIR"
    if inside_repo "$NAMED_BUILD_DIR"; then
        fail $EX_BUILD "build: build directory $NAMED_BUILD_DIR is inside the repository"
    fi
}

# lock_build_dir DIR -- takes an exclusive flock on DIR/nc-handshake.lock, held through an open descriptor that the
# script and every process it starts keep until they exit; a lock held by another run ends this one with exit 2.
lock_build_dir() {
    local lock=$1/nc-handshake.lock
    command -v flock >/dev/null 2>&1 || fail $EX_BUILD "build: toolchain missing: flock"
    exec {LOCK_FD}>>"$lock" || fail $EX_BUILD "build: cannot open the lock file $lock"
    flock -n "$LOCK_FD" || fail $EX_BUILD "build: build directory $1 is in use by another handshake run (lock $lock)"
}

# prepare_build_dir -- sets BUILD_DIR: NC_BUILD_DIR (created when absent, then locked), or a new mktemp -d directory;
# never inside the repository. The default directory is refused before it is created when TMPDIR is inside it.
# @spec NC-MUSEUM-HS-058
prepare_build_dir() {
    [ -n "$BUILD_DIR" ] && return 0
    local tmp
    if [ -n "$NAMED_BUILD_DIR" ]; then
        mkdir -p -- "$NAMED_BUILD_DIR" || fail $EX_BUILD "build: cannot create the build directory $NAMED_BUILD_DIR"
        lock_build_dir "$NAMED_BUILD_DIR"
        BUILD_DIR=$NAMED_BUILD_DIR
    else
        tmp=$(resolve "${TMPDIR:-/tmp}") || fail $EX_BUILD "build: cannot resolve TMPDIR=${TMPDIR:-/tmp}"
        if inside_repo "$tmp"; then
            fail $EX_BUILD "build: default build directory under TMPDIR=${TMPDIR:-/tmp} would be inside the repository ($tmp)"
        fi
        new_scratch build
        BUILD_DIR=$NEW_DIR
    fi
}

# build_cargo NAME MANIFEST [EXTRA ARGS...] -- cargo build --release into $BUILD_DIR/release (target dir = $BUILD_DIR).
build_cargo() {
    local name=$1 manifest=$2 log rc
    shift 2
    log=$BUILD_DIR/build-$name.log
    "${CARGO:-cargo}" build --release "$@" --manifest-path "$manifest" --target-dir "$BUILD_DIR" >"$log" 2>&1
    rc=$?
    if [ "$rc" -ne 0 ]; then
        warn "FAIL build: build failed: $name (cargo exited with status $rc; see $log)"
        tail_of "$log" 20
        exit $EX_BUILD
    fi
}

# resolve_nc_rust and resolve_nc_datagen -- before the first run.
resolve_nc_rust() {
    if [ -n "${NC_RUST_BIN:-}" ]; then
        is_executable_file "$NC_RUST_BIN" || fail $EX_BUILD "build: runtime missing: nc-rust (NC_RUST_BIN=$NC_RUST_BIN is not an executable file)"
        NC_RUST=$(abs "$NC_RUST_BIN")
    else
        prepare_build_dir
        build_cargo nc-rust "$REPO/libraries/runtimes/nc-rust/Cargo.toml" -p nc-cli
        NC_RUST=$BUILD_DIR/release/nc-rust
        is_executable_file "$NC_RUST" || fail $EX_BUILD "build: build failed: nc-rust (cargo did not produce $NC_RUST)"
    fi
    say "nc-rust ready: $NC_RUST"
}

resolve_nc_datagen() {
    if [ -n "${NC_DATAGEN_BIN:-}" ]; then
        is_executable_file "$NC_DATAGEN_BIN" || fail $EX_BUILD "build: runtime missing: nc-datagen (NC_DATAGEN_BIN=$NC_DATAGEN_BIN is not an executable file)"
        NC_DATAGEN=$(abs "$NC_DATAGEN_BIN")
    else
        prepare_build_dir
        build_cargo nc-datagen "$REPO/libraries/conformance/datagen/Cargo.toml"
        NC_DATAGEN=$BUILD_DIR/release/nc-datagen
        is_executable_file "$NC_DATAGEN" || fail $EX_BUILD "build: build failed: nc-datagen (cargo did not produce $NC_DATAGEN)"
    fi
    say "nc-datagen ready: $NC_DATAGEN"
}

# resolve_nc_elixir and resolve_nc_go -- once, before the first relay leg. An unavailable runtime adds its reason
# to UNAVAILABLE (the wording of the conformance runner); ensure_relay_runtimes reports them together.
resolve_nc_elixir() {
    local src log rc
    if [ -n "${NC_ELIXIR_BIN:-}" ]; then
        if is_executable_file "$NC_ELIXIR_BIN"; then
            NC_ELIXIR=$(abs "$NC_ELIXIR_BIN")
        else
            UNAVAILABLE+=("runtime missing: nc-elixir (NC_ELIXIR_BIN=$NC_ELIXIR_BIN is not an executable file)")
        fi
    elif [ -d "$REPO/libraries/runtimes/nc-elixir" ]; then
        if ! elixir --version >/dev/null 2>&1; then
            UNAVAILABLE+=("toolchain missing: elixir")
            return 0
        fi
        prepare_build_dir
        # An escript is written relative to its project directory, so build in a copy inside the build directory.
        src=$BUILD_DIR/nc-elixir-src
        log=$BUILD_DIR/build-nc-elixir.log
        rm -rf -- "$src"
        mkdir -p -- "$src"
        cp -R -- "$REPO/libraries/runtimes/nc-elixir/." "$src/" && rm -rf -- "$src/_build" "$src/deps" "$src/nc-elixir" "$src/nc-elixir-fault"
        (cd "$src" && mix escript.build) >"$log" 2>&1
        rc=$?
        if [ "$rc" -eq 0 ] && is_executable_file "$src/nc-elixir"; then
            NC_ELIXIR=$src/nc-elixir
        else
            UNAVAILABLE+=("build failed: nc-elixir (mix exited with status $rc; see $log)")
            UNAVAILABLE_LOGS+=("$log")
        fi
    else
        UNAVAILABLE+=("runtime missing: nc-elixir (set NC_ELIXIR_BIN to its executable)")
    fi
}

resolve_nc_go() {
    local log rc
    if [ -n "${NC_GO_BIN:-}" ]; then
        if is_executable_file "$NC_GO_BIN"; then
            NC_GO=$(abs "$NC_GO_BIN")
        else
            UNAVAILABLE+=("runtime missing: nc-go (NC_GO_BIN=$NC_GO_BIN is not an executable file)")
        fi
    elif [ -d "$REPO/libraries/runtimes/nc-go" ]; then
        if ! go version >/dev/null 2>&1; then
            UNAVAILABLE+=("toolchain missing: go")
            return 0
        fi
        prepare_build_dir
        log=$BUILD_DIR/build-nc-go.log
        (cd "$REPO/libraries/runtimes/nc-go" && go build -o "$BUILD_DIR/nc-go" ./cmd/nc-go) >"$log" 2>&1
        rc=$?
        if [ "$rc" -eq 0 ] && is_executable_file "$BUILD_DIR/nc-go"; then
            NC_GO=$BUILD_DIR/nc-go
        else
            UNAVAILABLE+=("build failed: nc-go (go exited with status $rc; see $log)")
            UNAVAILABLE_LOGS+=("$log")
        fi
    else
        UNAVAILABLE+=("runtime missing: nc-go (set NC_GO_BIN to its executable)")
    fi
}

# ensure_relay_runtimes -- resolves nc-elixir and nc-go once, after the first fixture's reference half, and ends the
# run with exit 2 and one line when either is unavailable.
ensure_relay_runtimes() {
    [ "$RELAY_RESOLVED" -eq 1 ] && return 0
    local msg='' r l
    resolve_nc_elixir
    resolve_nc_go
    if [ "${#UNAVAILABLE[@]}" -gt 0 ]; then
        for r in "${UNAVAILABLE[@]}"; do msg=${msg:+$msg; }$r; done
        warn "FAIL build: $msg"
        for l in ${UNAVAILABLE_LOGS[@]+"${UNAVAILABLE_LOGS[@]}"}; do tail_of "$l" 20; done
        exit $EX_BUILD
    fi
    RELAY_RESOLVED=1
    say "nc-elixir ready: $NC_ELIXIR"
    say "nc-go ready: $NC_GO"
}

# ---------------------------------------------------------------------------------------------------------------
# Running, exporting, comparing
# ---------------------------------------------------------------------------------------------------------------

# run_one LABEL DIR NAME EXE ARGS... -- one reference run or relay leg; ends the run on a timeout (5) or a non-zero
# exit (3). Its stderr is kept as DIR/NAME.stderr.
# @spec NC-MUSEUM-HS-053, NC-MUSEUM-HS-055
run_one() {
    local label=$1 dir=$2 name=$3
    shift 3
    run_timed "$dir/$name.stderr" "$dir/$name.stdout" "$@"
    if [ "$TIMED_OUT" -eq 1 ]; then
        warn "FAIL fixture=$label run=$name: timed out after $TIMEOUT_S s"
        tail_of "$dir/$name.stderr"
        exit $EX_TIMEOUT
    fi
    if [ "$RC" -ne 0 ]; then
        warn "FAIL fixture=$label run=$name: exited with status $RC (stderr: $dir/$name.stderr)"
        tail_of "$dir/$name.stderr"
        exit $EX_RUN
    fi
}

# do_export LABEL NAME BASE OUT DIR -- nc-rust savepoint export BASE --out OUT, under the per-run timeout; a non-zero
# exit or a timeout ends the run with exit 4.
# @spec NC-MUSEUM-HS-014, NC-MUSEUM-HS-026, NC-MUSEUM-HS-054
do_export() {
    local label=$1 name=$2 base=$3 out=$4 dir=$5
    run_timed "$dir/$name.export.stderr" "$dir/$name.export.stdout" "$NC_RUST" savepoint export "$base" --out "$out"
    if [ "$TIMED_OUT" -eq 1 ]; then
        warn "FAIL fixture=$label run=$name: savepoint export timed out after $TIMEOUT_S s"
        tail_of "$dir/$name.export.stderr"
        exit $EX_EXPORT
    fi
    if [ "$RC" -ne 0 ]; then
        warn "FAIL fixture=$label run=$name: savepoint export exited with status $RC (stderr: $dir/$name.export.stderr)"
        tail_of "$dir/$name.export.stderr"
        exit $EX_EXPORT
    fi
}

# print_mismatch LABEL RUN ARTIFACT EXPECTED EXPECTED_DESC ACTUAL ACTUAL_DESC -- the lines of NC-MUSEUM-HS-070.
print_mismatch() {
    warn "MISMATCH fixture=$1 run=$2 artifact=$3"
    warn "  expected sha256=$4 ($5)"
    warn "  actual   sha256=$6 ($7)"
}

# report_export_position EXPORT OFFSET -- the region of the first differing byte, derived from the slot_count in the
# header of the reference export (NC-LIB-STATE section 4), and in the slot region its 64 KiB chunk and slot index.
# @spec NC-MUSEUM-HS-072, NC-MUSEUM-HS-073
report_export_position() {
    local d=$2 slot_bytes trailer rel
    if ! le64 "$1" 24; then
        warn "  first differing byte offset: $d (the reference export has no readable slot_count)"
        return 0
    fi
    slot_bytes=$(((LE * 64 + 4095) / 4096 * 4096))
    trailer=$((4096 + slot_bytes))
    if [ "$d" -lt 4096 ]; then
        warn "  first differing region: header page"
    elif [ "$d" -lt "$trailer" ]; then
        rel=$((d - 4096))
        warn "  first differing region: slot region"
        warn "  first differing 64 KiB chunk: $((rel / 65536))"
        warn "  first differing slot index (domain_id): $((rel / 64))"
    else
        warn "  first differing region: Merkle trailer"
    fi
}

# compare_one LABEL RUN ARTIFACT REFRUN REFFILE ACTFILE -- compares two files by SHA-256 and, on a difference,
# prints the mismatch and counts it.
# @spec NC-MUSEUM-HS-070, NC-MUSEUM-HS-071
compare_one() {
    local label=$1 run=$2 artifact=$3 refrun=$4 ref=$5 act=$6 want got
    digest "$ref"
    want=$DIGEST
    digest "$act"
    got=$DIGEST
    if [ "$want" = "$got" ] && [ "$got" != missing ]; then
        return 0
    fi
    MISMATCHES=$((MISMATCHES + 1))
    print_mismatch "$label" "$run" "$artifact" "$want" "$refrun $artifact" "$got" "$run.$artifact"
    if [ -f "$ref" ] && [ -f "$act" ]; then
        first_diff "$ref" "$act"
        if [ -n "$DIFF_AT" ]; then
            case $artifact in
                export) report_export_position "$ref" "$DIFF_AT" ;;
                *) warn "  first differing record index: $((DIFF_AT / 128))" ;;
            esac
        fi
    fi
    return 0
}

# compare_step LABEL RUN REFRUN REFDIR ACTDIR -- export, egress and DLQ of a leg against its reference run, in that
# order; every differing artifact is reported before the run ends with exit 1. Savepoint state is compared through
# exports only; B.a and B.b are never hashed.
# @spec NC-MUSEUM-HS-040, NC-MUSEUM-HS-041, NC-MUSEUM-HS-042, NC-MUSEUM-HS-043
compare_step() {
    local label=$1 run=$2 refrun=$3 refdir=$4 actdir=$5
    MISMATCHES=0
    compare_one "$label" "$run" export "$refrun" "$refdir/export.bin" "$actdir/$run.export"
    compare_one "$label" "$run" egress "$refrun" "$refdir/egress.bin" "$actdir/$run.egress"
    compare_one "$label" "$run" dlq "$refrun" "$refdir/dlq.bin" "$actdir/$run.dlq"
    [ "$MISMATCHES" -eq 0 ] || exit $EX_MISMATCH
}

# ---------------------------------------------------------------------------------------------------------------
# One fixture
# ---------------------------------------------------------------------------------------------------------------

# materialise -- writes the fixture's ingress stream with nc-datagen and finds the cursor just past END_OF_STREAM.
# Sets INPUT and EOS_END.
# @spec NC-MUSEUM-HS-001
materialise() {
    local dir rc line
    new_scratch "$FX.stream"
    dir=$NEW_DIR
    INPUT=$dir/$FX.bin
    "$NC_DATAGEN" emit "$FX" --out "$INPUT" >"$dir/emit.stdout" 2>"$dir/emit.stderr" </dev/null
    rc=$?
    if [ "$rc" -ne 0 ]; then
        warn "FAIL fixture=$LABEL stream: nc-datagen emit $FX failed with status $rc"
        tail_of "$dir/emit.stderr"
        exit $EX_BUILD
    fi
    # Byte 22 of each 128-byte record is its status_flag; 0xFE is END_OF_STREAM.
    line=$(od -An -v -w128 -tx1 -- "$INPUT" | cut -c68-69 | LC_ALL=C sed -n '/^fe$/{=;q;}')
    [ -n "$line" ] || fail $EX_BUILD "fixture=$LABEL stream: no END_OF_STREAM record (status 0xFE) in $INPUT"
    EOS_END=$line
    say "$LABEL stream ready: $INPUT (END_OF_STREAM at record index $((EOS_END - 1)))"
}

# common_args IN OUT DLQ BASE PARTITION -- sets ARGS to the flags every reference run and relay leg shares
# (NC-MUSEUM-HS-002); the callers add --operator-impl, --stop-at-epoch and --verify-ownership.
common_args() {
    ARGS=(run --in "$1" --out "$2" --dlq "$3" --savepoint "$4" --profile account --layout fraud_auth --slots 3000
        --operators "$CHAIN" --partition "$5")
}

# check_stop_line LABEL RUN STDERR EXPECT_STOP EXPECT_EPOCH -- the run's stop line must exist and report code NC-OK,
# the expected stop and the expected last_epoch; a failure ends the run with exit 1. Leaves the line in STOP_LINE.
check_stop_line() {
    local label=$1 run=$2 errf=$3 expect_stop=$4 expect_epoch=$5
    read_stop_line "$errf"
    [ -n "$STOP_LINE" ] || fail $EX_MISMATCH "fixture=$label run=$run: no JSON stop line on stderr (see $errf)"
    json_str "$STOP_LINE" code
    [ "$JV" = NC-OK ] || fail $EX_MISMATCH "fixture=$label run=$run: stop line code is \"${JV:-absent}\", expected \"NC-OK\""
    json_str "$STOP_LINE" stop
    [ "$JV" = "$expect_stop" ] || fail $EX_MISMATCH "fixture=$label run=$run: stop line stop is \"${JV:-absent}\", expected \"$expect_stop\""
    json_num "$STOP_LINE" last_epoch
    [ "$JV" = "$expect_epoch" ] || fail $EX_MISMATCH "fixture=$label run=$run: stop line last_epoch is ${JV:-absent}, expected $expect_epoch"
}

# run_reference NAME STOP_EPOCH EXPECT_STOP EXPECT_EPOCH -- one reference run in its own scratch directory, its stop
# line, then its export.
# @spec NC-MUSEUM-HS-004, NC-MUSEUM-HS-010, NC-MUSEUM-HS-011, NC-MUSEUM-HS-012, NC-MUSEUM-HS-013, NC-MUSEUM-HS-014
# @spec NC-MUSEUM-HS-016
run_reference() {
    local name=$1 stop=$2 expect_stop=$3 expect_epoch=$4 dir
    new_scratch "$FX.$name"
    dir=$NEW_DIR
    REF_DIR[$name]=$dir
    common_args "$INPUT" "$dir/egress.bin" "$dir/dlq.bin" "$dir/B" 3
    ARGS+=(--operator-impl c-ffi)
    [ -n "$stop" ] && ARGS+=(--stop-at-epoch "$stop")
    ARGS+=(--verify-ownership)
    run_one "$LABEL" "$dir" "$name" "$NC_RUST" "${ARGS[@]}"
    check_stop_line "$LABEL" "$name" "$dir/$name.stderr" "$expect_stop" "$expect_epoch"
    do_export "$LABEL" "$name" "$dir/B" "$dir/export.bin" "$dir"
    say "$LABEL $name ok"
}

# golden_check -- ref-full's export, egress and DLQ against the digests committed with the fixture.
# @spec NC-MUSEUM-HS-015
golden_check() {
    local dir=${REF_DIR[ref-full]} a file want bad=0
    for a in export egress dlq; do
        file=$GOLDEN_DIR/$FX/$a.sha256
        want=''
        [ -r "$file" ] && read -r want _ <"$file"
        digest "$dir/$a.bin"
        if [ -z "$want" ] || [ "$want" != "$DIGEST" ]; then
            bad=1
            print_mismatch "$LABEL" ref-full "$a" "${want:-unreadable}" "${file#"$REPO"/}" "$DIGEST" "ref-full $a"
        fi
    done
    [ "$bad" -eq 0 ] || exit $EX_MISMATCH
    say "$LABEL golden ok"
}

# relay_leg N RUNTIME EXE PARTITION STOP_EPOCH EXPECT_STOP EXPECT_EPOCH REFRUN STOP_CURSOR -- one leg of the relay.
# @spec NC-MUSEUM-HS-004, NC-MUSEUM-HS-022, NC-MUSEUM-HS-023, NC-MUSEUM-HS-024, NC-MUSEUM-HS-025, NC-MUSEUM-HS-026
# @spec NC-MUSEUM-HS-027, NC-MUSEUM-HS-028, NC-MUSEUM-HS-030, NC-MUSEUM-HS-031, NC-MUSEUM-HS-032, NC-MUSEUM-HS-033
# @spec NC-MUSEUM-HS-034
relay_leg() {
    local n=$1 runtime=$2 exe=$3 partition=$4 stop=$5 expect_stop=$6 expect_epoch=$7 refrun=$8 stop_cursor=$9
    local leg=leg$n prev restore_cursor=0
    # A wrong savepoint base would otherwise mean a silent fresh start; the restore cursor is the
    # ingress_record_offset of the export the leg resumes from.
    if [ "$n" -gt 1 ]; then
        [ -e "$RELAY_BASE.a" ] || [ -e "$RELAY_BASE.b" ] || fail $EX_MISMATCH "fixture=$LABEL run=$leg: neither B.a nor B.b exists at $RELAY_BASE"
        prev=leg$((n - 1))
        le64 "$RELAY_DIR/$prev.export" 40 || fail $EX_MISMATCH "fixture=$LABEL run=$leg: cannot read ingress_record_offset from $RELAY_DIR/$prev.export"
        restore_cursor=$LE
    fi

    common_args "$INPUT" "$RELAY_EGRESS" "$RELAY_DLQ" "$RELAY_BASE" "$partition"
    [ "$runtime" = nc-rust ] && ARGS+=(--operator-impl c-ffi)
    [ -n "$stop" ] && ARGS+=(--stop-at-epoch "$stop")
    ARGS+=(--verify-ownership)
    run_one "$LABEL" "$RELAY_DIR" "$leg" "$exe" "${ARGS[@]}"

    # The stop line: code, stop and last_epoch, then records_in = stop cursor - restore cursor.
    check_stop_line "$LABEL" "$leg" "$RELAY_DIR/$leg.stderr" "$expect_stop" "$expect_epoch"
    json_num "$STOP_LINE" records_in
    [ "$JV" = "$((stop_cursor - restore_cursor))" ] ||
        fail $EX_MISMATCH "fixture=$LABEL run=$leg: stop line records_in is ${JV:-absent}, expected $((stop_cursor - restore_cursor)) (stop cursor $stop_cursor - restore cursor $restore_cursor)"

    # Export the base and copy the egress and DLQ files before the next leg starts; the harness only reads them.
    do_export "$LABEL" "$leg" "$RELAY_BASE" "$RELAY_DIR/$leg.export" "$RELAY_DIR"
    cp -- "$RELAY_EGRESS" "$RELAY_DIR/$leg.egress" 2>/dev/null
    cp -- "$RELAY_DLQ" "$RELAY_DIR/$leg.dlq" 2>/dev/null

    compare_step "$LABEL" "$leg" "$refrun" "${REF_DIR[$refrun]}" "$RELAY_DIR"
    say "$LABEL $leg ok ($runtime)"
}

# run_relay -- elixir (3, stop 1) -> go (2,1, stop 2) -> rust + C (1,1,1, to END_OF_STREAM) over one base. The stop
# cursors of legs 1 and 2 are the committed ingress_record_offset of ref-e1 and ref-e2; that of leg 3 is the index
# just past END_OF_STREAM.
# @spec NC-MUSEUM-HS-020, NC-MUSEUM-HS-021
run_relay() {
    local stop1 stop2
    le64 "${REF_DIR[ref-e1]}/export.bin" 40 || fail $EX_MISMATCH "fixture=$LABEL run=ref-e1: cannot read ingress_record_offset from ${REF_DIR[ref-e1]}/export.bin"
    stop1=$LE
    le64 "${REF_DIR[ref-e2]}/export.bin" 40 || fail $EX_MISMATCH "fixture=$LABEL run=ref-e2: cannot read ingress_record_offset from ${REF_DIR[ref-e2]}/export.bin"
    stop2=$LE

    new_scratch "$FX.relay"
    RELAY_DIR=$NEW_DIR
    RELAY_BASE=$RELAY_DIR/B
    RELAY_EGRESS=$RELAY_DIR/egress.bin
    RELAY_DLQ=$RELAY_DIR/dlq.bin

    relay_leg 1 nc-elixir "$NC_ELIXIR" 3 1 stop_at_epoch 1 ref-e1 "$stop1"
    relay_leg 2 nc-go "$NC_GO" "2,1" 2 stop_at_epoch 2 ref-e2 "$stop2"
    relay_leg 3 nc-rust "$NC_RUST" "1,1,1" "" end_of_stream 4 ref-full "$EOS_END"
}

# run_fixture FIXTURE -- stream, reference runs, golden check, relay.
# @spec NC-MUSEUM-HS-001
run_fixture() {
    FX=$1
    LABEL=${1^^}
    materialise
    run_reference ref-e1 1 stop_at_epoch 1
    run_reference ref-e2 2 stop_at_epoch 2
    run_reference ref-full "" end_of_stream 4
    golden_check
    ensure_relay_runtimes
    run_relay
    say "$LABEL ok"
}

# ---------------------------------------------------------------------------------------------------------------
# Main
# ---------------------------------------------------------------------------------------------------------------

case ${1:-} in
    '') ;;
    -h | --help)
        usage
        exit 0
        ;;
    *)
        usage >&2
        exit $EX_BUILD
        ;;
esac

# The per-run timeout (NC-MUSEUM-HS-056).
TIMEOUT_S=${NC_HANDSHAKE_TIMEOUT_S:-300}
if ! [[ $TIMEOUT_S =~ ^[0-9]+$ ]] || [[ $TIMEOUT_S =~ ^0+$ ]]; then
    fail $EX_BUILD "build: NC_HANDSHAKE_TIMEOUT_S=$TIMEOUT_S is not a positive whole number of seconds"
fi

for tool in sha256sum cmp timeout mktemp od cut head tail wc cp rm mkdir sed grep; do
    command -v "$tool" >/dev/null 2>&1 || fail $EX_BUILD "build: toolchain missing: $tool"
done

check_build_dir
resolve_nc_rust
resolve_nc_datagen

for fx in "${FIXTURES[@]}"; do
    run_fixture "$fx"
done
say "PASS (G1 G2 G3)"

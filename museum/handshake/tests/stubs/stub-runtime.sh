#!/usr/bin/env bash
# Stand-in for nc-rust (with the C operators), nc-go and nc-elixir in the nc-handshake-tests.
#
# The role is the basename of $0 (nc-rust, nc-go or nc-elixir). What a run leaves behind comes from the
# scenario directory $STUB_SCENARIO, in <fixture>/<dir>/ where <dir> is chosen from the flags:
# ref-e1, ref-e2, ref-full (nc-rust, partition 3), leg1 (nc-elixir), leg2 (nc-go), leg3 (nc-rust, partition 1,1,1).
#   export, egress, dlq, stderr   the savepoint image, egress and DLQ bytes, and the stop line the run prints
#   exit                          exit code of the run (default 0)
#   hang                          the run never finishes
#   hang-ignoring-term            the run never finishes and ignores SIGTERM
#   killed                        the run is killed with SIGKILL by another process (it sends it to itself)
#   nosavepoint, noegress, nodlq  the run does not create that file
#   export-exit                   exit code of the later `savepoint export` of this run's base (default 0)
#   hang-export                   the later `savepoint export` never finishes
#   export-delete-base            the later `savepoint export` removes B.a and B.b after exporting
#   export-delete-a               the later `savepoint export` removes B.a after exporting
# A savepoint file is the export image followed by a 32-byte role marker, so B.a and B.b differ between
# runtimes while their exports are equal. Every invocation is appended to $STUB_LOG as one line of
# fields separated by US (0x1f): kind, role, fixture, dir, state, path the stub was invoked by, flags.
set -u
role=${0##*/}
scn=${STUB_SCENARIO:?STUB_SCENARIO is not set}
logf=${STUB_LOG:?STUB_LOG is not set}
US=$'\x1f'

record() { local IFS=$US; printf '%s\n' "$*" >>"$logf"; }

stop_line() {
    printf '{"code":"%s","records_in":0,"records_out":0,"records_dlq":0,"records_dropped":0,"records_control":0,"epochs_committed":0,"last_epoch":0,"stop":"error","elapsed_ns":1}\n' "$1" >&2
}

usage_fail() {
    echo "stub $role: $1" >&2
    stop_line NC-E-USAGE
    exit 64
}

sha_or_dash() {
    if [ -e "$1" ]; then sha256sum -- "$1" | cut -d' ' -f1; else echo -; fi
}

state_of() { echo "a=$(sha_or_dash "$1.a") b=$(sha_or_dash "$1.b") egress=$(sha_or_dash "$2") dlq=$(sha_or_dash "$3")"; }

# epoch_id of an export image: little-endian u64 at byte 32.
epoch_of() {
    local b i v=0
    read -r -a b < <(od -An -v -tu1 -j32 -N8 -- "$1")
    for ((i = 7; i >= 0; i--)); do v=$(((v << 8) | b[i])); done
    echo "$v"
}

do_run() {
    local in='' out='' dlq='' sp='' profile='' layout='' slots='' ops='' partition='' impl='' stop='' verify=0
    local args=("$@")
    while [ $# -gt 0 ]; do
        case $1 in
            --verify-ownership) verify=1; shift; continue ;;
            --in | --out | --dlq | --savepoint | --profile | --layout | --slots | --operators | --partition | --operator-impl | --stop-at-epoch) ;;
            --batch | --ring) usage_fail "unexpected flag $1" ;;
            *) usage_fail "unknown flag $1" ;;
        esac
        [ $# -ge 2 ] || usage_fail "$1 needs a value"
        case $1 in
            --in) in=$2 ;;
            --out) out=$2 ;;
            --dlq) dlq=$2 ;;
            --savepoint) sp=$2 ;;
            --profile) profile=$2 ;;
            --layout) layout=$2 ;;
            --slots) slots=$2 ;;
            --operators) ops=$2 ;;
            --partition) partition=$2 ;;
            --operator-impl) impl=$2 ;;
            --stop-at-epoch) stop=$2 ;;
        esac
        shift 2
    done
    [ -n "$in" ] && [ -n "$out" ] && [ -n "$dlq" ] && [ -n "$sp" ] || usage_fail "--in, --out, --dlq and --savepoint are required"
    [ "$profile" = account ] && [ "$layout" = fraud_auth ] && [ "$slots" = 3000 ] &&
        [ "$ops" = fraud.spend,fraud.velocity,fraud.geo ] && [ "$verify" = 1 ] ||
        usage_fail "the common flags are missing or wrong"
    case $role in
        nc-rust) [ "$impl" = c-ffi ] || usage_fail "nc-rust must run the C operators (--operator-impl c-ffi)" ;;
        *) [ -z "$impl" ] || usage_fail "--operator-impl is rejected by $role" ;;
    esac
    if [ ! -f "$in" ]; then
        echo "stub $role: input missing: $in" >&2
        stop_line NC-E-INPUT-MISSING
        exit 66
    fi
    local fx dir
    fx=$(dd if="$in" bs=1 skip=64 count=2 2>/dev/null)
    case "$role:$partition:$stop" in
        nc-rust:3:1) dir=ref-e1 ;;
        nc-rust:3:2) dir=ref-e2 ;;
        nc-rust:3:) dir=ref-full ;;
        nc-rust:1,1,1:) dir=leg3 ;;
        nc-elixir:3:1) dir=leg1 ;;
        nc-go:2,1:2) dir=leg2 ;;
        *) usage_fail "unexpected invocation: partition '$partition', stop-at-epoch '$stop'" ;;
    esac
    local d=$scn/$fx/$dir
    [ -d "$d" ] || usage_fail "no scenario for $fx/$dir"

    record run "$role" "$fx" "$dir" "$(state_of "$sp" "$out" "$dlq")" "$0" "${args[@]}"
    [ -f "$d/hang" ] && exec sleep 120
    [ -f "$d/killed" ] && kill -KILL $$
    if [ -f "$d/hang-ignoring-term" ]; then
        trap '' TERM
        while :; do sleep 1; done
    fi

    [ -f "$d/noegress" ] || cp "$d/egress" "$out"
    [ -f "$d/nodlq" ] || cp "$d/dlq" "$dlq"
    if [ ! -f "$d/nosavepoint" ]; then
        local suffix=a
        [ $(($(epoch_of "$d/export") % 2)) -eq 0 ] && suffix=b
        { cat "$d/export"; printf '%-32s' "stub:$role"; } >"$sp.$suffix"
    fi
    printf '%s\n' "$d" >"$sp.stubrole"
    record run-end "$role" "$fx" "$dir" "$(state_of "$sp" "$out" "$dlq")" "$0"
    cat "$d/stderr" >&2
    exit "$(cat "$d/exit" 2>/dev/null || echo 0)"
}

do_export() {
    [ "$role" = nc-rust ] || usage_fail "savepoint export is always made by nc-rust"
    [ "${1:-}" = export ] && [ $# -eq 4 ] && [ "$3" = --out ] || usage_fail "usage: savepoint export BASE --out FILE"
    local base=$2 out=$4 d fx='-' dir='-'
    d=$(cat "$base.stubrole" 2>/dev/null || true)
    if [ -n "$d" ]; then dir=${d##*/}; fx=${d%/*}; fx=${fx##*/}; fi
    record export "$role" "$fx" "$dir" "a=$([ -e "$base.a" ] && echo 1 || echo 0) b=$([ -e "$base.b" ] && echo 1 || echo 0)" "$0" "$@"
    [ -n "$d" ] && [ -f "$d/hang-export" ] && exec sleep 120
    if [ -n "$d" ] && [ -f "$d/export-exit" ]; then
        echo "stub $role: savepoint export failing on request" >&2
        stop_line NC-E-SAVEPOINT-INVALID
        exit "$(cat "$d/export-exit")"
    fi
    local best='' best_epoch=-1 f e
    for f in "$base.a" "$base.b"; do
        [ -f "$f" ] || continue
        e=$(epoch_of "$f")
        if [ "$e" -gt "$best_epoch" ]; then best=$f best_epoch=$e; fi
    done
    if [ -z "$best" ]; then
        echo "stub $role: no valid savepoint file at $base" >&2
        stop_line NC-E-SAVEPOINT-INVALID
        exit 65
    fi
    head -c -32 -- "$best" >"$out.tmp" && mv -- "$out.tmp" "$out"
    [ -n "$d" ] && [ -f "$d/export-delete-base" ] && rm -f -- "$base.a" "$base.b"
    [ -n "$d" ] && [ -f "$d/export-delete-a" ] && rm -f -- "$base.a"
    printf '{"code":"NC-OK","records_in":0,"records_out":0,"records_dlq":0,"records_dropped":0,"records_control":0,"epochs_committed":0,"last_epoch":0,"stop":"end_of_input","elapsed_ns":1}\n' >&2
    exit 0
}

case ${1:-} in
    run) shift; do_run "$@" ;;
    savepoint) shift; do_export "$@" ;;
    *) usage_fail "unknown command '${1:-}'" ;;
esac

#!/usr/bin/env bash
# Stand-in for `nc-datagen emit g1|g2|g3 --out FILE` in the nc-handshake-tests.
# Writes 10,001 zero records of 128 bytes, the fixture name at bytes 64..65 of record 0 (the stub runtimes
# read it back) and END_OF_STREAM (status 0xFE at byte 22) in the last record.
# $STUB_SCENARIO/datagen-fail-<fixture> makes it exit 1; datagen-noeos-<fixture> omits END_OF_STREAM;
# datagen-eos-early-<fixture> also puts a 0xFE record at index 9999 (the first one is END_OF_STREAM).
set -u
logf=${STUB_LOG:?STUB_LOG is not set}
scn=${STUB_SCENARIO:?STUB_SCENARIO is not set}
US=$'\x1f'

record() { local IFS=$US; printf '%s\n' "$*" >>"$logf"; }

record datagen "$@"
if [ $# -ne 4 ] || [ "$1" != emit ] || [ "$3" != --out ]; then
    echo "usage: nc-datagen emit g1|g2|g3 --out FILE" >&2
    exit 64
fi
fx=$2
out=$4
if [ -f "$scn/datagen-fail-$fx" ]; then
    echo "stub nc-datagen: failing on request" >&2
    exit 1
fi
n=10001
head -c $((n * 128)) /dev/zero >"$out" || exit 74
printf '%s' "$fx" | dd of="$out" bs=1 seek=64 conv=notrunc 2>/dev/null
[ -f "$scn/datagen-noeos-$fx" ] || printf '\xfe' | dd of="$out" bs=1 seek=$(((n - 1) * 128 + 22)) conv=notrunc 2>/dev/null
[ -f "$scn/datagen-eos-early-$fx" ] && printf '\xfe' | dd of="$out" bs=1 seek=$(((n - 2) * 128 + 22)) conv=notrunc 2>/dev/null
exit 0

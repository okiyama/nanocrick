#!/bin/sh
# GnuCOBOL layout dumper (conformance-design §2.1): `cobol.sh fixed|free FIELDS_TXT`.
# Generates a COBOL program from fields.txt (cobol-gen.awk) that COPYs every
# crates/nanocrick-abi/copybooks/NC*.cpy and prints `<record> <field> <offset> <size>` per fields.txt
# line (ADDRESS OF / LENGTH OF), compiles it with `cobc -x -fixed` or `cobc -x -free`, and runs it.
# The free-form variant COPYs a margin-stripped copy of each copybook made under target/; the
# canonical copybooks are never modified. Exit 69 when cobc does not run.
# @spec NC-DST-CONF-001, NC-DST-CONF-038, NC-CORE-ABI-009
case "$1" in
fixed | free) mode=$1 ;;
*) echo "usage: cobol.sh fixed|free FIELDS_TXT" >&2; exit 64 ;;
esac
fields=$2
if ! cobc --version >/dev/null 2>&1; then
    echo "toolchain missing: cobc" >&2
    exit 69
fi
case $0 in */*) here=${0%/*} ;; *) here=. ;; esac
here=$(cd "$here" && pwd) || exit 1
copybooks=$here/../../../crates/nanocrick-abi/copybooks
work=$here/../target/cobol/$mode.$$
mkdir -p "$work" || exit 1

# cobc invokes the C compiler it was configured with; when that path does not exist on this
# machine (a relocated toolchain), use the system `cc`.
if [ -z "${COB_CC:-}" ]; then
    configured=$(cobc --info 2>/dev/null | sed -n 's/^COB_CC *: *//p')
    if [ -n "$configured" ] && ! command -v "$configured" >/dev/null 2>&1; then
        COB_CC=cc
        export COB_CC
    fi
fi

set -- "$copybooks"/NC*.cpy
copydir=$copybooks
if [ "$mode" = free ]; then
    copydir=$work/copy
    mkdir -p "$copydir" || exit 1
    for f in "$@"; do
        # fixed-form margin: columns 1-6 are the sequence area and must be blank
        if grep -q -v '^      ' "$f"; then
            echo "copybook $f has text in columns 1-6" >&2
            exit 1
        fi
        sed 's/^      //' "$f" >"$copydir/${f##*/}" || exit 1
    done
fi
awk -v mode="$mode" -f "$here/cobol-gen.awk" "$@" "$fields" >"$work/nclayout.cob" || exit 1
if ! cobc -x "-$mode" -I "$copydir" -o "$work/nclayout" "$work/nclayout.cob" 2>"$work/cobc.err"; then
    echo "cobc -$mode failed (see $work/cobc.err):" >&2
    cat "$work/cobc.err" >&2
    exit 1
fi
"$work/nclayout" || exit 1
rm -rf "$work"

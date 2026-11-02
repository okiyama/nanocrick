#!/bin/sh
# GnuCOBOL layout dumper (conformance-design §2.1): `cobol.sh fixed|free FIELDS_TXT`.
# Prints `<record> <field> <offset> <size>` per fields.txt line from the copybooks compiled with
# `cobc -fixed` or `cobc -free` (ADDRESS OF / LENGTH OF). Exit 69 when cobc does not run.
# @spec NC-LIB-CONF-001, NC-LIB-ABI-009
case "$1" in
fixed | free) ;;
*) echo "usage: cobol.sh fixed|free FIELDS_TXT" >&2; exit 64 ;;
esac
if ! cobc --version >/dev/null 2>&1; then
    echo "toolchain missing: cobc" >&2
    exit 69
fi
echo "cobol-$1 dumper not implemented: cobc runs, but no COBOL listing program exists in libraries/conformance/layout/dumpers/" >&2
exit 1

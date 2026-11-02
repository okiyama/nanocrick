#!/bin/sh
# Go layout dumper (conformance-design §2.1): `go.sh FIELDS_TXT`.
# Prints `<record> <field> <offset> <size>` per fields.txt line from unsafe.Offsetof / unsafe.Sizeof
# over the nanocrick/nc binding. Exit 69 when go does not run or the binding is absent.
# @spec NC-LIB-CONF-001, NC-LIB-ABI-009
here=${0%/*}
binding=libraries/runtimes/nc-go/abi.go
if ! go version >/dev/null 2>&1; then
    echo "toolchain missing: go" >&2
    exit 69
fi
if [ ! -f "$here/../../../../$binding" ]; then
    echo "binding missing: $binding" >&2
    exit 69
fi
echo "go dumper not implemented: $binding exists, but no Go listing program exists in libraries/conformance/layout/dumpers/" >&2
exit 1

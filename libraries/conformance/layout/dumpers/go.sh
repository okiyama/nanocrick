#!/bin/sh
# Go layout dumper (conformance-design §2.1): `go.sh FIELDS_TXT`.
# Prints `<record> <field> <offset> <size>` per fields.txt line from unsafe.Offsetof / unsafe.Sizeof
# over the nanocrick/nc binding (libraries/runtimes/nc-go/cmd/nc-layout). Builds offline with the
# standard library only. Exit 69 when go does not run or the binding is absent.
# @spec NC-LIB-CONF-001, NC-LIB-ABI-009
here=$(cd "${0%/*}" && pwd)
module="$here/../../../runtimes/nc-go"
binding=libraries/runtimes/nc-go/abi.go
if ! go version >/dev/null 2>&1; then
    echo "toolchain missing: go" >&2
    exit 69
fi
if [ ! -f "$module/abi.go" ]; then
    echo "binding missing: $binding" >&2
    exit 69
fi
fields=$1
case "$fields" in
    /*) ;;
    *) fields="$(pwd)/$fields" ;;
esac
cd "$module" || exit 1
GOFLAGS=-mod=mod GOPROXY=off GOTOOLCHAIN=local GOPATH="${GOPATH:-$module/.gopath}" GOCACHE="${GOCACHE:-$module/.gocache}" \
    exec go run ./cmd/nc-layout "$fields"

#!/bin/sh
# Elixir layout dumper (conformance-design §2.1): `elixir.sh FIELDS_TXT`.
# Prints `<record> <field> <offset> <size>` per fields.txt line from the Nanocrick.ABI field
# offset/width table. Exit 69 when elixir does not run or the binding is absent.
# @spec NC-LIB-CONF-001, NC-LIB-ABI-009
here=${0%/*}
binding=libraries/runtimes/nc-elixir/lib/nanocrick/abi.ex
if ! elixir --version >/dev/null 2>&1; then
    echo "toolchain missing: elixir" >&2
    exit 69
fi
if [ ! -f "$here/../../../../$binding" ]; then
    echo "binding missing: $binding" >&2
    exit 69
fi
echo "elixir dumper not implemented: $binding exists, but no Elixir listing program exists in libraries/conformance/layout/dumpers/" >&2
exit 1

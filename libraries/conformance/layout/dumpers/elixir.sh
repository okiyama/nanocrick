#!/bin/sh
# Elixir layout dumper (conformance-design §2.1): `elixir.sh FIELDS_TXT`.
# Prints `<record> <field> <offset> <size>` per fields.txt line from the Nanocrick.ABI field
# offset/width table (Nanocrick.ABI.layout_rows/0), loading only the binding's two source files.
# Exit 69 when elixir does not run or the binding is absent; exit 1 when a fields.txt line has no
# binding row.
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
lib="$here/../../../../libraries/runtimes/nc-elixir/lib/nanocrick"
exec elixir -r "$lib/wire.ex" -r "$lib/abi.ex" -e 'Nanocrick.ABI.dump_listing(hd(System.argv()))' -- "$1"

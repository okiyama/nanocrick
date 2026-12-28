#!/bin/bash
# Where `export` writes when the text of a path does not lead where the system goes. Usage: where-written.sh <card-year binary> <new scratch directory> <result file>
B=$(realpath "$1"); S=$2; R=$3; [ -e "$S" ] && { echo "$S exists"; exit 1; }; mkdir -p "$S" "$S.bin"; S=$(realpath "$S"); ln -sf "$B" "$S.bin/card-year"; export PATH="$S.bin:$PATH"; cd "$S" || exit 1
look() { echo "  exit $?; d: $([ -s d/$1 ] && wc -c < d/$1 || echo -), c/run: $([ -s c/run/$1 ] && wc -c < c/run/$1 || echo -)"; }
{
sha256sum "$B"; card-year run --fixture short --dir d > run.log 2>&1; echo "run: exit $?"; rm d/export.bin; mkdir -p c/run
unshare --user --map-root-user --mount sh -c 'mount --bind d c/run; echo $$ > pid; exec sleep 30' & until [ -s pid ]; do sleep 0.1; done
P="/proc/$(cat pid)/root$PWD/c/run"
echo "that process sees d at c/run; the file belongs in d"
echo "1. --out through /proc/<pid>/root, a file named precious there in the caller's c/run"; echo precious > c/run/mine.img
card-year export d --out "$P/mine.img"; look mine.img
echo "2. the default file, DIR through /proc/<pid>/root"; card-year export "$P"; look export.bin
echo "3. FILE is a directory where the system goes"; mkdir d/sub; card-year export d --out "$P/sub"; look sub
kill "$(cat pid)"; wait 2>/dev/null
echo "4. a relative FILE below a later mount: the file belongs in g, the mount is of empty"; mkdir g empty
unshare --user --map-root-user --mount sh -c 'cd g; mount --bind ../empty "$PWD"; card-year export ../d --out mine.img'; echo "  exit $?; g: $(ls g | wc -l), empty: $(ls empty | wc -l)"
} 2>&1 | tee "$R"

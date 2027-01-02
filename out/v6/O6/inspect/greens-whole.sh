#!/bin/bash
# greens-whole.sh CLONE OUT ID...: for a plant that stayed green under its named tests, builds every
# test program of the oracle with the same patch into OUT/W<ID>/, so that the whole suite can say
# whether any test sees the plant. Compiling only.
set -u
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
CLONE=$1; OUT=$2; shift 2; O=gym/card-year/oracle
cd "$CLONE" || exit 1
for id in "$@"; do
  d=$OUT/W$id; rm -rf "$d"; mkdir -p "$d"
  git checkout -q -- $O/src $O/tests
  git apply "$OUT/$id/patch.diff" || { echo "$id: patch does not apply"; continue; }
  cp "$OUT/$id/patch.diff" "$OUT/$id/lines" "$d/"
  nice -n 10 cargo test -p nc-gym-card-oracle --no-run --lib --tests > "$d/build.log" 2>&1
  grep -q 'Compiling nc-gym-card-oracle' "$d/build.log" && grep -q 'Finished' "$d/build.log" || { echo "$id: did not compile"; continue; }
  grep -o 'Executable [^(]* ([^)]*)' "$d/build.log" | sed 's/Executable unittests //; s/Executable //; s/[()]//g' | while read -r src exe; do
    stem=$(basename "$src" .rs); [ "$stem" = insp_hand ] && stem=zz_insp_hand; cp "$exe" "$d/$stem.bin"
  done
  echo "W$id built: programs $(ls "$d" | grep -c '\.bin$')"
done
git checkout -q -- $O/src $O/tests; git status --short -- $O

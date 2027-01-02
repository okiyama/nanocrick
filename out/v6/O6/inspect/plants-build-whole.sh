#!/bin/bash
# plants-build-whole.sh CLONE OUT: builds each plant of plants-def-whole.sh with every test program of
# the oracle and copies the programs to OUT/ID/. Compiling only.
set -u
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
HERE=$(cd "$(dirname "$0")" && pwd)
CLONE=$1; OUT=$2
O=gym/card-year/oracle
cd "$CLONE" || exit 1
[ "$(git rev-parse HEAD)" = eddd4645b0d57eba8fdd8689e0ac253cd96e79b0 ] || { echo "not at eddd4645"; exit 1; }
mkdir -p "$OUT"
mk() {
  local id=$1 ids=$2 file=$3 text old new
  text=$(cat)
  old=${text%%$'\n'====$'\n'*}; new=${text#*$'\n'====$'\n'}
  local d=$OUT/$id; rm -rf "$d"; mkdir -p "$d"
  git checkout -q -- $O/src
  OLD=$old NEW=$new perl -0pi -e 'BEGIN{$o=$ENV{OLD};$n=$ENV{NEW}} $k=()=/\Q$o\E/g; if($k!=1){print STDERR "matches: $k\n"; exit 3} s/\Q$o\E/$n/;' "$file" || { echo "$id: the old text does not stand exactly once in $file" | tee "$d/BUILD-FAILED"; git checkout -q -- $O/src; return; }
  git diff -- $O/src > "$d/patch.diff"
  echo "$ids" > "$d/lines"
  nice -n 10 cargo test -p nc-gym-card-oracle --no-run --lib --tests > "$d/build.log" 2>&1
  if ! grep -q 'Compiling nc-gym-card-oracle' "$d/build.log" || ! grep -q 'Finished' "$d/build.log"; then
    echo "$id: did not compile" | tee "$d/BUILD-FAILED"; tail -20 "$d/build.log"; git checkout -q -- $O/src; return
  fi
  grep -o 'Executable [^(]* ([^)]*)' "$d/build.log" | sed 's/Executable unittests //; s/Executable //; s/[()]//g' | while read -r src exe; do
    stem=$(basename "$src" .rs)
    case $stem in insp_hand) continue;; esac
    cp "$exe" "$d/$stem.bin"
  done
  git checkout -q -- $O/src
  echo "$id built: programs $(ls "$d" | grep -c '\.bin$')"
}
. "$HERE/plants-def-whole.sh"
git checkout -q -- $O/src; git status --short -- $O/src

#!/bin/bash
# plants-build.sh CLONE OUT [ID...]: builds each plant of plants-def.sh in CLONE (a scratch clone of
# eddd4645) and copies the test programs its named tests need to OUT/ID/. Compiling only; nothing is run.
# The named tests of a plant are the tests MARKS.txt lists for the lines the plant breaks.
set -u
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
HERE=$(cd "$(dirname "$0")" && pwd)
CLONE=$1; OUT=$2; shift 2; ONLY=" $* "
MARKS=$HOME/projects/nanocrick-notes/out/v6/O6/MARKS.txt
O=gym/card-year/oracle
cd "$CLONE" || exit 1
[ "$(git rev-parse HEAD)" = eddd4645b0d57eba8fdd8689e0ac253cd96e79b0 ] || { echo "not at eddd4645"; exit 1; }
mkdir -p "$OUT"

tests_of() { # MARKS ids -> test names, one a line
  for id in $1; do
    awk -F' \\| ' -v id="$id" '!/^#/ && $1==id {print $5}' "$MARKS" | tr ' ' '\n'
  done | grep -v '^$' | sort -u
}
bins_of() { # one test name -> the stems of the test programs that hold it
  local t=$1 last=${1##*::}
  case $t in
    settle::*|state_tests::*) echo lib; return;;
    barriers::*) echo standin; return;;
  esac
  local found
  found=$(cd $O && grep -lw -- "$last" tests/*.rs 2>/dev/null | grep -v insp_hand | sed 's|tests/||; s|\.rs$||')
  if [ -z "$found" ]; then
    grep -rqw -- "$last" $O/tests/standin_cases/barriers.rs && found=standin
  fi
  [ -z "$found" ] && grep -rqw -- "$last" $O/src && found=lib
  echo "$found"
}

mk() { # ID "MARKS ids" FILE  <<  old ==== new
  local id=$1 ids=$2 file=$3 text old new
  text=$(cat)
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $id "* ]]; then return; fi
  old=${text%%$'\n'====$'\n'*}; new=${text#*$'\n'====$'\n'}
  local d=$OUT/$id; rm -rf "$d"; mkdir -p "$d"
  git checkout -q -- $O/src
  OLD=$old NEW=$new perl -0pi -e 'BEGIN{$o=$ENV{OLD};$n=$ENV{NEW}} $k=()=/\Q$o\E/g; if($k!=1){print STDERR "matches: $k\n"; exit 3} s/\Q$o\E/$n/;' "$file" || { echo "$id: the old text does not stand exactly once in $file" | tee "$d/BUILD-FAILED"; git checkout -q -- $O/src; return; }
  git diff -- $O/src > "$d/patch.diff"
  echo "$ids" > "$d/lines"
  tests_of "$ids" > "$d/tests"
  : > "$d/map"
  while read -r t; do for b in $(bins_of "$t"); do echo "$b $t" >> "$d/map"; done; [ -z "$(bins_of "$t")" ] && echo "NOBIN $t" >> "$d/map"; done < "$d/tests"
  local args=""
  for b in $(awk '$1!="NOBIN"{print $1}' "$d/map" | sort -u); do [ "$b" = lib ] && args="$args --lib" || args="$args --test $b"; done
  nice -n 10 cargo test -p nc-gym-card-oracle --no-run $args > "$d/build.log" 2>&1
  if ! grep -q 'Compiling nc-gym-card-oracle' "$d/build.log" || ! grep -q 'Finished' "$d/build.log"; then
    echo "$id: did not compile" | tee "$d/BUILD-FAILED"; tail -20 "$d/build.log"; git checkout -q -- $O/src; return
  fi
  for b in $(awk '$1!="NOBIN"{print $1}' "$d/map" | sort -u); do
    if [ "$b" = lib ]; then exe=$(grep -o 'unittests src/lib.rs ([^)]*)' "$d/build.log" | sed 's/.*(//; s/)//')
    else exe=$(grep -o "tests/$b.rs ([^)]*)" "$d/build.log" | sed 's/.*(//; s/)//'); fi
    cp "$exe" "$d/$b.bin" || echo "$id: no program for $b" | tee -a "$d/BUILD-FAILED"
  done
  git checkout -q -- $O/src
  echo "$id built: $(wc -l < "$d/tests") named tests, programs: $(ls "$d" | grep -c '\.bin$')"
}
. "$HERE/plants-def.sh"
git checkout -q -- $O/src
git status --short -- $O/src

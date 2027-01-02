#!/bin/bash
# excluded-twins.sh CLONE OUT: gives each of the 37 old tests that the author left without a run at
# version 6 (late/exclude.tsv) such a run, in a module `insp_37` at the end of its file, and builds
# two sets of test programs into OUT: E0 (the head as it is) and E1 (the head with the two things of
# version 6 that the author's reasons G2 and G3 name taken out: a request does not write
# `network_next`, and a step does not reset the network's counters). Compiling only.
set -u
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
CLONE=$1; OUT=$2; O=gym/card-year/oracle
EX=$HOME/projects/nanocrick-notes/out/v6/O6/late/exclude.tsv
cd "$CLONE" || exit 1
git checkout -q -- $O/src $O/tests
for f in $(cut -f1 "$EX" | sort -u); do
  { echo; echo "mod insp_37 {"
    awk -F'\t' -v f="$f" '$1==f {printf "    #[test]\n    fn %s() {\n        super::at_version_6(super::%s);\n    }\n", $2, $2}' "$EX"
    echo "}"; } >> "$O/$f"
done
build() { # ID
  local d=$OUT/$1; rm -rf "$d"; mkdir -p "$d"
  git diff -- $O > "$d/patch.diff"
  nice -n 10 cargo test -p nc-gym-card-oracle --no-run --lib --tests > "$d/build.log" 2>&1
  grep -q 'Finished' "$d/build.log" || { echo "$1: did not compile"; grep -A12 '^error' "$d/build.log" | head -40; return; }
  grep -o 'Executable [^(]* ([^)]*)' "$d/build.log" | sed 's/Executable unittests //; s/Executable //; s/[()]//g' | while read -r src exe; do
    stem=$(basename "$src" .rs); case $stem in insp_hand|standin|standin_lines) continue;; esac
    cp "$exe" "$d/$stem.bin"
  done
  echo "$1 built: programs $(ls "$d" | grep -c '\.bin$')"
}
build E0
perl -0pi -e 's/        slot\.write\(NETWORK_NEXT, seen\.to_le_bytes\(\)\);/        let _ = seen;/ or die "legs"' $O/src/legs.rs
perl -0pi -e 's/        if plan\.standin && closes_a_day \{\n            reset_the_network\(&mut t, &plan, a\);\n        \}/        let _ = reset_the_network;/ or die "settle"' $O/src/settle.rs
build E1
git checkout -q -- $O/src $O/tests
git status --short -- $O

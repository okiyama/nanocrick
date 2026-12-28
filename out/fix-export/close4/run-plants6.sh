#!/bin/bash
# Plants every defect of plants6.py, builds once, runs each on the export and link tests of proof-core, restores the sources.
# The planted build stays in target/: rebuild after it.
# Usage: run-plants6.sh <worktree>. Writes plants6-result.txt beside itself.
W=$1; O=$(cd "$(dirname "$0")" && pwd); R=$O/plants6-result.txt; L=$W/target/plants6; mkdir -p "$L"
export PATH="$HOME/.cargo/bin:$PATH"; cd "$W" || exit 1
test -z "$(git status --short)" || { echo "tree not clean"; exit 1; }
trap 'git -C "$W" checkout -- gym/card-year/src' EXIT
python3 "$O/plants6.py" "$W" || exit 1
cargo test -p nc-gym-card --test proof-core --no-run > "$L/build.log" 2>&1 || { tail -30 "$L/build.log"; exit 1; }
# The path cargo printed: under target/debug/deps before cargo 1.100, under target/debug/build/<package>/<hash>/out from there on.
T=$W/$(grep -ao 'target/debug/[^ )]*/proof_core-[0-9a-f]*' "$L/build.log" | tail -1)
test -x "$T" || { echo "no test binary: $T"; exit 1; }
cd gym/card-year; : > "$R"
for p in none spared-by-name spared-own-directories spared-kill-directories dir-spared never-spared spared-by-link manifest-ignored \
  up-ignored by-path links-8 links-41 kill-to-come resolved-only links-not-listed ends-only fails-open lookup-fails-open dir-way-ignored control own-file-missing default-judged spared-always; do
  NC_PLANT=$p timeout 300 "$T" export_ link > "$L/$p.log" 2>&1; c=$?
  echo "$p: exit $c; $(grep -aE '^test .* \.\.\. FAILED' "$L/$p.log" | sed 's/^test files:://; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')" | tee -a "$R"
done

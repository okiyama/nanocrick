#!/bin/bash
# Plants every defect of plants5.py, builds once, runs each on the export and link tests of proof-core, restores the sources, rebuilds.
# Usage: run-plants5.sh <worktree>. Writes plants5-result.txt beside itself.
W=$1; O=$(cd "$(dirname "$0")" && pwd); R=$O/plants5-result.txt; L=$W/target/plants5; mkdir -p "$L"
export PATH="$HOME/.cargo/bin:$PATH"; cd "$W" || exit 1
test -z "$(git status --short)" || { echo "tree not clean"; exit 1; }
trap 'git -C "$W" checkout -- gym/card-year/src' EXIT
python3 "$O/plants5.py" "$W" || exit 1
cargo test -p nc-gym-card --test proof-core --no-run > "$L/build.log" 2>&1 || { tail -30 "$L/build.log"; exit 1; }
T=$W/$(grep -ao 'target/debug/deps/proof_core-[0-9a-f]*' "$L/build.log" | tail -1)
cd gym/card-year; : > "$R"
for p in none spared-by-name spared-own-directories spared-kill-directories dir-spared never-spared spared-by-link manifest-ignored \
  up-ignored by-path links-8 links-41 kill-to-come resolved-only links-not-listed ends-only fails-open lookup-fails-open dir-way-ignored control; do
  NC_PLANT=$p timeout 300 "$T" export_ link > "$L/$p.log" 2>&1; c=$?
  echo "$p: exit $c; $(grep -aE '^test .*FAILED' "$L/$p.log" | sed 's/^test files:://; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')" | tee -a "$R"
done

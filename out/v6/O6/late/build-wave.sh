#!/bin/bash
# build-wave.sh WORKTREE : every plant of plants-late.sh and the suite itself, built at the head into
# the scratch directory that late/plants-dir.txt names (a new, empty one), and the RUN file of each
# plant.
W=$1; L=$(dirname "$0"); P=$(cat "$L/plants-dir.txt")
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
cd "$W" || exit 2
echo "head $(git rev-parse --short HEAD), $(git status --short | wc -l) lines of git status" > "$P/wave.txt"
"$L/plants-late.sh" "$W" > "$P/plants-build.out" 2>&1
cp "$P/lines.tsv" "$L/lines.tsv"
perl "$L/mk-runs.pl" "$P" "$L/candidates.tsv" "$L/exclude.tsv"
CARGO_TARGET_DIR="$P/suite" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 nice -n 10 cargo test -p nc-gym-card-oracle --no-run > "$P/at6-build.log" 2>&1
echo "built $(grep -c ': built' "$P/plants-build.out") plants; not built: $(grep -vc ': built' "$P/plants-build.out"); suite programs: $(grep -c Executable "$P/at6-build.log"); status after: $(git status --short | wc -l)" >> "$P/wave.txt"

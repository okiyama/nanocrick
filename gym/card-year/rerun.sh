#!/usr/bin/env bash
# Regenerates the measurements of gym/card-year/RESULTS.md in one command (proof-design.md §12.2, §12.3):
# builds card-year in release mode and runs `card-year measure` from the workspace root. The section
# "Attack runs" of the file stays as it is. Extra arguments go to `card-year measure`, for example
# --world year, which regenerates the section "Measurements, year" instead, --runs 5 or --max-load 2.
#
# Cargo decides by file times whether a build is current. On a machine whose wall clock steps backwards (WSL2 does)
# it then keeps the output of older sources, the engine's as much as the card year's. So the script builds in a
# directory of its own, `rerun` in the target directory, and removes it whole first: where in it cargo keeps what it
# knows of a build differs between its releases. All output goes there, the intermediate too (CARGO_BUILD_BUILD_DIR).
#
# The program carries the revision and the compiler it was built with, and `measure` prints them: the commit, with +
# when anything in the working tree but the results file has a change.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
cd "$here/../.."
results=gym/card-year/RESULTS.md
head=$(git rev-parse HEAD)
changes=$(git status --porcelain --untracked-files=all -- ":/" ":(top,exclude,literal)$results")
CARD_YEAR_REVISION=${head:0:12}${changes:++}
CARD_YEAR_COMPILER=$("${RUSTC:-rustc}" -V)
export CARD_YEAR_REVISION CARD_YEAR_COMPILER
build=${CARGO_TARGET_DIR:-target}/rerun
rm -rf "$build"
CARGO_TARGET_DIR=$build CARGO_BUILD_BUILD_DIR=$build cargo build --release -p nc-gym-card
exec "$build/release/card-year" measure --results "$results" "$@"

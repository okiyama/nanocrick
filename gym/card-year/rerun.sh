#!/usr/bin/env bash
# Regenerates the measurements of gym/card-year/RESULTS.md in one command (proof-design.md §12.2, §12.3):
# builds card-year in release mode and runs `card-year measure` from the workspace root. The section
# "Attack runs" of the file stays as it is. Extra arguments go to `card-year measure`, for example
# --runs 5 or --max-load 2.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
cd "$here/../.."
cargo build --release -p nc-gym-card
exec "${CARGO_TARGET_DIR:-target}/release/card-year" measure --results gym/card-year/RESULTS.md "$@"

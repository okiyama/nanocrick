#!/usr/bin/env bash
# Regenerates the measurements of gym/card-year/RESULTS.md in one command (proof-design.md §12.2, §12.3):
# builds card-year in release mode and runs `card-year measure` from the workspace root. The section
# "Attack runs" of the file stays as it is. Extra arguments go to `card-year measure`, for example
# --world year, which regenerates the section "Measurements, year" instead, --runs 5 or --max-load 2.
#
# Cargo decides by file times whether a build is current. On a machine whose wall clock steps backwards (WSL2 does)
# it then keeps the output of older sources, and the numbers would be those of another program than the revision
# beside them names. So what cargo knows of the card year's packages is removed first, and they are built anew.
set -euo pipefail
here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
cd "$here/../.."
rm -rf "${CARGO_TARGET_DIR:-target}"/*/.fingerprint/nc-gym-card-*
cargo build --release -p nc-gym-card
exec "${CARGO_TARGET_DIR:-target}/release/card-year" measure --results gym/card-year/RESULTS.md "$@"

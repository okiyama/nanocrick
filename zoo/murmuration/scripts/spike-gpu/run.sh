#!/usr/bin/env bash
# SPIKE (untracked): run one parity experiment: ref.ts (wasm module) -> FIFO -> check.ts (WebGPU), separate processes.
#   ./scripts/spike-gpu/run.sh <scenario> <ticks> <onestep|alone> <stages> <out.json>
set -euo pipefail
cd "$(dirname "$0")/../.."
SC=${1:-default}; TICKS=${2:-200}; MODE=${3:-onestep}; STAGES=${4:-1,2a,2b,3}; OUT=${5:-/dev/null}
FIFO=$(mktemp -u "${TMPDIR:-/tmp}/spike-gpu-XXXXXX.fifo")
mkfifo "$FIFO"
trap 'rm -f "$FIFO"' EXIT
~/.bun/bin/bun ./scripts/spike-gpu/ref.ts --scenario "$SC" --ticks "$TICKS" --mode "$MODE" --to "$FIFO" &
REF=$!
~/.bun/bin/bun ./scripts/spike-gpu/check.ts --from "$FIFO" --stages "$STAGES" --out "$OUT" 2>&1 | grep -v "artificially reduced"
wait $REF

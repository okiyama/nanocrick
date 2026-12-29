#!/bin/bash
# run.sh CLONE DIR LOG : the first end-to-end run of rules version 4 in a release build. CLONE is a clone of the repository.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=6
HERE=$(cd "$(dirname "$0")" && pwd); cd "$1" || exit 1
mkdir -p gym/card-year/examples && cp "$HERE/make_v4.rs" gym/card-year/examples/
cargo build --release -p nc-gym-card --bin card-year --example make_v4 || exit 1
B=$PWD/target/release/card-year; D=$2; mkdir -p "$D"
say() { echo; echo "\$ $*"; "$@"; echo "exit $?"; }
{ git rev-parse HEAD; date
say target/release/examples/make_v4 "$D"
for s in expiry hostile-expiry; do
  echo; echo "== $s"; sha256sum "$D/$s/ingress.bin"; tail -1 "$D/$s/ingress.manifest"
  say $B check-stream "$D/$s"
  say $B run --dir "$D/$s"
  say python3 "$HERE/table.py" "$D/$s"
  say $B compare "$D/$s"
  say $B compare "$D/$s" --epochs all
  say $B check "$D/$s" > "$D/$s.check" 2>&1; head -30 "$D/$s.check"; echo "... $(wc -l < "$D/$s.check") lines"; tail -4 "$D/$s.check"
  say $B report summary "$D/$s"
done
date; } > "$3" 2>&1

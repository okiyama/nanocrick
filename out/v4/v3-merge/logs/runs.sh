# The three parts of the final check, in one hold of the lock.
export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
S=/tmp/claude-1000/s/932045526554/scratchpad/v3merge.zzfGdg; L=$PWD/target/logs
one() { log=$1; shift; { echo "start $(date -Is) head $(git rev-parse --short HEAD) dirty $(git status --short | wc -l) suspends $(journalctl -k | grep -c 'PM: suspend')"; "$@"; rc=$?; echo "end $(date -Is) exit $rc suspends $(journalctl -k | grep -c 'PM: suspend')"; } > "$log" 2>&1; }
one $L/leg.log cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast
one $L/settle-release.log cargo test --release -p nc-gym-card --test settle
one $L/e2e.log bash $S/e2e.sh

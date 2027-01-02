cd ~/projects/nanocrick-v6-oracle; git rev-parse HEAD; git status --short; ls target 2>&1; tail -1 ~/projects/clock.log
CARGO_BUILD_JOBS=4 cargo test -p nc-gym-card-oracle; echo "exit $?"; tail -1 ~/projects/clock.log

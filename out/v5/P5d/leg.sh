#!/bin/bash
r=0
cargo test -p nc-gym-card -p nc-gym-card-oracle --no-fail-fast || r=1
cargo test --release -p nc-gym-card --test settle > /home/julian/Projects/nanocrick-notes/out/v5/P5d/logs/leg-settle.log 2>&1 || r=1
exit $r

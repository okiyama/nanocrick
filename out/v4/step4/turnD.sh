#!/bin/bash
S=/home/julian/Projects/nanocrick-notes/out/v4/step4
cargo test -p nc-gym-card --lib -- no_source_file_of_either_package || exit 1
cargo test --release -p nc-gym-card --test proof-measure -- --ignored --exact scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval --nocapture

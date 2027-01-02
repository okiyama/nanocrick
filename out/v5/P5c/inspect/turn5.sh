#!/bin/bash
# clone g: a second LIMIT_SET really dead-lettered, by card.edge; then K19
cd ~/projects/cy-scratch/insp-suites.PurY/g
cargo test -p nc-gym-card --test proof-compare -- --exact limit_case_k19_holds_of_the_program_a_user_runs > ~/projects/nanocrick-notes/out/v5/P5c/inspect/logs/edge-dead-letter.log 2>&1

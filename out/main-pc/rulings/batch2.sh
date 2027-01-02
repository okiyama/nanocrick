#!/bin/bash
# second batch of model runs, one slot
R=~/projects/nanocrick-notes/out/main-pc/rulings
S=~/projects/cy-scratch/brief.I2dd
tail -1 ~/projects/clock.log
python3 $R/play_md.py $S/line $R/cases/cases-2.md
tail -1 ~/projects/clock.log

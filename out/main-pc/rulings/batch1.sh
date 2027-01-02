#!/bin/bash
# First batch of model runs for the brief: one shared slot.  Logs in the scratch folder.
export PYTHONDONTWRITEBYTECODE=1
J=/home/julian/projects/cy-scratch/brief.I2dd/line/gym/card-year/third-model/joined
cd /home/julian/projects/cy-scratch/brief.I2dd
echo "== start $(date -Is)"; tail -1 ~/projects/clock.log
python3 /home/julian/projects/nanocrick-notes/out/main-pc/rulings/play_md.py /home/julian/projects/cy-scratch/brief.I2dd/line /home/julian/projects/nanocrick-notes/out/main-pc/rulings/cases/cases-1.md
echo "== rows $(date -Is)"
( cd $J && python3 joined_rows.py )
echo "== without 202080 $(date -Is)"
( cd $J && python3 joined_payouts.py without 1 202080 15 )
( cd ~/projects/nanocrick-notes/out/vfinal/join/steps/call-42 && JOINED=$J python3 wo.py 202080 15 0 )
echo "== end $(date -Is)"; tail -1 ~/projects/clock.log

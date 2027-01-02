#!/bin/bash
D=$HOME/projects/nanocrick-notes/out/vfinal/join/steps/call-42-reader; export JOINED=$HOME/projects/cy-scratch/reader42.wfUr/line/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
O=$HOME/projects/cy-scratch/reader42.wfUr/out; cd $D; python3 maxret.py > $O/maxret.txt 2>&1; python3 scale.py > $O/scale.txt 2>&1; python3 clamp.py 501000 3000 > $O/clamp.txt 2>&1; JOINED=$JOINED python3 room.py > $O/room.txt 2>&1; exec bash $D/q2.sh long

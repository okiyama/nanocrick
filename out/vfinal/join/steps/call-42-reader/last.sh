#!/bin/bash
cd $(dirname $0); export PYTHONDONTWRITEBYTECODE=1; O=$HOME/projects/cy-scratch/reader42.wfUr/out
python3 -u ownclaim.py > $O/own.txt 2>&1; python3 -u rlate.py 520000 2000 > $O/late.txt 2>&1

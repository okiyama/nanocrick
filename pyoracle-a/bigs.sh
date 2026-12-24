#!/bin/bash
cd ~/projects/card-year-run/pyoracle-a
for s in 1 2 3; do echo "== slice seed $s"; ./big.sh slice 60 000000000000000$s; done
echo "== year"; ./big.sh year 150 0000000000000001
python3 campaign.py campaign.log 420 2

#!/bin/bash
cd "$(dirname "$0")"
~/projects/card-year-run/redteam/bin/card-year run --world year --dir runs/year > runs/year.stdout 2> runs/year.stderr; echo run $?
time ./oracle.py runs/year --out out/year > out-year.txt; echo model $?
./compare.sh runs/year out/year; echo compare $?
cat out-year.txt; tail -4 runs/year.stdout

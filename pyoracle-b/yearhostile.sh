#!/bin/bash
cd "$(dirname "$0")"; B=~/projects/card-year-run/redteam/bin/card-year
args=(); for k in $(grep '^mutation = ' runs/hostile-payments/ingress.manifest | sed 's/mutation = //; s/:.*//'); do args+=(--mutation $k:20); done
$B mutate --from runs/year --dir runs/year-hostile "${args[@]}" --mutation-seed 00000000000000bb > runs/yh.stdout 2>&1; echo mutate $?
rm -f runs/year/sp.a runs/year/sp.b
$B run --dir runs/year-hostile > runs/year-hostile.stdout 2> runs/year-hostile.stderr; echo run $?
./oracle.py runs/year-hostile --out out/year-hostile > out-year-hostile.txt; echo model $?
./compare.sh runs/year-hostile out/year-hostile; grep '^digest' out-year-hostile.txt runs/year-hostile.stdout; tail -2 runs/year-hostile.stderr; tail -2 runs/yh.stdout

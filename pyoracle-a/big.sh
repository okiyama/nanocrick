#!/bin/bash
# big.sh WORLD COUNT SEED: every kind of damage COUNT times in a whole January or year; sinks and last epoch byte for byte, every epoch by its recorded root.
cd ~/projects/card-year-run/pyoracle-a; B=~/projects/card-year-run/redteam/bin/card-year; w=$1 n=big-$1-$3
[ -f base/$w/ingress.manifest ] || $B generate --world $w --dir base/$w > /dev/null || exit 1
kinds=$(python3 -I -c "
s=open('campaign.py').read().split(\"'''\")[1].split(); print(' '.join('--mutation '+k+':'+str(max(1,min($2,20)) if 'checkpoint' in k or 'opening' in k else $2) for k in (s if '$w'=='year' else s[:33])))")
$B mutate --from base/$w --dir runs/$n $kinds --mutation-seed $3 > runs/$n.txt 2>&1 || { tail -2 runs/$n.txt; exit 1; }
$B run --dir runs/$n > runs/$n.txt 2>&1 || { tail -2 runs/$n.txt; exit 1; }
python3 oracle.py runs/$n --out out/$n > out/$n.txt; ./compare.sh runs/$n out/$n > out/$n.cmp; c=$?; tail -1 out/$n.cmp; grep -h ^digest runs/$n.txt out/$n.txt; grep -E '^(stream|dlq|world|responses|flags)' runs/$n.txt; python3 roots.py runs/$n; r=$?
[ $c = 0 ] && [ $r = 0 ] && rm -rf runs/$n out/$n; date +%s > /dev/null; exit $((c+r))

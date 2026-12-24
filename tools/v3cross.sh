#!/usr/bin/env bash
# Plays the two blind Python models of rules version 3 against each other: streams from both generators, every savepoint compared.
# usage: v3cross.sh FROM TO OUTFILE   (four side by side, low priority)
set -u; R=~/projects/card-year-run; W=$R/morning/v3/work; mkdir -p $W; out=$3; : > $out
one() { g=$1; s=$2; R=~/projects/card-year-run; d=$R/morning/v3/work/$g-$s; rm -rf $d; mkdir -p $d
  case $g in a) python3 $R/pyoracle-a/rand3.py $s $d/in >/dev/null 2>&1;; b) python3 $R/pyoracle-b/rand3.py $s $d/in >/dev/null 2>&1;; esac
  [ -s $d/in/ingress.bin ] || { echo "$g $s NOSTREAM"; rm -rf $d; return; }
  python3 $R/pyoracle-a/oracle.py $d/in --out $d/a --epochs all >$d/a.log 2>&1; ra=$?; python3 $R/pyoracle-b/oracle.py $d/in --out $d/b --epochs all >$d/b.log 2>&1; rb=$?
  n=0; bad=""; for f in $(ls $d/a 2>/dev/null | grep -E '\.bin$'); do n=$((n+1)); cmp -s $d/a/$f $d/b/$f || bad="$bad $f"; done
  m=$(ls $d/b 2>/dev/null | grep -cE '\.bin$')
  if [ $ra = 0 ] && [ $rb = 0 ] && [ -z "$bad" ] && [ $n = $m ] && [ $n -gt 2 ]; then echo "$g $s SAME files $n"; rm -rf $d; else echo "$g $s DIFFER ra=$ra rb=$rb files $n/$m:$(echo $bad | cut -c1-120)"; fi; }
export -f one; for s in $(seq $1 $2); do echo "a $s"; echo "b $s"; done | nice -n 12 xargs -P 4 -L 1 bash -c 'one $0 $1' >> $out
echo "streams $(wc -l < $out), same $(grep -c SAME $out), differ $(grep -c DIFFER $out), no stream $(grep -c NOSTREAM $out), files compared $(awk '/SAME/{n+=$5}END{print n}' $out)"

#!/bin/bash
# builds the clean and the planted test programs in the clone
S=/tmp/claude-1000/s/932045526554/scratchpad/v3fix.QvRK; cd $S/p
b() { # name, targets...
  n=$1; shift; cargo test -p nc-gym-card "$@" --no-run > $S/build-$n.log 2>&1; r=$?
  grep -oE 'Executable .*\((.*)\)' $S/build-$n.log | while read -r l; do e=$(sed -E 's/.*\((.*)\)/\1/' <<<"$l"); t=$(basename "$e" | sed 's/-[0-9a-f]*$//'); cp "$e" exe/$n.$t; done
  echo "$n exit $r $(date +%T)"; }
p() { n=$1 f=$2 a=$3 z=$4; shift 4; A="$a" Z="$z" python3 -c 'import os,sys;p=sys.argv[1];s=open(p).read();a,z=os.environ["A"],os.environ["Z"];assert s.count(a)==1,s.count(a);open(p,"w").write(s.replace(a,z))' $f && b $n "$@"; git diff > $S/plant-$n.patch; git checkout -q -- gym; }
b clean --test proof-evidence --test proof-sim --test proof-check --test proof-matrix --lib
C=gym/card-year/src/proof/check.rs; D='highest - number <= NUMBERS_OWED'
p A8b $C "$D" '(highest - number) & 15 <= NUMBERS_OWED' --test proof-check
p A8c $C "$D" '(highest - number) as u8 <= NUMBERS_OWED as u8' --test proof-check
p A8d $C "$D" '(highest - number) & 0x7fff <= NUMBERS_OWED' --test proof-check
p B9 gym/card-year/src/proof/kills.rs '(found != required)' '(found < required)' --lib
T=gym/card-year/src/proof/determinism.rs; M='make(&needed(name)?, &first)?;'
p C4 $T "$M" 'make(&needed(if name == "fees" { "payments" } else { name })?, &first)?;' --test proof-matrix
p C4golden $T "$M" 'make(&needed(if name == "golden" { "short" } else { name })?, &first)?;' --test proof-matrix
p C4payments $T "$M" 'make(&needed(if name == "payments" { "short" } else { name })?, &first)?;' --test proof-matrix
p C4staged $T "$M" 'make(&needed(if prefix == "staged-runs" { "short" } else { name })?, &first)?;' --test proof-matrix
echo built

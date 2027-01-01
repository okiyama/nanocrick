#!/bin/bash
# names.sh MERGED V4 V5: test names of either parent's leg that the merged leg lacks, new ones, and what is ignored.
names(){ awk '/^     Running|^   Doc-tests/{t=$0; sub(/\(.*/,"",t); gsub(/^ +| +$/,"",t)} /^test .* \.\.\. /{n=$2; print t" :: "n}' $1 | sort; }
ign(){ awk '/^     Running|^   Doc-tests/{t=$0; sub(/\(.*/,"",t); gsub(/^ +| +$/,"",t)} /^test .* \.\.\. ignored/{n=$2; print t" :: "n}' $1 | sort; }
echo "not in the merged leg, from version 4:"; comm -23 <(names $2) <(names $1)
echo "not in the merged leg, from version 5:"; comm -23 <(names $3) <(names $1)
echo "in neither parent:"; comm -13 <(sort -u <(names $2) <(names $3)) <(names $1)
echo "ignored here and in no parent:"; comm -13 <(sort -u <(ign $2) <(ign $3)) <(ign $1)
echo "ignored here but run in a parent:"; comm -12 <(ign $1) <(sort -u <(comm -23 <(names $2) <(ign $2)) <(comm -23 <(names $3) <(ign $3)))
echo "names: $(names $1 | wc -l) merged, $(names $2 | wc -l) version 4, $(names $3 | wc -l) version 5, $(comm -12 <(names $2) <(names $3) | wc -l) in both"

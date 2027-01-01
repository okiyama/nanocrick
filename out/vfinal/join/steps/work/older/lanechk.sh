# every lane's own lines_check.py and sections_check.py, on its branch and on the renumbered one, compared with the digits masked
S=/tmp/claude-1000/s/932045526554/scratchpad/join; N=/home/julian/Projects/nanocrick-notes/out; cd $S; rm -rf lc; git clone -q trial lc; mkdir -p lcs
for x in v7:v7 v8:v8 v9:v9 v11:v11 v13:v13 v14:credit-balance pay:payments rate:rate openings:openings acq:acquirers statement:statement changes:account-changes; do b=${x%:*}; l=${x#*:}
j=$(git -C trial rev-parse join/$b-text); h=$(git -C lc rev-parse $j^1); set -- $(git -C lc log -1 --format=%P $j); nb=${2:-}
for c in lines_check sections_check; do ob=$(grep -oE "BASE='[0-9a-f]+'" $N/$l/text/lines_check.py | cut -d"'" -f2); [ -z "$nb" ] && nb=$ob
for w in old:$h:$ob new:$j:$nb; do IFS=: read t r base <<< "$w"; git -C lc checkout -q --detach $r; sed -E "s#^W='[^']*'#W='$S/lc'#; s#BASE='[0-9a-f]+'#BASE='$base'#" $N/$l/text/$c.py > lcs/$c-$b.py; nice -n 15 python3 -B lcs/$c-$b.py > lcs/$b-$c-$t.txt 2>&1; echo "exit $?" >> lcs/$b-$c-$t.txt; done
if diff -q <(sed -E 's/[0-9]+/#/g' lcs/$b-$c-old.txt) <(sed -E 's/[0-9]+/#/g' lcs/$b-$c-new.txt) >/dev/null; then echo "$b $c: the same but for numbers, $(tail -1 lcs/$b-$c-new.txt)"; else echo "$b $c: DIFFERS"; diff <(sed -E 's/[0-9]+/#/g' lcs/$b-$c-old.txt) <(sed -E 's/[0-9]+/#/g' lcs/$b-$c-new.txt) | cut -c1-240 | head -6; fi; done; done

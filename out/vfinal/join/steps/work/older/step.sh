# step.sh CLONE REF NAME LANDED : merge REF into HEAD of CLONE, sort the conflicts, check, commit provisionally
J=/home/julian/Projects/nanocrick-notes/out/vfinal/join; cd $1; R=../reports; s=$(date +%s.%N)
git merge --no-commit --no-ff $2 >/dev/null 2>&1; m=$(date +%s.%N)
echo "== $3: files in conflict $(git diff --name-only --diff-filter=U | wc -l)"
nice -n 15 python3 $J/merge_help.py . --write --take-new --report $R/$3.merge.md; h=$(date +%s.%N)
git add -A docs gym; nice -n 15 python3 $J/joined_check.py . --landed $4 --read > $R/$3.check.txt; grep -vE '^  ' $R/$3.check.txt; c=$(date +%s.%N)
git commit -qm "TRIAL ONLY: $3, what was left is settled with the later text"
echo "seconds: merge $(echo "$m-$s"|bc) sort $(echo "$h-$m"|bc) check $(echo "$c-$h"|bc)"

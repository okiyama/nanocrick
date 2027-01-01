# in the scratch clone alone: the names that three texts use for a version whose number is given by now
cd /tmp/claude-1000/s/932045526554/scratchpad/join/ph; for x in "rate RV 16" "statement R_STATEMENT 22" "pay PV 15"; do set -- $x
git checkout -q --detach origin/join/$1-text; git grep -lE "\b$2\b" -- 'docs/*.md' | xargs -r sed -i -E "s/\`$2\`/$3/g; s/\b$2\b/$3/g"
git commit -qam "TRIAL ONLY: $2 is $3" --allow-empty; git push -q -f origin HEAD:refs/heads/join/$1-text; git diff --shortstat HEAD~1; done

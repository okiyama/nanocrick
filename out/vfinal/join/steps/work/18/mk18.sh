# usage: mk18.sh DIR [fix]   fix: the fixes as a provisional commit when wfix has not been committed
set -e; cd /tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1
D=$1; rm -rf "$PWD/$D"; git clone -q wfix $D; cd $D
git config user.name "$(git -C ../wfix config user.name)"; git config user.email "$(git -C ../wfix config user.email)"
if [ -n "$(git -C ../wfix status --porcelain -uno)" ]; then git -C ../wfix diff HEAD | git apply; git commit -qam provisional; fi
git fetch -q ../wfix join/openings-text:join/openings-text
git merge --no-commit --no-ff join/openings-text >/dev/null 2>&1 || true
git diff --name-only --diff-filter=U | xargs git checkout -q --conflict=diff3
cd ..; for s in res rules design model docs joined lane flags together facts; do [ -f w18/$s.py ] && { echo "== $s"; python3 w18/$s.py $D 2>&1 | tail -15 | cut -c1-300; }; done
grep -rlE '^(<<<<<<<|>>>>>>>)' $D/docs $D/gym || echo no markers

# usage: mk19.sh DIR [BASE-COMMIT]: the merge of step 19 made again from its scripts, not committed
set -e; . ~/projects/cy-scratch/join-work/env.sh; cd $WORK; export PYTHONDONTWRITEBYTECODE=1
D=$1; B=${2:-cc/line}; rm -rf "$WORK/$D"; git clone -q --no-checkout $REPO $D; cd $D; git checkout -q -B line origin/$B 2>/dev/null || git checkout -q -B line $B
git config user.name "$(git -C $LINE config user.name)"; git config user.email "$(git -C $LINE config user.email)"
git fetch -q ../t19 join/acq-text:join/acq-text
git merge --no-commit --no-ff join/acq-text >/dev/null 2>&1 || true
git diff --name-only --diff-filter=U | xargs git checkout -q --conflict=diff3
cd ..; for s in ${ONLY:-res rules design model page docs joined lane flags together facts breaks b123}; do [ -f w19/$s.py ] && { echo "== $s"; python3 w19/$s.py $D 2>&1 | tail -25 | cut -c1-300; }; done
grep -rlE '^(<<<<<<<|>>>>>>>)' $D/docs $D/gym || echo no markers

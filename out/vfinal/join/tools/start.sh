# A fresh scratch clone with the renumbered text merged into the line, conflicts left in diff3 form.
# usage: bash start.sh NAME BRANCH      e.g. bash start.sh c19 acq-text
set -e; . "$(dirname "$0")/paths.sh"; cd "$WORK"; [ -e "$1" ] && { echo "$WORK/$1 exists"; exit 1; }
git clone -q "$REPO" "$1"; cd "$1"
# a repository fresh from GitHub has the text branches only as origin/cc/...; a clone of it would not have them
# REMOTE: the name of that remote in $REPO (github on the main PC)
git fetch -q "$REPO" "+refs/remotes/${REMOTE:-origin}/cc/*:refs/remotes/origin/cc/*"
for k in user.name user.email; do v=$(git -C "$LINE" config $k) || { echo "$LINE has no $k"; exit 1; }; git config $k "$v"; done
git config merge.conflictStyle diff3; git checkout -q -B cc/line "$(git -C "$LINE" rev-parse HEAD)"
python3 "$J/renumber.py" apply --repo . --branch "$2" --report "$WORK/$2.renumber.md"; python3 "$J/renumber.py" verify --repo . --branch "$2"
git merge --no-commit --no-ff "join/$2" > "$WORK/$1.merge.txt" 2>&1 || true
[ -e .git/MERGE_HEAD ] || { echo "the merge did not start:"; cat "$WORK/$1.merge.txt"; exit 1; }
echo "files in conflict:"; git diff --name-only --diff-filter=U

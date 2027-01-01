#!/usr/bin/env bash
# Writes the table of every local branch of a clone: head, whether the remote has it, its worktree.
# usage: branches.sh CLONE > BRANCHES.md     (run `git -C CLONE fetch origin` first)
set -u
G="git -C $1"
echo "# Every branch of the laptop's clone, 1 January 2027"; echo
echo "Made by \`out/handoff/branches.sh\` from \`$1\` at $(date '+%H:%M') EST, after a fetch. A branch marked *local only* was never pushed under its own name; the script counts its commits that are on no remote branch (\`git rev-list BRANCH --not --remotes=origin\`). Where that count is 0, \`git branch NAME SHA\` brings the branch back from the remote's objects."; echo
echo "| Branch | Head | Last commit | On remote | Worktree on the laptop |"; echo "|---|---|---|---|---|"
$G for-each-ref --sort=refname --format='%(refname:short) %(objectname:short=8) %(committerdate:short)' refs/heads | while read -r b s d; do
  if $G rev-parse -q --verify "origin/$b" >/dev/null; then
    if [ "$($G rev-parse "origin/$b")" = "$($G rev-parse "$b")" ]; then r="yes, same head"
    else n=$($G rev-list --count "$b" --not --remotes=origin); r="yes, remote at $($G rev-parse --short=8 "origin/$b"); $n commits on no remote branch"; fi
  else n=$($G rev-list --count "$b" --not --remotes=origin)
    if [ "$n" = 0 ]; then r="*local only*, 0 commits on no remote branch"; else r="**local only, $n commits on no remote branch**"; fi
  fi
  w=$($G worktree list --porcelain | awk -v b="refs/heads/$b" '/^worktree /{w=$2} $1=="branch" && $2==b {n=split(w,a,"/"); print a[n]}')
  echo "| \`$b\` | \`$s\` | $d | $r | ${w:+\`$w\`} |"
done
echo; echo "## Remote branches with no local branch"; echo
$G for-each-ref --format='%(refname:short) %(objectname:short=8)' refs/remotes/origin | grep -v HEAD | while read -r rb s; do b=${rb#origin/}; $G rev-parse -q --verify "refs/heads/$b" >/dev/null || echo "- \`$b\` \`$s\`"; done

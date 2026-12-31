#!/bin/bash
# commit.sh MESSAGE-FILE : commits everything under gym/card-year and docs/intent/gym on the branch of this lane.
cd /home/julian/Projects/nanocrick-v4b || exit 1
[ "$(git branch --show-current)" = cc/v4-compare ] || exit 1
git add ${FILES:-gym/card-year docs/intent/gym/card-year}
{ cat; printf '\nCo-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>\nClaude-Session: https://claude.ai/code/session_01QPWJJs1uYWrkdoQ5ZRgwo5\n'; } | git commit -q -F - && git log --oneline -1 --stat

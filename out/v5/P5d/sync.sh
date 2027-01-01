#!/bin/bash
# sync.sh CLONE... : puts the worktree's state into clones and builds their tests. Touches, since cargo goes by time.
for c; do rsync -rc --delete /home/julian/Projects/nanocrick-v5/gym/card-year/ $c/gym/card-year/; rsync -rc /home/julian/Projects/nanocrick-v5/docs/ $c/docs/; done

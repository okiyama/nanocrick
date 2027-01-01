# the places that differ from machine to machine; source it first. Set WORK, LINE, NOTES, REPO or LOCK before, where the defaults are wrong.
export PYTHONDONTWRITEBYTECODE=1
export NOTES=${NOTES:-$HOME/Projects/nanocrick-notes}            # the worktree of the notes
export J=$NOTES/out/vfinal/join
export REPO=${REPO:-$HOME/Projects/nanocrick}                    # the repository
export LINE=${LINE:-$HOME/Projects/nanocrick-line}               # the worktree on cc/line
export LOCK=${LOCK:-$HOME/Projects/machine.lock}                 # one cargo test at a time on the machine
export WORK=${WORK:-$HOME/join-work}                             # clones and outputs; not under /mnt/c on WSL, not under /tmp if it is to last
mkdir -p "$WORK"

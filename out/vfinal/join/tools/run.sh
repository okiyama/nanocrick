# The checks of one clone, one after another, at most MAX (2) Python processes whose working directory lies under $WORK at a time.
# usage: CLONE=c19 OUT=19 bash run.sh GROUP "name script args" "name script args" ...     scripts as paths from third-model/, or absolute
# writes $WORK/reports/$OUT/NAME.txt, and a line for each in $WORK/reports/$OUT/A-GROUP: name, exit code, seconds, last line.
# END=0800: nothing starts after that time. Start a second group some seconds after the first: two that look at the same moment both start.
. "$(dirname "$0")/paths.sh"; cd "$WORK/$CLONE/gym/card-year/third-model" || exit 1; O=$WORK/reports/$OUT; mkdir -p "$O"; G=$1; shift; : > "$O/A-$G"
turn(){ local n p d pp; while :; do n=0
  for p in $(pgrep -x python3); do d=$(readlink /proc/$p/cwd) || continue; case $d in "$WORK"/*) pp=$(awk '/^PPid/{print $2}' /proc/$p/status); [ "$(cat /proc/$pp/comm 2>/dev/null)" = python3 ] || n=$((n+1));; esac; done
  [ $n -lt ${MAX:-2} ] && return; sleep 4; done; }
for item in "$@"; do
  turn; [ "$(date +%H%M)" -gt "${END:-2359}" ] && { echo "not started: $item" >> "$O/A-$G"; continue; }
  set -- $item; name=$1; shift; s=$(date +%s); nice -n 15 python3 "$@" > "$O/$name.txt" 2>&1; x=$?
  echo "$name exit $x $(( $(date +%s)-s )) s: $(tail -1 "$O/$name.txt" | cut -c1-160)" >> "$O/A-$G"; done
echo "end $(date)" >> "$O/A-$G"

# as w16/run.sh, but each item waits for its turn: three Python processes of mine while a joined_misread.py runs, two after that
S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/$CL/gym/card-year/third-model; O=$S/reports/$RP; mkdir -p $O; rm -f $O/A$1; G=$1; shift
turn(){ local n top p d c pp; while :; do n=0; top=2; for p in $(pgrep -x python3); do d=$(readlink /proc/$p/cwd) || continue; case $d in $S/*) c=$(tr '\0' ' ' </proc/$p/cmdline); pp=$(awk '/PPid/{print $2}' /proc/$p/status); [ "$(cat /proc/$pp/comm 2>/dev/null)" = python3 ] || n=$((n+1)); case $c in *joined_misread.py\ ) top=3;; esac;; esac; done; [ $n -lt $top ] && return; sleep 4; done; }
for x in "$@"; do set -- $x; n=$1; shift; turn; s=$(date +%s); nice -n 15 python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-160)" >> $O/A$G; done
echo "end $(date)" >> $O/A$G

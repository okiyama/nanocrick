S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1; cd $S/${CL:-line16}/gym/card-year/third-model; O=$S/reports/${RP:-16-docs}; mkdir -p $O; rm -f $O/A$1; G=$1; shift
for x in "$@"; do set -- $x; n=$1; shift; s=$(date +%s); nice -n 15 python3 "$@" > $O/$n.txt 2>&1; echo "$n exit $? $(( $(date +%s)-s )) s: $(tail -1 $O/$n.txt | cut -c1-160)" >> $O/A$G; done
echo "end $(date)" >> $O/A$G

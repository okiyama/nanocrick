S=/tmp/claude-1000/s/932045526554/scratchpad/join; export PYTHONDONTWRITEBYTECODE=1
python3 $S/exp/a_patch.py && python3 $S/exp/b_patch.py && cd $S/wf && for f in disp lane pay tog world rest; do [ -f $f.py ] && { python3 $f.py || exit 1; }; done; true

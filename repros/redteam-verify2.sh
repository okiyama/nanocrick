#!/usr/bin/env bash
# The three breaks that need the program's own process id. Usage: redteam-verify2.sh BINARY SCRATCH PART
B=$1; W=$2/$3; rm -rf "$W"; mkdir -p "$W"; cd "$W" || exit 1
case $3 in
orphan) f=0; ok=0; for i in 1 2 3 4 5 6; do prlimit --core=1:1 "$B" run --fixture short --dir o$i --kill-seed 7 --kills 1 >/dev/null 2>&1 & p=$!
    for n in $(seq 600); do [ -e o$i/kill-7-1/reference/epochs.tsv ] && break; sleep 0.005; done; kill -9 $p; wait $p 2>/dev/null
    "$B" run --fixture short --dir o$i --kill-seed 7 --kills 1 >o.out 2>o.err; e=$?; if [ $e = 0 ]; then ok=$((ok+1)); else f=$((f+1)); echo "  try $i exit $e: $(grep -m1 failed o.err | cut -c1-170)"; fi; done
    echo "R1 parent killed, same command again: $f of 6 failed, $ok passed";;
thread) (ulimit -u 1; exec prlimit --core=1:1 "$B" run --fixture short --dir t >/dev/null 2>e.txt); echo "R23 no thread can be made: exit $?; $(head -3 e.txt | tr '\n' ' ' | cut -c1-220)";;
append) hit=0; seen=0; for i in 1 2 3 4; do "$B" generate --world slice --accounts 200 --dir a$i >/dev/null 2>&1; "$B" run --dir a$i >r.out 2>&1 & p=$!
    for n in $(seq 400); do [ -s a$i/egress.bin ] && break; sleep 0.002; done; kill -STOP $p; st=$(cut -d' ' -f3 /proc/$p/stat 2>/dev/null); [ "$st" = T ] && { seen=$((seen+1)); head -c 10 /dev/zero >> a$i/egress.bin; }; kill -CONT $p; wait $p; x=$?
    s=$(stat -c %s a$i/egress.bin); echo "  try $i: state when appended $st, exit $x, size mod 128 = $((s % 128)), digest $(sed -n 's/^digest *//p' r.out | cut -c1-12)"; done
    "$B" run --dir a1 --fresh 2>/dev/null | sed -n 's/^digest *//p' | cut -c1-12 | sed 's/^/  reference /';;
esac

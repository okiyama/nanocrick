#!/bin/bash
# shorten.sh BINARY SCRATCH: a sink shortened under a life that then dies before its next commit
B=$1; W=$2; rm -rf $W; mkdir -p $W; cd $W
$B run --fixture short --dir ref | tail -1
$B generate --fixture short --dir d >/dev/null
python3 - <<'P'
b=open('d/ingress.bin','rb').read()
P
$B life d --plan "${PLAN:-source:900:0:-@3/b16/r4/v0+0,0,0x0000000000000001}" --evidence ev.tsv --pause-at ${PAUSE:-700} 2>life.err & p=$!
for i in $(seq 200); do [ -e d/paused ] && break; sleep .05; done
sleep 1; ls -l d/egress.bin; tail -1 d/epochs.tsv | cut -c1-40
truncate -s ${TO:--10} d/egress.bin; touch d/continue; wait $p; echo "life exit $?"; tail -2 life.err; tail -1 d/epochs.tsv|cut -c1-40; ls -l d/egress.bin
rm -f d/paused d/continue
$B run --dir d >out 2>err; echo "second run exit $?"; tail -1 out; tail -1 err

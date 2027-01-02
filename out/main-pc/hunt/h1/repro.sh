#!/bin/bash
# H-1: one JSONL line with deeply nested brackets aborts nc-ingest (stack overflow, SIGABRT),
# leaves the .tmp files behind and writes no stop line.
# usage: repro.sh REPO [DEPTH]   (REPO: a clone of nanocrick with target/release/nc-ingest built:
#        cargo build --release -p nanocrick-ingress)
set -u
REPO=${1:?repo}; DEPTH=${2:-20000}
ING=$REPO/target/release/nc-ingest
D=$(mktemp -d); cd "$D"
printf 'layout: 1\nfields:\n  category_code: { from: c }\n' > map.yaml
python3 - "$DEPTH" <<'PY'
import sys
n = int(sys.argv[1])
with open("deep.jsonl", "w") as f:
    f.write('{"c":7}\n')
    f.write('{"c":8,"x":' + "[" * n + "]" * n + "}\n")
    f.write('{"c":9}\n')
PY
ls -l deep.jsonl
# RLIMIT_CORE of 1 byte: no dump is piped to the crash collector (WSL writes one of 400 MB per crash otherwise)
prlimit --core=1:1 nice -n 19 timeout 120 "$ING" transcode --mapping map.yaml --in deep.jsonl --format jsonl --out out.bin --rejects rej.jsonl
echo "exit $?"
ls -l
echo "scratch: $D"

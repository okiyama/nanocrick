#!/bin/bash
# H-2: nc-ingest transcode that fails while it publishes has already replaced --out, and leaves a .tmp.
# usage: repro.sh REPO   (cargo build --release -p nanocrick-ingress)
set -u
REPO=${1:?repo}; ING=$REPO/target/release/nc-ingest
D=$(mktemp -d); cd "$D"
printf 'layout: 1\nfields:\n  category_code: { from: c }\n' > map.yaml
printf 'layout: 1\ncoat_check: true\nfields:\n  category_code: { from: c }\n' > mapc.yaml
printf '{"c":7}\n{"c":"x"}\n{"c":9}\n' > small.jsonl
run() { nice -n 19 timeout 60 "$ING" "$@"; echo "exit $?"; }
echo "== T1: --slab names an existing directory; out.bin exists and holds OLD"
mkdir -p t1/sdir; printf OLD > t1/out.bin
run transcode --mapping mapc.yaml --in small.jsonl --format jsonl --out t1/out.bin --rejects t1/rej.jsonl --slab t1/sdir
ls -la t1; echo "out.bin starts with: $(head -c 3 t1/out.bin | od -An -c | tr -s ' ')"
echo "== T2: --out and --rejects name one file"
mkdir t2; printf OLD > t2/x
run transcode --mapping map.yaml --in small.jsonl --format jsonl --out t2/x --rejects t2/x
ls -la t2
echo "== T3: --out and --slab name one file"
mkdir t3
run transcode --mapping mapc.yaml --in small.jsonl --format jsonl --out t3/x --rejects t3/r --slab t3/x
ls -la t3
echo "== T4: --slab and --rejects name one file"
mkdir t4
run transcode --mapping mapc.yaml --in small.jsonl --format jsonl --out t4/o.bin --rejects t4/s --slab t4/s
ls -la t4
echo "scratch: $D"

#!/bin/bash
# H-8: one flipped bit in the footer of a Parquet file (the row group's row count, 100 -> 101)
# makes nc-ingest transcode panic (index out of bounds), exit 70 NC-E-INVARIANT.
# usage: repro.sh REPO ROWS100_PARQUET   (the file that h8/hunt_pq.rs writes; cargo build --release -p nanocrick-ingress)
set -u
REPO=${1:?repo}; SRC=${2:?rows100.parquet}; ING=$REPO/target/release/nc-ingest
D=$(mktemp -d); cp "$SRC" "$D/ok.parquet"; cd "$D"
printf 'layout: 1\nfields:\n  primary_value: { from: k, as: i64 }\n' > m.yaml
python3 - <<'PY'
b = bytearray(open("ok.parquet", "rb").read())
foot = len(b) - 8 - int.from_bytes(b[-8:-4], "little")
at = max(i for i in range(foot, len(b) - 8) if b[i:i + 2] == b"\xc8\x01")   # the row group's num_rows, zigzag(100)
b[at] ^= 0x02                                                               # C8 -> CA: zigzag(101)
open("flip.parquet", "wb").write(b)
print(f"bit 1 of byte {at} flipped (footer byte {at - foot}); file of {len(b)} bytes")
PY
for f in ok flip; do
  echo "== $f.parquet"
  prlimit --core=1:1 nice -n 19 timeout 60 "$ING" transcode --mapping m.yaml --in $f.parquet --format parquet --out $f.bin --rejects $f.rej 2>&1 | cut -c1-230
  echo "exit ${PIPESTATUS[0]}"
done
ls -l
echo "scratch: $D"

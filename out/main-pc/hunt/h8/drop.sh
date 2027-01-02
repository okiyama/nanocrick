#!/bin/bash
# H-8, the silent form: one flipped bit in the footer of rows100.parquet (the row group's row count, 100 to 96:
# bit 3 of footer byte 231) and `nc-ingest transcode` exits 0 with NC-OK and 96 records; four rows are gone unreported.
# usage: drop.sh REPO ROWS100_PARQUET     (the file is written by hunt_pq.rs, see repro.sh)
set -u
REPO=${1:?repo}; SRC=${2:?rows100.parquet}; ING=$REPO/target/release/nc-ingest
D=$(mktemp -d); cp "$SRC" "$D/ok.parquet"; cd "$D"
printf 'layout: 1\nfields:\n  primary_value: { from: k, as: i64 }\n' > m.yaml
python3 - <<'PY'
b = bytearray(open("ok.parquet", "rb").read())
foot = len(b) - 8 - int.from_bytes(b[-8:-4], "little")
assert bytes(b[foot + 231:foot + 233]) == b"\xc8\x01", "not the file of hunt_pq.rs"
b[foot + 231] ^= 0x08
open("bit3.parquet", "wb").write(b)
PY
for f in ok bit3; do
  nice -n 19 timeout 60 "$ING" transcode --mapping m.yaml --in $f.parquet --format parquet --out $f.bin --rejects $f.rej 2>&1 | tail -1 | cut -c1-120
  echo "$f: exit ${PIPESTATUS[0]}, $(( $(stat -c %s $f.bin) / 128 )) records of 128 bytes, rejects file $(stat -c %s $f.rej) bytes"
done
cmp <(head -c $((96 * 128)) ok.bin) <(head -c $((96 * 128)) bit3.bin) && echo "the first 96 records are those of the undamaged file"
cd /; rm -rf "$D"

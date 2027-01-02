#!/bin/bash
# H-8, second part: a file with one required int64 column and 100 rows; the row group's row count in the
# footer is changed to 99, 101 and 120. usage: k.sh REPO K100_PARQUET
set -u
REPO=${1:?repo}; SRC=${2:?k100.parquet}; ING=$REPO/target/release/nc-ingest
D=$(mktemp -d); cp "$SRC" "$D/ok.parquet"; cd "$D"
printf 'layout: 1\nfields:\n  primary_value: { from: k, as: i64 }\n' > m.yaml
python3 - <<'PY'
b = open("ok.parquet", "rb").read()
foot = len(b) - 8 - int.from_bytes(b[-8:-4], "little")
places = [i for i in range(foot, len(b) - 8) if b[i:i + 2] == b"\xc8\x01"]
print("places of zigzag(100) in the footer:", [p - foot for p in places])
for n in (99, 101, 120):
    z = bytes([((2 * n) & 0x7F) | 0x80, (2 * n) >> 7])
    for j, p in enumerate(places):
        d = bytearray(b); d[p:p + 2] = z
        open(f"n{n}p{j}.parquet", "wb").write(d)
PY
for f in ok n*p*; do f=${f%.parquet}
  out=$(prlimit --core=1:1 nice -n 19 timeout 60 "$ING" transcode --mapping m.yaml --in $f.parquet --format parquet --out $f.bin --rejects $f.rej 2>&1); rc=$?
  echo "$f: exit $rc | $(echo "$out" | grep -v '^$' | tail -1 | cut -c1-140) | $(echo "$out" | grep -m1 -E 'panicked|NC-E' | cut -c1-120) | rejects: $(cut -c1-90 $f.rej 2>/dev/null | sort | uniq -c | head -2 | tr '\n' ' ')"
done
echo "scratch: $D"

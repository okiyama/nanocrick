#!/bin/bash
# End to end over the full sets, release binary. $1 = binary, $2 = new scratch directory, $3 = log directory
B=$1; W=$2; L=$3; mkdir -p "$L"; [ -e "$W" ] && { echo "$W exists"; exit 1; }; mkdir -p "$W"; cd "$W" || exit 1
say() { echo; echo "\$ card-year $*"; timeout 1500 "$B" "$@" > out 2> err; c=$?; tail -n "${T:-14}" out; tail -n 4 err; echo "exit $c"; }
{
for set in fees expiry limits; do
  say generate --world $set --dir $set
  T=4 say check-stream $set
  cp -r $set $set-stream
  T=30 say run --dir $set
  T=4 say compare $set --epochs all
  T=5 say check $set
done
"$B" check limits | grep -o '^V[0-9L]*\|violation[^ ]* V[0-9]*' | sort | uniq -c
# The offered barriers: those before the first record of kind 6.
python3 -I - > offered <<'P'
b=open('limits-stream/ingress.bin','rb').read(); ids=[]
for i in range(0,len(b),128):
    r=b[i:i+128]
    if r[22]==0xFF: ids.append((int.from_bytes(r[0:8],'little'),int.from_bytes(r[8:16],'little')//86400_000000000))
    if r[22]==1 and int.from_bytes(r[20:22],'little')==6: break
start=ids[0][1]
july=[i for i,d in ids if 21184+182<=d<21184+213]
print(ids[0][0], july[0] if july else ids[len(ids)//2][0], ids[-1][0])
P
echo "offered barriers tried: $(cat offered)"
n=0
for e in $(cat offered); do
  cp -r limits-stream c$e
  T=6 say run --dir c$e --apply-rules 4 --stop-at-epoch $e
  T=1 say run --dir c$e
  T=2 say compare c$e --epochs all
  cmp c$e/export.bin limits/export.bin && cmp c$e/egress.bin limits/egress.bin && cmp c$e/dlq.bin limits/dlq.bin && echo "c$e: files equal to the throughout run"
done
last=$(awk '{print $3}' offered)
cp -r limits-stream after
say run --dir after --apply-rules 4 --stop-at-epoch $((last+1))
T=3 say run --kill-seed 3 --dir limits
T=3 say run --kill-seed 4 --world limits --rules-version 5 --dir killed
} > "$L/e2e.log" 2>&1
rm -rf "$W"
W=$2.readme; mkdir -p "$W"; cd "$W" || exit 1
{ "$B" run --world limits --dir demo-limits; echo; "$B" generate --world limits --dir demo-change; echo; "$B" run --dir demo-change --apply-rules 4 --stop-at-epoch 200; echo; "$B" run --dir demo-change; } > "$L/readme.log" 2>&1
rm -rf "$W"

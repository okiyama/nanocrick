#!/bin/bash
# A full disk under nc-rust: sinks and savepoint on a tmpfs of SIZE kB in a private mount namespace.
# For each size: run (exit 0 or a named error is right), then grow the file system and run again:
# the second run must exit 0 and leave egress, dead letters and export equal to the reference.
# usage: full.sh REPO WORKDIR FROM_KB TO_KB STEP_KB [PARTITION]
set -u
REPO=$1; W=$2; FROM=$3; TO=$4; STEP=$5; PART=${6:-3}
NC=$REPO/target/release/nc-rust; GEN=$REPO/target/release/nc-datagen
mkdir -p "$W/mnt"; cd "$W"
[ -f g1.bin ] || "$GEN" emit g1 --out g1.bin
ARGS="--profile account --layout fraud_auth --slots 3000 --operators fraud.spend,fraud.velocity,fraud.geo"
if [ ! -f ref.sum ]; then
  mkdir -p ref; "$NC" run --in g1.bin --out ref/o.bin --dlq ref/d.bin --savepoint ref/sp $ARGS --partition 3 2>/dev/null
  "$NC" savepoint export ref/sp --out ref/x.bin 2>/dev/null
  (cd ref; sha256sum o.bin d.bin x.bin) > ref.sum
fi
export NC ARGS PART W
for ((kb=FROM; kb<=TO; kb+=STEP)); do
  KB=$kb unshare -rm sh -c '
    mount -t tmpfs -o size=${KB}k none mnt || exit 99
    cd mnt
    timeout 60 $NC run --in ../g1.bin --out o.bin --dlq d.bin --savepoint sp $ARGS --partition $PART > ../err1.txt 2>&1; rc1=$?
    code1=$(grep -o "\"code\":\"[A-Z-]*\"" ../err1.txt | head -1)
    files=$(ls | tr "\n" " ")
    va=$($NC savepoint verify sp.a 2>/dev/null | head -1); vb=$($NC savepoint verify sp.b 2>/dev/null | head -1)
    mount -o remount,size=8m none . 2>/dev/null || mount -o remount,size=8m mnt
    timeout 60 $NC run --in ../g1.bin --out o.bin --dlq d.bin --savepoint sp $ARGS --partition 3 > ../err2.txt 2>&1; rc2=$?
    $NC savepoint export sp --out x.bin > /dev/null 2>&1
    sha256sum o.bin d.bin x.bin > ../got.sum 2>/dev/null
    same=DIFFERENT; cmp -s ../got.sum ../ref.sum && same=equal
    msg=""; [ $rc1 -ne 0 ] && msg=$(head -1 ../err1.txt | cut -c1-110)
    msg2=""; [ $rc2 -ne 0 ] && msg2=$(head -1 ../err2.txt | cut -c1-140)
    echo "size ${KB}k: first exit $rc1 $code1 [$files] a=$va b=$vb | second exit $rc2, outputs $same | $msg | $msg2"
  '
done

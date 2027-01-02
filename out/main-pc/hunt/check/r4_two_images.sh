#!/bin/bash
# r4: sp.b and images/epoch-8.img both hold epoch 8 and differ in a cut statement; check reads both, compares the judged image with
# sp.b alone and passes. With sp.b removed the same directory fails V18. Run through slot.sh.  Usage: CY=REPO/target/release/card-year r4_two_images.sh EMPTY-DIR
CY=${CY:?set CY to the card-year binary, e.g. REPO/target/release/card-year}
cd "$1" || exit 9
$CY run --fixture short --dir d --keep-images all > run.out 2> run.err; echo "run exit $?"
python3 - <<'PY'
import hashlib, struct, zlib
p = 'd/images/epoch-8.img'; b = bytearray(open(p, 'rb').read())
n = struct.unpack_from('<Q', b, 24)[0] * 64
at = 4096 + 64 * 49 + 8                       # statement(0, 0).purchases, a statement cut before epoch 8
assert b[4096 + 64 * 49 + 40] == 1
struct.pack_into('<q', b, at, struct.unpack_from('<q', b, at)[0] + 1)
leaves = b''.join(hashlib.sha256(b'\x00' + bytes(b[4096 + o:4096 + min(o + 65536, n)])).digest() for o in range(0, n, 65536))
t = 4096 + (n + 4095) // 4096 * 4096
b[t:t + len(leaves)] = leaves
b[64:96] = hashlib.sha256(b'\x01' + leaves).digest()
struct.pack_into('<I', b, 124, zlib.crc32(bytes(b[:124])))
open(p, 'wb').write(b)
PY
cmp d/sp.b d/images/epoch-8.img; cmp d/sp.a d/images/epoch-8.img | head -1
$CY check d > c1.out 2> c1.err; echo "check with sp.b and a different images/epoch-8.img: exit $?"; grep -E '^(evaluated|violations|judged)' c1.out; cat c1.err
mv d/sp.b sp.b.away
$CY check d > c2.out 2> c2.err; echo "the same without sp.b: exit $?"; grep -E '^(violations|judged)' c2.out; cat c2.err

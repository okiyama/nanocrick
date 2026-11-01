"""Fake GPU worker for the NC-GYM-QUGB-029 streaming test: speaks the QGB1 protocol of
src/gpu.rs, writes every matrix it receives to the file named by argv[1], and answers
status 0 (near-isotropic reflector) so that the harness falls back to the CPU."""
import sys

out_path = sys.argv[1]
inp, out = sys.stdin.buffer, sys.stdout.buffer
out.write(b"QGB1 ready\n")
out.flush()


def read_exact(k):
    buf = bytearray()
    while len(buf) < k:
        chunk = inp.read(k - len(buf))
        if not chunk:
            raise SystemExit(1)
        buf += chunk
    return bytes(buf)


while True:
    head = inp.read(12)
    if len(head) < 12:
        break
    assert head[:4] == b"QGB1", head
    n = int.from_bytes(head[4:12], "little")
    data = read_exact(n * n * 16)
    with open(out_path, "wb") as f:
        f.write(data)
    out.write(b"\x00")
    out.flush()

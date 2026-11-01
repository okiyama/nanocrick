"""Fake GPU worker for the NC-GYM-QUGB-029/-030 tests: speaks the QGB1 protocol of src/gpu.rs,
writes the k-th matrix it receives to `<argv[1]>.<k>` (or discards it when argv[1] is "-"), and answers status 0 (near-isotropic
reflector) every time, so that the harness retries in its other site orders and then falls back."""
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


request = 0
while True:
    head = inp.read(12)
    if len(head) < 12:
        break
    assert head[:4] == b"QGB1", head
    n = int.from_bytes(head[4:12], "little")
    if out_path == "-":
        left = n * n * 16
        while left:
            chunk = inp.read(min(left, 64 << 20))
            if not chunk:
                raise SystemExit(1)
            left -= len(chunk)
    else:
        data = read_exact(n * n * 16)
        with open(f"{out_path}.{request}", "wb") as f:
            f.write(data)
    request += 1
    out.write(b"\x00")
    out.flush()

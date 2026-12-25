"""F1: one approval posted in two cycles (version 5). STMT-018 against the letter of STMT-027."""
import struct
from model import *
p = Params(days=60)
c = Card(p); T0 = p.start_day * DAY_NS; H = 3600 * NS; q = [0]
def send(cat, hour, dom_id, val, payload=b""):
    q[0] += 1
    c.push(envelope(q[0], T0 + int(hour * H), dom_id, cat, 0xFC if cat == 0 else 1, val, payload,
                    layout=0 if cat == 0 else 0xA0))
ap = c.approval(0, 0); body = struct.pack("<IIIHH", 1, ap, 77, 5411, 1)
send(1, -1, 1, 50_000, bytes([1]))
send(0, 0, 0, 0)
send(2, 9, 1, 30_000, body); send(3, 9, ap, 30_000, body); send(4, 15, ap, 12_000, body + bytes([0, 1]))
send(0, 24, 0, 0)
send(4, 84, ap, 18_000, body + bytes([1, 0]))
for d in range(4, 33):
    send(0, 24 * d, 0, 0)
for k in (0, 1):
    z = c.stmt(0, k)
    print("statement", k, "purchases", c.g(z, 8, 8), "new_balance", c.g(z, 16, 8))
print("APPROVAL.posted", c.g(ap, 56, 4), "- the only approval posted after statement 0, so the letter of STMT-027 gives", c.g(ap, 56, 4))

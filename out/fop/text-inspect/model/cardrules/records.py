"""Record codec, rules-design 3.1 and 3.2."""
import struct, zlib
DAY_NS = 86_400_000_000_000
TICK, EOS, CHECKPOINT = 0xFC, 0xFE, 0xFF
OPEN, DECIDE, RECORD, CLEARING, PAYMENT, LIMIT_SET = 1, 2, 3, 4, 5, 6
_H = struct.Struct('<QQIHBBqQIBBH')            # bytes 0..48

def pack(seq, ts, dom, cat, status, layout, prim, payload=b'', sec=0, flags=1, dlq_op=0, dlq_reason=0, scratch=b''):
    b = bytearray(_H.pack(seq, ts, dom, cat, status, layout, prim, sec, 0, flags, dlq_op, dlq_reason)
                  + scratch.ljust(16, b'\0') + payload.ljust(64, b'\0'))
    if flags & 1: seal(b)
    return bytes(b)

def crc(b):
    c = bytearray(b); c[40:44] = b'\0\0\0\0'
    return zlib.crc32(bytes(c))

def seal(b): b[40:44] = struct.pack('<I', crc(b))

def tick(ts, seq=0): return pack(seq, ts, 0, 0, TICK, 0, 0)
def checkpoint(ts, epoch): return pack(epoch, ts, 0, 0, CHECKPOINT, 0, 0)
def eos(ts=0): return pack(0, ts, 0, 0, EOS, 0, 0)
def account_open(p, a, ts, limit, cycle_day, seq=0):
    return pack(seq, ts, p.auth(a), OPEN, 1, 0xA0, limit, bytes([cycle_day]))
def _msg(p, a, n, issuer, merchant, mcc, answer=0):
    return struct.pack('<IIIHHI', p.auth(a), p.approval(a, n), merchant, mcc, issuer if issuer is not None else 1 + a % p.I, answer)
def auth_decide(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0, answer=0):
    return pack(seq, ts, p.auth(a), DECIDE, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc, answer))
def auth_record(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0, answer=0):
    return pack(seq, ts, p.approval(a, n), RECORD, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc, answer))
def clearing(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0):
    return pack(seq, ts, p.approval(a, n), CLEARING, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc))
def payment(p, a, number, ts, amount, seq=0):
    return pack(seq, ts, p.ledger(a), PAYMENT, 1, 0xA0, amount, struct.pack('<IH', p.auth(a), number))

def limit_set(p, a, ts, value, seq=0): return pack(seq, ts, p.auth(a), 6, 1, 0xA0, value)
def advice(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0):
    return pack(seq, ts, p.approval(a, n), 7, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc))

def present(p, rec, mode, ev, val=None):
    """The authorization leg `rec` with a presentation; val: None gives the correct value where bit 0 of ev is set."""
    from . import front
    b = bytearray(rec); b[84] = mode; b[85] = ev; b[88:96] = bytes(8)
    if ev & 1: b[88:96] = front.value(b) if val is None else val
    seal(b); return bytes(b)

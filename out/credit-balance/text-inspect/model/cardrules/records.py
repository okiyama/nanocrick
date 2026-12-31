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
def _msg(p, a, n, issuer, merchant, mcc):
    return struct.pack('<IIIHH', p.auth(a), p.approval(a, n), merchant, mcc, issuer if issuer is not None else 1 + a % p.I)
def auth_decide(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0):
    return pack(seq, ts, p.auth(a), DECIDE, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc))
def auth_record(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0):
    return pack(seq, ts, p.approval(a, n), RECORD, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc))
def clearing(p, a, n, ts, amount, issuer=None, merchant=0, mcc=0, seq=0):
    return pack(seq, ts, p.approval(a, n), CLEARING, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc))
def payment(p, a, number, ts, amount, seq=0):
    return pack(seq, ts, p.ledger(a), PAYMENT, 1, 0xA0, amount, struct.pack('<IH', p.auth(a), number))

def limit_set(p, a, ts, value, seq=0): return pack(seq, ts, p.auth(a), 6, 1, 0xA0, value)

def part(p, a, n, ts, amount, k=0, more=0, issuer=None, merchant=0, mcc=0, seq=0, tail=b''):
    return pack(seq, ts, p.approval(a, n), CLEARING, 1, 0xA0, amount, _msg(p, a, n, issuer, merchant, mcc) + bytes([k, more]) + tail)
def reversal(p, a, n, ts, total, issuer=None, merchant=0, mcc=0, seq=0, cat=8, tail=b''):
    return pack(seq, ts, p.approval(a, n), cat, 1, 0xA0, total, _msg(p, a, n, issuer, merchant, mcc) + tail)

def refund(p, a, k, ts, amount, approval=0, account_slot=None, slot=None, merchant=0, mcc=0, issuer=None, seq=0, cat=11, tail=b''):
    """approval: a slot id, 0 for none."""
    return pack(seq, ts, p.refund(a, k) if slot is None else slot, cat, 1, 0xA0, amount,
                struct.pack('<IIIHH', p.auth(a) if account_slot is None else account_slot, approval, merchant, mcc, issuer if issuer is not None else 1 + a % p.I) + tail)

def ask(p, a, ts, x=1, slot=None, account_slot=None, cat=14, tail=b''):
    return pack(0, ts, p.payout(a, 0) if slot is None else slot, cat, 1, 0xA0, x, struct.pack('<I', p.auth(a) if account_slot is None else account_slot) + tail)
def take(p, a, k, ts, x, reason=2, slot=None, account_slot=None, cat=15, tail=b''):
    return pack(0, ts, p.refund(a, k) if slot is None else slot, cat, 1, 0xA0, x, struct.pack('<IB', p.auth(a) if account_slot is None else account_slot, reason) + tail)

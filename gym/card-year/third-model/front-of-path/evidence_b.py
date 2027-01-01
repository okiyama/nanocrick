"""The evidence value of rules version 10 with a SHA-256 written out by hand, from FIPS 180-4 as RFC 6234 gives it, and HMAC
from RFC 2104. No import: the round constants are worked out from the primes with whole numbers.

value(record) reads the record byte by byte and never builds the message with a format string, as evidence_a.py does."""
M = 0xFFFFFFFF
KEY = bytes.fromhex('6e616e6f637269636b2063617264207965617220' '65766964656e6365206b6579')


def root(n, k):
    """The first 32 bits of the fraction of the k-th root of n, in whole numbers."""
    v, lo, hi = n << 32 * k, 0, 1 << 40
    while lo < hi:
        mid = (lo + hi + 1) // 2
        lo, hi = (mid, hi) if mid**k <= v else (lo, mid - 1)
    return lo & M


PRIMES = [n for n in range(2, 312) if all(n % d for d in range(2, n))]
K = [root(p, 3) for p in PRIMES]
START = [root(p, 2) for p in PRIMES[:8]]
blocks = 0                                                  # compressions done, for the cost that the design states


def turn(x, n):
    return (x >> n | x << 32 - n) & M


def compress(state, block):
    global blocks
    blocks += 1
    w = [int.from_bytes(block[i:i + 4], 'big') for i in range(0, 64, 4)]
    for i in range(16, 64):
        x, y = w[i - 15], w[i - 2]
        w.append(w[i - 16] + (turn(x, 7) ^ turn(x, 18) ^ x >> 3) + w[i - 7] + (turn(y, 17) ^ turn(y, 19) ^ y >> 10) & M)
    a, b, c, d, e, f, g, h = state
    for k, x in zip(K, w):
        t = h + (turn(e, 6) ^ turn(e, 11) ^ turn(e, 25)) + (e & f ^ ~e & g) + k + x
        s = (turn(a, 2) ^ turn(a, 13) ^ turn(a, 22)) + (a & b ^ a & c ^ b & c)
        a, b, c, d, e, f, g, h = t + s & M, a, b, c, d + t & M, e, f, g
    return [x + y & M for x, y in zip(state, (a, b, c, d, e, f, g, h))]


def sha256(data, state=START, before=0):
    """The digest of data; `state` and `before` go on after `before` bytes that are hashed already."""
    data = bytes(data) + b'\x80' + bytes((55 - len(data) - before) % 64) + (8 * (len(data) + before)).to_bytes(8, 'big')
    for i in range(0, len(data), 64):
        state = compress(state, data[i:i + 64])
    return b''.join(x.to_bytes(4, 'big') for x in state)


def keyed(key):
    """The two states after the first block of the inner and the outer hash: what a run keeps of its key."""
    key = (sha256(key) if len(key) > 64 else key).ljust(64, b'\0')
    return compress(START, bytes(b ^ 0x36 for b in key)), compress(START, bytes(b ^ 0x5C for b in key))


def hmac256(msg, states):
    inner, outer = states
    return sha256(sha256(msg, inner, 64), outer, 64)


STATES = keyed(KEY)


def value(rec):
    msg = bytearray(40)
    msg[0:6] = b'ONLINE' if rec[84] == 6 else b'CARD\0\0'
    msg[8:12] = rec[84:88]                                  # entry mode, evidence byte, the two bytes kept for a counter
    msg[12:24] = rec[64:76]                                 # account_slot, approval_slot, merchant
    msg[24:40] = rec[24:40]                                 # primary_value, secondary_value
    if any(rec[97:100]):                                    # kind and first, which version 13 gives a meaning
        msg += rec[97:100]
    return hmac256(msg, STATES)[:8]

"""Version 10, from front-of-path-design.md 2 to 5 and FRONT-005 to -043 alone (read before any of the author's Python)."""
import hmac, hashlib, struct
KEY = bytes.fromhex('6e616e6f637269636b206361726420796561722065766964656e6365206b6579')
def message(b):
    label = b'ONLINE\0\0' if b[84] == 6 else b'CARD\0\0\0\0'
    return label + b[84:88] + b[64:76] + b[24:40]
def value(b): return hmac.new(KEY, message(b), hashlib.sha256).digest()[:8]
def malformed(b):
    m, e = b[84], b[85]
    if m not in (1, 2, 3, 4, 5, 6) or e & ~7 or (e >> 1) == 3: return True
    if b[86] or b[87] or any(b[96:128]): return True
    return not e & 1 and any(b[88:96])
def result(b, wrong=()):
    """1 proven, 2 claimed, 3 refused (design 3, the table read row by row)."""
    m, c, p = b[84], b[85] >> 1, b[85] & 1
    ok = p and b[88:96] == value(b)
    row = {1: 'chip', 2: 'chip', 3: 'claim', 4: 'claim', 5: 'claim', 6: 'online'}[m]
    if row == 'chip' and c == 0: return 1 if ok else 3
    if row == 'claim' and c == 0 and not p: return 2
    if row == 'online' and c == 2: return 1 if ok else 3
    if row == 'online' and c in (0, 1) and not p: return 2
    return 3

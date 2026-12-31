"""Version 12, from tokens-design.md 2 to 5 and TOKEN-005 to -059 alone (written before any of the author's Python was opened)."""
import struct
TOP = 99_999_999
def check_digit(v15):
    """k such that the sum over 16 digits is a multiple of ten: digit 16 plain, 15 doubled, 14 plain, ... (TOKEN-006)."""
    t, dbl = 0, True
    while v15:
        v15, d = divmod(v15, 10)
        if dbl: d *= 2; d = d // 10 + d % 10
        t += d; dbl = not dbl
    return -t % 10
def number(c, a, I):
    body = int('9%d%05d%08d' % (c, 1 + a % I, a // I))
    return body * 10 + check_digit(body)
def class_of(v, a, I):
    """0 for none, 1 to 3, or None when it is no number of account a."""
    if v == 0: return 0
    for c in (1, 2, 3):
        if v == number(c, a, I): return c
    return None
def bad_credential(b, a, I):
    act, kind, month, z, merchant = struct.unpack_from('<BBBBI', b, 64); prim, sec = struct.unpack_from('<qQ', b, 24)
    c = class_of(sec, a, I)
    if not c: return True
    if z or any(b[72:128]) or act not in (1, 2): return True
    if act == 2: return bool(kind or month or merchant) or prim != TOP
    if kind not in ((4, 5, 6, 7) if c == 3 else (1, 2, 3)) or month > 127 or merchant > 1_048_575: return True
    if merchant and kind not in (2, 6, 7): return True
    return not 1 <= prim <= TOP or (c != 3 and prim != TOP)
kind = lambda w: w & 7
state = lambda w: w >> 3 & 3
month = lambda w: w >> 5 & 127
merchant = lambda w: w >> 12
def good(w, c, mode, shop):
    if state(w) != 1: return False
    if c == 3: return mode in (4, 5, 6)
    k = kind(w)
    return (k == 1 and mode == 2) or (k == 2 and mode == 5 and merchant(w) == shop) or (k == 3 and mode == 6)
FIELD = {1: 'token_1', 2: 'token_2', 3: 'card_word'}

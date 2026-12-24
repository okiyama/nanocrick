"""Request numbers at the top of a u16 (WIRE-117), openings on borders, one TICK over the whole range."""
import random, struct, sys
import fuzz as f, oracle as o
i = 6; text = f.manifest(f.SHAPES[i], i); p = o.read_params(f.edited(text, b'').encode()); H = f.HOUR
def tri(a, n): return struct.pack('<IIIHH', p.auth(a), p.approval(a, n), 1, 2, p.issuer_of(a))
def req(a, n, x, t): return [f.rec(1, 1, t, p.auth(a), 2, 0xA0, x, tri(a, n)), f.rec(1, 1, t, p.approval(a, n), 3, 0xA0, x, tri(a, n))]
def clr(a, n, x, t): return [f.rec(1, 1, t, p.approval(a, n), 4, 0xA0, x, tri(a, n))]
T = p.START_NS; e = [0]
def tick(t): return [f.rec(0xFC, 1, t)]
def cp(t): e[0] += 1; return [f.rec(0xFF, e[0], t)]
out = [f.rec(1, 1, p.OPEN_NS, p.auth(0), 1, 0xA0, 99_999_999, b'\x05'), f.rec(1, 1, p.END_NS-1, p.auth(1), 1, 0xA0, 1, b'\x06')] + tick(T) + cp(T)
out += req(0, 65_529, 100, T+1) + cp(T) + tick(T+H) + cp(T)
out += req(0, 65_534, 200, T+H) + req(0, 65_531, 300, T+H) + req(0, 65_530, 99_999_499, T+H) + req(0, 65_533, 1, T+H) + req(0, 65_534, 5, T+H) + cp(T) + clr(0, 65_534, 201, T+H) + clr(0, 0, 7, T+H) + cp(T) + tick(T+2*H) + cp(T)
out += req(0, 65_534, 200, T+3*H) + req(0, 0, 9, T+3*H) + clr(0, 65_533, 1, T+H) + req(1, 65_534, 1, T+H) + req(1, 0, 1, T+H)
out += [f.rec(1, 1, T, p.ledger(1), 5, 0xA0, 5, struct.pack('<IH', p.auth(1), 65_534))] + cp(T) + tick(p.END_NS) + cp(T) + tick(p.END_NS+1) + tick(p.END_NS) + req(1, 1, 1, T) + clr(1, 65_534, 1, T) + cp(T)
out += [f.rec(0xFE, 0, 0)]
sys.exit(0 if f.compare_dir('edge-u16', text, b''.join(out), sys.stdout) else 1)

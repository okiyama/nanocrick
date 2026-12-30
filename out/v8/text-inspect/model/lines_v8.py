"""The value tables that stand inside requirement lines INTEREST-043 and -055, read from the line and worked with my model; no script of the author reads them."""
import re, sys
sys.dont_write_bytecode = True
from cardrules.model import interest, minimum_due
t = open('/home/julian/Projects/nanocrick-v8-text/docs/intent/gym/card-year/rules/interest-specs.md').read()
n = lambda s: int(s.replace(',', '').replace('−', '-')); N = r'[−]?\d{1,3}(?:,\d{3})*'
for i, f in (('043', interest), ('055', lambda b, fee, i: minimum_due(b, fee, i))):
    l = next(x for x in t.split('\n') if f'INTEREST-{i}**' in x)
    a, b = l.split(' the card year shall ', 1); ins = [tuple(map(n, re.findall(N, x))) for x in re.findall(rf'\(({N}(?:, {N})+)\)', a)]
    outs = [n(x) for x in re.findall(N, b.split('respectively')[0].replace('`u32`', '').replace('at byte 44', ''))][-len(ins):]
    print(i, len(ins), len(outs), [(x, f(*x), y) for x, y in zip(ins, outs) if f(*x) != y] or 'all right')

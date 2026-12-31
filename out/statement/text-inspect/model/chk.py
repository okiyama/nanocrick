import sys, re, random; sys.dont_write_bytecode = True; sys.path.insert(0, '.')
import inspect, textwrap
from cardrules import v22
import stated_v22 as S
src = textwrap.dedent(inspect.getsource(v22.Model22.judge if hasattr(v22, 'Model22') else S.Model.judge)); a = 'hold = min(f, need, '; assert src.count(a) == 1
ns = dict(vars(v22)); exec(src.replace(a, 'hold = min(need, '), ns)
C = v22.Model22 if hasattr(v22, 'Model22') else S.Model; old = C.judge
C.judge = ns['judge']; k, n, bad = S.main(S.FILE, True); C.judge = old
print('no cap by the fee charged: examples that differ', sorted({b[0] for b in bad}, key=lambda x: int(x[1:])))
# the checker itself: raise one stated table number in 40 random places
t = open(S.FILE).read(); rnd = random.Random(7); got = miss = 0; where = []
rows = [m for m in re.finditer(r'^\| [SP]\d+[^\n]*$', t, re.M)]
for _ in range(40):
    r = rnd.choice(rows); cells = [m for m in re.finditer(r'(?<=\| )(\d[\d,]*)(?= \|)', r[0])]
    if not cells: continue
    c = rnd.choice(cells); i = r.start() + c.start(); v = str(int(c[1].replace(',', '')) + 1); u = t[:i] + v + t[i + len(c[1]):]
    open('/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/planted.md', 'w').write(u)
    b = S.main('/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/planted.md', True)[2]
    got += bool(b); miss += not b
    if not b: where.append(r[0][:90])
print('changed values', got + miss, 'noticed', got, 'not noticed', miss, where)

"""cmp_author.py KIND N FIRST: my model against disputes_a and disputes_b on the author's streams (make, story, regular)."""
import sys, os
sys.dont_write_bytecode = True
AD = '/tmp/claude-1000/s/932045526554/scratchpad/v11insp.yqps/author/gym/card-year/third-model/disputes'
sys.path.insert(0, AD)
import disputes_check as dc, disputes_streams as ds
from cardrules import Model, Params
def mine(d):
    k = {x: y for x, y in d.items() if x != 'R'}; return Model(d['R'], Params(**k))
def run(d, recs):
    """First place where the three tables or outputs differ."""
    ms = [mine(d), dc.new_a(d), dc.new_b(d)]
    for i, r in enumerate(recs):
        for m in ms[1:]: m.push(r)
        ms[0].apply(r)
        if r[22] != 1 or i == len(recs) - 1:
            t = [bytes(ms[0].table), dc.table(ms[1]), dc.table(ms[2])]
            if t[0] != t[1] or t[1] != t[2]:
                j = next(j for j in range(len(t[0])) if len({x[j] for x in t}) > 1) // 64
                return i, 'slot', j, ms[0].kind(j), [x[j * 64:j * 64 + 64].hex() for x in t], ms[0]
    if not ([bytes(x) for x in ms[0].egress] == [bytes(x) for x in ms[1].egress] and [bytes(x) for x in ms[0].dead] == [bytes(x) for x in ms[1].dlq]): return -1, 'outputs', 0, '', [], ms[0]
    return None
if __name__ == '__main__':
    f = {'make': ds.make, 'story': ds.story, 'regular': ds.regular}[sys.argv[1]]; bad = 0; n = 0
    for s in range(int(sys.argv[3]), int(sys.argv[3]) + int(sys.argv[2])):
        d, recs = f(s); r = run(d, recs); n += 1
        if r: bad += 1; print(sys.argv[1], s, r[:4]) if bad < 8 else 0; [print('  ', x) for x in r[4]] if bad < 4 else 0
    print(sys.argv[1], n, 'streams', bad, 'differ')

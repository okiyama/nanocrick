"""The wrong programs of design section 11 that move money, planted in my model: which example shows each, and how much money each moves on my own streams.
silent.py [streams]"""
import sys; sys.dont_write_bytecode = True
import stated_v22b as T, gen
from cardrules import v22b, resume as right_resume
from cardrules import Params, Model
BESIDE = {'records beside': [(0, 8)], 'counted beside': [(24, 32)], 'sums beside': [(32, 48)], 'late sum beside': [(40, 48)]}
def resume(m):
    k = right_resume(m); w = BESIDE.get(next(iter(v22b.MUT), ''), [])
    for i in range(k.p.slot_count, k.p.slots(22)):
        for lo, hi in w: k.table[i * 64 + lo:i * 64 + hi] = bytes(hi - lo)
    return k
T.resume = resume; F = '/tmp/claude-1000/s/932045526554/scratchpad/st-inspect-0Hic/new/docs/intent/gym/card-year/rules/statement-examples.md'
ex = [(n, b) for n, _, b in T.examples(open(F).read()) if T.re.search('^Run: ', b, T.re.M)]
def owed(s, wrong):
    d, recs = gen.make(s); p = Params(d['A'], d['START_DAY'], d['DAYS'], d['N'], d['I'], d['RUN_TAG'], d['LATE_FEE_FIRST'], d['LATE_FEE_REPEAT'], d['HOLD_DAYS'], 65535, 65535); v22b.MUT.clear(); v22b.MUT.update(wrong); m = Model(22, p)
    for r in recs:
        o = m.apply(r)
        if o == 'checkpoint' and wrong and next(iter(wrong)) in BESIDE: m = resume(m)
    v22b.MUT.clear(); return [m.ledger(a).posted_balance for a in range(p.A)]
n = int(sys.argv[1]); right = [owed(s, ()) for s in range(n)]
if n:
  for w in ['met whatever', 'late for itself', 'no less asked', 'waiver first', *BESIDE]:
      hit = []
      for name, b in ex:
          v22b.MUT.clear(); v22b.MUT.add(w)
          try: bad = T.check(name, b)[1]
          except Exception as e: bad = [repr(e)]
          if [x for x in bad if name != 'J47' or x[1] != (2, 'counts as')]: hit.append(name)
      v22b.MUT.clear(); gap = [abs(x - y) for s in range(n) for x, y in zip(owed(s, {w}), right[s])]
      print(f'{w:16} examples {" ".join(hit) or "NONE"} | streams: {sum(g > 0 for g in gap)} accounts of {len(gap)}, total {sum(gap):,}, greatest {max(gap):,}', flush=True)

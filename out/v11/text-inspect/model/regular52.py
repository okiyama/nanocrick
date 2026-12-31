"""The one violation of the author's `compare` with its default seeds: stream "regular 52". Current directory: gym/card-year/third-model/disputes."""
import sys, os; sys.path.insert(0, os.getcwd()); sys.dont_write_bytecode = True
import disputes_streams as ds, disputes_check as dc, struct
d, recs = ds.regular(52); a = dc.new_a(d); day = lambda n: n - d['START_DAY']
for r in recs: a.push(r)
F = ('state', 'reason', 'approval_slot', 'part', 'claim_amount', 'disputed', 'credited', 'opened_on', 'claim_s')
hit = [(z, e.approval_slot) for z in range(a.A) for e in a.disputes(z) if e.state > 6]; print('D', d['D'], 'hit', hit)
for z, app in hit:
    for k, e in enumerate(a.disputes(z)):
        if e.approval_slot == app: print(z, k, {f: getattr(e, f) for f in F})
    print('posted', a.slot(app).posted)

import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from ed import *
G='../../../../gym/card-year/third-model/disputes/'
def py(name,*prs):
    p='gym/card-year/third-model/disputes/'+name; t=open(p,encoding='utf-8').read()
    for a,b in prs:
        assert t.count(a)==1,(name,t.count(a),a[:80]); t=t.replace(a,b)
    return p,t
out=[py('disputes_invariants.py',
 ("            closed, was, grace, past = old[a]\n","            closed, was, grace, past, *_ = old[a]\n"),
 ("                closed, was, grace, _ = old[a]\n","                closed, was, grace, _, status, parts = old[a]\n"),
 ("                        need(want == (OPENED if OPENED <= d.state <= WITHDRAWN else d.state), 'DV11', i)\n",
  "                        # an account can be opened and a part arrive behind the TICK, so what refused the claim may be gone by now\n"
  "                        gone = d.state == 7 and not status or d.state == 8 and d.reason != NOT_CREDITED and not parts[d.approval_slot] >> d.part & 1\n"
  "                        need(gone or want == (OPENED if OPENED <= d.state <= WITHDRAWN else d.state), 'DV11', i)\n"),
 ("m.ledger(a).grace, m.ledger(a).past_due) for a in range(m.A)]",
  "m.ledger(a).grace, m.ledger(a).past_due,\n         m.auth(a).status, {m.P0 + a * m.N + n: m.slot(m.P0 + a * m.N + n).parts for n in range(m.N)}) for a in range(m.A)]")),
 py('disputes_examples.py',
 ("    ev.append((g.START_NS, 1, A.OPENRATE(1, 99_999_999, int(cycle[1]) if cycle else 1, rate, g.START_NS)))\n",
  "    opened = re.search(f'Account 0 is opened at {AT}', line)\n    opened = when(opened[1], par) if opened else g.START_NS\n"
  "    ev.append((opened, 1, A.OPENRATE(1, 99_999_999, int(cycle[1]) if cycle else 1, rate, opened)))\n"
  "    later = re.search(f'The CHECKPOINT of the last TICK stands at {AT}', line)\n"),
 ("            ev += [(t, 0, A.TICK(t)), (t, 0.5, A.CHECKPOINT(d, t))]\n",
  "            c = when(later[1], par) if later and d == par['DAYS'] else t\n            ev += [(t, 0, A.TICK(t)), (c, 0.5 if c == t else 2, A.CHECKPOINT(d, c))]\n")),
 py('disputes_check.py',
 ("        at, early = (ex.when(x + ' 00:00', d) if x else None for x in (day, before))\n",
  "        at, early = (ex.when(x if ':' in x else x + ' 00:00', d) if x else None for x in (day, before))\n"),
 ("    ('E94', '4 Feb', None, True, {(Q, 'credited_on'): 32}, 'DV7 VI5'),\n",
  "    ('E94', '4 Feb', None, True, {(Q, 'credited_on'): 32}, 'DV7 VI5'),\n"
  "    ('E95', '3 Jan 00:02', '2 Jan', True, {(Q, 'state'): 8}, 'DV11'),    # what refused these two claims is gone when the image is made\n"
  "    ('E96', '3 Jan 00:02', '2 Jan', True, {(Q, 'state'): 7}, 'DV11'),\n"))]
if __name__=='__main__':
    for p,t in out: open(p,'w',encoding='utf-8').write(t)

exec(open('author_judge.py').read().split('c = collections.Counter()')[0])
c = collections.Counter(); out = lambda a, d: (fc.hidden(fc.table(a), d, a), fc.cut(b''.join(a.egress)))
def end(recs, d, f):
    front_a.Model.auth_decide = f
    try:
        a = fc.new_a(d)
        for r in recs: a.push(r)
        now = out(a, d); return now, fc.misrouted(d, recs) != now
    finally: front_a.Model.auth_decide = right
for seed in range(int(sys.argv[2]), int(sys.argv[2]) + int(sys.argv[3])):
    p, recs, tags = R.make(seed); d = P(p); hits = []
    def spy(self, r):
        a, n = divmod(front_a.u(r, 68, 4) - self.P0, self.N); s = self.auth(a); x = front_a.u(r, 24, 8)
        before = s.standin_sum, s.standin_count
        got = wrong(self, r)
        if (s.standin_sum, s.standin_count) != before and got == 'unlogged' and front_a.result(r) == 3: hits.append(k)
        return got
    front_a.Model.auth_decide = spy; a = fc.new_a(d)
    for k, r in enumerate(recs): a.push(r)
    front_a.Model.auth_decide = right
    c['streams'] += 1; c['streams with a refused late request beyond the log that the misreading counts'] += bool(hits)
    if not hits: continue
    for what, part in (('whole stream', recs), ('stream cut after the request', recs[:hits[0] + 1])):
        R0, bad0 = end(part, d, right); R1, bad1 = end(part, d, wrong)
        c[what + ': right model reported'] += bad0; c[what + ': misreading shows in the end table'] += R1 != R0; c[what + ': misreading reported by misrouted'] += bad1
for k, v in c.items(): print(v, k)

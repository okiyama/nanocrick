"""Errors of mine planted in parts_a.py (author's model A); what notices: examples, 12 % vectors, compare with B on 60 mixed streams, invariants (author's checker), restarts."""
import sys, os, json, collections, types
D='/tmp/claude-1000/s/932045526554/scratchpad/v7insp.j1NE/a/gym/card-year/third-model/approval-parts'; sys.path.insert(0,D); sys.dont_write_bytecode=True
import parts_a, parts_check as pc, parts_examples as ex, parts_streams
src=open(parts_a.__file__).read()
M=[
('clearing_s keeps the greatest second, not that of the part taken last',("s.clearing_s = self.sec(u(r, 8, 8))","s.clearing_s = max(s.clearing_s, self.sec(u(r, 8, 8)))")),
('a repeated part still moves clearing_s',("        if s.parts >> k & 1:\n","        if s.parts >> k & 1:\n            s.clearing_s = self.sec(u(r, 8, 8))\n")),
('a posting to a PENDING approval leaves settled_s',("        s.settled_s = now\n        if s.state in (CLEARED, EXPIRED, REVERSED):","        if s.state != PENDING:\n            s.settled_s = now\n        if s.state in (CLEARED, EXPIRED, REVERSED):")),
('a posting to a DECLINED approval leaves settled_s',("        s.settled_s = now\n        if s.state in (CLEARED, EXPIRED, REVERSED):","        if s.state != 3:\n            s.settled_s = now\n        if s.state in (CLEARED, EXPIRED, REVERSED):")),
('OVER_CLEARED never on an EXPIRED approval',("if s.state in (CLEARED, EXPIRED, REVERSED) and not","if s.state in (CLEARED, REVERSED) and not")),
('OVER_CLEARED never on a REVERSED approval',("if s.state in (CLEARED, EXPIRED, REVERSED) and not","if s.state in (CLEARED, EXPIRED) and not")),
('OVER_CLEARED at equality',("s.posted > self.stands(s)","s.posted >= self.stands(s) and s.posted")),
('bit 5 of legs only when the total rises',("        s.legs |= BACK\n",""),("        s.reversed_amount = max(s.reversed_amount, u(r, 24, 8))\n","        if u(r, 24, 8) > s.reversed_amount:\n            s.legs |= BACK\n            s.reversed_amount = u(r, 24, 8)\n")),
('a reversal also sets the bit of a clearing',("s.legs |= BACK","s.legs |= BACK | TAKEN")),
('payload bytes 96 to 127 of a part are not looked at',("not any(r[82:])","not any(r[82:96])")),
('payload bytes 96 to 127 of a reversal are not looked at',("not any(rec[80:]))","not any(rec[80:96]))")),
('N = 2,048 is accepted',("> 2_047","> 2_048")),
('a posting to a declined approval is no purchase',("        led.cycle_purchase_count += 1\n","        led.cycle_purchase_count += s.state != 3\n")),
('an expiry is stamped with the end of the term, not the step',("s.state, s.hold, s.settled_s = EXPIRED, 0, now","s.state, s.hold, s.settled_s = EXPIRED, 0, s.settled_s + self.HOLD * 86_400")),
('a release at the confirming step waits one step',("        self.release(s, led, now)\n","        self.release(s, led, now) if s.settled_s != now or s.state != OPEN or s.posted else None\n")),
('a final part of number 0 is a single clearing and sets no bit 3',("        if more == 0:\n","        if more == 0 and k:\n")),
('a repeated final part sets bit 4',("        if s.parts >> k & 1:\n","        if s.parts >> k & 1:\n            if more == 0 and s.legs & FINAL:\n                s.legs |= SECOND_FINAL\n")),
('the timestamp of a reversal is not judged',("        return bool(r[44] & 1 and self.OPEN_NS <= u(r, 8, 8) < self.END_NS\n","        return bool(r[44] & 1 and (u(r, 20, 2) == 8 or self.OPEN_NS <= u(r, 8, 8) < self.END_NS)\n")),
('the END second is accepted on a part',("< self.END_NS\n","<= self.END_NS\n")),
('a reversal without a checksum is accepted',("bool(r[44] & 1 and","bool((r[44] & 1 or u(r, 20, 2) == 8) and")),
('a reversal of 0 is accepted',("and 1 <= int.from_bytes(","and (u(r, 20, 2) == 8) ^ 1 <= int.from_bytes(")),
('secondary_value of a part is not judged',("and not any(r[32:40])","and (u(r, 20, 2) == 4 or not any(r[32:40]))")),
('a part of a request beyond another account is taken (account not compared)',("and (app - self.P0) // self.N == acc - 1","and True")),
('the parts are kept in memory only for the repeat test',("        if s.parts >> k & 1:\n            return 'ignored'\n","        self.mem = getattr(self, 'mem', {})\n        if k in self.mem.setdefault(u(r, 16, 4), set()):\n            return 'ignored'\n        self.mem[u(r, 16, 4)].add(k)\n")),
('a reversal in the same window as a part that ends the approval is judged first (order Release, Post)',("        self.post_parts(s, led, now)\n        self.release(s, led, now)\n","        self.release(s, led, now)\n        self.post_parts(s, led, now)\n        self.release(s, led, now)\n")),
('a hold released to 0 with a posting in an earlier step is REVERSED',("CLEARED if s.posted else REVERSED","CLEARED if s.legs & FINAL or s.reversed_amount == 0 or s.posted >= self.stands(s) > 0 else REVERSED")),
('version 5 marks bit 3 too',("        if self.R < 7 or self.ended","        if self.R >= 5 and kind == 4 and rec[22] == 1 and self.R < 7 and not self.host(rec) and self.names_an_approval(rec) and not any(rec[80:]):\n            self.slot(u(rec, 16, 4)).legs |= FINAL\n        if self.R < 7 or self.ended")),
('the greatest reversal of the account, not of the approval, holds',("        s.reversed_amount = max(s.reversed_amount, u(r, 24, 8))\n","        self.g = getattr(self, 'g', {}); q = u(r, 64, 4); self.g[q] = max(self.g.get(q, 0), u(r, 24, 8)); s.reversed_amount = self.g[q]\n")),
]
vs=json.load(open(os.path.join(D,'vectors.json')))['vectors']
cases=[c for c in pc.pool(60,5000)]
for what,*pairs in M:
    s=src
    for o,n in pairs:
        assert s.count(o)>=1,(what,o); s=s.replace(o,n,1)
    mod=types.ModuleType('pa_'); mod.__file__=parts_a.__file__; exec(compile(s,'pa_','exec'),mod.__dict__)
    mk=lambda d,mod=mod: pc.new_a(d,mod)
    exs=[]; 
    for sec in ex.sections():
        try:
            if ex.example(sec,mk)[1]: exs.append(sec.split(':')[0])
        except Exception as e: exs.append(sec.split(':')[0]+'!')
    v=0
    for q in vs[46:]:
        recs=[bytes.fromhex(h).ljust(128,b'\0') for h in q['records']]
        try:
            run=ex.five.play(mk,q['params'],recs,[(q['params']['R'],None)]); v+= {**q,**pc.five.pack(run,recs,q['params'],q['name'])}!=q
        except Exception: v+=1
    hit=0; rs=0
    for name,d,recs in cases:
        hit+= pc.life.differ(mk(d),pc.new_b(d),recs) is not None
    print(f"{what}: examples {len(exs)} {' '.join(exs[:5])}; vectors {v} of 114; streams {hit} of {len(cases)}"+('   <<< NOTHING' if not exs and not v and not hit else ''),flush=True)

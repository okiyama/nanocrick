import re,sys
B='gym/card-year/third-model/payments/'
def ed(f,*prs):
    s=open(f).read()
    for a,b in prs:
        assert s.count(a)==1,(f,s.count(a),a); s=s.replace(a,b)
    open(f,'w').write(s)
ed(B+'pay_a.py',("        self.Y0 = self.slot_count                           # first PAYMENT slot\n","        self.old = self.slot_count                          # between the slots of version 8 and the places stand the PAYOUT slots of\n        self.Y0 = self.old + self.A * (1 - -self.DAYS // 6)  # version 14 with PAYOUT_DAYS 5 and PAYOUT_CYCLES 0, which nobody writes here\n"),
 ("        if self.R != R_PAYMENTS or s < self.Y0:\n            return super().kind(s)\n","        if self.R != R_PAYMENTS or s < self.old:\n            return super().kind(s)\n        if s < self.Y0:\n            return 'PAYOUT'\n"))
ed(B+'pay_b.py',("        self.old = self.slots                               # the slots of version 8\n","        self.old = self.slots + p.a * (1 + (p.days + 5) // 6)  # the slots of version 8, and those of version 14 for payouts, unused here\n"))
ed(B+'pay_examples.py',("(len(m.dlq), table(m)[64 * 20], table(m)[64 * 20 + 2]), (0, 1, 1))","(len(m.dlq), table(m)[64 * (g.Y0 + 3)], table(m)[64 * (g.Y0 + 3) + 2]), (0, 1, 1))"))
sys.path.insert(0,B); import pay_examples as P
par,g,pay,back=P.two()
print(g.Y0,g.C,g.PLACES)
def dump(r):
    h=r.hex(); return '\n'.join(' '.join(h[i+j:i+j+8] for j in range(0,32,8)) for i in range(0,256,32))+'\n'
E='docs/intent/gym/card-year/rules/payments-examples.md'; s=open(E).read()
a=s.index('## P44:'); z=s.index('## P46'); t=s[a:z]
t=t.replace('With `A = 2`, `N = 4`, `DAYS = 32` and so `C = 2` and `PLACES = 55`, slot 17 is the first place of account 0 and slot 73 that of account 1.','With `A = 2`, `N = 4`, `DAYS = 32` and so `C = 2` and `PLACES = 55`, slot %d is the first place of account 0 and slot %d that of account 1.'%(g.Y0,g.Y0+56))
blocks=re.findall(r'```\n.*?```',t,re.S); assert len(blocks)==2
for b,r in zip(blocks,(pay,back)): t=t.replace(b,'```\n'+dump(r)+'```')
for old,r in (('5E2CCA07',pay),('9666C8D9',back)):
    assert t.count(old)==1; t=t.replace(old,'%08X'%P.crc(r))
assert t.count('`domain_id` 21, the place of number 4')==2; t=t.replace('`domain_id` 21,','`domain_id` %d,'%(g.Y0+4))
s=s[:a]+t+s[z:]
o="- `R = 15`, `A = 2`, `N = 4`, `I = 4`, `HOLD_DAYS = 7`,"; assert o in s
s=s.replace(o,"- `R = 15`, `A = 2`, `N = 4`, `I = 4`, `F = 0`, `D = 0`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 0`, `HOLD_DAYS = 7`,")
o="are the request alone. They take"; 
o='"request `x` at `t`" is the request alone.'; assert o in s
s=s.replace(o,o+' Every request reads the chip (`entry_mode` 1), is neither an estimate nor an extending request, and every clearing has `part` 0 and `more` 0.')
open(E,'w').write(s)

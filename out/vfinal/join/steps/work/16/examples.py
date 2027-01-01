"""Step 16: the slots of second-rate-examples.md, of its example record and of the proof leaf behind the slots of version 15."""
import re,sys
L='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/'
D=L+'docs/intent/gym/card-year/'
sys.path.insert(0,L+'gym/card-year/third-model/second-rate'); sys.dont_write_bytecode=True
import rate_examples as ex, rate_a as A
def edit(f,pairs):
    t=open(D+f,encoding='utf-8').read()
    for a,b in pairs:
        assert t.count(a)==1,(f,t.count(a),a[:90]); t=t.replace(a,b)
    open(D+f,'w',encoding='utf-8').write(t)
edit('rules/refunds-design.md',[('and the rule is left to the version that brings the second rate. Two things bind it:','and the rule is that of the version that brings the second rate (`second-rate-design.md` §6.10). Two things bind it:')])
edit('rules/second-rate-design.md',[('has the properties that `payments-design.md` asks for, and','has the properties of a stream of version 15 (`../world/world-design.md` §23.4), and')])
g=A.Model(**{**ex.BASE,'DAYS':32}); old=g.slot_count-g.O0
up=2*(2*g.C+76); assert up==160 and g.O0==17
t=int(re.search(r'UTC \(`([\d,]+)`\)',ex.named(34))[1].replace(',',''))
rec=A.OFFER(1,177,10_000,1,730,1,6,t,seq=1); was=A.OFFER(1,17,10_000,1,730,1,6,t,seq=1)
crc=A.crc(rec); hx=lambda r,i:r.hex()[i:i+32]
pairs=[("- `R = 16`, `OFFERS = 1`, `A = 2`, `N = 4`, `I = 4`,","- `R = 16`, `OFFERS = 1`, `A = 2`, `N = 4`, `I = 4`, `F = 0`, `D = 0`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 0`, `PLACES` the least that is allowed, `2 × C + 51`,"),
 ('"`x` at `t`" is a request for `x` and its full clearing, both stamped `t`;','"`x` at `t`" is a request for `x`, which reads the chip, and its full clearing, both stamped `t`;'),
 ("At version 8 the same records, without the last run parameter, leave the same slots","At version 15 the same records, without the last run parameter, leave the same slots"),
 ("`domain_id` 17, `account_slot` 1","`domain_id` 177, `account_slot` 1"),("whose OFFER slots are 17 and 18, OFFER_STATEMENT slots 19 to 22 and `slot_count` 23","whose OFFER slots are 177 and 178, OFFER_STATEMENT slots 179 to 182 and `slot_count` 183"),
 ("`account_slot` 2, `domain_id` 18 |","`account_slot` 2, `domain_id` 178 |"),("`account_slot` 3, `domain_id` 19 |","`account_slot` 3, `domain_id` 179 |"),("`account_slot` 0, `domain_id` 16 |","`account_slot` 0, `domain_id` 176 |"),
 ("| `domain_id` 22 |","| `domain_id` 182 |"),("| `domain_id` 23 |","| `domain_id` 183 |"),("`OFFERS = 0`, `domain_id` 16 |","`OFFERS = 0`, `domain_id` 176 |"),
 ("`record_crc32 = 0x%08x`"%A.crc(was),"`record_crc32 = 0x%08x`"%crc),("are the OFFER slot 17,","are the OFFER slot 177,")]
text=open(D+'rules/second-rate-examples.md').read()
for i in range(0,256,32):
    a,b=hx(was,i),hx(rec,i)
    if a!=b: pairs.append((a,b))
edit('rules/second-rate-examples.md',pairs)
split=lambda r:' '.join(re.findall('.{32}',r.hex())[:5])
edit('rules/second-rate-specs.md',[(split(was).split(' ')[1],split(rec).split(' ')[1]),(split(was).split(' ')[2],split(rec).split(' ')[2]),("0x%08X"%A.crc(was),"0x%08X"%crc),("for OFFER slot 17 with","for OFFER slot 177 with")])
# the proof leaf: every slot behind the approvals, by the length of the example's run
p=open(D+'proof/proof-design.md',encoding='utf-8').read(); i=p.index('\n## 26. '); j=p.find('\n## ',i+5); j=len(p) if j<0 else j; sec=p[i:j]
def moved(m0,e):
    par,_,_=ex.records(ex.named(e)); g=A.Model(**par)
    return re.sub(r'slot (\d+)',lambda m:'slot %d'%(int(m[1])+(2*(2*g.C+76) if int(m[1])>=g.O0 else 0)),m0)
sec='\n'.join(moved(l,int(re.match(r'\| T(\d+), ',l)[1])) if re.match(r'\| T\d+, .*slot',l) else l for l in sec.split('\n'))
par,_,_=ex.records(ex.named(17)); g=A.Model(**par); new=38+2*(2*g.C+76); assert 38>=g.O0
assert sec.count('slots 12 and 38, the')==1; sec=sec.replace('slots 12 and 38, the','slots 12 and %d, the'%new)
open(D+'proof/proof-design.md','w',encoding='utf-8').write(p[:i]+sec+p[j:])
edit('proof/proof-specs.md',[('and slot 38 `accrued_sum` 13,940,013','and slot %d `accrued_sum` 13,940,013'%new),('in which slot 38 has','in which slot %d has'%new)])
print('crc 0x%08X'%crc,'slot',new)

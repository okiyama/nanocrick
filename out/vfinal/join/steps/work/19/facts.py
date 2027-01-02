"""step 19: N22 with its bank, the last lists, and the numbers that the folders' own document checks expect.  usage: facts.py CLONE"""
from ed19 import *
import zlib
T=sys.argv[1]+'/gym/card-year/third-model/'
def py(f,*p):
    t=open(T+f,encoding='utf-8').read()
    for a,b,*n in p:
        if t.count(a)!=(n[0] if n else 1): miss(f,t.count(a),a[:140]); continue
        t=t.replace(a,b)
    open(T+f,'w',encoding='utf-8').write(t)
# ---- N22: the request comes through the bank of merchant 77
sys.path.insert(0,T+'joined')
import joined_a
X,S='rules/card-numbers-examples.md','rules/card-numbers-specs.md'
t=rd(X); part=t[t.index('### N22.'):t.index('### N23.')]; new=part; crc=[]
for k,b in enumerate(re.findall(r'```\n(.*?)```',part,re.S)[1:3]):
    old=bytes.fromhex(re.sub(r'\s','',b)); rec=joined_a.seal(old[:100]+b'\3\0'+old[102:])
    lay='\n'.join(' '.join(rec[i+j:i+j+4].hex() for j in range(0,16,4)) for i in range(0,128,16))+'\n'
    new=new.replace(b,lay); o,n=('0x%08X'%int.from_bytes(r[40:44],'little') for r in (old,rec)); new=new.replace(o,n); crc+=[(o,n,old[40:44].hex(),rec[40:44].hex())]
new=new.replace('merchant 77, category 5411, issuer 1. The value','merchant 77, category 5411, issuer 1, and bank 3, which is that of the merchant. The value')
wr(X,t.replace(part,new))
(o1,n1,h1,g1),(o2,n2,h2,g2)=crc
line(S,'NUMBER-026',('issuer 1, `answer_ms` 0,','issuer 1, `acquirer` 3, `answer_ms` 0,'),('as record bytes 0 to 95 ','as record bytes 0 to 103 '),(h1,g1),('23918589` followed by zeros','23918589 00000000 03000000` followed by zeros'),(o1,n1),(o2,n2))
py('card-numbers/numbers_examples.py',('merchant=77, mcc=5411, issuer=1)\n    return o, A.shown(seal(d[:32] + DRAWN[1, 0].to_bytes(8, \'little\') + d[40:]), 2)',
  'merchant=77, mcc=5411, issuer=1)\n    return o, A.shown(seal(d[:32] + DRAWN[1, 0].to_bytes(8, \'little\') + d[40:100] + b\'\\3\\0\' + d[102:]), 2)'),
 ('    m = make(BASE)\n    m.push(blocks[0])\n    m.push(blocks[1])\n','    m = make(BASE)\n    plain = lambda r: r if banks(m) else seal(r[:100] + bytes(2) + r[102:])\n    m.push(blocks[0])\n    m.push(plain(blocks[1]))\n'),
 ("def f_requests(sec, make):","def banks(m):\n    \"\"\"Whether the model knows the merchants' banks of version 19; those of this folder do not.\"\"\"\n    return hasattr(m, 'bank_of') or isinstance(getattr(m, 'p', 0), dict) and 'Q' in m.p\n\n\ndef f_requests(sec, make):"),
 ("            there = 2 if v and int(v[1])","            if banks(m):\n                mine = seal(mine[:100] + b'\\3\\0' + mine[102:])\n            there = 2 if v and int(v[1])"),
 ('[inside[:22] + inside[23:40] + inside[44:]]','[plain(inside)[:22] + inside[23:40] + plain(inside)[44:]]'))
ed(X,('| `domain_id` 219 |','| `domain_id` 227 |'))
# ---- lists
WS='world/world-specs.md'
line(WS,'1673',('15, 16, 17 or 18 on','15, 16, 17, 18 or 19 on'),pre='WORLD-')
line(WS,'1771',('§24.1, §25.1 and §28.1','§24.1, §25.1, §26.1, §27.1 and §28.1'),pre='WORLD-')
line(WS,'1773',('17, 18, 19, 20 or 21 on','17, 18, 19 or 20 on'),pre='WORLD-')
ed('world/world-design.md',('§24.1, §25.1, §28.1 or §29.1 the broken','§24.1, §25.1, §26.1, §27.1, §28.1 or §29.1 the broken'),('§23.1, §25.1, §28.1 or §29.1 outside','§23.1, §24.1, §25.1, §26.1, §27.1, §28.1 or §29.1 outside'),('§24.1, §25.1, §28.1 or §29.1 that the','§24.1, §25.1, §26.1, §27.1, §28.1 or §29.1 that the'))
ed('proof/proof-design.md',('the rules versions 1, 2, 5 to 16, 20 and 21','the rules versions 1, 2, 5 to 16 and 18 to 21',2))
W,ES='world/world-design.md','engine/engine-specs.md'
ed(W,('version 18 the kinds 174 to 177, in §26.5, version 20','version 18 the kinds 174 to 177, in §26.5, version 19 the kinds 178 to 187, in §27.4, version 20'),
 ('§25.6, §26.5, §28.6 and §29.6 are among them','§25.6, §26.5, §27.4, §28.6 and §29.6 are among them'))
ed(ES,('| `NC-GYM-CARD-ENGINE-TICK-042`, `NC-GYM-CARD-ENGINE-TICK-239` | `NC-GYM-CARD-ENGINE-TICK-271` |','| `NC-GYM-CARD-ENGINE-TICK-042`, `NC-GYM-CARD-ENGINE-TICK-251` | `NC-GYM-CARD-ENGINE-TICK-271` |'))
t=rd(ES); a=t.index('## Rules version 19'); b=t.index('\n### ',a)
if 'Line that ends' in t[a:b]: miss('table there already')
wr(ES,t[:b]+'\n| Line that ends at version 18 | Its counterpart where `R` is 19 |\n|---|---|\n| `NC-GYM-CARD-ENGINE-TICK-239` | `NC-GYM-CARD-ENGINE-TICK-251` |\n'+t[b:])
# ---- the folders' checks
L18,L19='14, 15, 16, 17, 18, 20,','14, 15, 16, 17, 18, 19, 20,'
py('tokens/tokens_docs.py',("'ENGINE-OPS-356')","'ENGINE-OPS-356', 'ENGINE-OPS-392')"),(L18+" 21\\]', 20, 12",L19+" 21\\]', 21, 12"),
 ('+ 4 + 6 + 9)  #','+ 4 + 10 + 6 + 9)  #'),('the four of version 18, the six','the four of version 18, the ten of version 19, the six'))
t=open(T+'tokens/tokens_docs.py').read(); t,n=re.subn(r".*name no kind.*\n",'',t); n==1 or miss('name no kind',n); open(T+'tokens/tokens_docs.py','w').write(t)
py('entry-limits/entry_docs.py',("17, 18, (\\d+), 21\\]', 20, 20","17, 18, 19, (\\d+), 21\\]', 21, 20"),('the lines of version 18, and (\\w+) more','the lines of version 19, and (\\w+) more'),
 ('the first (\\d+) for 18, the first','the first (\\d+) for 19, the first'),('that version 18 does not have','that version 19 does not have'),
 ('|`R` is 19 or lower|','|`R` is 19 or lower|`Settlement` shall name the banks|'))
py('card-numbers/numbers_docs.py',("17, 18, 20, (\\d+)\\]', 20, 21","17, 18, 19, 20, (\\d+)\\]', 21, 21"),('BELOW, LATE, ENTRY = 183,','BELOW, LATE, ENTRY = 193,'),("r'(\\w+) rules versions\\.\\*\\*', 'Twenty'","r'([\\w-]+) rules versions\\.\\*\\*', 'Twenty-one'"))
py('stand-in-complete/complete_docs.py',('rules version 17, 18, 20 or 21,','rules version 17, 18, 19, 20 or 21,'))
py('openings/openings_prose.py',("'## 28. ', '\\n## References'","'## 28. ', '\\n## 29. '"))
line('rules/refunds-specs.md','REFUND-022',('(`FRONT-039`) bytes 44','(`FRONT-039`), bytes 44'))
print('facts bad',BAD[0])

"""Step 18: the folder openings/.  usage: lane.py CLONE"""
import sys,re
J=sys.argv[1]+'/gym/card-year/third-model/openings/'
def ed(f,*p):
    t=open(J+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:100]); t=t.replace(a,b)
    open(J+f,'w',encoding='utf-8').write(t)
ed('openings_a.py',("day inside its window and stores it, and a closed day closes a cycle only when it is after the stored one. Below version 18 it is\nversion 7's model.\"\"\"","day inside its window and stores it, and a closed day closes a cycle only when it is after the stored one. Below version 18 it is\nversion 7's model, and 17 is read as 7: nothing that versions 8 to 17 add is here. ../joined/ has version 18 on top of them.\"\"\""),
 ('if R not in (1, 2, 3, 4, 5, 7, 18):','if R not in (1, 2, 3, 4, 5, 7, 17, 18):'))
ed('openings_b.py',('rules_version=7 if v == 18 else','rules_version=7 if v in (17, 18) else'))
ed('openings_examples.py',("num, tables, table = five.num, five.tables, five.table","num, tables, table = five.num, five.tables, five.table\nGRACE = False                                               # bit 1 of a statement's flags is of version 8: the models of this folder do not have it"),
 ("            cmp((f'statement slot {z}', f), int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(v))",
  "            cmp((f'statement slot {z}', f), int.from_bytes(end[64 * int(z) + o:64 * int(z) + o + n], 'little', signed=bool(s)), num(v) & (3 if GRACE or f != 'flags' else 1) if f == 'flags' else num(v))"))
t=open(J+'openings_examples.py').read(); t=t.replace("num(v) & (3 if GRACE or f != 'flags' else 1) if f == 'flags' else num(v))","num(v) & ~2 if f == 'flags' and not GRACE else num(v))"); open(J+'openings_examples.py','w').write(t)
t=open(J+'openings_check.py',encoding='utf-8').read()
a=t.index('# -- vectors ---'); b=t.index("if __name__ == '__main__':")
t=t[:a]+t[a:t.index('\n',a)+1]+'''def write():
    return five.joined('write', 'openings')


def vectors():
    return five.joined('check', 'openings')


'''+t[b:]
assert t.count("'write': lambda: write(*(arg or [160]))")==1; t=t.replace("'write': lambda: write(*(arg or [160]))","'write': write")
open(J+'openings_check.py','w',encoding='utf-8').write(t)
ed('openings_prose.py',("r'for which `([^`]+)`, with')","r'for which `([^`]+)`, and which')"))
ed('openings_check.py',("{(3, 28, 1): 1}, 'INV-013'","{(3, 60, 1): 1}, 'INV-013'"))
p=sys.argv[1]+'/docs/intent/gym/card-year/world/world-design.md'; t=open(p,encoding='utf-8').read()
a='91 accounts open late, 23, 19, 21 and 28 in the four quarters'
assert t.count(a)==1; open(p,'w',encoding='utf-8').write(t.replace(a,'102 accounts open late, 30, 25, 19 and 28 in the four quarters'))
import shutil,os; shutil.copy(os.path.dirname(os.path.abspath(__file__))+'/openings_vectors.json',J+'vectors.json')
p=sys.argv[1]+'/docs/intent/gym/card-year/engine/engine-design.md'; t=open(p,encoding='utf-8').read()
a='Everything else it writes is what it writes at version 17 (`NC-GYM-CARD-ENGINE-TICK-233`).'
assert t.count(a)==1; open(p,'w',encoding='utf-8').write(t.replace(a,a+' For the documents that prescribe the whole step, those of the openings go before the others where they differ (`NC-GYM-CARD-ENGINE-TICK-239`).'))

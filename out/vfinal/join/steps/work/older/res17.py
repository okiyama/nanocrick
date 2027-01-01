import re
D='docs/intent/gym/card-year/'
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
bad=[0]
def run(f,ed):
    n=[-1]
    def r(m):
        n[0]+=1; o=m[1]
        for a,b in ed.get(n[0],[]):
            if o.count(a)!=1: bad[0]+=1; print('!!',f,n[0],o.count(a),a[:80])
            o=o.replace(a,b)
        return o
    s=open(f,encoding='utf-8').read(); s=R.sub(r,s); open(f,'w',encoding='utf-8').write(s); print(f,n[0]+1)
run(D+'rules/rules-design.md',{
0:[('(rules version 12, tokens and virtual card numbers)','(rules version 12, tokens and virtual card numbers), `stand-in-complete-design.md` (rules version 17, stand-in over days and with two answers)')],
1:[(', and "version 12" every run with `R >= 12`.',', "version 12" every run with `R >= 12`, and "version 17" every run with `R >= 17`.')],
2:[('(`refunds-design.md` §3).','(`refunds-design.md` §3). Version 17 has six more, the limits of days 2, 3 and 4 (`stand-in-complete-design.md` §2).')],
3:[('in version 12, 12.','in version 12, 12, or, in version 17, 17.')],
4:[('Codes 8 and 11 to 14 are reserved, below version 12 codes 9 and 10 are too,','Code 12 is an approval by the network that the issuer\'s late yes confirms, in version 17 (`stand-in-complete-design.md` §4). Codes 8, 11, 13 and 14 are reserved, below version 17 code 12 is too, below version 12 codes 9 and 10,')],
5:[('and no stream produces 8 or 11 to 14.','and no stream produces 8 or 11 to 14. In version 17 code 12 opens a hold like 1 (`stand-in-complete-design.md` §6), and no stream produces 8, 11, 13 or 14.')],
6:[('those of version 12 in `tokens-examples.md`.','those of version 12 in `tokens-examples.md`, those of version 17 in `stand-in-complete-examples.md`.')],
7:[('8, 9, 10 or 12;','8, 9, 10, 12 or 17;'),('as in `stand-in-design.md` §2; in','as in `stand-in-design.md` §2, the six limits of its days as in `stand-in-complete-design.md` §2; in')],
8:[('12, with these and tokens and virtual card numbers','12, with these and tokens and virtual card numbers; 17, with these and stand-in completed')]})
run(D+'rules/rules-specs.md',{})
run(D+'rules/stand-in-specs.md',{0:[('for version 12 in `tokens-specs.md`.','for version 12 in `tokens-specs.md`. One that says "is 6 to 16" has its counterpart in `stand-in-complete-specs.md`, which also says how the other lines here read where `R` is 17 or higher.')]})
run(D+'world/world-specs.md',{0:[('none of 1 to 10 and 12','none of 1 to 10, 12 and 17')]})
run(D+'proof/proof-specs.md',{})
run(D+'engine/engine-specs.md',{})
run('gym/card-year/third-model/stand-in/standin_docs.py',{0:[("' or higher')","'')")]})
print('bad',bad)

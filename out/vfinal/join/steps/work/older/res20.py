import re
D='docs/intent/gym/card-year/'
R=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
bad=[0]
V=re.compile(r'(\b1?\d(?:(?:, | to )1?\d)*),? (and|or) 17\b')
def a20(t):
    t=re.sub(r'\b12 or 17 without\b','12, 17 or 20 without',t)
    return V.sub(lambda m: m[1]+', 17 '+m[2]+' 20',t)
def run(f,ed,auto=False):
    n=[-1]
    def r(m):
        n[0]+=1; o=m[1]
        if auto or n[0] in ed.get('auto',()): o=a20(o)
        for a,b in ed.get(n[0],[]):
            if o.count(a)!=1: bad[0]+=1; print('!!',f,n[0],o.count(a),a[:90])
            o=o.replace(a,b)
        return o
    s=open(f,encoding='utf-8').read(); s=R.sub(r,s); open(f,'w',encoding='utf-8').write(s); print(f,n[0]+1)
run(D+'rules/front-of-path-design.md',{0:[('for the operators. The mode is','for the operators; bit 7 of `presentation`. The mode is'),('its limits, the bytes that count against them,','its limits, the byte that counts against them,'),('the right column of §5.4 |','the right column of §5.4 (`entry-limits-design.md`) |')]})
run(D+'rules/front-of-path-specs.md',{0:[('FRONT-046** — Where the run parameter `R` is 10 or higher','FRONT-046** — Where the run parameter `R` is 10 to 19')]+[]})
run(D+'rules/rules-specs.md',{})
run(D+'rules/stand-in-specs.md',{})
run(D+'rules/tokens-design.md',{0:[('(§5.4) until an area writes the number, or its class, on the approval |','(§5.4) below version 20, whose approvals say that they are the virtual card\'s |')],
 1:[(' Its counters are the issuer\'s and know no number. Where it gives amounts back to the account within a cycle, `card_left` does not follow. For `card_left` to come back it would have to hold less than nothing for a while, since a reversal can come after a later approval; it is unsigned here |',
     ' `card_left` becomes a signed number, since a charge can come after a later approval, and the rule that it only falls ends (`entry-limits-design.md` §5) |')]})
run(D+'rules/tokens-specs.md',{0:[('means that one where `R` is 17 or higher.','means that one where `R` is 17 or higher. One that says "is 12 to 19" has its counterpart in `entry-limits-specs.md`.')],
 2:[('TOKEN-037** — Where the run parameter `R` is 12 or higher','TOKEN-037** — Where the run parameter `R` is 12 to 19'),('TOKEN-038** — Where the run parameter `R` is 12 or higher','TOKEN-038** — Where the run parameter `R` is 12 to 19')],
 7:[('TOKEN-073** — Where the run parameter `R` is 12 or higher','TOKEN-073** — Where the run parameter `R` is 12 to 19')]})
run(D+'rules/rules-design.md',{0:[('(rules version 17, stand-in over days and with two answers)','(rules version 17, stand-in over days and with two answers), `entry-limits-design.md` (rules version 20, limits by entry method, and giving back to a virtual card)')],
 1:[(', and "version 17" every run with `R >= 17`.',', "version 17" every run with `R >= 17`, and "version 20" every run with `R >= 20`.')],
 2:[('Codes 8, 11, 13 and 14 are reserved, below version 17','Code 11 is a refusal by the limits of the entry method, in version 20 (`entry-limits-design.md` §4). Codes 8, 13 and 14 are reserved, below version 20 code 11 is too, below version 17')],
 3:[('those of version 17 in `stand-in-complete-examples.md`.','those of version 17 in `stand-in-complete-examples.md`, those of version 20 in `entry-limits-examples.md` and `entry-limits-waiting-examples.md`.')],
 4:[('10, 12 or 17; `RUN_TAG`','10, 12, 17 or 20; `RUN_TAG`'),('`stand-in-complete-design.md` §2; in','`stand-in-complete-design.md` §2; the five of the entry limits as in `entry-limits-design.md` §2.1; in')],
 5:[('17, with these and stand-in completed','17, with these and stand-in completed; 20, with these, limits by entry method and giving back to a virtual card')]})
run(D+'engine/engine-design.md',{'auto':(0,1),0:[('what version 17 adds in §21.','what version 17 adds in §21, what version 20 adds in §24.4.')],1:[('for 12 in §16.6','for 12 in §16.6, for 17 in §21, for 20 in §24.4')]})
for f in ('engine/engine-specs.md','proof/proof-design.md','proof/proof-specs.md','world/world-specs.md','world/world-design.md'): run(D+f,{},auto=True)
run('gym/card-year/third-model/tokens/tokens_docs.py',{})
print('bad',bad)

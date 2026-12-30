import re,sys
R=sys.argv[1]+'/docs/intent/gym/card-year/'
def res(f, fn):
    t=open(R+f).read(); n=[0]
    def one(m): n[0]+=1; return fn(n[0], m[1], m[2])
    t=re.sub(r'<<<<<<< HEAD\n(.*?)=======\n(.*?)>>>>>>> 792f11d5\n', one, t, flags=re.S); open(R+f,'w').write(t); print(f,n[0])
def rep(t,*ab):
    for a,b in ab:
        assert t.count(a)>=1,a; t=t.replace(a,b)
    return t
res('card-year-design.md', lambda n,o,t: rep(t,("but for the Mastercard rules. Of these","but for the three RFCs and the W3C draft on payment confirmation, opened on 2026-12-30, and for the Mastercard rules. Of these"),("Rules 2.2.2 and 2.3 and the definition of stand-in were read","Those graded as read as text were read")))
res('engine/engine-design.md', lambda n,o,t: rep(t,("for any number but 2 to 6 LEDGER","for any number but 2 to 6 and 10 LEDGER"),("For any number but 1 to 6 the answers are those for 1.","For any number but 1 to 6 and 10 the answers are those for 1; those for 10 are in §11.4.")))
def proof(n,o,t):
    if n==1: return rep(t,("1|2|3|4|5|6`","1|2|3|4|5|6|10`"),("`--request-limit-spread-days`, and only version 6 the ten of stand-in, from `--standin-timer-ms` to `--advice-delay-max-s`;","`--request-limit-spread-days`, only version 6 and higher the ten of stand-in, from `--standin-timer-ms` to `--advice-delay-max-s`, and only version 10 the ten of the presentation (§17.1);"),("none of 1, 2, 3, 4, 5 and 6)","none of 1, 2, 3, 4, 5, 6 and 10)"))
    return t+o.split('\n')[1]+'\n'
res('proof/proof-design.md', proof)
def world(n,o,t):
    if n==1: return o
    a,b,c=t.strip('\n').split('\n'); return a+'\n'+b.replace('is 6, if','is 6 or 10, if')+'\n'+o.strip('\n').split('\n')[1]+'\n'
res('world/world-specs.md', world)

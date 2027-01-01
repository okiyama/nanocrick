"""After step 18: PAY-201, a claim keeps what it found unless the return changes that.  usage: aside.py CLONE"""
import sys
W=sys.argv[1]
def ed(f,*p):
    t=open(W+'/'+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:90]); t=t.replace(a,b)
    open(W+'/'+f,'w',encoding='utf-8').write(t)
T='gym/card-year/third-model/joined/'
ed(T+'joined_a.py',
("        self.unjudged = []\n        for k in range(k0, v + 1):\n            b, z = self.book(a), self.statement(a, k - 1) if k else None\n",
 "        self.unjudged, other = [], False                    # whether the cycle has come to begin charged, or free, by this return\n        for k in range(k0, v + 1):\n            b, z = self.book(a), self.statement(a, k - 1) if k else None\n"),
("            if k:\n                paid = sum(y.amount for y in back","            turned = False                                  # whether the test in this cycle has another end by it\n            if k:\n                short = self.known(a, k - 1, 'missing') > 0\n                paid = sum(y.amount for y in back"),
("self.known(a, k - 1, 'missing') + paid + more)\n            began, fails","self.known(a, k - 1, 'missing') + paid + more)\n                turned = z.due_day <= end and short != (self.known(a, k - 1, 'missing') > 0)\n            began, fails"),
("                if DISPUTED <= e.state <= WITHDRAWN and first <= r","                if (other or turned) and DISPUTED <= e.state <= WITHDRAWN and first <= r"),
("            days = range(first, end + 1)\n            if began:\n                q = sum(max(0, on(d, 'balance')) for d in days)\n            elif fails:","            other = turned\n            days = range(first, end + 1)\n            if began:\n                q = sum(max(0, on(d, 'balance')) for d in days)\n            elif fails:"))
ed(T+'joined_b.py',
("        for c in range(c0, v + 1):\n            z = self.book(a, c).st[c - 1] if c else None","        flips = [0]                                         # by cycle: whether this return gives the test another end\n        for c in range(c0, v + 1):\n            z = self.book(a, c).st[c - 1] if c else None"),
("            if c:\n                self.less(a, c - 1, -fees","            had = self.bill(a, c - 1)[0] if c else 0\n            if c:\n                self.less(a, c - 1, -fees"),
("            for k, e in self.cases(a).items():              # PAY-201: whether interest ran when the claim came\n","            flips.append(int(c > 0 and z.due <= end and (had > 0) != (self.bill(a, c - 1)[0] > 0)))\n            for k, e in self.cases(a).items():              # PAY-201: whether interest ran when the claim came\n"),
("                if e.state in IN_EFFECT and begin <= day","                if any(flips[-2:]) and e.state in IN_EFFECT and begin <= day"))
P='docs/intent/gym/card-year/rules/'
ed(P+'payments-specs.md',("the card year shall for each cycle `k` from `k0` to `v`, before it takes `q(k)`, set `SET_ASIDE`","the card year shall for each cycle `k` from `k0` to `v` of which the step changes whether it began charged, or whether the full-balance test in it failed, before it takes `q(k)`, set `SET_ASIDE`"))
ed(P+'payments-design.md',("That is judged again too: with the payment the cycle was free, without it it was not.","That is judged again too, where the return gives the cycle another beginning or its test another end: with the payment the cycle was free, without it it was not. In every other cycle the claim keeps what it found (`PAY-201`, PB14). A step that comes late can take a claim and then close the due day before it, and that claim came while nothing ran."),
 ("**How far it goes.** A `sum` stops","**How far it goes.** Where the return does give the test another end, a claim opened after the due day is taken to have found interest running, also when one late step took the claim and closed the due day behind it. No slot says so. A `sum` stops"))
print('aside done')

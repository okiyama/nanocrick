W='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/rules/'
def ed(f,*p):
    t=open(W+f,encoding='utf-8').read()
    for a,b in p:
        assert t.count(a)==1,(f,t.count(a),a[:90]); t=t.replace(a,b)
    open(W+f,'w',encoding='utf-8').write(t)
ed('rules-design.md',
 ('| 17 | version 15 and `stand-in-complete-design.md` §2','| 16 | version 15 and `second-rate-design.md`: one offer of the issuer for each account, with a balance, a rate and a grace period of its own beside the standard ones, each payment divided between the two, and deferred interest |\n| 17 | version 16 and `stand-in-complete-design.md` §2'),
 ('`payment(a, m) = Y + a × (PLACES + 1) + m`, with `Y = 1 + A × (2 + C + N)`','`payment(a, m) = BASE + a × (PLACES + 1) + m`, with `BASE = 1 + A × (2 + C + N + F + D + Y)` and `Y` the PAYOUT slots of an account (`payments-design.md` §4.2)'),
 ('`history(a, k) = Y + A × (PLACES + 1) + 24 × a + k`','`history(a, k) = BASE + A × (PLACES + 1) + 24 × a + k`'),
 ('`offer(a) = P + a`, with `P = 1 + A × (2 + C + N)`','`offer(a) = P + a`, with `P = BASE + A × (PLACES + 25)`'))
ed('stand-in-complete-specs.md',
 ('every run parameter that exists at `R = 15` other than `STANDIN_DAY_COUNT` is in the range that `PAY-001` gives,','every run parameter that exists at `R = 16` other than `STANDIN_DAY_COUNT` is in the range that `PAY-001` and `OFFER-001` give,'),
 ('except that `R` is 15 in one and 17 in the other','except that `R` is 16 in one and 17 in the other'))
ed('stand-in-complete-design.md',
 ('at versions 15, 16 and 17, byte for byte, when no report and no late answer stands in it (`STANDIN-100`).','at versions 16 and 17, byte for byte, when no report and no late answer stands in it (`STANDIN-100`), and with `OFFERS = 0` at version 15 too (`OFFER-003`).'),
 ('100 versions 15, 16 and 17,','100 versions 16 and 17,'))
ed('rules-design.md',('HR-A1 to HR-A14','HR-A1 to HR-A16'),('V18, V19 and VI2 in the form of that version and VA1 to VA7; its lines','V18, V19, VI2 and VY7 in the form of that version and VA1 to VA7; its lines'))

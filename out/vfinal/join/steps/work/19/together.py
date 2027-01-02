"""step 19: the examples BQ1 to BQ8 of versions-together-examples.md.  usage: together.py CLONE"""
from ed19 import *
X='rules/versions-together-examples.md'
O='| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |\n'
H='| When | Record | Outcome |\n|---|---|---|\n'
def ex(n,title,run,text,rows,opened=True):
    return '### BQ%d. %s\n\nRun: %s.\n\n%s\n\n'%(n,title,run,text)+H+(O if opened else '')+''.join('| %s |\n'%' | '.join(r) for r in rows)+'\n'
D,E='dropped','**emitted**'
def st(t,x): return ('**%s**'%t,'**state**',x)
S='''## Banks on the merchants' side

With `F = 0` and `D = 0` the PARTY slot of issuer 1 is 187, those of the acquirers 1 to 3 are 191 to 193, and that of the unassigned bank, number 4, is 194. Each place for a refund or a dispute moves them by two. The merchant is always 77, whose bank is 3 of `Q = 3`. A record comes from that bank unless the row names another.

'''
S+=ex(1,'The network approves nothing that came the wrong way','`R = 19`','The issuer is silent. The first request comes from bank 2 and is not routed, so the network does not answer for the issuer: code 4 (`ACQUIRER-024`). The second comes from bank 3 and gets code 6. Its charge is owed to bank 3, as if the issuer had approved it (`ACQUIRER-030`).',[
 ('1 Jan 09:30','request: account 0, request 0, 20,000, `answer_ms` never, bank 2',D),
 ('1 Jan 09:40','request: account 0, request 1, 20,000, `answer_ms` never',E),
 st('1 Jan 09:50','AUTH 1: `decision_log` `0x64`'),
 ('1 Jan 09:55','`ADVICE` account 0, request 1, 20,000',D),
 ('1 Jan 10:20','`CLEARING` account 0, request 1, 20,000, part 0, `more` 0',D),
 st('1 Jan 11:00','APPROVAL 7: `state` 3, `response` 4, `hold` 0, `acquirer` 0; APPROVAL 8: `state` 2, `response` 6, `posted` 20,000, `acquirer` 3; PARTY 187: `position` −20,000; PARTY 193: `position` 20,000, `day_net` 20,000')])
S+=ex(2,'A refund through the wrong bank is taken back','`R = 19`, `F = 1`','The refund names merchant 77 and comes from bank 1. It is credited and marked, and bank 3 owes the money (`ACQUIRER-028`, `ACQUIRER-037`). The take-back undoes the booking on the next day (`ACQUIRER-061`, `ACQUIRER-062`), and the mark stays. `last_net` shows the day of the refund.',[
 ('1 Jan 10:10','request: account 0, request 0, 30,000',E),
 ('1 Jan 10:20','`CLEARING` account 0, request 0, 30,000, part 0, `more` 0',D),
 ('5 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 30,000, bank 1',D),
 st('5 Jan 11:00','REFUND 15: `state` 1, `wrong_bank` 1; PARTY 189: `position` 0, `day_net` 30,000; PARTY 193: `position` 0, `day_net` 0; PARTY 195: `position` 0, `day_net` −30,000'),
 ('6 Jan 10:10','`REFUND_TAKE_BACK` account 0, refund 0, 30,000, reason 2',D),
 st('6 Jan 11:00','REFUND 15: `state` 2, `wrong_bank` 1; PARTY 189: `position` −30,000; PARTY 193: `position` 0; PARTY 195: `position` 30,000, `day_net` 30,000, `last_net` −30,000, `last_day` 21,188; LEDGER 3: `posted_balance` 30,000')])
S+=ex(3,'What stays with the cardholder is not taken from the merchant','`R = 19`, `F = 2`, `D = 1`','The records of CD19. The dispute is won, so the whole 60,000 stay with the cardholder when the refund is taken back (`PAYOUT-144`), and the merchant\'s bank gets its 60,000 again all the same: the loss is the issuer\'s. The second refund gives the cardholder nothing more, and bank 3 pays it in full.',[
 ('1 Jan 10:10','request: account 0, request 0, 60,000',E),
 ('1 Jan 10:20','`CLEARING` account 0, request 0, 60,000, part 0, `more` 0',D),
 ('3 Jan 13:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 60,000, posted on 1 January, statement 0',D),
 ('5 Jan 10:10','`REFUND` account 0, refund 0 of request 0, 60,000',D),
 ('6 Jan 10:10','`DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 60,000',D),
 ('6 Jan 11:10','`REFUND_TAKE_BACK` account 0, refund 0, 60,000, reason 2',D),
 st('6 Jan 12:00','REFUND 15: `state` 2, `stays` 60,000; LEDGER 3: `posted_balance` 0; PARTY 193: `position` −60,000; PARTY 199: `position` 60,000, `day_net` 60,000, `last_net` −60,000'),
 ('12 Jan 10:10','`REFUND` account 0, refund 1 of request 0, 60,000',D),
 st('12 Jan 11:00','REFUND 16: `state` 1, `debit` 60,000; LEDGER 3: `posted_balance` 0; PARTY 193: `position` 0; PARTY 199: `position` 0, `day_net` −60,000')])
S+=ex(4,'A payment, a dispute and a payout move no position','`R = 19`, `D = 1`','30,000 are bought, claimed and paid. The dispute is won, and the payout sends the credit out. Between the banks there is the purchase alone (`ACQUIRER-039`).',[
 ('1 Jan 10:10','request: account 0, request 0, 30,000',E),
 ('1 Jan 10:20','`CLEARING` account 0, request 0, 30,000, part 0, `more` 0',D),
 ('1 Jan 13:10','`DISPUTE_CLAIM` account 0, dispute 0 about request 0, 30,000, posted on 1 January, statement 0',D),
 ('2 Jan 10:10','`PAYMENT` account 0, payment 0, 30,000',D),
 ('2 Jan 11:10','`DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 30,000',D),
 st('2 Jan 12:00','DISPUTE 15: `state` 2, `credited` 30,000; LEDGER 3: `posted_balance` −30,000; PARTY 189: `position` −30,000, `day_net` 0; PARTY 195: `position` 30,000, `day_net` 0, `last_net` 30,000'),
 ('2 Jan 12:10','`PAYOUT_REQUEST` account 0',D),
 st('8 Jan 00:00','LEDGER 3: `posted_balance` 0; PARTY 189: `position` −30,000; PARTY 195: `position` 30,000, `day_net` 0, `last_net` 0, `last_day` 21,190')])
S+=ex(5,'An extension through the wrong bank does not join','`R = 19`','A hotel raises its estimate. The extending request from bank 1 is refused with code 4 and adds nothing. The same amount from bank 3 joins (`LIFE-154`), and the charge of both stands under the first number.',[
 ('1 Jan 09:30','request: account 0, request 0, 10,000, estimate',E),
 ('1 Jan 10:10','request: account 0, request 1, 5,000, extends request 0, bank 1',D),
 st('1 Jan 11:00','APPROVAL 7: `hold` 10,000; APPROVAL 8: `state` 3, `response` 4'),
 ('1 Jan 11:10','request: account 0, request 2, 5,000, extends request 0',E),
 st('1 Jan 12:00','APPROVAL 7: `hold` 15,000'),
 ('2 Jan 10:10','`CLEARING` account 0, request 0, 15,000, part 0, `more` 0',D),
 st('2 Jan 11:00','APPROVAL 7: `posted` 15,000, `hold` 0, `acquirer` 3; APPROVAL 9: `posted` 0, `acquirer` 0; PARTY 193: `position` 15,000')])
S+=ex(6,'A request through the wrong bank uses no points','`R = 20`','Both requests are keyed in and prove nothing. The one from bank 2 gets code 4 and leaves the points alone, since the entry test is made of a request that is routed (`entry-limits-design.md` §2.2). The other costs `1 + 1 = 2` points.',[
 ('1 Jan 09:30','request: account 0, request 0, 10,000, keyed, bank 2',D),
 st('1 Jan 09:35','AUTH 1: `decision_log` `0x4`, `entry_points` 0'),
 ('1 Jan 09:40','request: account 0, request 1, 10,000, keyed',E),
 st('1 Jan 09:45','AUTH 1: `decision_log` `0x14`, `entry_points` 2')])
S+=ex(7,'A card number through the wrong bank','`R = 21`','The resolver finds the account by the number, whichever bank sent it. The request from bank 2 then gets code 4 and has used its request number: the repeat from bank 3 is no new request. The charge is posted, like that of every declined request, and is owed to bank 3.',[
 ('1 Jan 09:30','request: account 0, request 0, 10,000, bank 2',D),
 ('1 Jan 09:35','request: account 0, request 0, 10,000',D),
 st('1 Jan 09:38','AUTH 1: `decision_log` `0x4`'),
 ('1 Jan 09:40','request: account 0, request 1, 10,000',E),
 st('1 Jan 09:45','AUTH 1: `decision_log` `0x14`'),
 ('1 Jan 10:20','`CLEARING` account 0, request 0, 10,000, part 0, `more` 0',D),
 st('1 Jan 11:00','APPROVAL 7: `response` 4, `posted` 10,000, `acquirer` 3; PARTY 193: `position` 10,000; PARTY 194: `position` 0')])
S+=ex(8,'Days without a TICK before an account opens','`R = 19`. No TICK after 2 Jan 00:00 and before 6 Jan 00:00','A charge that nobody had requested is posted on 1 January and owed to the unassigned bank (`ACQUIRER-031`). The account opens on the 5th. The step of 6 January posts a purchase of the 5th and closes four days at once: the whole amount is the net of the last one, and `last_day` is the 5th (`ACQUIRER-040`). The positions do not ask when an account opened.',[
 ('1 Jan 10:10','`CLEARING` account 0, request 0, 10,000, part 0, `more` 0',D),
 st('2 Jan 00:00','APPROVAL 7: `acquirer` 4, `flags` 1; PARTY 194: `position` 10,000, `last_net` 10,000, `last_day` 21,184'),
 ('5 Jan 14:00','`ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15',D),
 ('5 Jan 16:10','request: account 0, request 1, 20,000',E),
 ('5 Jan 16:20','`CLEARING` account 0, request 1, 20,000, part 0, `more` 0',D),
 st('6 Jan 00:00','LEDGER 3: `opening_day` 6, `posted_balance` 30,000; PARTY 187: `position` −30,000, `day_net` 0, `last_net` −20,000; PARTY 193: `position` 20,000, `last_net` 20,000, `last_day` 21,188; PARTY 194: `position` 10,000, `last_net` 0')],opened=False)
t=rd(X); wr(X,t.rstrip('\n')+'\n\n'+S.rstrip('\n')+'\n')
ed(X,('an offer and a dispute | 18 |\n','an offer and a dispute | 18 |\n| BQ1 to BQ8 | records through a wrong bank, and the positions of the banks, beside what the other versions add | 19, 20 and 21 |\n'),
 ('RO1 to RO9 and OA1 to OA7 have `N = 4`','RO1 to RO9, OA1 to OA7 and BQ1 to BQ8 have `N = 4`'),
 ('From version 20 on "virtual card" is the number of class 3 of the account.','From version 20 on "virtual card" is the number of class 3 of the account. From version 19 on every record that names a merchant comes from the merchant\'s bank, unless the row names another.'))
ed(X,(', CD1 to CD23, PB1 to PB20, RO1 to RO9, OA1 to OA7 and BQ1 to BQ8 have',', CD1 to CD23, PB1 to PB20, RO1 to RO9, OA1 to OA7 and BQ1 to BQ8 have'))
J=sys.argv[1]+'/gym/card-year/third-model/joined/joined_rows.py'; t=open(J,encoding='utf-8').read()
for a,b in (('(CD|PB|RO|OA)','(CD|PB|RO|OA|BQ)'),('len(out) == 98','len(out) == 106'),
 ('''    n = r'([\\d,]+)'
''','''    n = r'([\\d,]+)'
    if m := re.fullmatch(f'(.*), bank {n}', cell):           # not its merchant's
        return lambda k: k.via(num(m[2]), reader(m[1])(k))
''')):
    if t.count(a)!=1: miss(J,t.count(a),a)
    t=t.replace(a,b)
open(J,'w',encoding='utf-8').write(t)
PD,PS='proof/proof-design.md','proof/proof-specs.md'
ed(PD,("**`card.issuer` writes one slot.** For a `REFUND` a test hands","**Take-backs, disputes, silent issuers, extensions, entry limits and numbers.** The examples BQ1 to BQ8 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well, each at its own version, run and judged as acquirer cases and counted apart from the 43 (`NC-GYM-CARD-PROOF-2361`).\n\n**`card.issuer` writes one slot.** For a `REFUND` a test hands"),within='## 29. ')
after(PS,'2342',('2361','When `card-year attack oracle` runs, at every scale, it shall run each of the examples BQ1 to BQ8 of `../rules/versions-together-examples.md` at the rules version that the example names as `NC-GYM-CARD-PROOF-2332` to `NC-GYM-CARD-PROOF-2335` state for an acquirer stream, and fail if it ran another number than 8.'),pre='PROOF-')
print('together bad',BAD[0])

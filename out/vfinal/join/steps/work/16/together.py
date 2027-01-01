D='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/rules/versions-together-examples.md'
t=open(D,encoding='utf-8').read()
def sub(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:80]); t=t.replace(a,b)
sub("| PB1 to PB8 | payments that come back beside payouts, refunds and disputes | 15 |\n","| PB1 to PB8 | payments that come back beside payouts, refunds and disputes | 15 |\n| RO1 to RO8 | an offer beside refunds, take-backs, estimates and a silent issuer | 16 and 17 |\n")
sub("M1 to M8, X1 to X5, CD1 to CD9 and PB1 to PB8 have `N = 4`","M1 to M8, X1 to X5, CD1 to CD9, PB1 to PB8 and RO1 to RO8 have `N = 4`")
sub('that `stand-in-complete-examples.md` and `entry-limits-examples.md` name. ','that `stand-in-complete-examples.md` and `entry-limits-examples.md` name. `OFFERS` is 0 but in RO1 to RO8. ')
HEAD='| When | Record | Outcome |\n|---|---|---|\n'
OPEN='| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 1, rate 3,650 | dropped |\n'
PROMO='| 1 Jan 10:10 | `RATE_OFFER` account 0, promotional at 730, least 10,000, window 1, further 6 | dropped |\n'
DEFER='| 1 Jan 10:10 | `RATE_OFFER` account 0, deferred, least 10,000, window 1, further 6 | dropped |\n'
def buy(d,n,x): return f'| {d} 10:10 | request: account 0, request {n}, {x} | **emitted** |\n| {d} 10:20 | `CLEARING` account 0, request {n}, {x}, part 0, `more` 0 | dropped |\n'
two=OPEN+PROMO+buy('10 Jan',0,'9,000')+buy('12 Jan',1,'60,000')+'| 10 Feb 10:10 | `PAYMENT` account 0, payment 0, 2,500 | dropped |\n'
ref=lambda d,of,x: f'| {d} 10:10 | `REFUND` account 0, refund 0 of {of}, {x} | dropped |\n'
back=lambda d,x: f'| {d} 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, {x}, reason 1 | dropped |\n'
st=lambda d,x: f'| **{d}** | **state** | {x} |\n'
out='''
## An offer beside refunds, estimates and a silent issuer

Account 0 has the standard rate 3,650 and one offer, whose window is 2 January to 1 February and whose last day is 1 August. A purchase of 9,000 is below its least amount and standard, one of 60,000 belongs to it. So the statement of 1 February has the parts 9,000 and 60,000, and a minimum of 2,500, which goes to the offer first. The OFFER slot and the OFFER_STATEMENT slots of account 0 stand behind its PAYMENT and HISTORY slots.
'''
def ex(name,title,run,text,rows):
    global out
    out+=f'\n### {name}. {title}\n\nRun: {run}.\n\n{text}\n\n{HEAD}{rows}'
ex('RO1','The goods of the offer go back, and the minimum pays the other debt','`R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`',
 'The refund takes the whole offer part off the statement. The 2,500 that had paid for it now pay for the standard part (`OFFER-122`, `OFFER-123`), of which 6,500 are left on the due day: `6,500 × 23 + 6,500 × 6 = 188,500` cent-days, 188 cents. `offer_paid` has the refund in it. A program that takes the refund off the offer balance alone is left with a credit of 2,500 beside a debt of 9,000.',
 two+st('10 Feb 11:00','LEDGER 3: `posted_balance` 66,500; OFFER {O}: `offer_balance` 57,500')+ref('12 Feb','request 1','60,000')+st('12 Feb 11:00','LEDGER 3: `posted_balance` 6,500; OFFER {O}: `offer_balance` 0')
 +st('2 Mar 00:00','STATEMENT 7: `interest_sum` 188,500, `new_balance` 6,688; OFFER_STATEMENT {Z2}: `offer_paid` 60,000, `offer_balance` 0, `offer_interest_sum` 0'))
ex('RO2','The same refund, taken back the next day','`R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`',
 'Both balances are again what they were (`OFFER-127`). On the due day 57,500 of the offer part and 9,000 of the standard part are open. The refund stood on one day, 12 February, and for it the offer part costs nothing (`OFFER-129`): `57,500 × 23 + 57,500 × 6 − 57,500 = 1,610,000`, which at 730 are 322 cents. The standard part was no lower on that day: `9,000 × 23 + 9,000 × 6 = 261,000`. A program that forgets the day shows 1,667,500.',
 two+ref('12 Feb','request 1','60,000')+back('13 Feb','60,000')+st('13 Feb 11:00','REFUND 19: `state` 2; LEDGER 3: `posted_balance` 66,500; OFFER {O}: `offer_balance` 57,500')
 +st('2 Mar 00:00','STATEMENT 7: `interest_sum` 261,000, `new_balance` 67,083; OFFER_STATEMENT {Z2}: `offer_paid` 2,500, `offer_balance` 57,822, `offer_interest_sum` 1,610,000'))
ex('RO3','A take-back after the next statement','`R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 62`',
 'The refund of 1 March comes after the test of 24 February and before the cut. The offer keeps the 322 cents that its days until then have cost. The take-back of 2 March falls into the next cycle, so all of the 60,000 is a new debit of the offer (`OFFER-128`), and the 2,500 stay with the standard balance. `offer_purchases` stays 0: nothing was bought.',
 two+ref('1 Mar','request 1','60,000')+st('2 Mar 00:00','LEDGER 3: `posted_balance` 7,080; OFFER {O}: `offer_balance` 322; OFFER_STATEMENT {Z2}: `offer_paid` 60,000, `offer_interest_sum` 1,610,000')
 +back('2 Mar','60,000')+st('2 Mar 11:00','LEDGER 3: `posted_balance` 67,080; OFFER {O}: `offer_balance` 60,322, `offer_purchases` 0'))
ex('RO4','A refund in the cycle of its purchase','`R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`',
 'All of the refund is a new part, and it comes off the offer (`OFFER-124`). `offer_purchases` stays what was posted, and the statement shows the refund in `offer_paid`.',
 OPEN+PROMO+buy('12 Jan',0,'60,000')+ref('15 Jan','request 0','20,000')+st('15 Jan 11:00','REFUND 19: `new_part` 20,000; LEDGER 3: `posted_balance` 40,000; OFFER {O}: `offer_balance` 40,000, `offer_purchases` 60,000')
 +st('2 Feb 00:00','OFFER_STATEMENT {Z1}: `offer_balance` 40,000, `offer_purchases` 60,000, `offer_paid` 20,000'))
ex('RO5','A refund that names no purchase','`R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 61`',
 'It is one of the standard balance, although the purchase of the offer is the larger one.',
 two+ref('12 Feb','no request','4,000')+st('12 Feb 11:00','LEDGER 3: `posted_balance` 62,500; OFFER {O}: `offer_balance` 57,500'))
ex('RO6','Interest accrued on goods that went back','`R = 16`, `OFFERS = 1`, `F = 1`, `DAYS = 215`',
 'Interest is deferred. The 60,000 accrue on 30 days until they are refunded, the 20,000 on 38 days until 19,999 of them are paid, and one cent on 164 days to the last: `60,000 × 30 + 20,000 × 38 + 1 × 164 = 2,560,164`. The refund leaves the sum (`OFFER-133`), so the one cent brings 2,560 of interest. The other reading of `second-rate-design.md` §17 takes `60,000 × 30` off and charges 760.',
 OPEN+DEFER+buy('12 Jan',0,'60,000')+buy('13 Jan',1,'20,000')+ref('11 Feb','request 0','60,000')+st('11 Feb 11:00','LEDGER 3: `posted_balance` 20,000; OFFER {O6}: `offer_balance` 20,000, `accrued_sum` 2,380,000')
 +'| 20 Feb 10:10 | `PAYMENT` account 0, payment 0, 19,999 | dropped |\n'+st('2 Aug 00:00','STATEMENT 12: `new_balance` 2,561; OFFER {O6}: `state` 2; OFFER_STATEMENT {Z67}: `accrued_sum` 2,560,164'))
ex('RO7','An estimate that an extending request lifts over the least amount','`R = 16`, `OFFERS = 1`, `DAYS = 61`',
 'The first approval asked for 5,000, and with the 8,000 that extend it for 13,000 when its clearing is posted. The purchase belongs to the offer (`OFFER-040`). A program that holds the first request against the least amount of 10,000 leaves it on the standard balance. `flags` is `IN_OFFER`.',
 OPEN+PROMO+'| 10 Jan 10:10 | request: account 0, request 0, 5,000, estimate | **emitted** |\n| 11 Jan 10:10 | request: account 0, request 1, 8,000, extends request 0 | **emitted** |\n| 12 Jan 10:20 | `CLEARING` account 0, request 0, 13,000, part 0, `more` 0 | dropped |\n'
 +st('12 Jan 11:00','APPROVAL 11: `request_amount` 13,000, `flags` 16, `posted` 13,000; OFFER {O7}: `offer_balance` 13,000'))
ex('RO8','The network approves in the window, and the clearing comes after it','`R = 17`, `OFFERS = 1`, `DAYS = 61`',
 'The issuer is silent for three requests of 10 January that are cleared on 3 February, after the window. The first is reported and the third gets the issuer\'s late yes, response 12: both are confirmed, and their requests decide. The second is not reported, so its clearing decides, and it is standard (`OFFER-041`). In `flags`, 4 is `AFTER_END`, 16 `IN_OFFER` and 32 `UNREPORTED`.',
 OPEN+PROMO+''.join(f'| 10 Jan 10:1{i} | request: account 0, request {i}, 12,000, `answer_ms` never | **emitted** |\n' for i in range(3))
 +'| 10 Jan 10:20 | `ADVICE` account 0, request 0, 12,000 | dropped |\n| 10 Jan 10:21 | `LATE_ANSWER` account 0, request 2, 12,000 | dropped |\n'+''.join(f'| 3 Feb 10:2{i} | `CLEARING` account 0, request {i}, 12,000, part 0, `more` 0 | dropped |\n' for i in range(3))
 +st('3 Feb 11:00','APPROVAL 11: `response` 6, `flags` 20; APPROVAL 12: `response` 6, `flags` 33; APPROVAL 13: `response` 12, `flags` 20; LEDGER 3: `posted_balance` 36,000; OFFER {O7}: `offer_balance` 24,000'))
for k,v in {'O':211,'Z2':215,'Z1':214,'O6':293,'Z67':302,'O7':209}.items(): out=out.replace('{%s}'%k,str(v))
open(D,'w',encoding='utf-8').write(t.rstrip('\n')+'\n'+out)

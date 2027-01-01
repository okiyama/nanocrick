import re
P='docs/intent/gym/card-year/rules/versions-together-examples.md'; s=open(P).read()
T={
1:"The cardholder claims 30,000 of 1 January, pays the balance and has no credit while the claim is open. The asked payout of the 10th falls on 15 March, the day on which the dispute lapses in the cardholder's favour. The disputes come first (`PAYOUT-036`), so the credit of that day is paid out: 30,000. A program that pays before the lapse finds a balance of 0, ends the request and leaves 30,000 on the account.",
2:"The credit of the dispute goes out on 7 January. The refund that follows names the same purchase, whose 30,000 the bank has already given back, so it takes nothing off (`DISP-156`): `debit` 30,000, and no debt and no second credit. Its take-back then adds nothing either, since it adds only what the refund took off (`PAYOUT-039`).",
3:"Statement 2 closes on 1 March with 100,000, due on 24 March (day 21,267). The refund stands on 5 March only. Nothing is paid, so interest counts from the cut: 23 days from 2 to 24 March at 100,000, less the one day on which the refund stood (`PAYOUT-136`), 2,200,000. Nothing is past due: the minimum is asked only of what a refund never took off. A program that forgets the day shows 2,300,000, and one that leaves the refund on the statement shows 0.",
4:"The refund stands on the due day, 24 March, so the statement counts as paid in full (`PAYOUT-137`), and the next day's take-back does not open it again: no interest and nothing past due, and 100,000 owed in the new cycle. A program that judges the due day again from the table of the 26th charges 2,300,000.",
5:"An estimate of 140,000 is approved against a limit of 100,000 and a credit of 50,000, and its hold lasts thirty days (rules version 13). On 23 January, after an ordinary hold would have ended, the room is `100,000 − 140,000 = −40,000`: 10,000 of the 50,000 go out, and the payout is marked as held back. The clearing then ends at the limit. A program that ends the hold after seven days pays 50,000, and the clearing leaves 140,000 owed.",
6:"The refund lowers what the dispute can still credit (`DISP-164`); its take-back raises it again (`PAYOUT-140`). The verdict then credits the whole 60,000. A program that leaves `refunded` at 60,000 credits nothing, and the cardholder wins the dispute and owes the purchase.",
7:"The same records with the verdict before the take-back. The dispute credits nothing, since the refund has returned the money, and nothing judges it again afterwards: the cardholder owes 60,000. Section 17 of `credit-balance-design.md` names the other value.",
8:"The statement of 1 February is not paid by its due day, so February charges 50,000 for 28 days, 920, and the payment of 60,000 leaves a credit of 9,080 on the statement of 1 March. The purchase of 90,000 on 5 March stands for ten days, on which `90,000 − 9,080` are owed: 809,200 cent-days, 532 of interest. The statement of 1 April would be the second in credit, so the credit goes out at that close, after the interest (`PAYOUT-036`): 8,548. A program that pays before the interest sends 9,080 and leaves a statement of 532."}
for i,t in T.items():
    assert s.count(f'TEXT{i}\n')==1; s=s.replace(f'TEXT{i}\n',t+'\n')
a=s.index('### CD3'); b=s.index('### CD4'); s=s[:a]+s[a:b].replace('STATEMENT 6:','STATEMENT 7:')+s[b:]
a=s.index('### CD8'); h=s[a:]
h=h.replace('`DAYS = 91`','`DAYS = 92`'); L=h.rstrip('\n').split('\n'); body=[x for x in L if re.match(r'\| \**\d',x)]; head=L[:L.index(body[0])]
pick=lambda k:[x for x in body if k in x]
rows=pick('31 Dec')+pick('| 10 Jan')+pick('1 Mar 10')+['| **2 Mar 00:00** | **state** | STATEMENT 7: `new_balance` −9,080, `interest_sum` 1,400,000 |']+pick('| 5 Mar')+pick('15 Mar')+['| **2 Apr 00:00** | **state** | STATEMENT 8: `new_balance` 0, `interest_sum` 809,200; PAYOUT 39: `state` 1, `amount` 8,548, `day` 21,275, `cycle` 3, `marks` 0; LEDGER 3: `posted_balance` 0 |']
s=s[:a]+'\n'.join(head+rows)+'\n'
open(P,'w').write(s)

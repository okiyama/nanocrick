import re
J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/model-task/PART-2.md'
R='/tmp/claude-1000/s/932045526554/scratchpad/join/line13/docs/intent/gym/card-year/rules/'
p=open(J,encoding='utf-8').read(); W=open(R+'entry-limits-waiting-examples.md',encoding='utf-8').read(); S=open(R+'stand-in-complete-examples-waiting.md',encoding='utf-8').read()
A=dict(re.findall(r'^### (.*?)\n\n(.*?)(?=\n\n|\Z)',p[p.index('## Annex A'):p.index('## Annex B')],re.M|re.S))
B=dict(re.findall(r'^### (.*?)\n\n(.*?)(?=\n\n|\Z)',p[p.index('## Annex B'):],re.M|re.S))
def table(t,day=()):
    return t.strip()
M=[('the first part ends every approval by the network',"A first part leaves the rest of an approval by the network held",7,'',
 "20,000 are approved by the network and reported. The first part takes 12,000 and is not the last, so 8,000 stay held (`LIFE-086`), and `100,000 − 12,000 − 8,000 = 80,000` are left to buy with. A program that ends such an approval with its first part shows 88,000."),
('a reversal that waited for the advice ends the approval',"A partial reversal waits for the advice and leaves the rest held",7,'',
 "5,000 of 20,000 are taken back before the network's report. The step finds both: the report opens the approval with 20,000, and the same step leaves 15,000 held (`LIFE-119`, `LIFE-086`). A program that takes a reversal before the report as the end of the approval holds nothing."),
('a purchase charged before its advice bears no interest',"A purchase charged before its advice bears interest",8,'',
 "The charge posts 20,000 without an approval (`LIFE-080`). The day adds what is posted, whoever approved it (`INTEREST-031`): `20,000 × 1` cent-days."),
('the refund comes off the money of the step first',"One step posts, credits a refund and closes a day",9,' No TICK after 2 Jan 23:00 and before 3 Jan 01:00.',
 "1 January ends with 5,000 posted and adds 5,000. The step of 3 Jan 01:00 posts 3,000, credits 2,000 and closes 2 January. Of its money `u = min(3,000, 8,000 − 2,000) = 3,000` is owed from the end of the step on only (`REFUND-086`), so 2 January adds `8,000 − 2,000 − 3,000 = 3,000` (`REFUND-085`), and the sum is 8,000. A program that takes the refund off the money of the step first has `u = 1,000` and a sum of 10,000."),
('no-approval counts as not posted',"A refund of a purchase that was charged without an approval",9,'',
 "20,000 are posted, so the refund finds something posted, with an approval or without one (`REFUND-041`): `marks` is 0, and all 5,000 are of the running cycle."),
('a bad token marks the block',"A bad number does not mark a block",17,'',
 "The request with the number of a token that was never issued gets code 9, and the issuer sees no purchase (`STANDIN-125`). The block goes on and is at its second day on 2 January with its 10,000. A program that takes this answer for a sign of the issuer ends the block at midnight."),
('the block is compared after reversals',"A block is compared by what was approved, not by what is left",17,'',
 "The network approved 20,000, and the issuer knows the purchase with 20,000, of which 5,000 were taken back. The comparison takes the 20,000 on both sides (`STANDIN-151`): no break."),
('a late yes uses points',"A late yes uses no points",20,'',
 "The network answered a typed purchase of 10,000. The yes of the issuer that comes after it uses none of the points either (`STANDIN-132`, `ENTRY-013`).")]
out=['''# rules — Worked Examples Where Rules of Several Versions Meet

Each example here needs the rules of two or more rules versions at once, so that the models of one version cannot play it. Every value follows from the requirement lines of the versions; no example adds a rule. The two models that have every version, `gym/card-year/third-model/joined/joined_a.py` and `joined_b.py`, give every value below. `joined_rows.py` in that folder reads the tables of this page, and raises each value by one, one at a time, and sees that the example then disagrees.

| Examples | Show | Rules version |
|---|---|---|
| M1 to M8 | single sentences that no example of their own version holds fast | 7, 8, 9, 17 and 20 |
| W01 to W11 | what a virtual card gets back with reversals and clearing in parts | 20 |
| T1 to T14 | reversals beside an issuer that answers late or never | 17 |
| U1 | a request with a wrong proof while the issuer is silent | 17 |

**Common to all examples**, unless one says otherwise:

- `A = 2`, `START_DAY = 21,184` (1 January 2028), `DAYS = 31`, `I = 4`, `RUN_TAG = 1`, `HOLD_DAYS = 7`, `D = 0`, and the parameters of stand-in and of entry limits that `stand-in-complete-examples.md` and `entry-limits-examples.md` name. M1 to M8 have `N = 4`, `LATE_FEE_FIRST = 0`, `LATE_FEE_REPEAT = 0` and `F = 0`; the others `N = 20`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100` and `F = 4`. The line "Run" names `R` and what else differs.
- The slots of account 0 are AUTH 1, LEDGER 3, `statement(0, 0)` 5 and APPROVAL `7 + n` for request `n`. With `N = 4` and `F = 1` the REFUND slot of account 0 is 15.
- A TICK stands at 1 January 00:00 and at every full hour after it, before any other record of that instant, and a CHECKPOINT after each one at 00:00. They are not listed.
- "Request:" stands for the two authorization legs, which go to issuer 1. They read the chip and carry the correct value for it, unless the row names another entry; `answer_ms` is 0 where the row names none, and "never" is 4,294,967,295. From version 20 on "virtual card" is the number of class 3 of the account.
- "Dropped" means accepted without output, "**emitted**" that the decision leg went out, and "refused" two dead letters of reason 11. A row **state** gives fields after every record above it and every TICK up to its time.
- `REVERSAL` states the total taken back so far. `state` is 1 open, 2 cleared, 3 declined, 4 expired and 5 reversed. In `legs`, 1 is the record leg, 4 the report and 32 a reversal; in `flags`, 1 is `NO_APPROVAL`, 2 `OVER_CLEARED`, 4 `AFTER_END` and 32 `UNREPORTED`.

## Single sentences
''']
for i,(key,title,r,more,words) in enumerate(M,1):
    f=', `F = 1`' if r==9 else ''
    out.append(f"### M{i}. {title}\n\nRun: `R = {r}`{f}.{more}\n\n{words}\n\n{table(A[key])}\n")
out.append('''## What a virtual card gets back with reversals and parts

A part and a reversal change the use of an approval, and `ENTRY-029` moves the amount left by the opposite of that change, as one sum for each approval and step. What version 7 says of the hold is taken as it stands: the step confirms with the whole amount, posts what is not posted, lowers the hold to the rest, and ends what has no rest. In each example one account has credit enough and one virtual card with a limit of 10,000, reusable unless the table says otherwise. The run has `R = 20`.
''')
for m in re.finditer(r'^## (W\d+)\. (.*?)\n\n(.*?)\n\n\|',W,re.M|re.S):
    out.append(f"### {m[1]}. {m[2]}\n\n{m[3].replace(chr(10),' ').replace('as in E27.','as in E27 of `entry-limits-examples.md`.')}\n\n{table(B[m[1]])}\n")
i=W.index('## What the two leave open'); o=W[i:].split('\n- ')[1:]
out.append("### What reversals and virtual cards leave open\n\n"+'\n'.join('- '+x.strip().replace('**Rule 3 and the state 5.**','**Rule 3 of `entry-limits-design.md` §5 and the state 5.**') for x in o)+'\n')
out.append('''## A shop that hears nothing takes its request back

The source gives the shop's side a general duty: when the answer cannot be delivered, the request is reversed in full. The run has `R = 17`, account 0 a limit of 50,000, and the purchase is one of 20,000 at 1 January 09:30, request 0. In T1 to T6 the issuer answered in time and the answer was lost on the way to the shop. In T7 to T14 the issuer is silent or late, the network approves and counts 20,000, and its answer does not reach the shop.
''')
T=dict((m[1],[c.strip() for c in m[0].strip().strip('|').split(' | ')]) for m in re.finditer(r'^\| ([TU]\d+) \|.*$',S,re.M))
title={'T1':'Taken back within the hour','T2':'Taken back after the step','T3':'The reversal overtakes the request','T4':'The reversal is lost','T5':'Taken back and charged all the same','T6':'The issuer had refused',
'T7':'Taken back before the report','T8':'Taken back after the report','T9':'Taken back after a late yes','T10':'The network refused','T11':'The report comes after the end of the block','T12':'Approved beyond the log','T13':'Taken back and asked again','T14':'Neither a reversal nor a report'}
words={'T1':'One step opens the hold and frees it.','T2':'The hold is freed one step later.','T3':'The reversal stands in the approval\'s slot and waits for the request. The values are those of T1.',
'T4':'Nothing but its term ends the hold.','T5':'A charge always posts and is flagged: nothing was left to claim, so `flags` is `4 + 2 = 6`.','T6':'There is nothing to free.',
'T7':'The reversal waits, and the report leaves no hold behind. The network\'s count does not go back: the block still counts 1 and 20,000, so `50,000 − 20,000 = 30,000` is left for its first day. The limits bound what the network promised in the issuer\'s name. A shop that takes a purchase back gives the promise up, and the network could count it back; nothing read says that it does. The error is towards fewer approvals and ends with the block.',
'T8':'`REVERSED` stands beside `response` 6.','T9':'Until the step the 20,000 are reserved, so the request for 40,000 is refused. `recon_breaks` stays 0, since the late yes and the record agree, and `REVERSED` stands beside `response` 12.',
'T10':'The shop, told nothing, reverses what the network had refused (`response` 7).','T11':'An answer in time to another request ends the block at midnight, before any report. The mark and `REVERSED` stand together in the end, so an invariant that wants `flags` 0 on a reversed approval leaves bit 5 out.',
'T12':'The seventeenth request of an hour has no entry in the log: the shop hears nothing in any case, and reverses. The reversal does not mend the count, and the block ends with a break.',
'T13':'The shop asks again as request 1, late as well. The network counts both, 40,000 on the first day, and the reversal of request 0 frees request 0 alone.',
'T14':'No report comes either. The approval is `PENDING` for good and marked at the end of the block. It has no hold, so there is nothing to free.'}
for k in title: out.append(f"### {k}. {title[k]}\n\n{words[k]}\n\n{table(B[k])}\n")
out.append('''## A failed check while the issuer is silent

### U1. A wrong value, and a late answer that names it

The run has `R = 17`. The value that proves the card is wrong, in a request with an `answer_ms` of 9,000. It is a dead letter before the network or the issuer sees it: no log entry, no count, no sum, no block, and its number stays free. Nine seconds later a late answer names it all the same, finds entry 0 and has no effect, as when nothing was asked (S82 of `stand-in-complete-examples.md`). An open block is not marked by such a request either, in time or late: nobody answered it. The genuine request with the same number is answered as if nothing had come before it, and in time it marks.

'''+table(B['U1'])+'\n')
open(R+'versions-together-examples.md','w',encoding='utf-8').write('\n'.join(out))

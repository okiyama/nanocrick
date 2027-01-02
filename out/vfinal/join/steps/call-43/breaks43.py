"""Call 43: the entries B-124 onward of gym/card-year/BREAKS.md, put before "## Surviving mutants".
python3 breaks43.py <worktree>      once; it refuses a file that has B-124 already."""
import sys
import textwrap

EX = '`docs/intent/gym/card-year/rules/versions-together-examples.md`'
CB = '`docs/intent/gym/card-year/rules/credit-balance-design.md`'
PD = '`docs/intent/gym/card-year/rules/payments-design.md`'
NOTE = 'documents and joined models only, no Rust program has these rules'
HERE = 'beside the report `out/vfinal/join/steps/call-43/REPORT.md` of branch `cc/notes-27-dec`'
JOINED = '`JOINED=<clone>/gym/card-year/third-model/joined`'
E = [
    ('B-124 Two claims were won while refunds stood, more was posted, and a take-back took the new part for money that had been there',
     'rules text', 'open (a limit named in the text with its price)',
     'after a take-back the account owes what it would owe had the refund never come (NC-GYM-CARD-RULES-PAYOUT-143)',
     'a second reading of NC-GYM-CARD-RULES-PAYOUT-152, with a case built by hand. No seeded run of that reading reached it; of the runs of `dense43.py` beside this entry @CD26RUNS@',
     'the example CD26 of ' + EX + ', on either joined model; or `python3 scale43.py` with ' + JOINED + ', which plays it with and without the refund that goes. The scripts of this entry and of B-125 to @LAST@ lie ' + HERE,
     'CD26: 200,000 posted, 150,000 and 50,000 in dispute, refunds of 100,000 and 200,000; both claims are won and credit nothing, 100,000 more are posted, and the second refund goes. '
     'Expected, 100,000 owed, as on the account to which that refund never came. Observed, 50,000: 50,000 cents for the cardholder, against the issuer. With one step a day the same',
     'no slot holds what was posted to the purchase when a dispute ended. NC-GYM-CARD-RULES-PAYOUT-152 takes the least of what is posted now and of the `posted_then` of the refunds of a later day, '
     'so where no refund came later a part that was posted since counts as if it had been there',
     'none. ' + CB + ' §17, item 11, names the limit, its price and a cure of one field on the DISPUTE slot',
     'none. CD26 states what the rules give, not what would be right'),
    ('B-125 Refunds of one day were played again in the order of their numbers, which the sender chooses',
     'rules text', 'mitigated (corrected with this entry; ' + NOTE + ')',
     'after a take-back the account owes what it would owe had the refund never come (NC-GYM-CARD-RULES-PAYOUT-143)',
     'a second reader\'s draw `rlate.py`, seeds 520824 and 521030, rules version 14, and a case built by hand',
     'in a clone at `495191fe`, the records of the example CD24 of ' + EX + '; or, with ' + JOINED + ' of this tree, `python3 rlate.py old 520000 3000`, which plays each run by the numbers and by the stamps and names the two seeds',
     'CD24: two refunds of 100,000 on one day, the one with the higher number first, a claim of 100,000 between them, and a third refund of that day that is taken back. '
     'Expected, `refunded` 100,000, nothing credited when the claim is won, 100,000 owed. Observed, `refunded` 0, 100,000 credited, 0 owed: 100,000 cents against the issuer. Seed 520824 ends 100,000 cents away, seed 521030 10,000',
     'NC-GYM-CARD-RULES-PAYOUT-146 ordered the refunds of one day by `posted_then` and then by slot id, while NC-GYM-CARD-RULES-PAYOUT-151 places a claim among them by its stamp',
     'NC-GYM-CARD-RULES-PAYOUT-146 orders them by `posted_then`, then by `refund_s`, then by slot id; both joined models. Of the 3,000 seeds from 520000 these two and no other end otherwise than before',
     'the examples CD24 and CD25 of ' + EX + ', on both joined models; the misreading "refunds of one day are played by their numbers" of `joined_misread.py` is noticed by CD24 in either model. No Rust test'),
    ('B-126 A step that comes late credits refunds and lets a dispute lapse on a day before theirs, and the play again puts the lapse first',
     'rules text', 'open (a limit named in the text with its price)',
     'after a take-back the account owes what it would owe had the refund never come (NC-GYM-CARD-RULES-PAYOUT-143)',
     'a second reading of ' + CB + ' §17, item 11, with a case built by hand; no seeded run has a lapse and a late step beside a take-back',
     'the example CD27 of ' + EX + ', on either joined model; or `python3 scale43.py` as in B-124',
     'CD27: 200,000 posted; 50,000 claimed on 3 January lapse on 15 March, 150,000 stay in dispute. No step from 15 to 18 March. The step of the 18th credits refunds of 100,000 and of 50,000 and then lets the 50,000 lapse. '
     'The first refund goes, 100,000 more are posted, and the 150,000 are won. Expected, 150,000 credited and 50,000 owed. Observed, 100,000 credited and 100,000 owed: 50,000 cents against the cardholder',
     'a lapse is credited on the closed day on which it lapsed (NC-GYM-CARD-RULES-DISP-066) and a refund on the last day of its step (NC-GYM-CARD-RULES-REFUND-036), and NC-GYM-CARD-RULES-PAYOUT-146 orders what it plays by these days',
     'none. ' + CB + ' §17, item 11, names the limit, its price and the cure it shares with B-114 and B-124',
     'none. CD27 states what the rules give, not what would be right'),
    ('B-127 A claim from before the payment that came back was judged again, by a cycle that its own credit had made free',
     'rules text', 'mitigated (corrected with this entry for a return in one step; B-135 is what stays open; ' + NOTE + ')',
     'after a payment came back the sum is that of the account without the payment (NC-GYM-CARD-RULES-PAY-213)',
     '`joined_payouts.py without`, seed 703099, rules version 15, in a second reader\'s 6,000 runs',
     'in a clone at `495191fe`: `python3 gym/card-year/third-model/joined/joined_payouts.py without 1 703099 15` names the run wrong; or the records of the example PB21 of ' + EX,
     'PB21: 30,000 claimed on 6 February while interest runs, 100,000 paid on the 25th, 15,000 found wrong on the 26th, the 100,000 back on the 27th. Expected, `SET_ASIDE` clear and 37,131 owed on 2 April, as without the payment. '
     'Observed, `SET_ASIDE` set and 36,693: 438 cents for the cardholder, against the issuer. After the correction the seed still ends 171 cents away from the run without the payment; they are B-136',
     'NC-GYM-CARD-RULES-PAY-201 judged again every claim of a cycle whose test the return turned, with the cycle as it stands now. The credit of the dispute itself had made the start of the cycle free, '
     'so a claim that found interest running, with the payment and without it, was set aside',
     'NC-GYM-CARD-RULES-PAY-201 judges again only a dispute whose `opened_on` is not before the least `credited_day` of the payments that the step takes back; both joined models',
     'the example PB21 of ' + EX + ', on both joined models; the misreading "a claim from before the payment is judged again" of `joined_misread.py` is noticed by PB21 in either model. No Rust test'),
    ('B-128 Two invariants called a right table wrong after a take-back',
     'rules text', 'mitigated (corrected with this entry; documents only, no checker is built from these lines)',
     'DV8 and VR1 hold at every barrier of a right program (NC-GYM-CARD-RULES-DISP-131, NC-GYM-CARD-RULES-DISP-164, NC-GYM-CARD-RULES-PAYOUT-078)',
     'a second reading of the lines beside the examples CD17, CD18 and CD23',
     'with ' + JOINED + ': `OLD=1 python3 lines_rows.py` evaluates the lines as they stood at `495191fe` at every TICK of the examples on joined model A and names CD18 and CD23 for DV8, CD2 and CD17 for VR1',
     'expected, no violation on a right table. Observed, DV8 fails where a take-back sets the `refunded` of an ended dispute (CD18: 100,000 to 50,000), and VR1 where a refund that was taken back keeps its `debit` (CD17: 100,000). 0 cents',
     'NC-GYM-CARD-RULES-PAYOUT-147 sets `refunded` of ended disputes and NC-GYM-CARD-RULES-PAYOUT-143 lets a `debit` outlive its refund, and the lines that forbid both were not read again',
     'NC-GYM-CARD-RULES-DISP-069 and NC-GYM-CARD-RULES-DISP-131 allow `refunded` to differ when a refund of the purchase is taken back between the two barriers; '
     'NC-GYM-CARD-RULES-PAYOUT-078 lets a refund that was taken back keep its `debit`',
     '`python3 lines_rows.py` without `OLD` names none of @LINESN@ examples and cases for the two lines as they now stand (the sum of B-137 read from the slots apart), and they named nothing at any TICK of the fresh runs of the report. That script lies beside it; no check of the repository reads these lines. No Rust test'),
    ('B-129 The invariant of payouts read `stays` as a number without a sign',
     'rules text', 'mitigated (corrected with this entry; documents only)',
     'nobody is paid out more than came in (VC12, NC-GYM-CARD-RULES-PAYOUT-092)',
     'a second reading of the line; nothing was run',
     'in a clone at `495191fe` NC-GYM-CARD-RULES-PAYOUT-092 has "`REFUND.stays` (`u32` at byte 36)", beside `i32` in NC-GYM-CARD-RULES-PAYOUT-024',
     'expected, the −100,000 of the example CD17 lowers what came in. Observed, read as the line says it is 4,294,867,296, and the invariant holds for any payout. 0 cents',
     'the line was not changed when `stays` got its sign',
     'the line says `i32`, also below 0',
     'none by a check of the repository; `broken` of `joined_payouts.py` reads the field with its sign. No Rust test'),
    ('B-130 A line and a term said that the stamp of a refund decides nothing',
     'rules text', 'mitigated (corrected with this entry; documents only)',
     'two streams that differ in the `timestamp_ns` of one record give the same, but for the stored second, unless the record is of a dispute (NC-GYM-CARD-RULES-DISP-148)',
     'a second reader\'s `stamp.py`: the example CD22 with the stamp of its first refund changed from 02:10 to 05:15 and its place in the stream kept',
     '`python3 stamp.py` with ' + JOINED + '; it lies beside `out/vfinal/join/steps/call-42-READER.md` of branch `cc/notes-27-dec`, in `call-42-reader/`',
     'expected by the line, equal tables but for `refund_s`. Observed, the claim of 05:10 credits 0 and not 100,000, and 200,000 are owed and not 100,000',
     'NC-GYM-CARD-RULES-PAYOUT-151 compares `claim_s` with `refund_s`, and since this entry NC-GYM-CARD-RULES-PAYOUT-146 orders refunds by `refund_s`; the line and the term "Day received" of ' + CB + ' §2 were not read again',
     'NC-GYM-CARD-RULES-DISP-148 names a `REFUND` that names an approval among its exceptions from version 14 on, and the term says what the stamp of a refund decides',
     'none'),
    ('B-131 A claim that was cut while a refund stood stays cut when the refund is taken back',
     'rules text', 'open (a limit named in the text with its price)',
     'after a take-back the account owes what it would owe had the refund never come (NC-GYM-CARD-RULES-PAYOUT-143)',
     'a second reader\'s case `cutclaim.py`, built by hand. The seeded runs put such a run aside as another answer to a claim and judge it by nothing',
     'the example CD28 of ' + EX + ', on either joined model',
     'CD28: 100,000 bought, 60,000 refunded, the whole 100,000 claimed two hours later, the refund taken back, the claim won. Expected, 100,000 credited and nothing owed, as without the refund. '
     'Observed, `disputed` 40,000, 40,000 credited, 60,000 owed: 60,000 cents against the cardholder. A second claim about the purchase is a duplicate',
     'NC-GYM-CARD-RULES-DISP-053 cuts `disputed` to what is left when the claim comes, no line raises it afterwards (NC-GYM-CARD-RULES-DISP-131), and NC-GYM-CARD-RULES-DISP-049 refuses the second claim. Older than the play again',
     'none. ' + CB + ' §17, item 7, names the limit and its price',
     'none. CD28 states what the rules give, not what would be right'),
    ('B-132 No invariant held what a credited refund says was posted when it came',
     'rules text', 'mitigated (corrected with this entry; documents only)',
     'VR7 names the bytes of a credited refund that never change (NC-GYM-CARD-RULES-PAYOUT-079), and `posted_then` never changes (NC-GYM-CARD-RULES-PAYOUT-046)',
     'a second reading of the line; nothing was run',
     'in a clone at `495191fe`, NC-GYM-CARD-RULES-PAYOUT-079 lists bytes 28 to 31 of a refund that was credited at the earlier barrier, and not 32 to 35',
     'expected, a program that changes `posted_then` of a credited refund between two barriers breaks an invariant. Observed, it breaks none, and every later take-back of a refund of that purchase is played from a wrong figure. 0 cents in any run',
     'the field is new with the play again, and the line was not read again',
     'the line has bytes 28 to 35',
     '`python3 lines43.py self` with ' + JOINED + ' raises `posted_then` of a credited refund by one in a right table, and VR7 as the line now stands names it. The script lies beside the report; no check of the repository reads the line. No Rust test'),
    ('B-133 Two sentences of the engine pages were true of older versions only',
     'rules text', 'mitigated (corrected with this entry; documents only)',
     'the operators do at `R = 16` with `OFFERS = 0` what they do at `R = 15` (NC-GYM-CARD-ENGINE-TICK-203 says it of settlement)',
     'a second reading; nothing was run',
     'in a clone at `495191fe`: NC-GYM-CARD-ENGINE-OPS-335 speaks of `OFFERS = 1` alone and NC-GYM-CARD-ENGINE-OPS-305 of `R = 15` alone; and `docs/intent/gym/card-year/engine/engine-design.md`, "Masks on the new slot", calls REFUND `32..40` free',
     'expected, a line for every setting, and no byte called free that settlement writes. Observed, no line of the operators for `R = 16` with `OFFERS = 0`, and bytes called free that hold `posted_then` and `stays` from version 14 on. 0 cents',
     'version 16 joined the line of version 15 without widening it, and the sentence about the masks speaks of version 9',
     'NC-GYM-CARD-ENGINE-OPS-305 holds where `R` is 15, and where `R` is 16 and `OFFERS` is 0; the sentence says that settlement writes `32..40` from version 14 on',
     'none'),
    ('B-134 A payment that comes back turned a mark of disputes that two lines said never changes',
     'rules text', 'mitigated (corrected with this entry; documents only)',
     'DV8: no open dispute differs in `marks` between two barriers, and no ended one in its bytes from 27 on (NC-GYM-CARD-RULES-DISP-131, NC-GYM-CARD-RULES-DISP-069)',
     'inspection, while the two lines were changed for B-128; then `lines_rows.py`',
     'with ' + JOINED + ': `OLD=1 python3 lines_rows.py` names the examples PB17 and PB19, in which `DISPUTE.marks` goes from 1 to 0 at a return',
     'expected, no violation on a right table. Observed, DV8 as it stood at `495191fe` fails at every return that judges a claim again (NC-GYM-CARD-RULES-PAY-201). 0 cents',
     'version 15 gave NC-GYM-CARD-RULES-PAY-201 the right to set `SET_ASIDE` anew, and the two lines of version 11 were not read again',
     'both lines leave `SET_ASIDE` of a dispute in one of the states 1 to 6 free when a payment of the account is returned between the two barriers',
     '`python3 lines_rows.py` without `OLD` names neither example. The script lies beside the report; no check of the repository reads the line. No Rust test'),
    ('B-135 Two payments that come back in two steps: a claim keeps what it found with a payment that an earlier step took back',
     'rules text', 'open (found with the correction of B-127; named in the text as an open question, with its price)',
     'after a payment came back the sum is that of the account without the payment (NC-GYM-CARD-RULES-PAY-213)',
     'inspection of the condition that B-127 put into NC-GYM-CARD-RULES-PAY-201, with a case worked by hand before it was played@TWOSEEDS@',
     '`python3 twosteps.py` with ' + JOINED + ': both returns in two steps, both in one, neither payment, and the same on a copy of joined model A without the condition',
     '30,000 of a first statement are paid in time and claimed two days after the due day, while nothing runs; 15,000 are paid a day later and half of the claim is found wrong. The first payment comes back and the test does not fail, '
     'since the late 15,000 cover what the credit left of the statement (NC-GYM-CARD-RULES-PAY-197). Then the 15,000 come back. Expected, `SET_ASIDE` clear and 38,111 owed on 2 April, as without the two payments. '
     'Observed on both joined models, `SET_ASIDE` set and 37,644: 467 cents for the cardholder, against the issuer. With both returns in one step, and without the condition, 38,111',
     'the condition asks which payments this step takes back. What the claim found depended on a payment that an earlier step took back, whose return did not turn the test while the later payment stood',
     'none. ' + PD + ' §19, item 7, has the case, its price and a cure: to ask whether a payment that stood on the day of the claim has come back by now. NC-GYM-CARD-RULES-PAY-213 does not hold in this case, and no line says so',
     'none'),
    ('B-136 The text said of one line that it only ends a favour, and a drawn run has it the other way',
     'rules text', 'mitigated (the sentence is added; whether NC-GYM-CARD-RULES-DISP-092 is to stay as it is stands open for the owner in the same item)',
     'at the credit of a dispute in a cycle that a return forms anew the compared sum is the one formed from the days (NC-GYM-CARD-RULES-PAY-219), and ' + PD + ' §19, item 5, says what that costs',
     '`joined_payouts.py without`, seed 703099, rules version 15, read record by record after B-127 was corrected',
     'with ' + JOINED + ' of this tree: `python3 trace.py full 703099 15`, and `python3 trace.py days 4380578 15` for a second run of the fresh draw',
     'the run ends 171 cents below the same records without the payment that came back, and the check puts it under NC-GYM-CARD-RULES-PAY-219. By hand: at the credit of 26 February NC-GYM-CARD-RULES-DISP-092 leaves 1,310,000 cent-days in the account without the payment; '
     'formed from the days it is 30,000 × 23 + 15,000 × 18 + 45,000 × 2 = 1,050,000. The 260,000 between them are a refund of 20,000 on the 13 days of the cycle that were closed before it was credited; at 24% the statement of 1 March has 808 cents and not 979. '
     'Expected by the text, a return that costs the account a favour. Observed, one that leaves it 171 cents better off than the account without the payment. Seed 4380578 ends 45 cents better: 3,000 credited of an unpaid statement lower what is missing on it for the 23 days to its due day, 69,000 cent-days, and NC-GYM-CARD-RULES-DISP-092 had taken nothing off for them',
     'the credit gave the cycle before it its grace back, so the running cycle no longer begins charged. NC-GYM-CARD-RULES-DISP-092 lowers a sum that was added up while it did; the sum from the days takes what is missing on the statement after the refund',
     PD + ' §19, item 5, names this direction with both figures',
     'none'),
    ('B-137 The sum of debits in an invariant of refunds fails on right tables when it is read from the slots',
     'rules text', 'mitigated (corrected with this entry; documents only)',
     'VR1: for each approval the `debit` of its credited refunds is at most the `credited` of its ended disputes (NC-GYM-CARD-RULES-DISP-164, NC-GYM-CARD-RULES-PAYOUT-078)',
     '`lines_rows.py`, which evaluates the line on joined model A at every TICK of the examples',
     'with ' + JOINED + ': `python3 lines_rows.py` reads the sum both ways and names the examples CD19 and BQ3 for the slots alone',
     'CD19: 60,000 stay of a refund that was taken back, and a later refund has a `debit` of 60,000 while the dispute has credited 0. Expected, VR1 holds. Observed, read from the slots 60,000 is above 0. '
     'Read with what stays as a credited refund with a `debit` of −60,000 (NC-GYM-CARD-RULES-PAYOUT-144) it holds. 0 cents',
     'NC-GYM-CARD-RULES-PAYOUT-144 says "in every line that counts refunds", and the line that takes VR1 over did not say that its sum is one of them',
     'NC-GYM-CARD-RULES-PAYOUT-078 says that the sum is taken with the two refunds of NC-GYM-CARD-RULES-PAYOUT-144',
     '`python3 lines_rows.py` names nothing for the sum read so, on the examples and on the fresh runs of the report. No check of the repository reads the line. No Rust test'),
    ('B-138 A refund cost a dispute more than its own amount, and what stays of it when it is taken back is bounded by that amount',
     'rules text', 'open (found by the fresh runs of this entry; named in the text with its price)',
     'after a take-back the account owes what it would owe had the refund never come (NC-GYM-CARD-RULES-PAYOUT-143)',
     '`dense43.py late`, seed 4331031, rules version 14: 1 of 2,000 runs with a step after each record, and none of 1,000 with one step a day',
     'with ' + JOINED + ': `python3 dense43.py late 4331031 1` prints the run cut down to ten records, and `python3 cap43.py 4331031` the smallest case with the refund taken back, standing and never sent',
     '200,000 posted, two claims of 100,000 open. A refund of 50,000 raises no `refunded`, since each claim alone is covered by the 150,000 left. The first claim credits 100,000. A refund of 10,000 sets `refunded` of the second to 60,000. '
     '200,000 more are posted, the second claim credits 40,000, and a later step of the day takes the 10,000 back. Expected, 150,000 owed, as without that refund. Observed on both joined models, 200,000: 50,000 cents against the cardholder. '
     'With a refund of 1 cent the same 50,000',
     'NC-GYM-CARD-RULES-PAYOUT-143 bounds `stays` by what the refund takes off. The play again finds 60,000 missing of the second claim and can let 10,000 stay. On a copy of joined model A without the bound the seed and the case end right',
     'none. ' + CB + ' §17, item 13, names the limit and its price. A cure lets a take-back credit an ended dispute, and then a take-back can lower what is owed',
     'none'),
]
FIELDS = ('Class', 'Status', 'Claim', 'Found by', 'Reproduce', 'What happened', 'Root cause', 'Fix', 'Guard')


def text(fill):
    out = []
    for title, *values in E:
        out.append('## ' + title + '\n')
        for name, value in zip(FIELDS, values):
            for k, v in fill.items():
                value = value.replace(k, v)
            assert '@' not in value, value
            out.append(textwrap.fill('- %s: %s' % (name, value), width=118, subsequent_indent='  ', break_long_words=False, break_on_hyphens=False))
        out.append('')
    return '\n'.join(out) + '\n'


if __name__ == '__main__':
    import json
    path = sys.argv[1] + '/gym/card-year/BREAKS.md'
    fill = json.load(open(sys.argv[2], encoding='utf-8'))
    fill['@LAST@'] = E[-1][0].split()[0]
    s = open(path, encoding='utf-8').read()
    assert '## B-124 ' not in s and s.count('\n## Surviving mutants\n') == 1
    new = text(fill)
    assert not [l for l in new.split('\n') if l.startswith('  - ')]
    s = s.replace('\n## Surviving mutants\n', '\n' + new + '## Surviving mutants\n')
    open(path, 'w', encoding='utf-8').write(s)
    print(len(E), 'entries,', E[0][0].split()[0], 'to', E[-1][0].split()[0])

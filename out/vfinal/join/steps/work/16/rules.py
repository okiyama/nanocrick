"""Step 16: second-rate-specs.md on version 15 and beside refunds and take-backs."""
import re
D='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/'
P=D+'rules/second-rate-specs.md'
s=open(P,encoding='utf-8').read()
def sub(old,new,n=1):
    global s
    assert s.count(old)==n,(s.count(old),old[:110]); s=s.replace(old,new)
def line(k,*pairs):
    """Changes inside one requirement line."""
    global s
    m=re.search(rf'^- \[ \] \*\*NC-GYM-CARD-RULES-OFFER-{k:03d}\*\*.*$',s,re.M); t=m[0]
    for old,new in pairs:
        assert t.count(old)==1,(k,t.count(old),old); t=t.replace(old,new)
    s=s[:m.start()]+t+s[m.end():]
def after(k,*new):
    global s
    m=re.search(rf'^- \[ \] \*\*NC-GYM-CARD-RULES-OFFER-{k:03d}\*\*.*\n',s,re.M)
    s=s[:m.end()]+''.join(f'- [ ] **NC-GYM-CARD-RULES-OFFER-{i:03d}** — {t}\n' for i,t in new)+s[m.end():]
RUN='Where the run parameter `OFFERS` is 1, '
BAR='when a CHECKPOINT is accepted in any stream (a barrier), '
EV=RUN+BAR+'for each account `a`, with `m` the smaller of `LEDGER.cycles_closed` (`u16` at byte 24) and `C`, '

sub("with the words of `interest-specs.md`, and `WIRE-…`, `STMT-…`, `LIFE-…`, `SWITCH-…`, `INTEREST-…` and `OFFER-…` abbreviate",
    "with the words of `interest-specs.md`, `refunds-specs.md`, `disputes-specs.md`, `credit-balance-specs.md` and `payments-specs.md`, and `WIRE-…`, `SETTLE-…`, `STMT-…`, `LIFE-…`, `STANDIN-…`, `SWITCH-…`, `INTEREST-…`, `REFUND-…`, `DISP-…`, `PAYOUT-…`, `PAY-…` and `OFFER-…` abbreviate")
sub('A line of the other files that says "`OFFERS` is not 1" has a counterpart here.',
    'A line of the other files that says "`OFFERS` is not 1" or "without a running offer" has a counterpart here.')
sub("and `OFFER-093` to `OFFER-120` the invariant checker.","and `OFFER-093` to `OFFER-120` and `OFFER-132` to `OFFER-136` the invariant checker.")
sub("""- The *offer balance* of an account""","""- `BASE` and `PLACES` are those of `payments-specs.md`, and `P = BASE + A × (PLACES + 25)`, the `slot_count` of version 15 (`PAY-008`), is the first slot behind those of version 15.
- An account *has a running offer* at a point of a step when `OFFERS` is 1 and its `OFFER.state` (`u8` at byte 10) is 1 there.
- An approval is *confirmed* when bit 0 of its `APPROVAL.legs` (`u8` at byte 0) is set and its `APPROVAL.response` (`u8` at byte 49) is 1, or 6 with bit 2 of `legs` set, or, where `R` is 17 or higher, 12.
- A credited refund *of the offer* is one of an account with a running offer that names an approval with `IN_OFFER` set and has bit 1 (`NOT_POSTED`) of `REFUND.marks` (`u8` at byte 49) clear. Every other refund, an unnamed one included, is one *of the standard balance*. What it takes off is `refund_amount − debit`, its *new part* `REFUND.new_part` (`u32` at byte 56), and its *old part* what it takes off less the new part (`DISP-157`).
- The *offer balance* of an account""")
sub("`S`, `O` and `m` are those of the *last statement*","`S`, `O` and `m` are, before `OFFER-122` lowers them for refunds, those of the *last statement*")
sub("`P` is `LEDGER.cycle_payments` (`i64` at byte 48).\n","In the lines on payments `P` is `LEDGER.cycle_payments` (`i64` at byte 48).\n- What payments and refunds *have taken* from a part of the last statement is that part as the statement has it, less the part as `OFFER-122` lowers it, plus what the division of `LEDGER.cycle_payments` by the lowered parts gives it.\n")
sub("they are the sums of what the step posted to the account as standard debits and as debits of the offer.",
    "they are the sums of what the step posted to the account as standard debits and as debits of the offer, each amount less what refunds of the running cycle took of it as `REFUND-086` counts it.\n- `n1` and `n2` are the sums of the new parts of the refunds credited to the account in the running cycle, `n2` of those of the offer and `n1` of the others.")
sub("of the table, nothing. It keeps every posted part, late fee and interest as a debit with its day and its balance, by its own judgement of `OFFER-040` to `OFFER-042`, puts every credited payment on these debits cent by cent in the order of `OFFER-045` to `OFFER-051`,",
    "of the table, nothing. It keeps every posted part, late fee and interest as a debit with its day and its balance, by its own judgement of `OFFER-040` to `OFFER-042`, takes every refund and take-back as `OFFER-122` to `OFFER-131` say, puts every credited payment on these debits cent by cent in the order of `OFFER-045` to `OFFER-051`,")

line(1,("that `INTEREST-001` gives for `R = 8` and `1 + A × (2 + C + N) + OFFERS × A × (1 + C)`","that `PAY-001` gives for `R = 15` and `P + OFFERS × A × (1 + C)`"))
line(3,("`R` is 8 in one","`R` is 15 in one"))
line(4,("`R` is 8 in one","`R` is 15 in one"),("of `1 + A × (2 + C + N)` or more","of `P` or more"),("equal slots `0 ..= A × (2 + C + N)`","equal slots `0 ..= P − 1`"))
line(8,(" slots, with `P = 1 + A × (2 + C + N)`."," slots."))
line(9,("If `1 + A × (2 + C + N) + OFFERS × A × (1 + C)`, evaluated","If the run parameter `R` is 16 or higher and `P + OFFERS × A × (1 + C)`, evaluated"))
line(10,(", with `P = 1 + A × (2 + C + N)`",""))
line(11,(", with `P = 1 + A × (2 + C + N)`",""))
line(19,("Where the run parameter `R` is 16 and `OFFERS` is 0","Where the run parameter `R` is 16 or higher and `OFFERS` is 0"))
line(20,("other than 1, 2, 3, 4, 5, 6, 8 and 16","other than 1 to 12, 14 to 16 and 20"))
line(26,("those that `INTEREST-012` names for `OFFERS = 0`","those that `LIFE-162`, or `STANDIN-138` for 17 to 19 or `ENTRY-039` for 20 and higher, names for it"))
line(31,("bits 0 to 2 as `LIFE-008` says for `OFFERS = 0`, and keep bits 3 and 5 to 7 zero","and every other bit as `LIFE-152`, or `STANDIN-116` where `R` is 17 or higher, says"))
s=re.sub(r'^- \[ \] \*\*NC-GYM-CARD-RULES-OFFER-032\*\*.*\n','',s,flags=re.M)     # bits of `legs` that versions 6, 7 and 13 use
line(34,("for every account the window close, then for each of its approvals the five rules of `LIFE-072` in their order and the membership rule, then the use of a credit by the new debits, then the credit and division of its payments, then the taking in of its offer; then, for every closed day in ascending order, first the day's additions of both balances of every account, after them the day's due tests, and after them the day's cycle closes with the end of an offer; then the open-to-buy of every account",
         "that of `PAY-039`, and, for an account with an offer, the membership rule directly after the postings of the step, then the use of a credit by the new debits, then the division of each amount that a payment, a refund or a take-back moves, at the place of that event in the order; the taking in of its offer after the last event that stands before the first closed day; and on each closed day the additions of both balances in the place of the day's addition, the full-balance tests of both parts in the place of that test, and the end of an offer within the cycle close"))
line(40,("and bit 0 of `APPROVAL.legs` (`u8` at byte 0) is set and `APPROVAL.response` (`u8` at byte 49) is 1 after the confirm rule","and the approval is *confirmed* (*Words*) after the confirm rule"))
line(41,("and bit 0 of `APPROVAL.legs` (`u8` at byte 0) is clear or `APPROVAL.response` (`u8` at byte 49) is not 1 after the confirm rule","and the approval is not *confirmed* (*Words*) after the confirm rule"))
line(45,("to an account, the card year shall","to an account with a running offer, the card year shall"))
line(50,("when payments of a cycle exceed `S + O`","when payments of a cycle exceed `S + O` of an account with a running offer"))
line(55,("of every open account `x` when","of every open account with a running offer `x` when"),("`LEDGER.cycle_purchases − OFFER.offer_purchases − u`","`LEDGER.cycle_purchases − OFFER.offer_purchases − n1 − u`"),
     (", with `x` the greater of 0 and `LEDGER.posted_balance − u` where `OFFER.state` (`u8` at byte 10) is not 1",""))
line(56,("`OFFER.offer_purchases − v` (`i64` at byte 48)","`OFFER.offer_purchases − n2 − v` (`i64` at byte 48)"))
line(58,("the payments it credits and the account and offer it finds","the payments and the refunds it credits and the account and offer it finds"),("days before the timestamp of a payment or of an `ACCOUNT_OPEN` included","days before the timestamp of a payment, of a refund or of an `ACCOUNT_OPEN` included"))
line(59,("count as `u` of these days all that the step posted to the account","count as `u` of `REFUND-086` for these days all that the step posted to the account, the debits of the offer included"))
line(61,("of an account's last statement and the division","of the last statement of an account with a running offer and the division"))
line(63,("on the due day of the last statement, `S = 0`","on the due day of the last statement of an account with a running offer, `S = 0`"))
line(65,("when an account misses its minimum payment, the card year shall make the test on `LEDGER.cycle_payments` (`i64` at byte 48) and `STATEMENT.minimum_due` (`u32` at byte 44) alone, whatever the division, charge one late fee, and count it as a debit of the standard balance",
          "when the minimum of a statement is tested, the card year shall make the one test of `PAY-051` to `PAY-054` on the payments and the minimum of the whole account, whatever the division, and count the late fee as a debit of the standard balance"))
line(72,("less the offer balance after `i2`; `offer_interest_sum`","less the offer balance after `i2`, so that refunds are in it and take-backs against it, also when it is then below 0; `offer_interest_sum`"))
line(71,("of `INTEREST-045`, `INTEREST-046`, `INTEREST-047` and `INTEREST-054` the sum","of `INTEREST-045` to `INTEREST-047`, `PAY-057` and `PAY-137` the sum"))
line(82,("as `INTEREST-054` states with `i = i1 + i2 + i3`","as `PAY-057` states with `i = i1 + i2 + i3`"))
line(83,("those that `INTEREST-039` names for `OFFERS = 0`","those that `PAY-047` names"))
line(93,("shall equal the sum that `INTEREST-066` names for `OFFERS = 0`","shall equal the sum that `PAY-086` names"))
line(94,("what `INTEREST-067` asks for `OFFERS = 0`","what `PAY-087` asks"))
line(95,("what `INTEREST-069` asks for `OFFERS = 0`","what `PAY-090` asks"))
line(96,("beside those that `INTEREST-068` names (V13)","beside those that `PAY-089` names (V13)"))
line(98,("shall satisfy what `LIFE-099`, `LIFE-105` and `LIFE-112` ask of it for `OFFERS = 0`, with bit 4","shall satisfy every line of its version that asks for a value of the whole `APPROVAL.flags`, `LIFE-099`, `LIFE-197` and `LIFE-209`, or `STANDIN-164`, `STANDIN-169` and `STANDIN-179` where `R` is 17 or higher, among them, with bit 4"),("(V8, VP2, VP8)","(V8, VP2, VP8)"))
line(99,("; `INTEREST-073` (VI3) and what `INTEREST-072` says of the full-balance test are not asked","; `INTEREST-073` (VI3) is not asked"),("bits 2 to 7 of `LEDGER.grace` (`u8` at byte 57) and of `STATEMENT.flags` (`u8` at byte 41) of each cut statement","bits 2 to 7 of `LEDGER.grace` (`u8` at byte 57) and bits 3 to 7 of `STATEMENT.flags` (`u8` at byte 41) of each cut statement"))
line(100,("the parts and the minimum of the statement before it, `P` its payments","the parts and the minimum of the statement before it as `OFFER-132` lowers them, `P` its payments"),
     ("`q` what the offer balance got of them (","`q` what the offer balance got of them as `OFFER-132` reads it ("))
line(103,("and, when bit 0 (`NO_APPROVAL`) of its `APPROVAL.flags` is clear, a request","and, when it is *confirmed* and bit 0 (`NO_APPROVAL`) of its `APPROVAL.flags` is clear, a request"))
line(108,("with `S`, `O` and `m1` those of the statement before it","with `S`, `O` and `m1` those of the statement before it, lowered by the old parts of the refunds that its test counted (`OFFER-126`)"))
line(117,("beside VI1, VI4 and the invariants that `LIFE-113` names, these and VI2 in the forms of `OFFER-093` to `OFFER-099`, and name VA5, the rest of VA2 and of VA7, and VI6 as skipped","beside the invariants that `PAY-102` names, these in the forms of `OFFER-093` to `OFFER-099`, and name VA5 and the rest of VA2 and of VA7 as skipped, beside what `PAY-102` names so"))
line(118,(", and not evaluate VI5",", and VY7 and VY9 not for an account whose `OFFER.state` is 1 or 2"))

sub("## OFFER: the day's additions\n","""## OFFER: refunds and take-backs beside an offer

- [ ] **NC-GYM-CARD-RULES-OFFER-122** — Where the run parameter `OFFERS` is 1, when a line of this file reads `S`, `O` and `m` of the last statement of an account with a running offer, the card year shall lower `O` by the old parts of the refunds of the offer and `S` by those of the other refunds credited in the running cycle, take what then is below 0 in one of the two off the other and neither below 0, and take as `m` at most their sum, a refund that was taken back before left out.
- [ ] **NC-GYM-CARD-RULES-OFFER-123** — Where the run parameter `OFFERS` is 1, when a settlement step credits a refund to an account with a running offer, the card year shall lower each of the two balances by the difference of what payments and refunds *have taken* (*Words*) from its part of the last statement with the refund and without it, and by what of the refund then remains beside its new part as `OFFER-050` places an excess.
- [ ] **NC-GYM-CARD-RULES-OFFER-124** — Where the run parameter `OFFERS` is 1, when a settlement step credits a refund to an account with a running offer, the card year shall take its new part off the balance to which its purchase belongs down to 0, then off the other down to 0, and what remains off the standard balance, which it leaves below 0.
- [ ] **NC-GYM-CARD-RULES-OFFER-127** — Where the run parameter `OFFERS` is 1, when a settlement step accepts a take-back in the cycle in which the refund was credited, for an account with a running offer, the card year shall first count what the refund took off beyond the last statement as a new debit of the balance of the refund, which a credit covers as `OFFER-051` says, and then raise each of the two balances by what less is *taken* (*Words*) from its part of the statement without the refund.
- [ ] **NC-GYM-CARD-RULES-OFFER-128** — Where the run parameter `OFFERS` is 1, when a settlement step accepts a take-back in a later cycle than the one in which the refund was credited, for an account with a running offer, the card year shall count all that the refund takes off as a new debit of the balance of the refund, which a credit covers first as `OFFER-051` says.
- [ ] **NC-GYM-CARD-RULES-OFFER-131** — Where the run parameter `OFFERS` is 1, when a settlement step credits a refund of a purchase with `IN_OFFER` set, or accepts the take-back of one, while the account has no running offer, the card year shall count it as one of the standard balance.
- [ ] **NC-GYM-CARD-RULES-OFFER-133** — Where the run parameter `OFFERS` is 1, when a settlement step credits a refund or accepts a take-back, the card year shall leave `OFFER.accrued_sum` (`i64` at byte 56) and `OFFER.offer_interest_sum` (`i64` at byte 24) unchanged on its behalf.

## OFFER: the day's additions
""")
after(60,(125,RUN+"when a settlement step processes a closed day `d` with `S > (d + 1) × DAY_NS` after it has accepted a take-back for an account with a running offer, the card year shall make the additions of `OFFER-055` to `OFFER-057` for the day as if the step had accepted none of its take-backs, each balance without what the take-backs raised it by."))
after(65,(126,RUN+"when a settlement step makes the full-balance tests of `OFFER-061` and `OFFER-062`, the card year shall take, as the refunds by which `OFFER-122` lowers the parts, those credited since the statement was cut whose bit 2 (`AFTER_TEST`) of `REFUND.marks` (`u8` at byte 49) is clear, one that was taken back on a day before the `due_day` left out and one that was taken back later counted."),
 (129,RUN+"when `OFFER-061` or `OFFER-062` adds the unpaid part of a statement, the card year shall lower the addition by the sum, over the epoch days `q` from `cut_day` to the due day, of the lesser of the unpaid amount and what the part would be lower by on `q` with those refunds counted that `OFFER-126` leaves out and whose `credited_day` is at most `q` and whose `taken_back_day` is greater than `q`."),
 (130,RUN+"when a settlement step writes the figures of a closed day into the HISTORY slots of an account with a running offer, the card year shall form those of `DISP-097` and `DISP-098` that `PAY-049` and `PAY-133` name for the whole account, its offer balance and its purchases of the offer included."))
after(116,(132,RUN+"a checker of the card year's invariants shall ask `OFFER-101` for no cycle in which a refund of the account was credited or taken back, and `OFFER-100` for such a cycle only where no refund was taken back in it, every refund credited in it has a new part of 0 and was not taken back, and `P` and their old parts are together at most `S + O`, and there with `S`, `O` and `m1` lowered as `OFFER-122` says and with `q` less what this takes off `O`."),
 (134,RUN+"a checker of the card year's invariants shall evaluate, for an account whose `OFFER.state` (`u8` at byte 10) is 1 or 2 and that is disputed or has a returned payment, none of V2, V3, V19, VI1, VI2, VY5, VY7 and VA1 to VA6, and name them as skipped."),
 (135,RUN+"a checker of the card year's invariants shall evaluate VI5 and VY9 for no account whose `OFFER.state` (`u8` at byte 10) is 1 or 2, and name VA5 in their place."),
 (136,RUN+"a checker of the card year's invariants shall evaluate VY7 for an account whose `OFFER.state` (`u8` at byte 10) is 1 or 2 with the interest of *the recount* (*Words*) in the place of that of `PAY-100`."))
open(P,'w',encoding='utf-8').write(s)
s=open(P,encoding='utf-8').read()
line(83,("no bytes of any slot other than those that `PAY-047` names, bit 4","no bytes of any slot other than those that `PAY-047` names without this line, bit 4"))
line(99,("`INTEREST-073` (VI3) is not asked","`DISP-121` (VI3) is not asked"))
line(108,("the first set exactly when `x < m1`","the first set exactly when `x` is less than the minimum that `PAY-051` asks for it"))
line(134,("VY5, VY7 and VA1 to VA6","VY5, VY7 and VA1 to VA6, nor `PAY-178` of VY8"))
line(87,("`(STATEMENT.interest_sum × AUTH.rate) / 3,650,000`, truncated, and as Total Interest","`(STATEMENT.interest_sum × AUTH.rate) / 3,650,000`, truncated, plus what `PAY-081` adds for returned payments, and as Total Interest"),
     ("the sum of `i1`, `i2` and `i3` of each statement","the sum of that amount, `i2` and `i3` of each statement"))
open(P,'w',encoding='utf-8').write(s)

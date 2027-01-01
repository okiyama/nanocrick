"""Cases where one hand could have given both joined models one reading.  Each was worked from the requirement lines before either model ran.

python3 joined_hand.py [CASE]     every case on both models: a mismatch names what the model gives and what the text gives

The rows are those of joined_cases.py.  SENTENCES names the lines that decide each case, with the arithmetic."""
import sys
import joined_a
import joined_b
from joined_cases import A0, CARD, CHIP, CONTACTLESS, DEAD, DROPPED, EMITTED, HOUR, KEYED, NEVER, P, S0, S1, S2, ns, play

ON_FILE = 5, 0
L = lambda f: ('LEDGER', 0, f)
Q = lambda f, k=0: ('REFUND', 0, f, k)
W = lambda f: ('WORLD', 0, f)
sec = lambda text: (ns(text) - ns('31 Dec 23:00')) // 10**9 + 23 * 3_600           # OPEN_NS is 31 December, 00:00
opened = lambda limit=100_000, day=1, rate=3_650: ('31 Dec 23:00', lambda k: k.open(0, limit, day, rate), DROPPED)
ask = lambda at, n, x, out, *a, **b: (at, lambda k: k.ask(0, n, x, *a, **b), out)
late = lambda at, n, x, out=EMITTED, *a, **b: ask(at, n, x, out, *(a or (CHIP,)), ms=NEVER, **b)
part = lambda at, n, x, no=0, more=1: (at, lambda k: k.clear(0, n, x, no, more), DROPPED)
advice = lambda at, n, x: (at, lambda k: k.advice(0, n, x), DROPPED)
reversal = lambda at, n, x: (at, lambda k: k.reversal(0, n, x), DROPPED)
refund = lambda at, j, n, x: (at, lambda k: k.refund(0, j, n, x), DROPPED)
pay = lambda at, no, x: (at, lambda k: k.rec(5, 1 + k.g.A, x, (1).to_bytes(4, 'little') + no.to_bytes(2, 'little')), DROPPED)
SWIPE_CARD = ('31 Dec 23:10', lambda k: k.issue(0, CARD, 4, 11, 25_000), DROPPED)


def unnamed(k, j, x):
    r = bytearray(k.refund(0, j, 0, x))
    r[68:72] = bytes(4)
    return bytes(r)


SENTENCES = {
    'term_from_the_advice': 'STANDIN-061, LIFE-117: the term runs from the step that took the advice. 3 Jan 13:00 + 7 days = 10 Jan 13:00, so the first '
                            'step that closes a day and is as late stands on 11 Jan 00:00',
    'late_yes_of_another_amount': 'STANDIN-131, -141, -143: the window counts 15,000, the hold is 20,000, so the account breaks once in recon_breaks; term from '
                                  '1 Jan 10:00, ends 9 Jan 00:00. STANDIN-151: 20,000 known of 20,000',
    'part_and_advice_in_one_window': 'LIFE-072, -074, -085: confirm first: hold 20,000, posted 12,000, rest 8,000',
    'taken_back_and_reported_after_the_block': 'LIFE-119, STANDIN-148, -149, -151, -153, -155: days 1 to 4, ends 5 Jan 00:00; nothing known of 1; UNREPORTED stays; '
                                               'the advice then opens 20,000 and releases it in one step: REVERSED',
    'taken_back_then_charged': 'LIFE-075, -080, -082, -091: NO_APPROVAL, never OVER_CLEARED beside it; the second part adds AFTER_END',
    'surplus_of_refunds': 'REFUND-039: e = 10,000, c = 6,000. First 12,000: min(6,000, 12,000 - 10,000) = 2,000. Second 9,000: T = 12,000, T_new = 2,000: '
                          'min(4,000, 9,000 - 0) = 4,000. Third: min(0, ...) = 0. REFUND-085: two days at 6,000, then 6,000 - 6,000',
    'late_step_with_a_refund': 'REFUND-086: S is 06:00, so u = min(30,000, 30,000 - 10,000) = 20,000 on every closed day: 30,000 - 10,000 - 20,000 = 0; '
                               'the next day 20,000',
    'late_step_at_midnight': 'REFUND-086: u = 0 for the last closed day alone: 0 + 0 + 20,000',
    'refund_before_the_charge': 'REFUND-039, -041, -042: nothing posted: marks 2, new 0; then T = 5,000, T_new = 0, e = 0: min(20,000, 18,000 - 0) = 18,000; '
                                '20,000 < 23,000: OVER_REFUNDED. LIFE-118: posted without the advice',
    'virtual_card_taken_back': 'ENTRY-027, -029: 25,000 - 10,000 = 15,000; use 10,000 -> 6,000 -> 5,000 gives back 4,000 and 1,000; cost 1 + 1 stays',
    'virtual_card_expires': 'ENTRY-029: use 10,000 -> 3,000 at the expiry gives back 7,000; a part of 2,000 after the end takes 2,000',
    'charge_before_the_answer': 'ENTRY-029, -031: posted 5,000 while PENDING: -5,000; approved 10,000: -10,000; the code 1 for a purchase that is no longer '
                                'PENDING gives 10,000 back: 25,000 - 5,000',
    'out_of_reach': 'ENTRY-058, -059, -011: 17 >= 1 + 16 is dropped, 16 is not; then 17 <= 17 + 15 is applied, beyond the log, and costs a point',
    'late_beyond_the_log': 'ENTRY-059, STANDIN-122, -126, -139, -151, -153: a proven one is approved by the network without an answer: a block opens, code 15; at the end '
                           '0 known of 1: a break, and no UNREPORTED, whose code must be 6',
    'numbers_that_are_not_good': 'ENTRY *limited*, -007, -012, -013, -016; STANDIN-124, -125: a bad virtual card uses points and marks the block, a bad token neither',
    'changed_year_repeat': 'SWITCH-062, -063, -064, STANDIN-035: a repeat before the first TICK is asked of the network: 10,000 + 15,000; the second repeat has '
                           '0 < 2: declined',
    'over_cleared_by_a_later_reversal': 'LIFE-087, -091, -095: 20,000 - 8,000 = 12,000 posted: CLEARED; stands at 10,000 later: OVER_CLEARED, settled_s stays',
    'due_test_after_a_refund_met': 'REFUND-046, -047, -088: left 2,000, required min(2,500, 2,000) = 2,000, paid 2,000',
    'due_test_after_a_refund_missed': 'REFUND-048, -089, INTEREST-026: fee min(2,000, 3,000); 1 x 23; then 2,001 x 8 = 16,008; 16,031 / 1,000 = 16; 2,017',
    'refund_after_the_due_day_in_its_step': 'REFUND-051, -090, -044: due 24 Jan, step from 23 Jan 12:00: 24 < 23 is false: no AFTER_TEST and the refund counts; the '
                                            'next one has AFTER_TEST and OVER_REFUNDED',
    'part_before_the_block_ends': 'LIFE-118, STANDIN-124, -149, -151, -153: marked, ends 2 Jan 00:00; 1 + 32, not known; the next part adds 4',
    'late_yes_after_a_reversal_and_a_part': 'LIFE-074, -085, STANDIN-142, -151: 20,000 - 10,000 posted - 5,000 = 5,000 held; known 1 of 1',
    'end_before_the_issue_21': 'NUMBER-012, -015, -016, -022: the end settles the place and binds nothing; the issue is for a settled place: a dead letter',
    'end_before_the_issue_20': 'TOKEN-026, -027, -033: the word has state 2 and no kind: 9',
    'block_over_a_late_step': 'STANDIN-119, -148, -149: 1 + 3 = 4 stays open with 75,000: 60,000 yes, 80,000 no, 75,000 yes',
    'unnamed_refund_in_a_free_cycle': 'REFUND-040, -085: it lowers the balance and not the daily addition: 3 x 10,000',
}
CASES = {
    'term_from_the_advice': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 10_000), advice('3 Jan 12:20', 0, 10_000),
        ('3 Jan 13:30', {P('state'): 1, P('settled_s'): sec('3 Jan 13:00')}),
        ('10 Jan 23:30', {P('state'): 1, P('hold'): 10_000}), ('11 Jan 00:30', {P('state'): 4, P('hold'): 0, P('flags'): 0, (*A0, 'open_to_buy'): 100_000})]),
    'late_yes_of_another_amount': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), ('1 Jan 09:40', lambda k: k.late(0, 0, 15_000), DROPPED),
        ('1 Jan 09:41', {(*A0, 'decision_log'): 12, (*A0, 'holds_window'): 15_000}),
        ('1 Jan 10:30', {P('hold'): 20_000, P('response'): 12, W('recon_breaks'): 1, (*A0, 'open_to_buy'): 80_000, P('settled_s'): sec('1 Jan 10:00')}),
        ('5 Jan 00:30', {W('standin_breaks'): 0, (*A0, 'standin_block'): 0, P('flags'): 0}),
        ('8 Jan 23:30', {P('state'): 1}), ('9 Jan 00:30', {P('state'): 4})]),
    'part_and_advice_in_one_window': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), part('1 Jan 12:05', 0, 12_000), advice('1 Jan 12:20', 0, 20_000),
        ('1 Jan 13:30', {P('state'): 1, P('hold'): 8_000, P('posted'): 12_000, P('flags'): 0, P('legs'): 7, L('confirmed_holds'): 8_000,
                         P('settled_s'): sec('1 Jan 13:00')})]),
    'taken_back_and_reported_after_the_block': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), reversal('1 Jan 11:10', 0, 20_000),
        ('1 Jan 12:30', {P('state'): 0, P('reversed_amount'): 20_000, P('hold'): 0}),
        ('4 Jan 00:30', {(*A0, 'standin_block'): 4, (*A0, 'standin_sum'): 20_000}),
        ('5 Jan 00:30', {(*A0, 'standin_block'): 0, (*A0, 'standin_sum'): 0, P('flags'): 32, P('state'): 0, W('standin_breaks'): 1}),
        advice('5 Jan 12:20', 0, 20_000),
        ('5 Jan 13:30', {P('state'): 5, P('flags'): 32, P('hold'): 0, L('confirmed_holds'): 0, (*A0, 'open_to_buy'): 100_000})]),
    'taken_back_then_charged': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), reversal('1 Jan 10:10', 0, 20_000), part('1 Jan 11:10', 0, 12_000),
        ('1 Jan 12:30', {P('state'): 2, P('flags'): 1, P('posted'): 12_000, P('hold'): 0}),
        advice('1 Jan 12:40', 0, 20_000), part('1 Jan 13:10', 0, 3_000, 1, 0),
        ('1 Jan 14:30', {P('state'): 2, P('flags'): 5, P('posted'): 15_000, P('hold'): 0, P('legs'): 47})]),
    'surplus_of_refunds': (dict(R=9, DAYS=91, F=4), None, [
        opened(), ask('10 Jan 09:30', 0, 20_000, EMITTED), part('10 Jan 12:20', 0, 10_000), part('10 Feb 12:20', 0, 6_000, 1, 0),
        ('10 Feb 13:30', {P('flags'): 4, P('last_cycle_posted'): 6_000, P('last_cycle'): 2}),
        refund('12 Feb 10:10', 0, 0, 12_000), refund('12 Feb 10:20', 1, 0, 9_000), refund('12 Feb 10:30', 2, 0, 5_000),
        ('12 Feb 11:30', {Q('new_part'): 2_000, Q('new_part', 1): 4_000, Q('new_part', 2): 0, Q('marks'): 0, Q('marks', 1): 1, Q('marks', 2): 1,
                          L('posted_balance'): -10_000}),
        ('13 Feb 00:30', {L('interest_sum'): 12_000}),
        ('2 Mar 00:30', {S1: (10_000, 0, 0, 0, 10_000, 2_500, 0), S2: (6_000, 26_000, 0, 0, -10_000, 0, 0)})]),
    'late_step_with_a_refund': (dict(R=9, DAYS=31, F=4), ('10 Jan 12:00', '13 Jan 06:00'), [
        opened(), ask('10 Jan 09:30', 0, 30_000, EMITTED), part('10 Jan 12:30', 0, 30_000, 0, 0), refund('12 Jan 12:20', 0, 0, 10_000),
        ('13 Jan 06:30', {L('interest_sum'): 0, L('cycle_purchases'): 30_000, Q('new_part'): 10_000}), ('14 Jan 00:30', {L('interest_sum'): 20_000})]),
    'late_step_at_midnight': (dict(R=9, DAYS=31, F=4), ('10 Jan 12:00', '13 Jan 00:00'), [
        opened(), ask('10 Jan 09:30', 0, 30_000, EMITTED), part('10 Jan 12:30', 0, 30_000, 0, 0), refund('12 Jan 12:20', 0, 0, 10_000),
        ('13 Jan 00:30', {L('interest_sum'): 20_000}), ('14 Jan 00:30', {L('interest_sum'): 40_000})]),
    'refund_before_the_charge': (dict(R=17, DAYS=31, F=4), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), refund('1 Jan 12:10', 0, 0, 5_000),
        ('1 Jan 13:30', {Q('marks'): 2, Q('new_part'): 0, L('posted_balance'): -5_000}), part('1 Jan 15:15', 0, 20_000, 0, 0),
        ('1 Jan 16:30', {P('state'): 2, P('flags'): 1, P('posted'): 20_000}), refund('1 Jan 17:20', 1, 0, 18_000),
        ('1 Jan 18:30', {Q('marks', 1): 1, Q('new_part', 1): 18_000, Q('marks'): 2, L('posted_balance'): -3_000}),
        ('2 Jan 00:30', {S0: (20_000, 23_000, 0, 0, -3_000, 0, 0)})]),
    'virtual_card_taken_back': (dict(R=20, DAYS=31), None, [
        opened(), SWIPE_CARD, ask('1 Jan 09:30', 0, 10_000, EMITTED, KEYED, cls=CARD),
        ('1 Jan 10:30', {(*A0, 'card_left'): 15_000, (*A0, 'entry_points'): 2, P('hold'): 10_000, P('presentation'): 196}), reversal('1 Jan 10:40', 0, 4_000),
        ('1 Jan 11:30', {P('hold'): 6_000, (*A0, 'card_left'): 19_000}), part('1 Jan 11:40', 0, 5_000, 0, 0),
        ('1 Jan 12:30', {P('state'): 2, P('posted'): 5_000, (*A0, 'card_left'): 20_000, (*A0, 'entry_points'): 2})]),
    'virtual_card_expires': (dict(R=20, DAYS=31), None, [
        opened(day=15), SWIPE_CARD, ask('1 Jan 09:30', 0, 10_000, EMITTED, KEYED, cls=CARD), part('1 Jan 11:20', 0, 3_000),
        ('1 Jan 12:30', {P('hold'): 7_000, (*A0, 'card_left'): 15_000}), ('8 Jan 23:30', {P('state'): 1}),
        ('9 Jan 00:30', {P('state'): 4, (*A0, 'card_left'): 22_000}), part('10 Jan 12:20', 0, 2_000, 1, 0),
        ('10 Jan 13:30', {P('state'): 4, P('flags'): 4, P('posted'): 5_000, (*A0, 'card_left'): 20_000})]),
    'charge_before_the_answer': (dict(R=20, DAYS=31), None, [
        opened(), SWIPE_CARD, ('1 Jan 09:10', lambda k: k.ask(0, 0, 10_000, KEYED, cls=CARD)[1], DROPPED), part('1 Jan 09:20', 0, 5_000, 0, 0),
        ('1 Jan 10:10', {P('state'): 2, P('flags'): 1, (*A0, 'card_left'): 20_000, (*A0, 'entry_points'): 0}),
        ('1 Jan 10:20', lambda k: k.ask(0, 0, 10_000, KEYED, cls=CARD)[0], EMITTED), ('1 Jan 10:30', {(*A0, 'card_left'): 10_000}),
        ('1 Jan 11:30', {P('response'): 1, P('state'): 2, L('confirmed_holds'): 0, (*A0, 'card_left'): 20_000, W('recon_breaks'): 0})]),
    'out_of_reach': (dict(R=20, DAYS=31, N=40), None, [
        opened(day=15), ask('1 Jan 09:30', 0, 100, EMITTED), (*ask('1 Jan 10:10', 17, 1_000, DROPPED, KEYED), 'no byte of AUTH'),
        ask('1 Jan 10:20', 16, 1_000, EMITTED, KEYED), ('1 Jan 10:21', {(*A0, 'entry_points'): 1, (*A0, 'network_next'): 17, (*A0, 'window_next'): 17}),
        ask('1 Jan 10:30', 17, 1_000, DROPPED, KEYED),
        ('1 Jan 10:31', {(*A0, 'entry_points'): 2, (*A0, 'network_next'): 18, (*A0, 'window_next'): 18, (*A0, 'holds_window'): 1_000}),
        ('1 Jan 11:30', {P('response', 17): 15, P('state', 17): 3, P('response', 16): 1, P('state', 16): 1, P('response', 5): 15, P('state', 5): 0,
                         (*A0, 'window_base'): 18, (*A0, 'entry_points'): 2})]),
    'late_beyond_the_log': (dict(R=20, DAYS=31, N=40), None, [
        opened(day=15), ask('1 Jan 09:30', 0, 100, EMITTED), (*late('1 Jan 10:10', 17, 5_000, DROPPED, KEYED), 'no byte of AUTH'),
        late('1 Jan 10:20', 17, 5_000, DROPPED),
        ('1 Jan 10:21', {(*A0, 'standin_block'): 1, (*A0, 'standin_sum'): 5_000, (*A0, 'standin_count'): 1, (*A0, 'network_next'): 18, (*A0, 'decision_log'): 0}),
        ('1 Jan 11:30', {P('response', 17): 15, P('state', 17): 3, P('presentation', 17): 68, L('block_first'): 2}),
        ('5 Jan 00:30', {W('standin_breaks'): 1, P('flags', 17): 0, L('block_first'): 0, (*A0, 'standin_block'): 0})]),
    'numbers_that_are_not_good': (dict(R=20, DAYS=31, N=8), None, [
        opened(day=15), late('1 Jan 09:30', 0, 100), ask('1 Jan 09:32', 1, 15_000, DROPPED, KEYED, cls=CARD),
        ('1 Jan 09:33', {(*A0, 'decision_log'): 0x96, (*A0, 'entry_points'): 2, (*A0, 'standin_block'): 5}),
        ask('1 Jan 09:34', 2, 25_000, DROPPED, KEYED, cls=CARD), ask('1 Jan 09:36', 3, 1_000, DROPPED, ON_FILE, cls=2),
        ('1 Jan 09:37', {(*A0, 'decision_log'): 0x9996, (*A0, 'entry_points'): 2}),
        ('1 Jan 09:38', lambda k: k.issue(0, 2, 2, 11, merchant=77), DROPPED), ask('1 Jan 09:39', 4, 10_000, EMITTED, ON_FILE, cls=2),
        ('1 Jan 09:40', {(*A0, 'decision_log'): 0x19996, (*A0, 'entry_points'): 4})]),
    'changed_year_repeat': (dict(PRIOR_R=5, PRIOR_TAG=1, CHANGE_EPOCH=2, R=6, RUN_TAG=2, DAYS=31), None, [
        opened(rate=0), ask('1 Jan 09:30', 0, 10_000, EMITTED), late('2 Jan 00:20', 0, 10_000, DROPPED),
        ('2 Jan 00:25', {(*A0, 'standin_sum'): 10_000, (*A0, 'standin_count'): 1, (*A0, 'network_next'): 1}), late('2 Jan 00:30', 1, 15_000),
        late('2 Jan 00:35', 0, 10_000, DROPPED), ('2 Jan 00:40', {(*A0, 'standin_sum'): 25_000, (*A0, 'standin_count'): 2, (*A0, 'network_next'): 2}),
        ('2 Jan 01:30', {(*A0, 'standin_sum'): 25_000, (*A0, 'network_next'): 2, P('response', 1): 6, P('state', 1): 0, W('run_tag'): 2}),
        ('3 Jan 00:30', {(*A0, 'standin_sum'): 0, (*A0, 'standin_count'): 0})]),
    'over_cleared_by_a_later_reversal': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), advice('1 Jan 10:10', 0, 20_000), part('1 Jan 11:10', 0, 12_000),
        ('1 Jan 12:05', {P('state'): 1, P('hold'): 8_000}), reversal('1 Jan 12:10', 0, 8_000),
        ('1 Jan 13:30', {P('state'): 2, P('flags'): 0, P('hold'): 0, P('settled_s'): sec('1 Jan 13:00')}), reversal('1 Jan 14:10', 0, 10_000),
        ('1 Jan 15:30', {P('state'): 2, P('flags'): 2, P('settled_s'): sec('1 Jan 13:00'), L('posted_balance'): 12_000})]),
    'due_test_after_a_refund_met': (dict(R=9, DAYS=60, F=4, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100), None, [
        opened(), ('1 Jan 09:30', lambda k: k.buy(0, 0, 3_000), EMITTED), refund('10 Jan 10:10', 0, 0, 1_000), pay('20 Jan 10:10', 0, 2_000),
        ('2 Feb 00:30', {Q('new_part'): 0, Q('marks'): 0, S0: (3_000, 0, 0, 0, 3_000, 2_500, 0), S1: (0, 1_000, 0, 0, 0, 0, 0)})]),
    'due_test_after_a_refund_missed': (dict(R=9, DAYS=60, F=4, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100), None, [
        opened(), ('1 Jan 09:30', lambda k: k.buy(0, 0, 3_000), EMITTED), refund('10 Jan 10:10', 0, 0, 1_000), pay('20 Jan 10:10', 0, 1_999),
        ('25 Jan 00:30', {L('interest_sum'): 23, L('cycle_late_fee'): 2_000, L('posted_balance'): 2_001}),
        ('2 Feb 00:30', {S1: (0, 1_000, 16_031, 16, 2_017, 2_017, 3)})]),
    'refund_after_the_due_day_in_its_step': (dict(R=9, DAYS=60, F=4, LATE_FEE_FIRST=3_000, LATE_FEE_REPEAT=4_100), ('23 Jan 12:00', '26 Jan 06:00'), [
        opened(), ('1 Jan 09:30', lambda k: k.buy(0, 0, 3_000), EMITTED), refund('25 Jan 12:20', 0, 0, 3_000),
        ('26 Jan 06:30', {Q('marks'): 0, Q('new_part'): 0, Q('credited_day'): 21_209, L('past_due'): 0}), refund('27 Jan 10:10', 1, 0, 100),
        ('27 Jan 11:30', {Q('marks', 1): 5}), ('2 Feb 00:30', {S1: (0, 3_100, 0, 0, -100, 0, 0)})]),
    'part_before_the_block_ends': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), ask('1 Jan 09:40', 1, 100, EMITTED), part('1 Jan 11:10', 0, 12_000),
        ('1 Jan 12:30', {P('state'): 2, P('flags'): 1, (*A0, 'standin_block'): 5}),
        ('2 Jan 00:30', {P('flags'): 33, W('standin_breaks'): 1, (*A0, 'standin_block'): 0}), advice('2 Jan 10:10', 0, 20_000),
        part('2 Jan 11:10', 0, 8_000, 1, 0), ('2 Jan 12:30', {P('flags'): 37, P('posted'): 20_000, P('hold'): 0, W('standin_breaks'): 1})]),
    'late_yes_after_a_reversal_and_a_part': (dict(R=17, DAYS=31), None, [
        opened(), late('1 Jan 09:30', 0, 20_000), reversal('1 Jan 09:32', 0, 5_000), part('1 Jan 09:35', 0, 10_000),
        ('1 Jan 09:40', lambda k: k.late(0, 0, 20_000), DROPPED),
        ('1 Jan 10:30', {P('response'): 12, P('state'): 1, P('hold'): 5_000, P('posted'): 10_000, P('flags'): 0, (*A0, 'open_to_buy'): 85_000}),
        ('5 Jan 00:30', {W('standin_breaks'): 0, P('flags'): 0})]),
    'end_before_the_issue_21': (dict(R=21, DAYS=31), None, [
        opened(), ('31 Dec 23:10', lambda k: k.end(0, 1), DROPPED), ('31 Dec 23:20', lambda k: k.issue(0, 1, 1, 11), DROPPED),
        (*ask('1 Jan 09:30', 0, 100, DEAD, CONTACTLESS, cls=1), 'no byte of AUTH')]),
    'end_before_the_issue_20': (dict(R=20, DAYS=31), None, [
        opened(), ('31 Dec 23:10', lambda k: k.end(0, 1), DROPPED), ('31 Dec 23:20', lambda k: k.issue(0, 1, 1, 11), DROPPED),
        ask('1 Jan 09:30', 0, 100, DROPPED, CONTACTLESS, cls=1), ('1 Jan 09:31', {(*A0, 'decision_log'): 9, (*A0, 'token_1'): 2 << 3})]),
    'block_over_a_late_step': (dict(R=17, DAYS=31, N=8), ('1 Jan 12:00', '4 Jan 06:00'), [
        opened(1_000_000), late('1 Jan 09:30', 0, 20_000), late('1 Jan 09:32', 1, 20_000), late('1 Jan 09:34', 2, 20_000, DROPPED),
        ('4 Jan 06:30', {(*A0, 'standin_block'): 4, (*A0, 'standin_sum'): 40_000}), late('4 Jan 06:40', 3, 20_000), late('4 Jan 06:42', 4, 20_000, DROPPED),
        late('4 Jan 06:44', 5, 15_000), ('4 Jan 06:45', {(*A0, 'standin_sum'): 75_000, (*A0, 'standin_count'): 4}),
        ('5 Jan 00:30', {(*A0, 'standin_block'): 0, (*A0, 'standin_sum'): 0, W('standin_breaks'): 1, P('flags'): 32, P('flags', 2): 0, P('flags', 5): 32})]),
    'unnamed_refund_in_a_free_cycle': (dict(R=9, DAYS=31, F=4), None, [
        opened(), ('3 Jan 12:10', lambda k: k.buy(0, 0, 10_000), EMITTED), ('5 Jan 10:10', lambda k: unnamed(k, 0, 4_000), DROPPED),
        ('6 Jan 00:30', {L('interest_sum'): 30_000, L('posted_balance'): 6_000, Q('new_part'): 0, Q('marks'): 0})]),
}


def pairs(module):
    """SWITCH-057: only 4 to 5 and 5 to 6 can change; SWITCH-055: the two tags differ."""
    wrong = []
    for prior, r, tag, want in (4, 5, 1, True), (5, 6, 1, True), (4, 6, 1, False), (5, 7, 1, False), (6, 7, 1, False), (7, 8, 1, False), (20, 21, 1, False), (5, 6, 2, False):
        try:
            module.Model(A=2, N=4, PRIOR_R=prior, PRIOR_TAG=tag, CHANGE_EPOCH=2, R=r, RUN_TAG=2)
            got = True
        except module.Refused:
            got = False
        if got != want:
            wrong.append((prior, r, tag, 'accepted' if got else 'refused'))
    return 8, wrong


def main(only=''):
    ok = True
    for name, module in ('A', joined_a), ('B', joined_b):
        cases = values = 0
        for case, what in {**CASES, 'pairs_of_a_changed_year': None}.items():
            if not case.startswith(only):
                continue
            n, bad = play(lambda par: module.Model(**par), what) if what else pairs(module)
            cases, values, ok = cases + 1, values + n, ok and not bad
            for b in bad:
                print('model %s: %s' % (name, case), *b, sep=' | ')
        print('model %s: %d cases, %d values' % (name, cases, values))
    return ok


if __name__ == '__main__':
    sys.exit(not main(*sys.argv[1:]))

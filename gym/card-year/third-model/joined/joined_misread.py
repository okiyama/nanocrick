"""Faithful-looking misreadings of single sentences, planted one at a time in a joined model: what notices each?

python3 joined_misread.py [A|B [FIRST [LAST]]]     each plant of joined_a.py (or of joined_b.py) against, each up to the first that notices:
    example   the worked examples of every page
    case      joined_cases.py, joined_hand.py and the examples of versions-together-examples.md
    folder    20 streams of each version folder's own generator, table and outputs after every record, against the unplanted other model
    joined    the streams of joined_streams.py: 60 of make, 24 of regular; and 40 each of joined_rate.py and joined_openings.py
A line of the result: the plant, the sentence, what noticed it in each of the four, "-" where nothing did."""
import os
import sys
import time
import zlib
import joined_a
import joined_b
import joined_cases
import joined_check as check
import joined_examples as ex
import joined_hand
import joined_openings
import joined_rate
import joined_rows
import joined_streams

HERE = os.path.dirname(os.path.abspath(__file__))
ACCOUNT = 'self.auth(led.o // 64 - self.L0)'
SURPLUS = 'min(in_cycle - T_new, x - max(0, q.posted - in_cycle - (T - T_new)))'
U_OF_A_DAY = '            u = 0 if self.S == (d + 1) * DAY_NS else self.fresh_money[a]\n            late = []'
REST = 'rest = 0 if s.legs & FINAL else'
GIVES_BACK = 'for s in every:\n                if s.presentation & MARK:'
LIMITED = 'f.limited = asked and not f.late and claimed'
A = [  # name, version, sentence, (old, new) ...
    ('a part before the advice leaves it waiting', 7, 'LIFE-118',
     ('else AFTER_END\n            s.state = CLEARED if s.state == PENDING else s.state', 'else AFTER_END\n            s.state = CLEARED if s.state == PENDING and s.response != 6 else s.state')),
    ('the first part ends every approval by the network', 7, 'LIFE-086', (REST, 'rest = 0 if s.legs & FINAL or s.response == 6 and s.posted else')),
    ('a part is posted before the advice of its window is read', 7, 'LIFE-072',
     ("(1, TOP, 'confirm'), (1, 6, 'post_whole'), (7, TOP, 'post_parts')", "(7, TOP, 'post_parts'), (1, TOP, 'confirm'), (1, 6, 'post_whole')")),
    ('a reversal that waited for the advice ends the approval', 7, 'LIFE-119', (REST, 'rest = 0 if s.legs & FINAL or self.confirmed and s.response == 6 and s.reversed_amount else')),
    ('the term of an approval by the network runs from the request', 6, 'STANDIN-061', ('s.settled_s = self.now\n        if opens', 's.settled_s = s.request_s if code == 6 else self.now\n        if opens')),
    ('the network gets its count back when a part comes before the advice', 7, 'LIFE-118',
     ("            s.settled_s = self.now\n            s.flags |= NO_APPROVAL if", "            if s.state == PENDING and s.response == 6 and %s.byte38 & 31:\n                q = %s\n                q.byte38, q.standin_sum = q.byte38 - 1, q.standin_sum - s.request_amount\n"
      "            s.settled_s = self.now\n            s.flags |= NO_APPROVAL if" % (ACCOUNT, ACCOUNT))),
    ('over-cleared is marked beside no-approval too', 7, 'LIFE-091', ('REVERSED) and not s.flags & NO_APPROVAL and s.posted', 'REVERSED) and s.posted')),
    ('over-cleared compares with the requested amount', 7, 'LIFE-091', ('s.posted > max(0, s.request_amount - s.reversed_amount)', 's.posted > s.request_amount')),
    ('a part renews the term', 7, 'LIFE-086', ('        self.post(s, led, d)\n        if s.state != OPEN:', '        self.post(s, led, d)\n        s.settled_s = self.now\n        if s.state != OPEN:')),
    ('reversals add up', 7, 'LIFE-067', ('max(s.reversed_amount, u(r, 24, 8))', 's.reversed_amount + u(r, 24, 8)')),
    ('a purchase in parts is counted once', 7, 'LIFE-078', ('led.cycle_purchase_count += 1', 'led.cycle_purchase_count += s.posted == d')),
    ('without a final part an ended approval is reversed', 7, 'LIFE-087', ('CLEARED if s.posted else REVERSED', 'CLEARED if s.legs & FINAL else REVERSED')),
    ('a whole reversal ends an approval that waits for its advice', 7, 'LIFE-119',
     ('        if s.state != OPEN:\n            return\n        rest', '        if s.state == PENDING and s.response == 6 and s.legs & BACK and s.reversed_amount >= s.request_amount:\n            s.state, s.settled_s = REVERSED, self.now\n        if s.state != OPEN:\n            return\n        rest')),
    ('after-end is not set beside no-approval', 7, 'LIFE-082', ('DECLINED) else AFTER_END\n', 'DECLINED) else 0 if s.flags & NO_APPROVAL else AFTER_END\n')),
    ('an advice takes the mark no-approval away', 6, 'STANDIN-066', ('            s.legs |= ADVISED', '            s.legs |= ADVISED\n            s.flags &= ~NO_APPROVAL')),
    ('the request limit binds the network', 6, 'STANDIN-044', ('f.late and f.network_yes)', 'f.late and f.network_yes and f.within)')),
    ('the count of the day starts again at every step', 6, 'STANDIN-069', ('if closed and 6 <= self.R <= 16', 'if 6 <= self.R <= 16')),
    ('a request that is not routed does not reach the network', 6, 'STANDIN-042', ('        if R >= 6:\n            s.network_next', '        if R >= 6 and f.routed:\n            s.network_next')),
    ('an approval beyond the log uses nothing of the day', 6, 'STANDIN-052', ('f.network_yes = self.network_yes(s, n, x)', 'f.network_yes = i < 16 and self.network_yes(s, n, x)')),
    ('a repeat after the change is not asked of the network', 6, 'SWITCH-062', ('                f.routed and f.late and self.network_yes(s, n, x)\n', '')),
    ('a repeat in time after the change is not seen by the network', 6, 'SWITCH-063', ('                s.network_next = max(s.network_next, n + 1)\n            return', '                s.network_next = max(s.network_next, n + 1) if f.late else s.network_next\n            return')),
    ('only an effective TICK levels the changed year', 6, 'SWITCH-064', ('if first_after_change: ', 'if first_after_change and w.last_settle_ns == S: ')),
    ('only open accounts are levelled', 6, 'SWITCH-064', ('                self.auth(a).network_next = self.auth(a).window_next', '                self.auth(a).network_next = self.auth(a).window_next if self.auth(a).status else self.auth(a).network_next')),
    ('money of a late step is owed from the first day it closes', 8, 'INTEREST-020', (U_OF_A_DAY, '            u = 0\n            late = []')),
    ('money of a step at midnight is owed from the next day', 8, 'INTEREST-020', (U_OF_A_DAY, '            u = self.fresh_money[a]\n            late = []')),
    ('what refunds gave back of the step stays out twice', 9, 'REFUND-086', ('min(x, s.last_cycle_posted - h) if self.R >= 9 else x', 'x')),
    ('the refund comes off the money of the step first', 9, 'REFUND-086', ('min(x, s.last_cycle_posted - h) if self.R >= 9 else x', 'max(0, x - h) if self.R >= 9 else x')),
    ('a free cycle does not see refunds', 9, 'REFUND-085', 
     ('led.cycle_purchases - sum(r.new_part for r in self.credited(a, led.cycles_closed) + [r for r in late if r.credited_cycle == led.cycles_closed])', 'led.cycle_purchases')),
    ('a free cycle sees the whole of each refund', 9, 'REFUND-085', ('sum(r.new_part for r in self.credited(a, led.cycles_closed) +', 'sum(r.refund_amount for r in self.credited(a, led.cycles_closed) +')),
    ('a refund takes the money of the running cycle first', 9, 'REFUND-039', (SURPLUS, 'min(in_cycle - T_new, x)')),
    ('the older money of a purchase can be refunded twice', 9, 'REFUND-039', (SURPLUS, 'min(in_cycle - T_new, x - (q.posted - in_cycle))')),
    ('no-approval counts as not posted', 9, 'REFUND-041', ('NOT_POSTED if q.posted == 0', 'NOT_POSTED if q.posted == 0 or q.flags & NO_APPROVAL')),
    ('a refund of all that was posted is too much', 9, 'REFUND-042', ('if q.posted < T + x', 'if q.posted <= T + x')),
    ('after-test looks at the day of the step', 9, 'REFUND-044', ('.due_day < self.first', '.due_day < self.last')),
    ('a refund does not lower what must be paid', 9, 'REFUND-046', ('min(z.minimum_due, max(0, z.new_balance - self.old_parts(a, c, True))) if self.R >= 9 else z.minimum_due', 'z.minimum_due')),
    ('the late fee is bounded by the minimum of the statement', 9, 'REFUND-048', ('self.late_fee(a, c, asked)', 'self.late_fee(a, c, z.minimum_due)')),
    ('the full balance is that of the statement', 9, 'REFUND-088', ('max(0, z.new_balance - self.old_parts(a, c)) - led.cycle_payments', 'z.new_balance - led.cycle_payments')),
    ('interest from the cut on is on the whole statement', 9, 'REFUND-089', ('led.interest_sum += unpaid * (', 'led.interest_sum += (z.new_balance - led.cycle_payments) * (')),
    ('a refund comes off the purchases of the cycle', 9, 'REFUND-037', ('        r.state, r.credited_cycle, r.credited_day = 1', '        led.cycle_purchases -= r.new_part\n        r.state, r.credited_cycle, r.credited_day = 1')),
    ('the day of a refund is the day of the step', 9, 'REFUND-036', ('1, c, (self.S - 1) // DAY_NS', '1, c, self.S // DAY_NS')),
    ('what was posted in an older cycle counts as of this one', 9, 'REFUND-031', ('(s.last_cycle_posted if s.last_cycle == c else 0)', 's.last_cycle_posted')),
    ('a charged cycle does not follow a missed one', 8, 'INTEREST-051', ('led.interest_sum, led.grace = 0, led.grace >> 1', 'led.interest_sum, led.grace = 0, 0')),
    ('the late fee is in the balance of its own day', 8, 'INTEREST-026', ("(8, TOP, 'day_addition'), (2, TOP, 'due_test')", "(2, TOP, 'due_test'), (8, TOP, 'day_addition')")),
    ('the due day is not among the days from the cut', 8, 'INTEREST-032', ('led.interest_sum += unpaid * (z.due_day + 1 - z.cut_day)', 'led.interest_sum += unpaid * (z.due_day - z.cut_day)')),
    ('the interest is not in the minimum payment', 8, 'INTEREST-054', ('if kept is None else kept) + i', 'if kept is None else kept)')),
    ('a purchase charged before its advice bears no interest', 8, 'INTEREST-031', ('            led.interest_sum += max(0, owed - u)',
     '            owed -= sum(q.posted for q in map(self.approval, [a] * self.N, range(self.N)) if q.flags & NO_APPROVAL and q.response == 6 and not q.legs & ADVISED)\n            led.interest_sum += max(0, owed - u)')),
    ('a wrong keyed value uses its request number', 10, 'FRONT-030', ("            reason, op = 11, 0\n", "            reason, op = 11, 0\n            if u(rec, 20, 2) == 2 and self.R >= 10 and 1 <= rec[84] <= 6 and rec[85] <= 5 and rec[85] & 1 and self.kind(u(rec, 16, 4)) == 'AUTH':\n                q = self.at(u(rec, 16, 4))\n                q.window_next = max(q.window_next, (u(rec, 68, 4) - self.P0) % self.N + 1)\n")),
    ('the approval keeps the claim of the wrong kind', 10, 'FRONT-040', ('32 * result(r)', '32 * (PROVEN if r[85] >> 1 else result(r))')),
    ('an account that is not open says so of a bad token too', 12, 'TOKEN-033', ('f.cls in (1, 2) and not f.good)', 'f.cls in (1, 2) and not f.good and (f.open or f.late))')),
    ('the network answers for a virtual card', 12, 'TOKEN-040', ('lambda f: f.late and f.cls == CARD)', 'lambda f: False)'), ('if asked and f.late and f.cls != CARD', 'if asked and f.late')),
    ('only the plain single-use card ends with its use', 12, 'TOKEN-051', ('if kind in (5, 7)', 'if kind == 5')),
    ('a number ends with the first day of its last good month', 12, 'TOKEN-057', ('state == ACTIVE and last < month', 'state == ACTIVE and last <= month')),
    ('a token of a merchant file is good at any merchant', 12, 'TOKEN-029', ('(kind != 2 or merchant == u(r, 72, 4))', 'True')),
    ('a bad number uses no place of the request limit', 12, 'TOKEN-045', ('f.within = self.limit_test(s, n)', 'f.within = self.cls(u(r, 32, 8)) in (1, 2, 3) and not self.good(s, self.cls(u(r, 32, 8)), r) or self.limit_test(s, n)')),
    ('every day of a block allows what the first does', 17, 'STANDIN-119', ('d = max(self.day(s), 1) - 1 if blocks else 0', 'd = 0')),
    ('an overtaken request in time marks the block', 17, 'STANDIN-125', ('and n >= s.network_next and s.byte38 >> 5', 'and s.byte38 >> 5')),
    ('only a request that the credit covers marks the block', 17, 'STANDIN-124', ('if R >= 17 and asked and not f.late and', 'if R >= 17 and asked and not f.late and x <= f.left and')),
    ('a bad token marks the block', 17, 'STANDIN-125', ('if R >= 17 and asked and not f.late', 'if R >= 17 and f.routed and not f.late')),
    ('a late step is one day of the block', 17, 'STANDIN-148', ('if block <= 4 and block + closed <= 4:\n            s.byte38 += closed << 5', 'if block <= 4 and block + 1 <= 4:\n            s.byte38 += 1 << 5')),
    ('a block has three days', 17, 'STANDIN-148', ('block + closed <= 4', 'block + closed < 4')),
    ('a late yes is not known to the issuer', 17, 'STANDIN-151', ('if q.response == 12 or q.response == 6 and', 'if q.response == 6 and')),
    ('only a waiting approval is marked unreported', 17, 'STANDIN-153', ('            elif q.response == 6:\n', '            elif q.response == 6 and q.state == PENDING:\n')),
    ('the block is compared after reversals', 17, 'STANDIN-151', ('known.append(q.request_amount)', 'known.append(max(0, q.request_amount - q.reversed_amount))')),
    ('a late yes does not look at the request limit', 17, 'STANDIN-129', ('                and not (s.request_limit and s.cycle_requests == s.request_limit) and y', '                and y')),
    ('a late yes waits for the advice as well', 17, 'STANDIN-142', ('if opens and code == 6 and not', 'if opens and code in (6, 12) and not')),
    ('an advice of another amount counts', 17, 'STANDIN-136', ('if self.R < 17 or not s.legs & RECORDED or s.request_amount == u(r, 24, 8):', 'if True:')),
    ('a late yes is not in the sum of the window', 17, 'STANDIN-141', ('counted = (1, 12) if self.R >= 17 else (1,)', 'counted = (1,)')),
    ('the block starts at the first request after the step', 17, 'STANDIN-139', ('led.block_first = s.window_base + 1', 'led.block_first = s.window_next + 1')),
    ('a proven request can be out of reach', 20, 'ENTRY-059', ('if claimed and n >= s.network_next + 16', 'if R >= 20 and n >= s.network_next + 16')),
    ('the reach is fifteen', 20, 'ENTRY-058', ('n >= s.network_next + 16', 'n >= s.network_next + 15')),
    ('the reach is counted from the window', 20, 'ENTRY-058', ('n >= s.network_next + 16', 'n >= s.window_base + 16')),
    ('a late request is never out of reach', 20, 'ENTRY-058', ('if claimed and n >=', 'if claimed and u(r, 80, 4) <= self.STANDIN_TIMER_MS and n >=')),
    ('a late request uses points', 20, 'ENTRY-013', (LIMITED, 'f.limited = asked and claimed')),
    ('a late yes uses points', 20, 'STANDIN-132', ("            s.holds_window += y\n", "            s.holds_window += y\n            s.entry_points += (1 + y // 10_000) * (self.R >= 20 and self.ENTRY_POINTS > 0)\n")),
    ('a virtual card gets back what is charged', 20, 'ENTRY-029', (' - s.hold - s.posted)\n', ' - s.hold)\n')),
    ('an approval that comes after the charge gives nothing back', 20, 'ENTRY-031', ('if self.R >= 20 and c == 1 and', 'if False and')),
    ('a hold that expires is not given back', 20, 'ENTRY-029', (GIVES_BACK, GIVES_BACK[:-1] + ' and not (s.state == EXPIRED and s.settled_s == self.now and s.clearing_s != self.now):')),
    ('a reversal is not given back', 20, 'ENTRY-029', (GIVES_BACK, GIVES_BACK[:-1] + ' and not (s.legs & BACK and s.state in (OPEN, REVERSED)):')),
    ('the cost is rounded up', 20, 'ENTRY-006', ('1 + x // 10_000', '-(-x // 10_000)')),
    ('a bad virtual card uses no points', 20, 'ENTRY-012', (LIMITED, 'f.limited = asked and not f.late and claimed and f.good')),
    ('a proven request uses points', 20, 'ENTRY-013', ('claimed = R >= 20 and result(r) == CLAIMED\n', 'claimed = R >= 20 and result(r) == CLAIMED\n        limits = R >= 20 and r[84] in CEILING\n'), (LIMITED, 'f.limited = asked and not f.late and limits')),
    ('the entry limits come before the request limit', 20, 'ENTRY-016', ('(5, 5, TOP, lambda f: not f.within)', '(5, 5, TOP, lambda f: not f.within and not (f.limited and not f.passed))')),
    ('a purchase that was charged before its record is marked too', 20, 'ENTRY-027', ('== CARD and s.posted == 0', '== CARD')),
    ('an overtaken request can pass the entry test', 20, 'ENTRY-008', ('(n < s.network_next or s.entry_points', '(s.entry_points')),
    ('an end binds its number', 21, 'NUMBER-015', ('self.settles(r, r[64] == 1)', 'self.settles(r, True)')),
    ('an end settles nothing', 21, 'NUMBER-012', ('self.settles(r, r[64] == 1)', 'r[64] == 1 and self.settles(r, True)')),
    ('a number goes to its last account', 21, 'NUMBER-014', ('binds = binds and v not in self.bound', 'binds = bool(binds)')),
    ('a leg that names a slot is taken when its number is known', 21, 'NUMBER-019', ('if account is None or any(r[16:20]) or any(r[64:68])', 'if account is None or any(r[64:68])')),
    ('a payout takes no account of held money', 15, 'PAY-192', ('led.confirmed_holds - self.held(a, d + 1) - self.unknown(s))', 'led.confirmed_holds - self.unknown(s))')),
    ('held money leaves room for a take-back', 15, 'PAY-192', ('led.confirmed_holds - self.held(a, self.first)', 'led.confirmed_holds')),
    ('a refund leaves what is missing on the statement', 15, 'PAY-190', ('elif c and self.R >= 15:', 'elif False:')),
    ('a take-back leaves what is missing on the statement', 15, 'PAY-191', ('if self.R >= 15 and c and c == led.cycles_closed and not r.marks', 'if False and not r.marks')),
    ('a fee found by a return belongs to the statement before its own cycle', 15, 'PAY-188', ('sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1 and not y.marks & FEE_AGAIN) + (0 if late else super().fee(i))', 'super().fee(i)')),
    ('a payment that came back earns a fee back', 15, 'PAY-189', ('return super().paid(i) - self.came_back(i)', 'return super().paid(i)')),
    ('a take-back gives a dispute all that the refund took off', 14, 'PAYOUT-140', ("rest = max(0, d.refunded - r.raised)", "rest = max(0, d.refunded - r.refund_amount + r.debit)")),
    ('nothing stays of a refund when the claim was won', 14, 'PAYOUT-143', ('stays = min(off, sum(own.values()))', 'stays = 0')),
    ('the other refund has raised nothing', 14, 'PAYOUT-150', ('if stands and carried:', 'if False:')),
    ('a refund that went before the due day is off the statement', 14, 'PAYOUT-138', ('if least or r.taken_back_day >= self.st[i].due_day]', ']')),
    ('a payout does not know of the block', 17, 'PAYOUT-145', ('return s.standin_sum if self.R >= 17 else 0', 'return 0')),
    ('the printed balance of a statement stands', 15, 'PAY-196', ('x = self.book.recount(self.k)', 'x = self.z.new_balance')),
    ('the printed mark of a statement stands', 15, 'PAY-197', ('x = self.z.flags & ~NOT_IN_FULL | NOT_IN_FULL * self.book.failed(self.k)', 'x = self.z.flags')),
    ('the printed cent-days of a statement stand', 15, 'PAY-210', ("self.book, self.k, self.z, self.interest_sum = book, k, z, sum_", "self.book, self.k, self.z, self.interest_sum = book, k, z, z.interest_sum")),
    ('a claim is judged again at every return', 15, 'PAY-201', ('if (other or turned) and DISPUTED <= e.state', 'if DISPUTED <= e.state')),
    ('a claim keeps what it found', 15, 'PAY-201', ('if mark != e.marks & disputes_refunds.A.SET_ASIDE:', 'if False:')),
    ('a fee that went back stays away', 15, 'PAY-209', ('led.posted_balance += interest + fees', 'led.posted_balance += interest')),
    ('a fee charged again is the fee of a statement', 15, 'PAY-203', ('fees, first.marks | FEE_AGAIN', 'fees, first.marks')),
    ('the due day of a disputed account writes nothing', 15, 'PAY-205', ("self.note(a, i, 'missing', unpaid)", 'pass')),
    ('a verdict leaves the kept days', 15, 'PAY-199', ('self.move(a, q, -owed - sum(x for h', 'self.move(a, q, 0 * sum(x for h')),
    ('a verdict leaves what is missing', 15, 'PAY-206', ('            if due <= summed:', '            if False:')),
    ('a refund of the offer comes off the standard part', 16, 'OFFER-122', ("            if self.of_offer(a, r):\n                O -= old", "            if False:\n                O -= old")),
    ('the minimum stays what was printed', 16, 'OFFER-122', ('return S, O, min(z.minimum_due, S + O)', 'return S, O, z.minimum_due')),
    ('payments stay where they went when a refund comes', 16, 'OFFER-123', ('return whole[1] - left[1] + to_offer, whole[0] - left[0] + to_standard', 'to_offer, to_standard = split(led.cycle_payments, *whole, self.turned(a, self.first))\n        return whole[1] - left[1] + to_offer, whole[0] - left[0] + to_standard')),
    ('the new part comes off the standard balance first', 16, 'OFFER-124', ("(new, ('offer', 'standard') if of_offer else ('standard', 'offer'))", "(new, ('standard', 'offer'))")),
    ('a take-back is a debit of the standard balance', 16, 'OFFER-127', ('*((0, rest) if self.of_offer(a, r) else (rest, 0))', '*(rest, 0)')),
    ('a take-back puts nothing back on the offer part', 16, 'OFFER-127', ('o.offer_balance += taken[0] - now[0]', 'pass')),
    ('a late step counts its take-backs on every day', 16, 'OFFER-125', ('self.late2[a] = s_ + off - (o.offer_balance - had), o_ + o.offer_balance - had', 'self.late2[a] = s_, o_')),
    ('a refund of a posted purchase is one of the offer whatever it names', 16, '*Words*', ('and not r.marks & NOT_POSTED and self.at(r.approval_slot).flags & IN_OFFER', 'and self.at(r.approval_slot).flags & IN_OFFER')),
    ('an approval by the network decides before its report', 16, 'OFFER-041', ('and (s.response != 6 or s.legs & ADVISED)', '')),
    ('only the issuer confirms', 16, 'OFFER-040', ("s.legs & RECORDED and self.R >= CODE_OPENS.get(s.response, TOP) and (s.response != 6 or s.legs & ADVISED)", 's.legs & RECORDED and s.response == 1')),
    # version 18
    ('a step at midnight counts the day that begins as one of its window', 18, 'OPEN-005', ('day = min((S - 1) // DAY_NS,', 'day = min(S // DAY_NS,')),
    ('a stated day before the window counts', 18, 'OPEN-005', ('max(self.START_DAY + s.stated_day - 2, before // DAY_NS)', 'self.START_DAY + s.stated_day - 2')),
    ('a stated day after the window counts', 18, 'OPEN-005', ('day = min((S - 1) // DAY_NS, max(self.START_DAY + s.stated_day - 2, before // DAY_NS))', 'day = max(self.START_DAY + s.stated_day - 2, before // DAY_NS)')),
    ('a cycle can close on the opening day', 18, 'OPEN-011', ('self.R >= 18 and d <= self.opened(a)', 'self.R >= 18 and d < self.opened(a)')),
    ('a day before the opening bears interest', 18, 'OPEN-033', ('(self.R < 18 or d >= self.opened(a))', 'True')),
    ('the opening day bears no interest', 18, 'OPEN-033', ('(self.R < 18 or d >= self.opened(a))', '(self.R < 18 or d > self.opened(a))')),
    ('the stated day is the one before', 18, 'OPEN-027', ('// DAY_NS - self.START_DAY + 2 if self.R >= 18 else 0', '// DAY_NS - self.START_DAY + 1 if self.R >= 18 else 0')),
    ('only a step that closes a day finds an account', 18, 'OPEN-005', ('if s.status == 1 and led.opening_day == 0:', 'if s.status == 1 and led.opening_day == 0 and S // DAY_NS > before // DAY_NS:')),
]
B = [
    ('the first part ends every approval by the network', 7, 'LIFE-086', ('left = 0 if last_part else', 'left = 0 if last_part or answer == 6 and claimed else')),
    ('a reversal that waited for the advice ends the approval', 7, 'LIFE-119', ('left = 0 if last_part else', 'left = 0 if last_part or answer == 6 and undone and self.g(q, 48, 1) == 0 else')),
    ('the term of an approval by the network runs from the request', 6, 'STANDIN-061', ('since = self.now if state else since', 'since = self.g(q, 8, 4) if state == 1 and answer == 6 else self.now if state else since')),
    ('over-cleared is marked beside no-approval too', 7, 'LIFE-091', ('and over and not flags & 1', 'and over')),
    ('a refund takes the money of the running cycle first', 9, 'REFUND-039', ('min(young, max(0, min(x - calm, bold)) + max(0, x - old - bold))', 'min(young, x)')),
    ('what refunds gave back of the step stays out twice', 9, 'REFUND-086', ('min(x, self.g(q, 32, 4) - took[q]) if self.R >= 9 else x', 'x')),
    ('a refund does not lower what must be paid', 9, 'REFUND-046', ('            least = min(least, max(0, balance - book.returned(c, None, True)))\n', '')),
    ('after-test looks at the day of the step', 9, 'REFUND-044', ('32, 4) < self.first', '32, 4) < self.end')),
    ('the network answers for a virtual card', 12, 'TOKEN-040', ('return 7 if cls == 3 else self.instead', 'return self.instead')),
    ('a late yes is not known to the issuer', 17, 'STANDIN-151', ('if answer == 12 or answer == 6 and', 'if answer == 6 and')),
    ('the reach is fifteen', 20, 'ENTRY-058', ('n > known + 15', 'n > known + 14')),
    ('a proven request can be out of reach', 20, 'ENTRY-059', ('if claimed and n > known', 'if R >= 20 and n > known')),
    ('an approval that comes after the charge gives nothing back', 20, 'ENTRY-031', ('if R >= 20 and code == 1 and', 'if False and')),
    ('an end settles nothing', 21, 'NUMBER-012', ('if self.take(twin, came) and kind in (1, 12)', 'if self.take(twin, came) and (kind == 1 or kind == 12 and rec[64] == 1)')),
    ('a repeat after the change is not asked of the network', 6, 'SWITCH-062', ('self.instead(h, n, x, known)            #', 'pass            #')),
    ('the last day of the window is the opening day', 18, 'OPEN-005', ('or sorted(three)[1])', 'or sorted(three)[2])'), ('2, sorted(three)[1])', '2, sorted(three)[2])')),
    ('a cycle can close on the opening day', 18, 'OPEN-011', ('d - self.start > self.met - 2', 'd - self.start >= self.met - 2')),
    ('a day before the opening bears interest', 18, 'OPEN-033', ('if not is_open or q - self.start < self.met - 2:', 'if not is_open:')),
]


def planted(which, edits):
    path = os.path.join(HERE, 'joined_%s.py' % which.lower())
    text = open(path, encoding='utf-8').read()
    for old, new in edits:
        assert text.count(old) == 1, (text.count(old), old)
        text = text.replace(old, new)
    module = type(sys)('planted')
    module.__file__ = path
    exec(compile(text, path, 'exec'), module.__dict__)
    return lambda par: module.Model(**par)


def mark(m):
    return zlib.crc32(m.t), len(m.egress), len(m.dlq), zlib.crc32((m.egress or [b''])[-1] + (m.dlq or [b''])[-1] + m.disk)


SLOW = ['%s-examples.md' % p for p in ('account-openings', 'disputes-refunds', 'front-of-path', 'card-numbers', 'stand-in-complete', 'tokens', 'year-change', 'entry-limits', 'stand-in',
                                       'refunds-interest', 'approval-parts', 'approval-life', 'refunds', 'interest', 'mid-year-rule', 'payments', 'second-rate', 'credit-balance', 'approval-kinds', 'disputes')]


class Streams:
    """The streams with what the unplanted model says after each record, made once."""

    def __init__(self, module, folders=20, make=60, regular=24):
        self.sets = {'folder': [], 'joined': []}
        for name, (generate, _, _) in check.FOLDERS.items():
            for seed in range(folders):
                par, recs = generate(seed)
                par = check.parameters(par)
                recs = [ex.chip(r) if name in ('stand-in-complete', 'payments', 'openings') and par['R'] >= 10 else bytes(r) for r in map(bytes, recs)]
                self.add('folder', '%s %d' % (name, seed), par, recs, module)
        for kind, n in ('make', make), ('regular', regular):
            for seed in range(n):
                self.add('joined', '%s %d' % (kind, seed), *getattr(joined_streams, kind)(seed), module)
        for seed in range(40):
            self.add('joined', 'offers %d' % seed, *joined_rate.drawn(seed), module)
            self.add('joined', 'openings %d' % seed, *joined_openings.drawn(seed), module)

    def add(self, group, name, par, recs, module):
        m, marks = module.Model(**par), []
        recs = [ex.at_its_place(m, bytes(r)) for r in recs] if par['R'] >= 15 else recs
        for r in recs:
            m.push(r)
            marks.append(mark(m))
        self.sets[group].append((name, par, recs, marks))

    def first(self, make, group, version):
        for name, par, recs, marks in self.sets[group]:
            if par['R'] < version:
                continue
            try:
                m = make(par)
                for i, r in enumerate(recs):
                    m.push(r)
                    if mark(m) != marks[i]:
                        return name
            except Exception as e:
                return '%s (%s)' % (name, type(e).__name__)
        return '-'


def examples(make, version):
    """The first example that fails, page by page from the fastest page."""
    pages = [page for page, (at, *_) in ex.PAGES.items() if (version <= 6 if isinstance(at, str) else at >= version)]
    for page in sorted(pages, key=SLOW.index):
        _, sections, example = ex.PAGES[page]
        named, short = ex.named_by_the_page(page, make if page.startswith(('payments', 'second-rate')) else ex.placed(make)), page.replace('-examples.md', '')
        for sec in sections():
            try:
                if example(sec, named)[1]:
                    return '%s %s' % (short, ex.name(sec))
            except Exception:                               # a model that stops is a model that differs
                return '%s %s' % (short, ex.name(sec))
        if page.startswith(('mid-year', 'stand-in-complete')):  # what a page checks beside its sections
            for g in ex.play(page, make):
                if g[2]:
                    return '%s %s' % (short, g[0])
    return '-'


def cases(make):
    for name, case in {**joined_cases.CASES, **joined_hand.CASES, **joined_rows.cases()}.items():
        try:
            if joined_cases.play(make, case)[1]:
                return name
        except Exception as e:
            return '%s (%s)' % (name, type(e).__name__)
    return '-'


def main(which='A', first=0, last=999):
    plants = {'A': A, 'B': B}[which][int(first):int(last)]
    for p in plants:
        planted(which, p[3:])
    streams = Streams({'A': joined_b, 'B': joined_a}[which])
    print('ready', len(plants), time.strftime('%H:%M'), flush=True)
    for name, version, line, *edits in plants:
        make = planted(which, edits)
        print(' | '.join((name, str(version), line, examples(make, version), cases(make), streams.first(make, 'folder', version), streams.first(make, 'joined', version))), flush=True)


if __name__ == '__main__':
    main(*sys.argv[1:])

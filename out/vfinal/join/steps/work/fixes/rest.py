from ed import *
ES=D+'engine/engine-specs.md'; ED=D+'engine/engine-design.md'; XS=D+'proof/proof-specs.md'; XD=D+'proof/proof-design.md'
import os
# engine
ed(ES,("bytes `0..1`, `51..52` and `60..64` of REFUND slots, bytes `0..1`, `4..8`, `48..49` and `52..60` of request places","bytes `0..1`, `32..40`, `51..52` and `60..64` of REFUND slots, bytes `0..1`, `4..8`, `48..49` and `52..60` of request places"),
("and the five of `../rules/credit-balance-design.md` §5.3 and the reserved ranges `2..4` and `32..48`,","and the seven of `../rules/credit-balance-design.md` §5.3 and the reserved ranges `2..4` and `40..48`,"),
("bytes `32..36` and `40..60` of PAYMENT slots and the bytes of HISTORY slots","bytes `12..16` and `32..64` of PAYMENT slots and the bytes of HISTORY slots"),
("bytes `0..4`, `8..24` and `48..60` of a PAYMENT slot","bytes `0..4`, `8..24`, `36..40` and `48..64` of a PAYMENT slot"),
("it shall write bytes `0..32` of the PAYMENT slot as","it shall write bytes `0..12` and `16..32` of the PAYMENT slot as"))
ed(ED,("| REFUND | bit 1 of byte 0 (`legs`), `51..52` (`taken_back_cycle`), `60..64` (`taken_back_day`) |","| REFUND | bit 1 of byte 0 (`legs`), `32..36` (`raised`), `36..40` (`stays`), `51..52` (`taken_back_cycle`), `60..64` (`taken_back_day`) |"),
("the five new fields of REFUND (`NC-GYM-CARD-ENGINE-RUN-386`)","the seven new fields of REFUND (`NC-GYM-CARD-ENGINE-RUN-386`)"),
("`DISPUTE.refunded`, is lowered by what the refund took off (`NC-GYM-CARD-RULES-PAYOUT-140`).","`DISPUTE.refunded`, is lowered by what the credit of the refund had raised it (`NC-GYM-CARD-RULES-PAYOUT-140`). Where the dispute was won meanwhile, a part of the refund stays instead (`NC-GYM-CARD-RULES-PAYOUT-143`)."),
("| PAYMENT | `32..36`, `40..60` |","| PAYMENT | `12..16` (`sum0`), `32..64` |"),
("`card.issuer` writes both into `0..32` of the PAYMENT slot (`NC-GYM-CARD-ENGINE-OPS-302`)","`card.issuer` writes both into `0..12` and `16..32` of the PAYMENT slot (`NC-GYM-CARD-ENGINE-OPS-302`)"),
("On a PAYMENT slot settlement's `held` at `32..36` lies in the mask of the network's operator and","On a PAYMENT slot settlement's `sum0` at `12..16` lies in the mask of the issuer's operator, `held` at `32..36` and `sum1` at `36..40` in that of the network's and"),
("a return can need the four before.","a return can need the four before. A return to an account with a dispute reads every cut statement of the account and its DISPUTE and REFUND slots, like the end of a dispute."))
# proof
ed(XS,("reports a difference in byte 1, bytes 20 to 27, byte 51 or bytes 60 to 63 of a REFUND slot","reports a difference in byte 1, bytes 20 to 27, bytes 32 to 39, byte 51 or bytes 60 to 63 of a REFUND slot"),
("X5, CD1 to CD9, PB1 to PB8 or RO1","X5, CD1 to CD13, PB1 to PB13 or RO1"),base=False)
ed(XD,("X5, CD1 to CD9, PB1 to PB8 and RO1","X5, CD1 to CD13, PB1 to PB13 and RO1"),
("| — | What a return does to the interest and the grace of a disputed account | **Open** in the rules (`../rules/payments-design.md` §19). No stream of this version has both |",
 "| — | A payment that comes back to an account with a dispute leaves the interest, the grace and the fees of the account without it | **In part**. PB9 to PB12 of `../rules/versions-together-examples.md` state values, and pipeline and oracle are compared on them (§17.3). `returns` has no disputes, so no generated stream of this section has both. A world whose settings give disputes and returns has both; of its images the checker names V19, V20, V24, V25, VI1, VI2, VI5, VY5, VY7 and VY9 as skipped for such an account (`NC-GYM-CARD-RULES-PAY-194`) |"),
("and V14, V20, V21, V22, V24, V25, VI1, VI2 and VI5 are neither evaluated nor named (`NC-GYM-CARD-PROOF-2066`).","and V14, V20, V21, V22, V24, V25, VI1, VI2 and VI5 are neither evaluated nor named for an account without a dispute (`NC-GYM-CARD-PROOF-2066`); what is judged on one with a dispute, `NC-GYM-CARD-RULES-PAY-194` says."),
("| P56 | 6 Mar | the ingress | payment 0 `interest_added` −637;","| P3 | 6 Feb | the ingress | payment 0 `sum0` +1 | VY8 |\n| P56 | 6 Mar | the ingress | payment 0 `interest_added` −637;"),base=False)
ed(T+'payments/pay_check.py',("    ('P56', '6 Mar', None, True, {('payment 0', 'interest_added'): -637,","    ('P3', '6 Feb', None, True, {('payment 0', 'sum0'): 1}, 'VY8'),\n    ('P56', '6 Mar', None, True, {('payment 0', 'interest_added'): -637,"))
# the prose check of version 7 reads the proof text from its own section up to that of version 15, whose examples are named P44 as well
ed(T+'approval-parts/parts_prose.py',("PROOF7 = PROOF[PROOF.index('## 17. Rules Version 7'):]","PROOF7 = PROOF[PROOF.index('## 17. Rules Version 7'):PROOF.index('## 25. Rules Version 15')]      # which has a P44 of its own"))
# misreadings
ed(T+'joined/joined_misread.py',
("('led.confirmed_holds - self.held(a, d + 1))', 'led.confirmed_holds)')","('led.confirmed_holds - self.held(a, d + 1) - self.unknown(s))', 'led.confirmed_holds - self.unknown(s))')"),
("('sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1) + (0 if late else super().fee(i))', 'super().fee(i)')","('sum(y.fee_charged for y in self.bounced if y.credited_cycle == i + 1 and not y.marks & FEE_AGAIN) + (0 if late else super().fee(i))', 'super().fee(i)')"),
("('return super().paid(i) - sum(y.amount for y in self.bounced if y.credited_cycle == i + 1)', 'return super().paid(i)')),\n","""('return super().paid(i) - self.came_back(i)', 'return super().paid(i)')),
    ('a take-back gives a dispute all that the refund took off', 14, 'PAYOUT-140', ("rest = max(0, d.refunded - r.raised)", "rest = max(0, d.refunded - r.refund_amount + r.debit)")),
    ('nothing stays of a refund when the claim was won', 14, 'PAYOUT-143', ('stays = min(off, sum(own.values()))', 'stays = 0')),
    ('the other refund has raised nothing', 14, 'PAYOUT-150', ('if stands and carried:', 'if False:')),
    ('a refund that went before the due day is off the statement', 14, 'PAYOUT-138', ('if least or r.taken_back_day >= self.st[i].due_day]', ']')),
    ('a payout does not know of the block', 17, 'PAYOUT-145', ('return s.standin_sum if self.R >= 17 else 0', 'return 0')),
    ('the printed balance of a statement stands', 15, 'PAY-196', ('x = self.book.recount(self.k)', 'x = self.z.new_balance')),
    ('the printed mark of a statement stands', 15, 'PAY-197', ('x = self.z.flags & ~NOT_IN_FULL | NOT_IN_FULL * self.book.failed(self.k)', 'x = self.z.flags')),
    ('the printed cent-days of a statement stand', 15, 'PAY-210', ("self.book, self.k, self.z, self.interest_sum = book, k, z, sum_", "self.book, self.k, self.z, self.interest_sum = book, k, z, z.interest_sum")),
    ('a claim keeps what it found', 15, 'PAY-201', ('if mark != e.marks & disputes_refunds.A.SET_ASIDE:', 'if False:')),
    ('a fee that went back stays away', 15, 'PAY-209', ('led.posted_balance += interest + fees', 'led.posted_balance += interest')),
    ('a fee charged again is the fee of a statement', 15, 'PAY-203', ('fees, first.marks | FEE_AGAIN', 'fees, first.marks')),
    ('the due day of a disputed account writes nothing', 15, 'PAY-205', ("self.note(a, i, 'missing', unpaid)", 'pass')),
    ('a verdict leaves the kept days', 15, 'PAY-199', ('self.move(a, q, -owed - sum(x for h', 'self.move(a, q, 0 * sum(x for h')),
    ('a verdict leaves what is missing', 15, 'PAY-206', ('            if due <= summed:', '            if False:')),
"""))
print('rest ok')

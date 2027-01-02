"""Step 19: acquirers-examples.md on version 18, and its reader.  usage: page.py CLONE"""
from ed19 import *
import re
X='rules/acquirers-examples.md'
ed(X,
('`DAYS = 60`, `N = 4`, `F = 4`, `I = 4`, `Q = 3`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`. "Run" always names `R`.','`DAYS = 60`, `N = 4`, `F = 4`, `D = 0`, `I = 4`, `Q = 3`, `LATE_FEE_FIRST = 3,000`, `LATE_FEE_REPEAT = 4,100`, `HOLD_DAYS = 7`, `PAYOUT_DAYS = 5`, `PAYOUT_CYCLES = 0`, `PLACES = 55`, `OFFERS = 0`; the others have their default values. "Run" always names `R`.'),
('The PARTY slots are 25 to 28 for the issuers 1 to 4, 29 to 31 for the acquirers 1 to 3 and 32 for the unassigned bank, number 4. The table has `1 + 2 × (2 + 2 + 4 + 4) + 4 + 3 + 1 = 33` slots.','An account has 11 slots for payouts, 56 for payments and 24 for the days behind, so `PARTIES = 1 + 2 × (2 + 2 + 4 + 4 + 11 + 56 + 24) = 207`. The PARTY slots are 207 to 210 for the issuers 1 to 4, 211 to 213 for the acquirers 1 to 3 and 214 for the unassigned bank, number 4. The table has `207 + 4 + 3 + 1 = 215` slots.'),
('limit 1,000,000, cycle day 1, stamped','limit 1,000,000, cycle day 1, interest rate 0, stamped'),
('- Every request goes to its account\'s issuer.','- Every request goes to its account\'s issuer, is answered in time (`answer_ms` 0) and reads the chip (`entry_mode` 1); none is an estimate or an extending request.'),
('| `REFUND`: slot 25, 5,000 for no purchase, `account_slot` 3 |','| `REFUND`: slot 207, 5,000 for no purchase, `account_slot` 3 |'),
('| `REFUND`: slot 25, 5,000 for no purchase, account 1 |','| `REFUND`: slot 207, 5,000 for no purchase, account 1 |'),
('| `REFUND`: slot 31, 5,000','| `REFUND`: slot 213, 5,000'),('| `CLEARING`: slot 31, 5,000','| `CLEARING`: slot 213, 5,000'),('| `REVERSAL`: slot 31, 5,000','| `REVERSAL`: slot 213, 5,000'),
('| `REFUND`: slot 33, 5,000','| `REFUND`: slot 215, 5,000'),
('If the REFUND slots went on behind slot 24, slot 25 would be the first place of an account 2, whose AUTH slot would be 3. The run has no such account, and slot 25 is issuer 1. Slot 32 is the last of the table.','Slot 207 is issuer 1 and slot 213 acquirer 3, and no record can be addressed to either, whatever account it names. Slot 214 is the last of the table.'),
('Version 19 reads two bytes that version 9 wants to be 0, and no others.','Version 19 reads two bytes that version 18 wants to be 0, and no others.'),
('Run: `R = 9`.','Run: `R = 18`.'),
('| `REFUND`: slot 25, 10,000 for no purchase, account 1 | dead letter, reason 8 |','| `REFUND`: slot 207, 10,000 for no purchase, account 1 | dead letter, reason 8 |'),
('In version 9 the two bytes have to be 0, and the table ends with slot 24.','In version 18 the two bytes have to be 0, and the table ends with slot 206.'),
('| 19 | 1 | 65,535 | 65,532 | 4 | 9 | accepted |\n| 19 | 1 | 65,535 | 65,532 | 4 | 10 | refused |\n| 9 | 1 | 65,535 | 65,532 | 4 | 10 | accepted |\n| 9 | 4 | 4 | 2 | 4 | 0 | accepted |\n| 10 | 4 | 4 | 2 | 4 | 3 | refused |\n| 18 | 4 | 4 | 2 | 4 | 3 | refused |','| 19 | 1 | 65,535 | 65,441 | 4 | 9,018 | accepted |\n| 19 | 1 | 65,535 | 65,441 | 4 | 9,019 | refused |\n| 18 | 1 | 65,535 | 65,441 | 4 | 9,019 | accepted |\n| 18 | 4 | 4 | 2 | 4 | 0 | accepted |\n| 22 | 4 | 4 | 2 | 4 | 3 | refused |'),
('With two statements an account has `2 + 2 + 1 + 65,535 = 65,540` slots in the sixth to eighth row. `1 + 65,532 × 65,540 = 4,294,967,281`, and the banks add `4 + 9 + 1 = 14`: together','With two statements an account has `2 + 2 + 1 + 65,535 + 11 + 56 + 24 = 65,631` slots in the sixth to eighth row. `1 + 65,441 × 65,631 = 4,294,958,272`, and the banks add `4 + 9,018 + 1 = 9,023`: together'),
('Version 9 does not read `Q`.','Version 18 does not read `Q`.'),
('so no image of another version fits it.','so no image of a lower version fits it.'),
('| 19 | 9 | refused |','| 19 | 18 | refused |'),('| 9 | 19 | refused |','| 18 | 19 | refused |'),
('`25 + 4 + 400 = 429`','`207 + 4 + 400 = 611`'),
('After the TICK of 1 Jan 10:00, slot 30 has `position` 1,000.','After the TICK of 1 Jan 10:00, slot 212 has `position` 1,000.'),
('The table has `25 + 4 + 1 + 1 = 31` slots.','The table has `207 + 4 + 1 + 1 = 213` slots.'))
t=rd(X)
print('   left:',[l[:140] for l in t.split('\n') if re.search(r'ersion 9|R = 9|\b25 to|slot 2[5-9]|slot 3\d\b|slot 4\d\d',l)])
J=sys.argv[1]+'/gym/card-year/third-model/'
def py(f,*p):
    t=open(J+f,encoding='utf-8').read()
    for a,b in p:
        if t.count(a)!=1: miss(f,t.count(a),a[:120]); continue
        t=t.replace(a,b)
    open(J+f,'w',encoding='utf-8').write(t)
py('acquirers/acquirers_examples.py',
('"""Reads acquirers-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches)."""','"""Reads acquirers-examples.md and plays each example on a model: example(section, make) -> (values compared, mismatches).\n\nThe models of this folder have no slot of the versions 11 to 18, 182 in the run of the page, so a PARTY slot that it names is theirs 182 slots\nearlier (`BETWEEN`), and the two rows of RQ37 at the bound of the table are not theirs to judge.  The joined models have them all."""'),
("VALUES = 1_094 ","BETWEEN = 182\nVALUES = 1_091 "),
('    slot, x = int(slot), num(x)\n','    slot, x = int(slot), num(x)\n    slot -= BETWEEN if slot >= 207 else 0\n'),
("        want[when(t)] += [(int(h), f, num(v)) for f, v in got]","        want[when(t)] += [(int(h) - BETWEEN * (int(h) >= 207), f, num(v)) for f, v in got]"),
('        for *row, out in lines:\n            try:','        for *row, out in lines:\n            if BETWEEN and num(row[3]) > 2 and num(row[0]) == 19:\n                continue\n            try:'))
py('acquirers/acquirers_a.py',('if R not in (1, 2, 3, 4, 5, 7, 9, 19):','if R not in (1, 2, 3, 4, 5, 7, 9, 18, 19):'),
("Below version 19 it is version 9's model, and `Q` is not read.\"\"\"","Below version 19 it is version 9's model, and `Q` is not read;\n18 is read as 9: nothing that versions 10 to 18 add is here. ../joined/ has version 19 on top of them.\"\"\""))
py('acquirers/acquirers_b.py',('rules_version=9 if v == 19 else 0 if v in (6, 8) or v > 9 else v','rules_version=9 if v in (18, 19) else 0 if v in (6, 8) or v > 9 else v'))
py('joined/joined_examples.py',
("'credit-balance', 'payments', 'second-rate', 'openings')]","'credit-balance', 'payments', 'second-rate', 'openings', 'acquirers')]"),
('  second-rate         the lane','  acquirers           a PARTY slot lies behind all others, and every row of RQ37 is judged\n  second-rate         the lane'),
("credit.REFUSED = Refused,\n","credit.REFUSED = Refused,\nbanks = read_again('acquirers_examples', 'acquirers', [\n    ('BETWEEN = 182', 'BETWEEN = 0'), ('return g.Y0 + {', 'return g.PARTIES + {'),\n    (\"            except (A.Refused, REFUSED):\\n                got = 'refused'\\n\", \"            except (A.Refused, REFUSED):\\n                got = 'refused'\\n            except MemoryError:\\n                got = 'accepted'\\n\")])\nbanks.A = types.SimpleNamespace(**{**vars(banks.A), 'Model': lambda **par: joined_a.Model(**{**BANKS_PAGE, **par}), 'F': joined_a.F})\nbanks.REFUSED, BANKS_PAGE = Refused, {'D': 0, 'PAYOUT_CYCLES': 0}\n"),
("    'entry-limits-examples.md': (20,","    'acquirers-examples.md': (19, banks.sections, lambda s, make: banks.example(s, chipped(make))),\n    'entry-limits-examples.md': (20,"),
("'F': 0} if page == 'disputes-examples.md' else {}","'F': 0} if page == 'disputes-examples.md' else BANKS_PAGE if page.startswith('acquirers') else {}"))
py('joined/joined_examples.py',
('rec[23] == 0xA0 and not any(rec[84:]):','rec[23] == 0xA0 and not any(rec[84:100]) and not any(rec[102:]):'),
('def at_its_place(m, rec):','''def banked(make):
    """A model that takes the records of readers and streams written before version 19: from that version on each comes through its merchant's bank."""
    def made(par):
        m = make(par)
        if m.R >= 19:
            push = m.push
            m.push = lambda rec: push(through_its_bank(m, bytes(rec)))
        return m
    return made


def through_its_bank(m, rec):
    if rec[22] == 1 and rec[20] in joined_a.NAMES_A_BANK and not rec[21] and rec[44] == 1 and not any(rec[100:102]) and joined_a.crc(rec) == int.from_bytes(rec[40:44], 'little'):
        Q = m.Q if hasattr(m, 'Q') else m.p['Q']
        rec = joined_a.seal(rec[:100] + (1 + int.from_bytes(rec[72:76], 'little') % Q).to_bytes(2, 'little') + rec[102:])
    return rec


def at_its_place(m, rec):'''),
("    out, make = [], named_by_the_page(page,","    make = make if page.startswith('acquirers') else banked(make)\n    out, make = [], named_by_the_page(page,"))
print('bad',BAD[0])

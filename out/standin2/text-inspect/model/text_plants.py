#!/usr/bin/env python3
"""Errors of mine in the documents, one at a time in memory, against the author's `complete_docs.py lines` and `facts`.  text_plants.py CLONE"""
import sys, os
C = os.path.join(sys.argv[1], 'gym/card-year/third-model/stand-in-complete'); sys.path[:0] = [C, os.path.join(C, '../stand-in')]; sys.dont_write_bytecode = True
import complete_docs as D
RS, RD, DD = 'rules/stand-in-complete-specs.md', 'rules/stand-in-complete-design.md', 'decisions/stand-in-complete.md'
P = [
 ('D1 the count may reach 30 only', RS, 'lies outside `0 ..= 31`', 'lies outside `0 ..= 30`'),
 ('D2 another default for the missing sums', RS, 'state in that manifest 75,000 for a missing', 'state in that manifest 57,000 for a missing'),
 ('D3 a block moves on while d + k < 4', RS, 'has an open block of day `d` that is not marked and has `d + k <= 4`', 'has an open block of day `d` that is not marked and has `d + k < 4`'),
 ('D4 the late yes adds the amount of the request', RS, 'the card year shall add `y` to `AUTH.holds_window` (`u32` at byte 28), also when `y` differs', 'the card year shall add `x` to `AUTH.holds_window` (`u32` at byte 28), also when `y` differs'),
 ('D5 the comparison of the window leaves the entries 12 out', RS, 'is 1 or 12 and `APPROVAL.legs`', 'is 1 and `APPROVAL.legs`'),
 ('D6 one digit of the CRC of the worked record', RS, '0x40B0FD5C', '0x40B0FD5D'),
 ('D7 UNREPORTED in bit 4', RS, 'bit 2 for `AFTER_END` and bit 5 for `UNREPORTED`, and keep bits 3, 4, 6 and 7 zero', 'bit 2 for `AFTER_END` and bit 4 for `UNREPORTED`, and keep bits 3, 5, 6 and 7 zero'),
 ('D8 a counterpart that is not one', RS, '| `STANDIN-063` | `STANDIN-147` |', '| `STANDIN-063` | `STANDIN-146` |'),
 ('D9 decision page: the column "Last days" of ten silent days', DD, '| Ten silent days, the same | $4,000 | $1,800 | $1,800 | $600 |', '| Ten silent days, the same | $4,000 | $1,800 | $1,600 | $600 |'),
 ("D10 Canada's number on day 4", RD, '| Canada | 4, 6, 6, then **5** | |', '| Canada | 4, 6, 6, then **4** | |'),
 ('D11 the bound of outage_max_s', 'world/world-design.md', '`outage_max_s` may be up to 432,000', '`outage_max_s` may be up to 342,000'),
 ('D12 unknown_kind may write the known kind 17', 'world/world-specs.md', '`below(3)`-th, from 0, of 0, 18 and 65,535', '`below(3)`-th, from 0, of 0, 17 and 65,535'),
 ('D13 20 kills in the line, 25 in the design', 'proof/proof-specs.md', 'shall also run `standin-answers` and `standin-days` under 3 seeds with 25 kills each', 'shall also run `standin-answers` and `standin-days` under 3 seeds with 20 kills each'),
 ('D14 card.network tells card.issuer 3 for a wrong issuer', 'engine/engine-specs.md', 'to 1 where the record names the issuer that holds the account and to 2 otherwise', 'to 1 where the record names the issuer that holds the account and to 3 otherwise'),
 ('D15 pairing table: a late no is stored as 7', RD, '| approved | no | 6; nothing | `PENDING`, 6, none.', '| approved | no | 7; nothing | `PENDING`, 7, none.'),
 ('D16 block_first is window_base', RS, 'shall set `block_first` to `window_base + 1`', 'shall set `block_first` to `window_base`'),
 ('D17 a new line marked as implemented', RS, '- [ ] **NC-GYM-CARD-RULES-STANDIN-131**', '- [x] **NC-GYM-CARD-RULES-STANDIN-131**'),
 ('D18 an unchanged older line loses a word', 'rules/stand-in-specs.md', 'and bit 2 for "an accepted `ADVICE` was received", and keep bits 3 to 7 zero', 'and bit 2 for "an accepted `ADVICE` was received", and keep bits 4 to 7 zero'),
]
import contextlib, io
docs = D.documents(); found = D.facts()
def noticed(d):
    with contextlib.redirect_stdout(io.StringIO()): a, b = D.lines(d), D.told(d, found)
    return [str(e)[:90] for e in list(a) + list(b)]
print('unchanged:', noticed(docs) or 'nothing reported', flush=True); n = 0
for what, f, old, new in P:
    assert docs[f].count(old) == 1, (what, docs[f].count(old))
    got = noticed({**docs, f: docs[f].replace(old, new)}); n += not got; print(what, '|', got[:2] or 'NOT NOTICED', flush=True)
print(n, 'of', len(P), 'not noticed')

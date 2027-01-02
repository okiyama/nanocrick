"""fix7.py CLONE: the example BQ9 (a take-back of a refund in another merchant's name), its row syntax, the count, and the plant that it notices."""
import sys, pathlib
C = pathlib.Path(sys.argv[1])
D = C / 'docs/intent/gym/card-year'
J = C / 'gym/card-year/third-model/joined'
def rep(p, old, new):
    s = p.read_text(encoding='utf-8')
    assert s.count(old) == 1, (p.name, s.count(old), old[:70])
    p.write_text(s.replace(old, new), encoding='utf-8')
page = D / 'rules/versions-together-examples.md'
rep(page, '| BQ1 to BQ8 | records through a wrong bank', '| BQ1 to BQ9 | records through a wrong bank')
rep(page, 'The merchant is always 77, whose bank is 3 of `Q = 3`. A record comes from that bank unless the row names another.',
    'The merchant is 77, whose bank is 3 of `Q = 3`, unless the row names another. A record comes from the bank of its merchant unless the row names a bank.')
s = page.read_text(encoding='utf-8')
assert s.endswith('\n') and '### BQ9' not in s
page.write_text(s + '''
### BQ9. A refund in another merchant's name is taken back from that merchant's bank

Run: `R = 19`, `F = 1`.

The purchase was made at merchant 77, whose bank is 3. The refund names merchant 78, whose bank is 1, and comes through bank 2. It is credited and marked, and bank 1 owes the money: the bank of the merchant in the refund, neither the bank that sent it nor the bank of the purchase (`ACQUIRER-028`, `ACQUIRER-037`). The take-back gives the same bank its 30,000 again (`ACQUIRER-062`). Bank 3 keeps what the purchase brought it, and bank 2 never has a position.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 100,000, cycle day 15 | dropped |
| 1 Jan 10:10 | request: account 0, request 0, 30,000 | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 30,000, part 0, `more` 0 | dropped |
| 5 Jan 10:10 | `REFUND` account 0, refund 0 of request 0, 30,000, merchant 78, bank 2 | dropped |
| **5 Jan 11:00** | **state** | REFUND 15: `state` 1, `wrong_bank` 1; LEDGER 3: `posted_balance` 0; PARTY 189: `position` 0, `day_net` 30,000; PARTY 193: `position` −30,000, `day_net` −30,000; PARTY 194: `position` 0, `day_net` 0; PARTY 195: `position` 30,000, `day_net` 0 |
| 6 Jan 10:10 | `REFUND_TAKE_BACK` account 0, refund 0, 30,000, reason 2 | dropped |
| **6 Jan 11:00** | **state** | REFUND 15: `state` 2, `wrong_bank` 1; LEDGER 3: `posted_balance` 30,000; PARTY 189: `position` −30,000, `day_net` −30,000, `last_net` 30,000; PARTY 193: `position` 0, `day_net` 30,000, `last_net` −30,000, `last_day` 21,188; PARTY 194: `position` 0; PARTY 195: `position` 30,000, `day_net` 0, `last_net` 0 |
''', encoding='utf-8')
rep(D / 'proof/proof-specs.md', 'it shall run each of the examples BQ1 to BQ8 of', 'it shall run each of the examples BQ1 to BQ9 of')
rep(D / 'proof/proof-design.md', 'The examples BQ1 to BQ8 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well',
    'The examples BQ1 to BQ9 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well')
rows = J / 'joined_rows.py'
rep(rows, "    if m := re.fullmatch(f'(.*), bank {n}', cell):           # not its merchant's\n        return lambda k: k.via(num(m[2]), reader(m[1])(k))\n",
    "    if m := re.fullmatch(f'(.*), bank {n}', cell):           # not its merchant's\n        return lambda k: k.via(num(m[2]), reader(m[1])(k))\n"
    "    if m := re.fullmatch(f'(.*), merchant {n}', cell):       # in the name of another merchant, through that merchant's bank\n"
    "        return lambda k: named(k, num(m[2]), reader(m[1])(k))\n")
rep(rows, "def reader(cell):\n", "def named(k, merchant, r):\n    \"\"\"A record, or the legs of a request, in the name of a merchant and through the merchant's bank.\"\"\"\n"
    "    if isinstance(r, list):\n        return [named(k, merchant, x) for x in r]\n"
    "    return k.via(1 + merchant % k.g.Q, r[:72] + merchant.to_bytes(4, 'little') + r[76:])\n\n\ndef reader(cell):\n")
rep(rows, 'assert len(out) == 114, sorted(out)', 'assert len(out) == 115, sorted(out)')
mis = J / 'joined_misread.py'
rep(mis, "    ('the net of a day is not set back', 19, 'ACQUIRER-040', ('p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last - 1', 'p.last_net, p.last_day = p.day_net, self.last - 1')),\n]\n",
    "    ('the net of a day is not set back', 19, 'ACQUIRER-040', ('p.last_net, p.day_net, p.last_day = p.day_net, 0, self.last - 1', 'p.last_net, p.last_day = p.day_net, self.last - 1')),\n"
    "    ('a take-back is booked to the bank of the purchase', 19, 'ACQUIRER-062',\n"
    "     ('self.owe(a, self.R >= 19 and self.bank_of(r.merchant), r.refund_amount)', 'self.owe(a, self.R >= 19 and self.bank_of(self.at(r.approval_slot).merchant if r.approval_slot else r.merchant), r.refund_amount)')),\n]\n")
rep(mis, "    ('the unassigned bank is the last acquirer', 19, 'ACQUIRER-031', ('if self.g(q, 0, 1) & 1 else Q))', 'if self.g(q, 0, 1) & 1 else Q - 1))')),\n]\n",
    "    ('the unassigned bank is the last acquirer', 19, 'ACQUIRER-031', ('if self.g(q, 0, 1) & 1 else Q))', 'if self.g(q, 0, 1) & 1 else Q - 1))')),\n"
    "    ('a take-back is booked to the bank of the purchase', 19, 'ACQUIRER-062',\n"
    "     ('                owed[self.I + self.g(z, 16, 4) % Q] -= self.g(z, 8, 4)\\n',\n"
    "      '                owed[self.I + self.g(z, 16, 4) % Q] -= self.g(z, 8, 4)\\n'\n"
    "      '            if self.g(z, 48, 1) == 2 and self.g(z, 4, 4):     # the refund stays with its bank, and the purchase\\'s bank gets the amount\\n'\n"
    "      '                owed[self.I + self.g(z, 16, 4) % Q] -= self.g(z, 8, 4)\\n'\n"
    "      '                owed[self.I + self.g(self.g(z, 4, 4), 12, 4) % Q] += self.g(z, 8, 4)\\n')),\n]\n")
print('ok')

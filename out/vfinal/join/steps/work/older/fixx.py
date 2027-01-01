def ed(f,*prs):
    s=open(f).read()
    for a,b in zip(prs[::2],prs[1::2]):
        if s.count(a)!=1: print('ERR',f,s.count(a),a[:80]); continue
        s=s.replace(a,b)
    open(f,'w').write(s)
J='gym/card-year/third-model/joined/'
ed(J+'joined_cases.py',
"shown=CHIP, ms=0, cls=0, wrong=False, unknown=False):\n        \"\"\"The two legs of a request; unknown: with a number that nobody has.\"\"\"","shown=CHIP, ms=0, cls=0, wrong=False, unknown=False, mark=(0, 0)):\n        \"\"\"The two legs of a request; unknown: with a number that nobody has; mark: its kind and first of version 13.\"\"\"",
"                r[84:86] = bytes(shown)\n","                r[84:86], r[97], r[98:100] = bytes(shown), mark[0], mark[1].to_bytes(2, 'little')\n",
"    def buy(self, a, n, x):","    def claim(self, a, k, n, x, day, shown, part=0):        # of reason 3; day 1 is the first day of the run\n        return self.rec(9, self.g.D0 + a * self.g.D + k, x, self.body(a, n)[:8] + bytes((3, part, shown, 0)) + (self.g.START_DAY + day - 1).to_bytes(4, 'little'))\n\n    def verdict(self, a, k, x, which=1): return self.rec(10, self.g.D0 + a * self.g.D + k, x, (1 + a).to_bytes(4, 'little') + bytes(4) + bytes((which,)))\n    def buy(self, a, n, x):",
"'REFUND': g.Q0 + a * g.F + n}[kind]","'REFUND': g.Q0 + a * g.F + n,\n             'DISPUTE': g.D0 + a * g.D + n}[kind]")
ed(J+'joined_rows.py',
"    m = re.fullmatch(f'request: account 0, request {n}, {n}(?:, `answer_ms`","""    if m := re.fullmatch(f'`DISPUTE_CLAIM` account 0, dispute {n} about request {n}, {n}, posted on 1 January, statement 0', cell):
        return lambda k: k.claim(0, num(m[1]), num(m[2]), num(m[3]), 1, 0)
    if m := re.fullmatch(f'`DISPUTE_VERDICT` account 0, dispute {n}, for the cardholder, {n}', cell):
        return lambda k: k.verdict(0, num(m[1]), num(m[2]))
    m = re.fullmatch(f'request: account 0, request {n}, {n}(?:, (estimate)|, extends request {n})?(?:, `answer_ms`""",
"    ms = 0 if not m[3] else NEVER if m[3] == 'never' else num(m[3])\n    cls = {None: 0, 'first token': 1, 'virtual card': 3}.get(m[6])","    ms = 0 if not m[5] else NEVER if m[5] == 'never' else num(m[5])\n    mark = (1, 0) if m[3] else (2, num(m[4])) if m[4] else (0, 0)\n    cls = {None: 0, 'first token': 1, 'virtual card': 3}.get(m[8])",
"ENTRIES[m[5]], ms, cls, wrong=bool(m[7]))","ENTRIES[m[7]], ms, cls, wrong=bool(m[9]), mark=mark)",
"{'APPROVAL': g.P0, 'REFUND': g.Q0}.get(kind, int(h))","{'APPROVAL': g.P0, 'REFUND': g.Q0, 'DISPUTE': g.D0}.get(kind, int(h))",
"r'[MWTU]\\d+'","r'[MWTUX]\\d+'","len(out) == 34","len(out) == 39")
P='docs/intent/gym/card-year/rules/versions-together-examples.md'
s=open(P).read()
s=s.replace("| U1 | a request with a wrong proof while the issuer is silent | 17 |\n","| U1 | a request with a wrong proof while the issuer is silent | 17 |\n| X1 to X5 | extending requests beside the issuer's late answer, a virtual card, a refund and a dispute | 13, 17 and 20 |\n")
s=s.replace("M1 to M8 have `N = 4`","M1 to M8 and X1 to X5 have `N = 4`").replace("With `N = 4` and `F = 1` the REFUND slot of account 0 is 15.","With `N = 4` and `F = 1` the REFUND slot of account 0 is 15, and with `D = 1` beside it the DISPUTE slot is 17.")
s=s.replace("`state` is 1 open, 2 cleared, 3 declined, 4 expired and 5 reversed.","`state` is 1 open, 2 cleared, 3 declined, 4 expired, 5 reversed and 6 served.")
s=s.rstrip('\n')+'''

## Extending requests beside later versions

An *estimate* is a request whose amount can still be raised, and a request that *extends* it adds to it, also for 0, which only renews its term (`approval-kinds-design.md` §2).

### X1. A late answer to an extension for 0

Run: `R = 17`.

The issuer answers the extension after nine seconds. Its answer has the amount 0 as the request has, and is accepted (`LIFE-218`). It is a yes, so the log entry becomes 12 and nothing is reserved (`STANDIN-130`, `STANDIN-131`). The step confirms the extension by it, and it joins: no money moves, and the term of the estimate starts anew at 11:00.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 30,000, estimate | **emitted** |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 122,400 |
| 1 Jan 10:30 | request: account 0, request 1, 0, extends request 0, `answer_ms` 9,000 | **emitted** |
| 1 Jan 10:30:09 | `LATE_ANSWER` account 0, request 1, 0 | dropped |
| **1 Jan 10:30:09** | **state** | AUTH 1: `decision_log` `0xc`, `holds_window` 0 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 126,000; APPROVAL 8: `state` 6, `response` 12 |

### X2. The same on an account over its limit

Run: `R = 17`.

A charge without an approval leaves the account 40,000 over what it may owe. The late answer asks whether 0 is at most `open_to_buy − holds_window`, which is below 0, so it is a late no and changes nothing (`STANDIN-129`). In time the same request would have been approved (`LIFE-154`). The network's approval stands all the same, and the extension joins with its report, an hour later than in X1.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 30,000, estimate | **emitted** |
| 1 Jan 09:40 | `CLEARING` account 0, request 3, 60,000, part 0, `more` 0 | dropped |
| **1 Jan 10:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 122,400; AUTH 1: `open_to_buy` −40,000 |
| 1 Jan 10:30 | request: account 0, request 1, 0, extends request 0, `answer_ms` 9,000 | **emitted** |
| 1 Jan 10:30:09 | `LATE_ANSWER` account 0, request 1, 0 | dropped |
| **1 Jan 10:30:09** | **state** | AUTH 1: `decision_log` `0x6`, `holds_window` 0 |
| **1 Jan 11:00** | **state** | APPROVAL 7: `settled_s` 122,400; APPROVAL 8: `state` 0, `response` 6 |
| 1 Jan 11:10 | `ADVICE` account 0, request 1, 0 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 1, `hold` 30,000, `settled_s` 129,600; APPROVAL 8: `state` 6, `response` 6 |

### X3. An extension for 0 on a virtual card that is overdrawn

Run: `R = 20`.

A charge under an approval that was taken back leaves 10,000 less than nothing on the card. The extension for 0 takes nothing from it and is approved (`ENTRY-017`), as it is on an account over its limit (`LIFE-154`). One for 1 cent is declined by the card.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 1,000,000, cycle day 15 | dropped |
| 31 Dec 23:00 | `CREDENTIAL` account 0, issue virtual card, reusable, 10,000, last month 3 | dropped |
| 1 Jan 09:10 | request: account 0, request 0, 10,000, online, virtual card | **emitted** |
| 1 Jan 09:20 | `REVERSAL` account 0, request 0, 10,000 | dropped |
| 1 Jan 10:10 | request: account 0, request 1, 10,000, estimate, online, virtual card | **emitted** |
| 1 Jan 10:20 | `CLEARING` account 0, request 0, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 11:00** | **state** | AUTH 1: `card_left` −10,000; APPROVAL 8: `state` 1, `hold` 10,000, `settled_s` 126,000 |
| 1 Jan 11:10 | request: account 0, request 2, 0, extends request 1, online, virtual card | **emitted** |
| 1 Jan 11:20 | request: account 0, request 3, 1, extends request 1, online, virtual card | dropped |
| **1 Jan 12:00** | **state** | AUTH 1: `card_left` −10,000; APPROVAL 8: `state` 1, `hold` 10,000, `settled_s` 129,600; APPROVAL 9: `state` 6, `response` 1; APPROVAL 10: `state` 3, `response` 10 |

### X4. Cleared, refunded and disputed under two numbers

Run: `R = 13`, `F = 1`, `D = 1`.

A merchant clears the extension under its own number, although its amount has joined the estimate (`approval-kinds-design.md` §7.5). Then the 25,000 of the purchase come back under the first number, and the cardholder disputes the 10,000 under the second. Refunds and disputes meet by number, so neither sees the other: the refund goes beyond what number 0 has posted, and the dispute finds its 10,000 untouched. Both count in full, and the cardholder has 35,000 for a purchase of 25,000.

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, estimate | **emitted** |
| 1 Jan 10:30 | request: account 0, request 1, 10,000, extends request 0 | **emitted** |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 25,000, `request_amount` 25,000; APPROVAL 8: `state` 6, `request_amount` 0 |
| 1 Jan 11:10 | `CLEARING` account 0, request 0, 15,000, part 0, `more` 0 | dropped |
| 1 Jan 11:20 | `CLEARING` account 0, request 1, 10,000, part 0, `more` 0 | dropped |
| **1 Jan 12:00** | **state** | APPROVAL 7: `state` 2, `posted` 15,000; APPROVAL 8: `state` 6, `posted` 10,000, `flags` 6; LEDGER 3: `posted_balance` 25,000 |
| 1 Jan 12:10 | `REFUND` account 0, refund 0 of request 0, 25,000 | dropped |
| 1 Jan 13:10 | `DISPUTE_CLAIM` account 0, dispute 0 about request 1, 10,000, posted on 1 January, statement 0 | dropped |
| 1 Jan 13:20 | `DISPUTE_VERDICT` account 0, dispute 0, for the cardholder, 10,000 | dropped |
| **1 Jan 14:00** | **state** | REFUND 15: `marks` 1; DISPUTE 17: `state` 2, `credited` 10,000, `refunded` 0; LEDGER 3: `posted_balance` −10,000 |

### X5. A join takes an amount out of a block

Run: `R = 17`.

The network approves an extension of 10,000 and reports it, and nothing is lost. The extension joins an estimate that the issuer had approved, and its own amount becomes 0. When the block ends, the sum of its approvals is 0 and the network's sum 10,000, so `standin_breaks` rises (`STANDIN-151`). With extending requests the count is no sign of a lost report (`approval-kinds-design.md` §17).

| When | Record | Outcome |
|---|---|---|
| 31 Dec 23:00 | `ACCOUNT_OPEN` account 0, limit 50,000, cycle day 15 | dropped |
| 1 Jan 09:30 | request: account 0, request 0, 15,000, estimate | **emitted** |
| 1 Jan 10:30 | request: account 0, request 1, 10,000, extends request 0, `answer_ms` never | **emitted** |
| 1 Jan 10:40 | `ADVICE` account 0, request 1, 10,000 | dropped |
| **1 Jan 11:00** | **state** | APPROVAL 7: `state` 1, `hold` 25,000; APPROVAL 8: `state` 6, `request_amount` 0; AUTH 1: `standin_sum` 10,000, `standin_count` 1 |
| 1 Jan 11:30 | request: account 0, request 2, 1,000 | **emitted** |
| **2 Jan 00:30** | **state** | AUTH 1: `standin_sum` 0, `standin_count` 0; WORLD 0: `standin_breaks` 1 |
'''
open(P,'w').write(s)

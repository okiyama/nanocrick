"""Makes the shared-file edits of rules version PV. Every shared file is read from the base commit and written into the worktree, so
the script can be run again; `python3 shared_edits.py list` prints each requirement line changed, before and after."""
import os
import re
import subprocess
import sys
HERE = os.path.dirname(os.path.abspath(__file__))
PARTS = os.path.join(HERE, 'parts')
sys.path.insert(0, PARTS)
import expand  # noqa: E402
import version  # noqa: E402
W = '/home/julian/Projects/nanocrick-pay-text'
BASE = '0b46ff5a'
CY = 'docs/intent/gym/card-year/'
FILES = {k: CY + v for k, v in {
    'rd': 'rules/rules-design.md', 'rs': 'rules/rules-specs.md', 'ps7': 'rules/approval-parts-specs.md',
    'ed': 'engine/engine-design.md', 'es': 'engine/engine-specs.md', 'wd': 'world/world-design.md', 'ws': 'world/world-specs.md',
    'pd': 'proof/proof-design.md', 'ps': 'proof/proof-specs.md', 'cy': 'card-year-design.md'}.items()}
old = {k: subprocess.run(['git', '-C', W, 'show', BASE + ':' + p], capture_output=True, check=True).stdout.decode() for k, p in FILES.items()}
T = dict(old)


def rep(f, a, b, within=None, count=1):
    """Replaces a by b, which stands `count` times in the file, or in the one line that holds `within`."""
    if within is None:
        assert T[f].count(a) == count, (f, T[f].count(a), a[:90])
        T[f] = T[f].replace(a, b)
        return
    lines = T[f].split('\n')
    at = [i for i, l in enumerate(lines) if within in l]
    assert len(at) == 1, (f, within, len(at))
    assert lines[at[0]].count(a) == count, (f, within, a[:90], lines[at[0]].count(a))
    lines[at[0]] = lines[at[0]].replace(a, b)
    T[f] = '\n'.join(lines)


def after(f, anchor, text):
    rep(f, anchor, anchor + text)


def end(f, part):
    T[f] = T[f].rstrip('\n') + '\n\n' + part.rstrip('\n') + '\n'


# ---- lists of versions: "7 or 8", "7 and 8"
SKIP = re.compile(r'steps 1 to 8|cycle days 5 to 8|slots 7 and 8|slots 5, 6, 7 and 8|makes the same bytes at versions|comparison of versions 7 and 8|\*\*Versions 7 and 8\.\*\*|change[sd]? from version 7 to 8')
for f in ('rd', 'rs', 'ed', 'es', 'wd', 'ws', 'pd', 'ps', 'cy'):
    out = []
    for l in T[f].split('\n'):
        if not SKIP.search(l) or 'RUN-228' in l:
            l = re.sub(r'(?<![\d,])7 (and|or) 8\b(?!\d|,\d|`)', r'7, 8 \1 `PV`', l)
        out.append(l)
    T[f] = '\n'.join(out)

# ---- rules: the lines on the window of payment numbers, the credit, the tests, the room and what a table shows of them
R = lambda n: f'RULES-{n}**'
for n in ('WIRE-126', 'WIRE-127', 'WIRE-130', 'WIRE-131', 'WIRE-132', 'WIRE-134', 'WIRE-148', 'WIRE-149', 'AUTH-053', 'AUTH-055', 'AUTH-056', 'AUTH-057', 'AUTH-073', 'AUTH-074',
          'SETTLE-060', 'SETTLE-061', 'SETTLE-062', 'SETTLE-063', 'SETTLE-064', 'SETTLE-066', 'SETTLE-069', 'SETTLE-070', 'SETTLE-071', 'SETTLE-072', 'SETTLE-073', 'SETTLE-092', 'SETTLE-093',
          'STMT-045', 'STMT-046', 'INV-032', 'INV-033', 'INV-036', 'INV-037'):
    line = next(l for l in T['rs'].split('\n') if R(n) in l)
    v = re.search(r'— Where the run parameter `R` is ([23]) or higher,', line)[1]
    rep('rs', f'— Where the run parameter `R` is {v} or higher,', f'— Where the run parameter `R` is {v} or higher and lower than `PV`,', R(n))
for n in ('AUTH-049', 'AUTH-050'):
    rep('rs', 'run parameter `R` >= 2,', 'run parameter `R` >= 2 and < `PV`,', R(n))
for n, a, b in (('SETTLE-050', '— When an effective TICK', '— Where the run parameter `R` is lower than `PV`, when an effective TICK'),
                ('INV-004', '— When a CHECKPOINT', '— Where the run parameter `R` is lower than `PV`, when a CHECKPOINT'),
                ('INV-014', '— When a CHECKPOINT', '— Where the run parameter `R` is lower than `PV`, when a CHECKPOINT'),
                ('WIRE-030', "— The card year's table shall have", "— Where the run parameter `R` is lower than `PV`, the card year's table shall have"),
                ('INV-021', 'where `R` is 3 or higher, V24 and V25', 'where `R` is 3 or higher and lower than `PV`, V24 and V25'),
                ('INV-021', 'V22 (`INV-033`) needs also', 'V22 (`INV-033`), which is not evaluated where `R` is `PV` or higher, needs also')):
    rep('rs', a, b, R(n))
for f, n in (('rs', 'WIRE-072'), ('rs', 'WIRE-078'), ('ps7', 'LIFE-048')):
    rep(f, '(`1 + 2A + A × C ..= slot_count − 1`)', '(`1 + 2A + A × C ..= A × (2 + C + N)`)', R(n))
rep('rs', '\nA line that names several fields (a layout,', '\n**The version with a place for each payment.** `PV` is the number that `payments-design.md` §1 gives. The lines of what it adds are in `payments-specs.md`. A line here that says "lower than `PV`" has a counterpart there; every other line that holds at version 8 holds at `PV` as well.\n\nA line that names several fields (a layout,')

# ---- rules-design
rep('rd', '`interest-design.md` (rules version 8, interest)\n', '`interest-design.md` (rules version 8, interest), `payments-design.md` (a place for each payment, and payments that come back; its §1 has the number of the version, which every other text calls `PV`)\n')
rep('rd', 'and from version 8 on interest at one rate for each account.', 'from version 8 on interest at one rate for each account, and from `PV` on the return of a payment.')
after('rd', 'interest at the cycle close and in the minimum payment, and what a statement says about it |\n',
      '| `PV` | version 8 and `payments-design.md`: a slot for each payment in place of the window of payment numbers, the `PAYMENT_RETURN` record, interest and minimum payment made again when a payment comes back, and room that money beyond what was owed does not raise |\n')
rep('rd', 'and "version 8" every run with `R >= 8`.', '"version 8" every run with `R >= 8`, and "`PV`" every run with `R >= PV`. What a section says of the window of payment numbers, §5.6 above all, ends before `PV`, and each such place says so.')
after('rd', 'All of its rules are in `interest-design.md`; the sections here name them where they join.\n',
      '\n`PV` gives each payment a slot. A payment is then credited or counted as refused, and none is lost. The bank can say within 60 days that it was not honoured; the account then owes what it would have owed without it. All of its rules are in `payments-design.md`, which says what takes the place of which rule here.\n')
rep('rd', 'for one with `R = 7` and one with `R = 8` `interest-design.md` §1.', 'for one with `R = 7` and one with `R = 8` `interest-design.md` §1. A stream with `R = PV` addresses its payments to other slots, so none has both versions; `payments-design.md` §1 compares the two.')
after('rd', 'none; 7 for a version 4 run |\n', '| `PLACES` | `PV`: payment numbers of each account that have a slot (`payments-design.md` §4.1) | `2 × C + 51 ..= 65,535` | none; `2 × C + 51` for a run at `PV` |\n')
after('rd', '`HOLD_DAYS` belongs to a version 4 run and reaches it in the same way (`approval-life-design.md` §3).\n', '\n`PLACES` belongs to a run at `PV` or higher and reaches it in the same way, by the line `payment_places`; the oracle receives it as the field `places: u32` of its `Params`.\n')
after('rd', '| account `a`, request number `n` in `0 ..= N − 1` |\n', '| PAYMENT (`PV`) | `payment(a, m) = Y + a × (PLACES + 1) + m`, with `Y = 1 + A × (2 + C + N)` | account `a`, payment number `m`, and for `m = PLACES` every number from there on |\n| HISTORY (`PV`) | `history(a, k) = Y + A × (PLACES + 1) + 24 × a + k` | account `a`: its last 92 days and four statements, for `k` in `0 ..= 23` |\n')
rep('rd', '`slot_count = 1 + A × (2 + C + N)`, computed without overflow,', '`slot_count = 1 + A × (2 + C + N)`, at `PV` more by `A × (PLACES + 25)`, computed without overflow,')
rep('rd', '| 5 | `PAYMENT` (version 2) | LEDGER | amount paid |', '| 5 | `PAYMENT` (version 2) | LEDGER; at `PV` PAYMENT | amount paid |')
after('rd', "the merchant's cancellation; no ATICA message is claimed for it |\n", "| 20 | `PAYMENT_RETURN` (`PV`) | PAYMENT | amount of the payment that came back | the issuer's own event |\n")
rep('rd', '**Payload of `PAYMENT`** (version 2).\n', '**Payload of `PAYMENT`** (version 2; at `PV`, with that of `PAYMENT_RETURN`, `payments-design.md` §4.3).\n')
rep('rd', 'or, in version 5, 6, or, in version 7, 8.', 'or, in version 5, 6, or, in version 7, 8, or, at `PV`, 20.')
rep('rd', '9. For `PAYMENT`: `account_slot + A = domain_id`,', '9. For `PAYMENT`, up to the version before `PV` (then `payments-design.md` §4.3, also for `PAYMENT_RETURN`): `account_slot + A = domain_id`,')
rep('rd', 'WORLD and STATEMENT are written at settlement only, in any byte. LEDGER is', 'PAYMENT (`PV`) is a kind that a record addresses too: the issuer writes its bytes `0..32`, and settlement the rest, some of it in the zone `40..48` (`payments-design.md` §4.4). HISTORY (`PV`) is written at settlement only.\n\nWORLD and STATEMENT are written at settlement only, in any byte. LEDGER is')
rep('rd', 'In version 3 settlement also leaves the five highest bits of byte 37 as they are (§4.4).', 'In version 3 settlement also leaves the five highest bits of byte 37 as they are (§4.4). At `PV` no record addresses a LEDGER slot, and `32..40` is settlement\'s.')
rep('rd', '| 32 | u48 | `payments_window` | I, S | version 2: sum', '| 32 | u48 | `payments_window` | I, S | version 2, up to the version before `PV` like the two fields after it: sum')
after('rd', 'one more than the highest payment number taken; 0 before the first |\n', '| 32 | i64 | `returned_interest` | S | `PV`, in place of the three fields above: interest added in the running cycle because payments came back (`payments-design.md` §4.6) |\n')
rep('rd', '### 5.6 `PAYMENT` on LEDGER slot of account `a` (version 2)\n', '### 5.6 `PAYMENT` on LEDGER slot of account `a` (version 2, up to the version before `PV`)\n\nAt `PV` a payment has a slot of its own, and `payments-design.md` §5 takes the place of this section.\n')
rep('rd', '`approval-parts-design.md` §7 in version 7 and `interest-design.md` §6 in version 8.', '`approval-parts-design.md` §7 in version 7, `interest-design.md` §6 in version 8 and `payments-design.md` §6 at `PV`.')
rep('rd', '3. for every account, `AUTH.open_to_buy = credit_limit − posted_balance − confirmed_holds`;', '3. for every account, `AUTH.open_to_buy = credit_limit − posted_balance − confirmed_holds`, at `PV` less the held money of its payments (`payments-design.md` §9);')
rep('rd', 'a number that is owed before the step is owed after it. This happens', 'a number that is owed before the step is owed after it. At `PV` the payments that are credited are those whose slots say that they are not credited yet, after those that came back are taken back (`payments-design.md` §6). This happens')
rep('rd', '`b / 100 + f + i` (`interest-design.md` §6.5).', '`b / 100 + f + i` (`interest-design.md` §6.5), and at `PV` the interest that returned payments added in it (`payments-design.md` §8.5).')
rep('rd', 'When `z.due_day = d` and `LEDGER.cycle_payments < z.minimum_due`, the test fails:', 'When `z.due_day = d` and `LEDGER.cycle_payments < z.minimum_due`, at `PV` without the payments of the cycle that came back, the test fails:')
rep('rd', '`open_to_buy` exceeds the credit limit by it, and a statement', '`open_to_buy` exceeds the credit limit by it, at `PV` once no payment behind it can come back any more, and a statement')
rep('rd', 'in version 3 one whose number is more than five below the highest. It is never credited,', 'in version 3 one whose number is more than five below the highest, and at `PV` one whose number was used before or has no slot, which is counted on the account. It is never credited,')
rep('rd', '**When.** A late fee is charged when a due test fails, by the same step and directly after the mark is set, so before any cycle close of that day. Nothing else charges one.', '**When.** A late fee is charged when a due test fails, by the same step and directly after the mark is set, so before any cycle close of that day. Up to the version before `PV` nothing else charges one; at `PV` the return of a payment can (`payments-design.md` §7).')
rep('rd', 'The same cycle cannot hold two fees, because a cycle contains at most one due test.', 'The same cycle cannot hold two fees, because a cycle contains at most one due test, and at `PV` because a second one is not charged.')
rep('rd', 'It is the minimum of `z`, never that of the next statement.', 'It is the minimum of `z`, never that of the next statement; for a fee that a return brings at `PV` it can be the lesser of the two (`payments-design.md` §7.2).')
rep('rd', '`z` is tested once. However long', '`z` is tested once, at `PV` once more when a payment for it comes back, and fails at most once. However long')
rep('rd', 'A fee therefore never uses up a credit balance.', 'A fee therefore never uses up a credit balance. At `PV` that holds for the fee of a due test; one that a return brings can meet an account in credit.')
after('rd', 'In a run with `R <= 7` they are neither evaluated nor named.\n', '- **VY1 to VY10** belong to `PV` and are stated in `payments-design.md` §12, with V2, V3, V4, V13, V19, VI1 and VI2 in the form of that version. VY3 to VY5 and VY9 take the place of V14, V20 to V22, V24, V25 and VI5, which are not evaluated there. VY1, VY7, VY8 and VY9 need the ingress before the barrier, VY10 an earlier table. In every other run they are neither evaluated nor named.\n')
rep('rd', 'those of version 8 in `interest-examples.md`.', 'those of version 8 in `interest-examples.md`, those of `PV` in `payments-examples.md`.')
rep('rd', 'So no payment of a well-formed stream is overtaken, and in version 3 `payments_owed` is 0 in every table of one.', 'So no payment of a well-formed stream is overtaken, and in version 3 `payments_owed` is 0 in every table of one. At `PV` each number has a slot, and a `PAYMENT_RETURN` names an earlier payment, each payment at most once.')
rep('rd', 'those of interest HR-I1 to HR-I8 in `interest-design.md` §12.', 'those of interest HR-I1 to HR-I8 in `interest-design.md` §12, those of payments that come back HR-Y1 to HR-Y10 in `payments-design.md` §15.')
rep('rd', '`HOLD_DAYS` 1 to 3,660 |', '`HOLD_DAYS` 1 to 3,660; `PLACES` `2 × C + 51` to 65,535 |', '| HR-18 |')
rep('rd', '6 `LIMIT_SET`, 8 `REVERSAL` |', '6 `LIMIT_SET`, 8 `REVERSAL`, 20 `PAYMENT_RETURN` |')
rep('rd', '8, with these and interest |', '8, with these and interest; `PV`, with these, a slot for each payment and payments that come back |', '| HR-24 |')
rep('rd', 'in version 8 the interest of its cycle; never above', 'in version 8 the interest of its cycle, at `PV` with what returned payments added; never above', '| HR-27 |')
rep('rd', 'raises open-to-buy above the credit limit, not refunded.', 'raises open-to-buy above the credit limit, at `PV` after 60 days, not refunded.', '| HR-28 |')
rep('rd', 'with no hold on the funds', 'with no hold on the funds up to the version before `PV`, and from there on with one on what was not owed (HR-Y10)', '| HR-29 |')
rep('rd', 'in version 3 five payment numbers', 'in version 3 five payment numbers, up to the version before `PV`,', '| HR-37 |')
after('rd', 'VI1 to VI6; its lines are in `interest-specs.md` |\n', '| `PAY` | `payments-design.md`: all of `PV`, with V2, V3, V4, V13, V19, VI1 and VI2 in the form of that version and VY1 to VY10; its lines are in `payments-specs.md` |\n')
after('rd', '- `interest-design.md`: interest\n', '- `payments-design.md`: a place for each payment, and payments that come back\n')

# ---- card-year-design
rep('cy', 'at settlement; at intake by a payment, in eight bytes of its own (rules version 2) |', 'at settlement; at intake by a payment, in eight bytes of its own (rules version 2, up to the version before `PV`) |')
rep('cy', 'the balance it is charged on and the date by which to pay to avoid it; no second rate', 'the balance it is charged on and the date by which to pay to avoid it, and in `PV` payments that came back and the interest added for them; no second rate')
after('cy', '(`rules/interest-design.md`, `decisions/interest.md`).', ' Payments are completed by rules version 15: each has a slot of its own, and one that the bank does not honour can come back (`rules/payments-design.md`, `decisions/payments.md`).')
exec(open(os.path.join(PARTS, 'leaves.py'), encoding='utf-8').read())
rep('rd', 'No rules have the number 6, which is held for stand-in (§12).', 'No rules here have the number 6 or one of 9 to 14: 6 is held for stand-in (§12), the others for other areas.')
T = {k: version.fifteen(v) for k, v in T.items()}

for k, p in FILES.items():
    if '`PV`' in T[k]:
        assert 'payments-design.md' in T[k], k
    open(os.path.join(W, p), 'w', encoding='utf-8').write(T[k])
LINE = re.compile(r'^- \[(.)\] \*\*NC-GYM-CARD-(\S+?)\*\* — (.*)$', re.M)
n = 0
for k in FILES:
    a = {i: (m, t) for m, i, t in LINE.findall(old[k])}
    b = {i: (m, t) for m, i, t in LINE.findall(T[k])}
    assert all(i in b and a[i][0] == b[i][0] for i in a), k
    for i in a:
        if a[i] != b[i]:
            n += 1
            if sys.argv[1:] == ['list']:
                import difflib
                x, y = a[i][1].split(' '), b[i][1].split(' ')
                parts = ['"%s" -> "%s"' % (' '.join(x[max(0, i1 - 3):i2 + 2]), ' '.join(y[max(0, j1 - 3):j2 + 2])) for t, i1, i2, j1, j2 in difflib.SequenceMatcher(None, x, y, autojunk=False).get_opcodes() if t != 'equal']
                print(f'- {i} [{b[i][0]}]: ' + '; '.join(parts))
print(n, 'lines changed')

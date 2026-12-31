"""Makes the shared-file edits of the second rate. Every shared file is read from the base commit and written into the worktree, so
the script can be run again; `python3 shared_edits.py list` prints each requirement line changed, before and after."""
import sys
sys.exit('shared_edits.py: refused. It writes the shared files from the base commit 0b46ff5a and would undo every later edit of them on '
         'cc/rate-text (the fix round from aef59c78 on). Edit the files themselves.')
import os
import re
import subprocess
import sys
W = '/home/julian/Projects/nanocrick-rate-text'
BASE = '0b46ff5a'
CY = 'docs/intent/gym/card-year/'
PARTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'parts')
FILES = {k: CY + v for k, v in {
    'rd': 'rules/rules-design.md', 'rs': 'rules/rules-specs.md', 'is': 'rules/interest-specs.md', 'ps7': 'rules/approval-parts-specs.md', 'ls': 'rules/approval-life-specs.md',
    'ed': 'engine/engine-design.md', 'es': 'engine/engine-specs.md', 'wd': 'world/world-design.md', 'ws': 'world/world-specs.md',
    'pd': 'proof/proof-design.md', 'ps': 'proof/proof-specs.md', 'cy': 'card-year-design.md', 'id': 'rules/interest-design.md'}.items()}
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


# ---- lists of versions: "7 or 8", "7 and 8"
SKIP = re.compile(r'steps 1 to 8|cycle days 5 to 8|slots 7 and 8|slots 5, 6, 7 and 8|makes the same bytes at versions|comparison of versions 7 and 8|\*\*Versions 7 and 8\.\*\*|change[sd]? from version 7 to 8')
for f in ('rd', 'rs', 'ed', 'es', 'wd', 'ws', 'pd', 'ps', 'cy'):
    out = []
    for l in T[f].split('\n'):
        if not SKIP.search(l) or 'RUN-228' in l:
            l = re.sub(r'(?<![\d,])7 (and|or) 8\b(?!\d|,\d|`)', r'7, 8 \1 `RV`', l)
        out.append(l)
    T[f] = '\n'.join(out)

# ---- rules: lines bounded to runs without offers
OFF = 'Where the run parameter `R` is 8 or higher and `OFFERS` is not 1,'
for n in (12, 19, 20, 21, 28, 29, 30, 31, 32, 33, 34, 35, 39, 41, 42, 43, 52, 58, 59, 60, 61, 62, 65, 66, 67, 69, 72, 73, 75, 77, 78):
    rep('is', 'Where the run parameter `R` is 8 or higher,', OFF, f'RULES-INTEREST-{n:03}**')
for n in (99, 105, 112):
    rep('ps7', 'Where the run parameter `R` is 7 or higher,', 'Where the run parameter `R` is 7 or higher and `OFFERS` is not 1,', f'RULES-LIFE-{n:03}**')
rep('ls', 'Where the run parameter `R` is 4 or higher,', 'Where the run parameter `R` is 4 or higher and `OFFERS` is not 1,', 'RULES-LIFE-008**')
rep('rs', "The card year's table shall have", "Where the run parameter `OFFERS` is not 1, the card year's table shall have", 'RULES-WIRE-030**')
for f, n in (('rs', 'WIRE-072'), ('rs', 'WIRE-078'), ('ps7', 'LIFE-048')):
    rep(f, '(`1 + 2A + A × C ..= slot_count − 1`)', '(`1 + 2A + A × C ..= A × (2 + C + N)`)', f'RULES-{n}**')
NOTE = '"`OFFERS` is not 1" is true at every version below `RV` and in a run at `RV` or higher without offers; `OFFERS` and `RV`, the number of a version, are those of `second-rate-design.md` §1 and §4.1, and the counterparts of these lines are in `second-rate-specs.md`.'
rep('rs', '\nA line that names several fields (a layout,', '\n**The version with a second rate.** The lines of what it adds are in `second-rate-specs.md`. ' + NOTE + ' Every other line that holds at version 8 holds at `RV` as well.\n\nA line that names several fields (a layout,')

# ---- rules-design
rep('rd', '`interest-design.md` (rules version 8, interest)\n', '`interest-design.md` (rules version 8, interest), `second-rate-design.md` (a second rate and the division of payments; its §1 has the number of the version, which every other text calls `RV`)\n')
rep('rd', 'and from version 8 on interest at one rate for each account.', 'from version 8 on interest at one rate for each account, and from `RV` on one offer of the issuer for each account, with a balance and a rate of its own.')
after('rd', 'interest at the cycle close and in the minimum payment, and what a statement says about it |\n',
      '| `RV` | version 8 and `second-rate-design.md`: the `RATE_OFFER` record, two slot kinds behind the others and the run parameter that turns them on, one more flag of an approval, a second balance with its own rate and grace, the division of each payment, and deferred interest |\n')
rep('rd', 'and "version 8" every run with `R >= 8`.', '"version 8" every run with `R >= 8`, and "`RV`" every run with `R >= RV`.')
after('rd', 'All of its rules are in `interest-design.md`; the sections here name them where they join.\n',
      '\n`RV` lets an issuer make an account an offer: a lower rate on the purchases of some cycles, or no interest on them if they are paid in full by a last day. The account then has two balances, and each payment is divided between them as 12 CFR 1026.53 asks. All of its rules are in `second-rate-design.md`. With the run parameter `OFFERS` at 0 its runs are those of version 8.\n')
rep('rd', 'for one with `R = 7` and one with `R = 8` `interest-design.md` §1.', 'for one with `R = 7` and one with `R = 8` `interest-design.md` §1, for one with `R = 8` and one with `R = RV` `second-rate-design.md` §4.1 and §12.')
after('rd', 'none; 7 for a version 4 run |\n', '| `OFFERS` | `RV`: offers an account can have (`second-rate-design.md` §4.1) | 0 or 1 | none; 1 for a run at `RV` |\n')
after('rd', '`HOLD_DAYS` belongs to a version 4 run and reaches it in the same way (`approval-life-design.md` §3).\n', '\n`OFFERS` belongs to a run at `RV` or higher and reaches it in the same way, by the line `offers_per_account`; the oracle receives it as the field `offers: u32` of its `Params`.\n')
after('rd', '| account `a`, request number `n` in `0 ..= N − 1` |\n', '| OFFER (`RV`, `OFFERS = 1`) | `offer(a) = P + a`, with `P = 1 + A × (2 + C + N)` | account `a`, its offer |\n| OFFER_STATEMENT (`RV`, `OFFERS = 1`) | `offer_statement(a, c) = P + A + a × C + c` | account `a`, cycle `c`, the offer\'s part of the statement |\n')
rep('rd', '`slot_count = 1 + A × (2 + C + N)`, computed without overflow,', '`slot_count = 1 + A × (2 + C + N)`, with `OFFERS = 1` more by `A × (1 + C)`, computed without overflow,')
after('rd', "the merchant's cancellation; no ATICA message is claimed for it |\n", "| 16 | `RATE_OFFER` (`RV`) | OFFER | the least amount of a purchase that belongs to the offer | the issuer's own event |\n")
rep('rd', 'That of a `REVERSAL` (version 7) is the same, with 48 zero bytes.\n', 'That of a `REVERSAL` (version 7) is the same, with 48 zero bytes. That of a `RATE_OFFER` (`RV`) is in `second-rate-design.md` §4.3, with what is tested of it.\n')
rep('rd', 'or, in version 5, 6, or, in version 7, 8.', 'or, in version 5, 6, or, in version 7, 8, or, in a run with `OFFERS = 1`, 16.')
rep('rd', 'WORLD and STATEMENT are written at settlement only, in any byte.', 'OFFER (`RV`) is a kind that a record can address too: the issuer writes its bytes `0..10`, and settlement the others that are used, two of its fields in the zones `0..32` and `40..48` among them (`second-rate-design.md` §4.4). OFFER_STATEMENT is written like STATEMENT.\n\nWORLD and STATEMENT are written at settlement only, in any byte.')
rep('rd', 'in version 4 bit 2 `AFTER_END` (`approval-life-design.md` §4) |', 'in version 4 bit 2 `AFTER_END` (`approval-life-design.md` §4); with `OFFERS = 1` bit 4 `IN_OFFER` (`second-rate-design.md` §6.2) |')
rep('rd', '`approval-parts-design.md` §7 in version 7 and `interest-design.md` §6 in version 8.', '`approval-parts-design.md` §7 in version 7, `interest-design.md` §6 in version 8 and `second-rate-design.md` §6 with `OFFERS = 1`.')
rep('rd', 'and `AUTH.rate` in version 8.\n', '`AUTH.rate` in version 8, and the first ten bytes of an OFFER slot with `OFFERS = 1`.\n')
rep('rd', 'follows that of the minimum payment (`interest-design.md` §6).\n', 'follows that of the minimum payment (`interest-design.md` §6). With `OFFERS = 1` there are two sums and a test for each balance, and a cycle close can end an offer (`second-rate-design.md` §6).\n')
rep('rd', 'a number that is owed before the step is owed after it. This happens', 'a number that is owed before the step is owed after it. With `OFFERS = 1` the credited amount is divided between two balances whose sum is `posted_balance` (`second-rate-design.md` §6.3). This happens')
rep('rd', '`b / 100 + f + i` (`interest-design.md` §6.5).', '`b / 100 + f + i` (`interest-design.md` §6.5); with `OFFERS = 1` that of both balances (`second-rate-design.md` §6.7).')
after('rd', 'In a run with `R <= 7` they are neither evaluated nor named.\n', '- **VA1 to VA7** belong to `RV` with `OFFERS = 1` and are stated in `second-rate-design.md` §9, with V2, V3, V13, V18, V19 and VI2 in the form they have there. VA5 takes the place of VI5, and needs the ingress before the barrier. In every other run they are neither evaluated nor named.\n')
rep('rd', 'those of version 8 in `interest-examples.md`.', 'those of version 8 in `interest-examples.md`, those of `RV` in `second-rate-examples.md`.')
rep('rd', 'those of interest HR-I1 to HR-I8 in `interest-design.md` §12.', 'those of interest HR-I1 to HR-I8 in `interest-design.md` §12, those of a second rate HR-A1 to HR-A14 in `second-rate-design.md` §13.')
rep('rd', '`HOLD_DAYS` 1 to 3,660 |', '`HOLD_DAYS` 1 to 3,660; `OFFERS` 0 or 1 |', '| HR-18 |')
rep('rd', '6 `LIMIT_SET`, 8 `REVERSAL` |', '6 `LIMIT_SET`, 8 `REVERSAL`, 16 `RATE_OFFER` |')
rep('rd', '8, with these and interest |', '8, with these and interest; `RV`, with these and a second rate |', '| HR-24 |')
rep('rd', 'in version 8 the interest of its cycle; never above', 'in version 8 the interest of its cycle, of both balances and with accrued interest that falls due where there is an offer; never above', '| HR-27 |')
rep('rd', '(a second rate, other fees, refund of a credit balance)', '(other fees, refund of a credit balance)')
a, b = T['rd'].index('**A second rate or another kind of fee** needs'), T['rd'].index('A new record kind or a new use of held bytes makes')
T['rd'] = T['rd'][:a] + '**Another kind of fee** needs more bytes than are left. LEDGER has eight free (`28..32`, `60..64`), in two halves that hold no `i64`, and STATEMENT has none. A minimum charge in place of interest would be a fee of its own (comment 7(b)(6)-4), and cannot share `late_fee`, because the repeat amount is decided from that field. The area that brings one sizes a slot kind of its own (§16), as the second rate does (`second-rate-design.md` §4.4).\n\n' + T['rd'][b:]
after('rd', 'VI1 to VI6; its lines are in `interest-specs.md` |\n', '| `OFFER` | `second-rate-design.md`: all of `RV`, with V2, V3, V13, V18, V19 and VI2 in the form of that version and VA1 to VA7; its lines are in `second-rate-specs.md` |\n')
rep('rd', '6. Where an area that adds a second balance or another kind of fee keeps them. LEDGER has no free eight-byte field and STATEMENT no free byte (§12). A slot kind of its own, one per account or per statement, would hold them, at the price of a larger table.', '6. Where an area that adds another kind of fee keeps it. LEDGER has no free eight-byte field and STATEMENT no free byte (§12). A slot kind of its own, one per account or per statement, would hold it, at the price of a larger table.')
after('rd', '- `interest-design.md`: interest\n', '- `second-rate-design.md`: a second rate and the division of payments\n')

# ---- card-year-design
rep('cy', 'the balance it is charged on and the date by which to pay to avoid it; no second rate and no other fees |', 'the balance it is charged on and the date by which to pay to avoid it, and in `RV` a second balance at the rate of an offer, or with deferred interest and its last day; no other fees |')
rep('cy', '(`rules/interest-design.md`, `decisions/interest.md`).', '(`rules/interest-design.md`, `decisions/interest.md`), and a second rate with the order of payments between the balances is the version that every text calls `RV` (`rules/second-rate-design.md`, whose §1 has its number, and `decisions/second-rate.md`).')
rep('cy', '2. Whether a second rate, with a balance for each, takes a slot kind of its own (`rules/rules-design.md` §16).', '2. Whether an account that changes its rate by notice keeps the old balance in the slots of an offer (`rules/second-rate-design.md` §12).')
exec(open(os.path.join(PARTS, 'leaves.py'), encoding='utf-8').read())

for k, p in FILES.items():
    if '`RV`' in T[k]:
        assert 'second-rate-design.md' in T[k], k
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

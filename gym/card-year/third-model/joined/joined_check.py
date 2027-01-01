"""Checks of the two joined models, joined_a.py and joined_b.py.  Standard library only.

python3 joined_check.py examples [PAGE]     every example of every version on both models, by page (PAGE: the beginning of its name)
python3 joined_check.py later               the examples of versions 11, 13 and 14 at every later version up to 20, and those of version 18 at 20, on both models
python3 joined_check.py cases               the cases of joined_cases.py, in which rules of several versions meet
python3 joined_check.py raised              raises each number in the results of P24 and B19 by one, one at a time: each is noticed
python3 joined_check.py beside [N [FIRST [R]]]   N runs of refunds beside disputes, at version R (11): the table after every day, at 11 also
                                            against the model of ../disputes/disputes_refunds.py
python3 joined_check.py compare [N [FIRST [FOLDER]]]   N streams of each folder's own generator on both models: the table and the outputs
                                            after every record; at the end also against model A of that folder, which was written for
                                            its version: only the fields of versions that it does not have may differ.  A
                                            stream is left to A and B from a record on that only the line knows (`newer`),
                                            or from the second day of a block on where the folder has no blocks.
                                            From version 15 on held money is taken as 0 against a folder that has none

A stream of a folder has only what its version was written with.  No generator here puts late issuers beside parts and reversals."""
import collections
import sys
import joined_a
import joined_b
import joined_cases
import joined_examples as ex
import streams
import limit_a, limit_streams, model_a
import change_a, change_streams, standin_a, standin_streams
import interest_a, interest_streams, parts_a, parts_streams
import front_a, front_streams, refunds_a, refunds_streams
import complete_a, complete_streams, tokens_a, tokens_streams
import entry_a, entry_streams, numbers_a, numbers_streams
import pay_a, pay_streams
import openings_a, openings_streams

MODELS = {'A': lambda par: joined_a.Model(**par), 'B': lambda par: joined_b.Model(**par)}
# the two with held money taken as 0
FREE = {'A': type('Free', (joined_a.Model,), {'held': lambda m, a, day: 0}), 'B': type('Free', (joined_b.Model,), {'stuck': lambda m, a, day: 0})}
COUNTED = ['AUTH.network_next']                             # by a network that answers for the issuer
PARTS = ['APPROVAL.legs', 'APPROVAL.parts']
REFUNDS = ['APPROVAL.last_cycle_posted', 'APPROVAL.last_cycle']
INTEREST = ['LEDGER.interest_sum', 'LEDGER.grace', 'STATEMENT.flags', 'STATEMENT.interest_sum']
PLACES = ['LEDGER.payment_next', 'LEDGER.payments_u48', 'LEDGER.returned_interest', *('%s.%s' % (k, f) for k in ('PAYMENT', 'HISTORY') for f in joined_a.F[k])]
BLOCKS = ['WORLD.standin_breaks', 'AUTH.byte38', 'AUTH.standin_sum', 'LEDGER.block_first', 'APPROVAL.flags']
# folder: (generator, model A, what that model lacks)
FOLDERS = {
    'approval-life': (streams.hostile, model_a, []), 'mid-year-rule': (limit_streams.make, limit_a, []),
    'stand-in': (standin_streams.make, standin_a, []), 'year-change': (change_streams.make, change_a, []),
    'approval-parts': (parts_streams.make, parts_a, COUNTED), 'interest': (interest_streams.make, interest_a, COUNTED),
    'refunds': (refunds_streams.make, refunds_a, COUNTED + INTEREST),
    'front-of-path': (front_streams.make, front_a, PARTS + REFUNDS + INTEREST),
    'tokens': (tokens_streams.make, tokens_a, PARTS + REFUNDS + INTEREST),
    'stand-in-complete': (complete_streams.make, complete_a, PARTS + REFUNDS + INTEREST + PLACES + ['APPROVAL.presentation']),
    'entry-limits': (entry_streams.make, entry_a, PARTS + REFUNDS + INTEREST + BLOCKS + PLACES + ['AUTH.stated_day', 'LEDGER.opening_day']),
    'payments': (pay_streams.make, pay_a, COUNTED + REFUNDS + ['APPROVAL.presentation']),
    'openings': (openings_streams.make, openings_a, COUNTED + REFUNDS + INTEREST + PLACES + ['APPROVAL.presentation']),
    'card-numbers': (numbers_streams.make, numbers_a, None)}          # nor has it the give-back and the reach of version 20: dead letters and file alone


def examples(page=''):
    ok = True
    for name in (p for p in ex.PAGES if p.startswith(page)):
        for model, make in MODELS.items():
            got = ex.play(name, make)
            bad = [g for g in got if g[2]]
            ok &= not bad
            print('%-34s version %-15s model %s: %d of %d, %d values' % (name, ex.PAGES[name][0], model, len(got) - len(bad), len(got), sum(g[1] for g in got)), flush=True)
            for g in bad:
                print('   ', g[0], *g[2][:3], sep=' | ')
    return ok


def opened_before(make):
    """A model that takes each opening of the first day as one of the day before."""
    def made(par):
        m, start = make(par), joined_a.Model(**par).START_DAY * joined_a.DAY_NS
        push = m.push

        def earlier(r):
            r = bytes(r)
            if r[22] == 1 and r[20:22] == b'\1\0' and start <= int.from_bytes(r[8:16], 'little') < start + joined_a.DAY_NS:
                r = joined_a.seal(r[:8] + (start - 1).to_bytes(8, 'little') + r[16:])
            return push(r)
        m.push = earlier
        return m
    return made


def later():
    """What versions 11 and 13 to 16 say beside the versions that came after them.  From version 14 on an account has places for payouts
    after those for disputes: a claim of E58 that names a slot past the last one then names a payout's, and the table of E61 is longer.  From version 15 on a payment stands in a place,
    the table is longer again (CX1, CX4, CX5), and what it brings beyond what was owed gives no room: the examples of versions 13 and
    14 are played with held money taken as 0, and then hold as printed.  The pages of version 11 open their account on 1 January, which is its
    cycle day: from 18 on it has no statement of that day, so there the opening states the day before.  T29 compares whole tables, which have the two days of version 18."""
    ok = True
    for name, versions in (('disputes-examples.md', (12, 13, 14, 15, 16, 17, 18, 20)), ('disputes-refunds-examples.md', (12, 13, 14, 15, 16, 17, 18, 20)),
                           ('approval-kinds-examples.md', (14, 15, 16, 17, 18, 20)), ('credit-balance-examples.md', (15, 16, 17, 18, 20)),
                           ('payments-examples.md', (16, 17, 18, 20)), ('second-rate-examples.md', (17, 18, 20)),
                           ('account-openings-examples.md', (20,))):
        own = ex.PAGES[name][0]
        for R in versions:
            for model, make in MODELS.items():
                if R >= 15 and own in (13, 14):
                    make = lambda par, model=model: FREE[model](**par)
                at = (lambda make: lambda par: make({**par, 'R': R if par['R'] == own else par['R']}))(make)
                got = ex.play(name, opened_before(at) if R >= 18 and own == 11 else at)
                bad = [g for g in got if g[2]]
                longer = {'disputes-examples.md': ['E58', 'E61'] * (R >= 14), 'credit-balance-examples.md': ['CX1', 'CX4', 'CX5'], 'second-rate-examples.md': ['T29'] * (R >= 18)}
                ok &= [g[0].split(':')[0] for g in bad] == longer.get(name, [])
                print('%-30s at version %d, model %s: %d of %d, %d values' % (name, R, model, len(got) - len(bad), len(got), sum(g[1] for g in got)), *bad[:2], flush=True)
    return ok


def cases():
    ok = True
    for model, make in MODELS.items():
        got = joined_cases.played(make)
        bad = [g for g in got if g[2]]
        ok &= not bad
        print('model %s: %d of %d cases, %d values' % (model, len(got) - len(bad), len(got), sum(g[1] for g in got)))
        for g in bad:
            print('   ', g[0], *g[2][:3], sep=' | ')
    return ok


def raised():
    ok, parts = True, ex.read_again('parts_examples', 'approval-parts', ex.PARTS_READ + ex.PARTS_RAISED)
    ex.with_standin(parts)
    for model, make in MODELS.items():
        for name in 'P24', 'B19':
            parts.alone = lambda: [s for s in parts.sections() if s.startswith(name + ':')]
            n, silent = parts.raised(ex.named_by_the_page('approval-parts', make))
            ok &= not silent
            print('model %s, %s: %d numbers raised by one, %d not noticed' % (model, name, n, len(silent)), *silent)
    return ok


def beside(n=200, first=0, R=11):
    """N seeded runs of refunds beside disputes (../disputes/disputes_refunds.py): the table after every day on both models, at version 11
    also against the model of that folder."""
    lane, wrong, days = ex.beside, [], 0
    plain = lane.Model
    for kind, fields in lane.FIELDS.items():                # models of other folders lay these slots out anew
        lane.F[kind].update(fields)
    at = joined_a.Model(**{**lane.RUN, 'R': R})
    kind = lambda h, i: (at.kind(h), i)                     # network_next and the mark of the entry are not in the lane's model
    for seed in range(first, first + n):
        told = []
        for make in [plain] * (R == 11) + [*(lambda make=make, **par: ex.Beside(make, {**par, 'R': R}) for make in MODELS.values())]:
            lane.Model, tables = make, []
            try:
                lane.play(lane.drawn(seed), look=lambda m, day: tables.append(bytes(m.m.t) if hasattr(m, 'm') else b''.join(bytes(m.slot(h).b) for h in range(m.slot_count))), **lane.HIGH)
            finally:
                lane.Model = plain
            told.append(tables)
        days += len(told[-1])
        for d, tables in enumerate(zip(*told)):
            odd = [(h, i) for h in range(0, len(tables[0]), 64) for i in range(64) if len({t[h + i] for t in tables}) > 1
                   and (len({t[h + i] for t in tables[-2:]}) > 1 or kind(h // 64, i) not in (('AUTH', 36), ('APPROVAL', 1)))]
            if odd:
                wrong.append((seed, 'day %d' % (d + 1), sorted({kind(h // 64, i) for h, i in odd})[:6]))
                break
    print('refunds beside disputes at version %d: %d runs, %d days, %d where the models differ' % (R, n, days, len(wrong)), *wrong[:3])
    return not wrong


def parameters(par):
    """A stream's parameters, with those it does not name set to what its models did without them."""
    p = {'F': 0, 'D': 0, **{n: 0 for n, *_ in joined_a.PARAMETERS if n.startswith('ENTRY_') and par['R'] > 20}, 'PAYOUT_CYCLES': 0, **par}
    if par['R'] >= 17 and 'STANDIN_DAY2_SUM' not in par:    # written before a block had days: each day of it allows the same
        p['STANDIN_DAY_SUM'], p['STANDIN_DAY_COUNT'] = par.get('STANDIN_DAY_SUM', 50_000), min(par.get('STANDIN_DAY_COUNT', 5), 31)
        for d in '234':
            p['STANDIN_DAY%s_SUM' % d], p['STANDIN_DAY%s_COUNT' % d] = p['STANDIN_DAY_SUM'], p['STANDIN_DAY_COUNT']
    return p


def differs(a, b):
    """The fields in which two tables differ, by name."""
    out = set()
    for h in range(a.slot_count) if bytes(a.t) != b else ():
        s, u = a.slot(h), b[64 * h:64 * h + 64].ljust(64, b'\0')
        if s != u:
            out |= {a.kind(h) + '.' + f for f, (o, n, _) in joined_a.F[a.kind(h)].items() if s[o:o + n] != u[o:o + n]} or {'a byte without a name'}
    return out


def table(m): return bytes(m.t) if hasattr(m, 't') else m.table()


def as_sent(records, name):
    """Output records; those of version 17's own streams without the presentation that was added to them, and its checksum."""
    return [r[:40] + r[44:84] + r[96:] if name in ('stand-in-complete', 'payments', 'openings') else r for r in map(bytes, records)]


def newer(r):
    """An answer time, an ADVICE, a numbered part, a reversal: what folders that were written without versions 6 or 7 refuse."""
    kind = int.from_bytes(r[20:22], 'little')
    return kind in (7, 8) or kind in (2, 3) and any(r[80:84]) or kind == 4 and any(r[80:82])


def compare(n=20, first=0, folder=''):
    ok = True
    for name, (generate, lane, lacks) in FOLDERS.items():
        if not name.startswith(folder):
            continue
        records, wrong, against, dead, alone = 0, [], collections.Counter(), collections.Counter(), 0
        for seed in range(first, first + n):
            par, recs = generate(seed)
            c, par = lane.Model(**par), parameters(par)
            a, b, beside = joined_a.Model(**par), joined_b.Model(**par), True
            alike = FREE['A'](**par) if par['R'] >= 15 and name != 'payments' else a         # those folders hold no money
            for i, own in enumerate(map(bytes, recs)):
                r = ex.chip(own) if name in ('stand-in-complete', 'payments', 'openings') and par['R'] >= 10 else own
                r = ex.at_its_place(a, r) if par['R'] >= 15 and name != 'payments' else r
                had = alike is not a and own[20:22] == b'\5\0' and table(a)
                a.push(r)
                b.push(r)
                if alike is not a:
                    alike.push(r)
                if a.t != b.t or a.egress[-1:] != b.egress[-1:] or a.dlq[-1:] != b.dlq[-1:]:
                    wrong.append((seed, i, sorted(differs(a, bytes(b.t))), len(a.egress), len(b.egress), len(a.dlq), len(b.dlq)))
                    break
                if beside:
                    payment = alike is not a and own[20:22] == b'\5\0' and table(c)
                    c.push(own)
                    if payment == table(c) and table(a) != had:       # behind the window of numbers, which version 15 does not have
                        beside = False
                        continue
                    beside = len(a.dlq) == len(c.dlq) or not newer(r)
                    if name == 'entry-limits' and par['R'] >= 17:
                        beside &= all(a.slot(h)[38] >> 5 in (0, 1, 5) for h in range(1, 1 + a.A))
            if a.egress != b.egress or a.dlq != b.dlq or a.disk != b.disk:
                wrong.append((seed, 'the outputs at the end'))
            records += len(recs)
            dead.update(e[46] for e in a.dlq)
            if alike is not a:                              # a payment whose place is taken is refused from version 15 on
                beside &= not any(joined_a.Slot(a.t, h, 'PAYMENT').refused_count for h in range(a.M0, a.H0))
            alone += not beside
            if beside:
                found = {w for w in (('dlq',) if lacks is None else ('egress', 'dlq')) if as_sent(getattr(alike, w), name) != as_sent(getattr(c, w), name)}
                if lacks is None:
                    found |= {w for w in ('disk', 'committed') if hasattr(c, w) and getattr(alike, w) != getattr(c, w)}
                else:
                    found |= differs(alike, table(c)) - set(lacks)
                against.update(found)
        ok &= not wrong and not against
        print('%-18s %d streams, %d records (%d dead letters): %d where A and B differ; against its own model, %d streams: %s'
              % (name, n, records, sum(dead.values()), len(wrong), n - alone, dict(against) or 'nothing but what it lacks'), flush=True)
        for w in wrong[:3]:
            print('   ', w)
    return ok


if __name__ == '__main__':
    command, *rest = sys.argv[1:] or ['cases']
    done = {'examples': examples, 'later': later, 'cases': cases, 'raised': raised, 'compare': compare, 'beside': beside}[command](*(int(x) if x.isdigit() else x for x in rest))
    print(command, 'ok' if done else 'FAILED')
    sys.exit(not done)

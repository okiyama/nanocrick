"""Version 21 of the joined models with kills: the number file, the table and the two sinks after a restart.

python3 joined_kills.py lives [N]     N streams of version 21 of ../card-numbers/ and N of joined_streams.py on both models: a kill after every
                                      accepted CHECKPOINT; and one at a random record behind each, where the next life finds the file with the
                                      entries that were written since and half an entry more, and both sinks
                                      too long, up to the second CHECKPOINT from there; the same stream in one life for each CHECKPOINT, to its end
python3 joined_kills.py steps         the engine of ../card-numbers/numbers_kills.py (batches, a file, two images, two sinks) with joined model A
                                      as its rules: a kill at every step, a second one in the next life, and as a power cut
python3 joined_kills.py defects       the same with each defect that numbers_kills.py names: which of them shows"""
import importlib.util
import os
import random
import sys
import types
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, '..', 'card-numbers')]
import joined_a
import joined_b
import joined_check as check
import joined_streams
import numbers_a
import numbers_streams
from joined_a import u


def pool(n):
    """Streams of version 21 alone, with every parameter named."""
    for generate, name in ((numbers_streams.make, 'card-numbers'), (joined_streams.make, 'joined'), (joined_streams.regular, 'joined, well formed')):
        k = seed = 0
        while k < n:
            par, recs = generate(seed)
            if par['R'] == 21:
                yield '%s %d' % (name, seed), check.parameters(par), [bytes(r) for r in recs]
                k += 1
            seed += 1


def file_of(m):
    return m.disk[:m.committed]


def run(module, par, recs):
    """-> the state at the end, [(index of an accepted CHECKPOINT, epoch, table, file, egress, dead letters)]"""
    m, stops = module.Model(**par), []
    for i, r in enumerate(recs):
        epoch = m.epoch
        m.push(r)
        if r[22] == 0xFF and m.epoch != epoch:
            stops.append((i, m.epoch, bytes(m.t), file_of(m), len(m.egress), len(m.dlq)))
    return (bytes(m.t), m.egress, m.dlq, file_of(m)), stops


def goes_on(module, par, recs, stop, egress, dlq, until, behind=b''):
    """One life from an image to the record `until`. -> the model"""
    m = module.Model(**par)
    if stop:
        i, epoch, table, disk, sent, dead = stop
        m.load(table, epoch, disk + behind, len(disk), i + 1)
    else:
        i, sent, dead = -1, 0, 0
    m.egress, m.dlq = egress[:sent], dlq[:dead]
    for r in recs[i + 1:until]:
        m.push(r)
    return m


def lives(n=20):
    bad, kills, streams, entries = [], 0, 0, 0
    for name, par, recs in pool(n):
        streams += 1
        for module in (joined_a, joined_b):
            rng = random.Random(name)
            whole, stops = run(module, par, recs)
            entries += len(whole[3]) // 32
            for k, stop in enumerate([None] + stops):
                # what is on the disk at the kill: the sinks and the file of a life that went on behind the CHECKPOINT
                end = stops[k][0] if k < len(stops) else len(recs)
                at = rng.randint(stop[0] + 1 if stop else 0, end)
                dying = goes_on(module, par, recs, stop, *whole[1:3], at)
                good = stop[3] if stop else b''
                later = next((s[3] for s in stops[k:]), whole[3])[len(good):] if k < len(stops) else b''
                goal = stops[k + 1] if k + 1 < len(stops) else None      # the second CHECKPOINT from there, or the end
                want = (goal[2], whole[1][:goal[4]], whole[2][:goal[5]], goal[3]) if goal else whole
                for behind in (b'', later, later + b'\7' * 17):
                    kills += 1
                    m = goes_on(module, par, recs, stop, dying.egress, dying.dlq, goal[0] + 1 if goal else len(recs), behind)
                    if (bytes(m.t), m.egress, m.dlq, file_of(m)) != want:
                        bad.append((name, module.__name__, k, len(behind)))
            m, last = module.Model(**par), None             # one run in as many lives as there are CHECKPOINTs
            for stop in [*stops, None]:
                m = goes_on(module, par, recs, last, m.egress, m.dlq, stop[0] + 1 if stop else len(recs))
                last = stop and (stop[0], m.epoch, bytes(m.t), file_of(m), len(m.egress), len(m.dlq))
            if (bytes(m.t), m.egress, m.dlq, file_of(m)) != whole:
                bad.append((name, module.__name__, 'every CHECKPOINT'))
    print(streams, 'streams on both models,', kills, 'kills,', entries, 'entries in the files at the end;', len(bad), 'other ends', bad[:5])
    return not bad and entries > 0


class Rules(joined_a.Model):
    """What stands behind the resolver of numbers_kills.py: joined model A without its own."""
    def resolve(self, r): return r
    def settles(self, r, binds): return None
    def table(self): return bytes(self.t)

    def push(self, r):
        epoch = self.epoch
        super().push(r)
        return 'checkpoint' if r[22] == 0xFF and self.epoch != epoch else None


def engine():
    spec = importlib.util.spec_from_file_location('kills_of_the_joined_model', os.path.join(HERE, '..', 'card-numbers', 'numbers_kills.py'))
    k = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(k)

    class Judge(numbers_a.Model):
        """Which record settles a place: one that the joined rules accept. Those of numbers_a.py refuse an opening with a rate."""
        def settles(self, r):
            if r[22] != 1 or u(r, 20, 2) not in (1, 12) or self.joined.host(r) or not self.joined.application(r):
                return None
            return u(r, 16, 4), self.cls(r), u(r, 32, 8), u(r, 20, 2) == 1 or r[64] == 1

    class Resolver(k.Resolver):
        def __init__(self, m, recs, file, defect=''):       # it judges a record by the numbers alone
            old = {n: v for n, v in par_of(m).items() if not n.startswith(('ENTRY_', 'STANDIN_DAY2', 'STANDIN_DAY3', 'STANDIN_DAY4')) and n not in ('F', 'D', 'ESTIMATE_DAYS', 'ESTIMATE_LIFE_DAYS')}
            super().__init__(Judge(**old), recs, file, defect)
            self.m.joined = m

    def par_of(m):
        return {n: getattr(m, n) for n, _, _, _, first, last in joined_a.PARAMETERS if first <= m.R <= last} | {'R': m.R}

    def right(d, recs):
        whole, stops = run(joined_a, d, recs)
        return whole[0], b''.join(whole[1]), b''.join(whole[2]), {epoch: (table, len(disk), disk) for _, epoch, table, disk, _, _ in stops}
    k.Rules, k.Resolver, k.right = Rules, Resolver, right
    k.A = types.SimpleNamespace(**{**vars(numbers_a), 'tokens': types.SimpleNamespace(Model=types.SimpleNamespace(load=lambda m, t, e: m.load(t, e)))})
    return k


def cases(k, seeds):
    named = [k.aimed(), k.forms(), k.ended_first(), k.opened_late()] + ([k.wide()] if seeds else [])
    out = [(check.parameters(d), [bytes(r) for r in recs]) for d, recs in named]
    return out + [(par, recs[:60] + [k.A.CHECKPOINT(10**6, 0)]) for _, par, recs in pool(seeds)]


def steps():
    k = engine()
    n, wrong = k.attack(cases(k, 3))
    print(n, 'runs with one or two kills,', sum(wrong.values()) if isinstance(wrong, dict) else wrong, 'other ends', dict(list(wrong.items())[:5]))
    return n > 0 and not wrong


def defects():
    k, ok = engine(), True
    for name, defect in k.DEFECTS.items():
        n, wrong = k.attack(cases(k, 0), defect)
        ok &= bool(wrong)
        print('%-75s %d of %d runs' % (name, sum(wrong.values()), n), flush=True)
    return ok


if __name__ == '__main__':
    command, *rest = sys.argv[1:] or ['lives']
    done = {'lives': lives, 'steps': steps, 'defects': defects}[command](*map(int, rest))
    print(command, 'ok' if done else 'FAILED')
    sys.exit(not done)

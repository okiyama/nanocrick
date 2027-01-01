#!/usr/bin/env python3
"""Lines of other versions held against the right tables of the worked examples of version 13, with version 13 on the joined model A
(approval-kinds/kinds_joined.py, which gives every stated value).  The predicates are those of old_lines_v12.py, old_lines_v17.py and
old_lines_v20.py beside this file: each speaks of a line that was there before the version of its script and that the text keeps for 13 and
later, or ends.  They are tried here at versions 13, 17 and 20 on every record and every step of the 82 examples of version 13, J1 to J3 with
them where they run at that version.  Lines of versions 1 to 7 have their own test at version 13, approval-kinds/kinds_lines.py.

python3 old_lines_v13.py TREE    (TREE: a checkout of the line)

A line that a table breaks is printed with the version and the examples.  It has to be one that the text ends below 13, bounds, or rewords
for an extending request: `KNOWN` says which, with the reason; every other is a fault."""
import collections
import os
import re
import sys
sys.dont_write_bytecode = True
HERE, TREE = '/home/julian/Projects/nanocrick-notes/out/vfinal/join/steps/checks', sys.argv[1]
sys.path.insert(0, TREE + '/gym/card-year/third-model/approval-kinds')
import kinds_joined as K
import kinds_examples as own
from kinds_joined import J, u
own.REFUSED.append(J.Refused)
result = J.result
F = {**J.F, 'AUTH': {**J.F['AUTH'], 'standin_count': (38, 1, 0)}}
NAMES = dict(DAY_NS=86_400 * 10**9, CARD=3, CLAIMED=4, MARK=8, PROVEN=1, REFUSED=2)

# what the text itself excepts at version 13: the predicate takes the exception over, so that the rest of the line is still held
REWORDED = [
    ("say('WIRE-073', 1 <= x", "say('WIRE-073', (0 if cat == 7 or cat in (2, 3) and rec[97] == 2 else 1) <= x"),                 # LIFE-145, LIFE-217
    ("c[0] == b[0] | 1 and", "c[0] & 63 == b[0] & 63 | 1 and"),                                                                     # LIFE-156, -157
    ("say('AUTH-039 FRONT-041', b == c)", "say('AUTH-039 FRONT-041', same(b, c, (0, 44), (46, 64)))"),                              # LIFE-159
    ("and i != 39 and not 46 <= i < 48 for i", "and i != 39 and not 46 <= i < 48 or kind == 'APPROVAL' and 44 <= i < 46 for i"),    # TOKEN-063
    ("say('REFUND-055 STANDIN-072 APPROVAL', q[:48] == r[:48] and q[51] == r[51])",
     "say('REFUND-055 APPROVAL', q[0] | 64 == r[0] | 64 and same(q, r, (1, 4), (8, 32), (36, 46)))"),                                # LIFE-190
    ("say('REFUND-055 STANDIN-072 APPROVAL', q[:32] == r[:32] and q[36:48] == r[36:48])",
     "say('REFUND-055 APPROVAL', q[0] | 64 == r[0] | 64 and same(q, r, (1, 4), (8, 32), (36, 46)))"),
]
# predicates of lines that the text ends below 13, or that a line of version 13 replaces: no table has to keep them
KNOWN = {
    'AUTH-043 to -045': 'the predicate is that of a run without parts: AUTH-042 ends at 6, bit 3 of legs from LIFE-057 on',
    'LIFE-067 to -070': 'the same', 'AUTH-042 -046': 'the same',
    'SETTLE moves of a state': 'states 5 and 6: SETTLE lines of versions below 7', 'LIFE moves of a state': 'state 6, SERVED',
    'V18 states': 'INV-018 to 3, LIFE-102 to 12; LIFE-192 is the line of version 13',
    'STANDIN-029': '6 to 11', 'STANDIN-031': '6 to 11', 'TOKEN-041': 'the bytes of the slot: TOKEN-063 with 44 and 45 of APPROVAL',
    'WIRE-104 reserved': 'to 7; byte 57 is grace from version 8 on', 'REFUND-005 reserved': 'byte 57 is grace from version 8 on',
}
ZERO = 'E8 alone: an amount of 0 with a free line below 0; LIMIT-030 is for an amount of at least 1, LIFE-144 decides'
KNOWN.update({k: ZERO for k in ('AUTH-026 LIMIT-028 LIMIT-030 LIMIT-031', 'no number: codes of version 10', 'TOKEN-037 -038', 'TOKEN-038 of a proven request')})


class Base(K.Model):
    """What the predicates ask of a model, from the joined one."""
    def table(m): return b''.join(bytes(m.slot(h)) for h in range(m.slot_count))

    TIMER = property(lambda m: m.STANDIN_TIMER_MS)
    MAX = property(lambda m: m.STANDIN_MAX_AMOUNT)
    DAY_SUM = property(lambda m: m.STANDIN_DAY_SUM)
    DAY_COUNT = property(lambda m: m.STANDIN_DAY_COUNT)
    clean = False                                           # no data record since the last TICK

    def cls(m, v): return super().cls(v if isinstance(v, int) else u(v, 32, 8))

    @property
    def slots(m): return {h: type('S', (), {'b': m.slot(h)}) for h in range(m.slot_count)}

    def sec(m, t): return super().sec(t) if isinstance(t, bytes) else (t - m.OPEN_NS) // 10**9

    def token_good(m, *k): return False                     # no example shows a token

    def push(m, rec):
        rec = bytes(rec)
        e, d, k = len(m.egress), len(m.dlq), u(rec, 20, 2) if rec[22] == 1 else 0
        before = m.table()
        super().push(rec)
        if len(m.dlq) > d:
            return 'dead letter'
        if rec[22] in (1, 0xFC):
            m.clean = rec[22] == 0xFC
        if rec[22] == 0xFC:
            return 'tick' if m.table()[64:] != before[64:] or m.table()[8:16] != before[8:16] else 'no step'
        if k == 2:
            h = 64 * u(rec, 16, 4)
            log = u(m.table(), h + 16, 8) ^ u(before, h + 16, 8)
            while log and not log & 15:
                log >>= 4
            return 'code %d' % (log & 15) if log else 'no entry'
        return 'taken'


def predicates(version):
    """The class Watch of one script, over Base."""
    text = open(os.path.join(HERE, 'old_lines_v%d.py' % version)).read()
    text = text[text.index('used, hits, name'):text.index('\nran = []')]
    text = re.sub(r'class Watch\(.*?\):', 'class Watch(Base):', text)
    text = text.replace('m.R != %d' % version, 'm.R != %d' % (13 if version == 12 else version))
    for old, new in REWORDED:
        text = text.replace(old, new)
    space = dict(NAMES, collections=collections, Base=Base, u=u, F=F, crc=J.crc, result=result, T=type('T', (), NAMES), DAY_NS=NAMES['DAY_NS'],
                 parts=lambda word: (word & 7, word >> 3 & 3, word >> 5 & 0, word >> 32))
    exec(compile(text, 'old_lines_v%d.py' % version, 'exec'), space)
    return space


if __name__ == '__main__':
    fault = 0
    for version, at in ((12, 13), (17, 17), (20, 20)):
        space = predicates(version)
        K.Played.at, K.Model = at, space['Watch']
        ran = 0
        for sec in own.sections():
            space['name'] = sec.split(':')[0]
            space['past'][space['name']] = ({}, {}, [], {})[:3 + (version == 20)]
            n, err = own.example(sec, K.Played)
            ran += 1
            if err:
                print('WRONG VALUE', space['name'], err[:2])
        used, hits = space['used'], space['hits']
        print('version', at, ':', ran, 'examples,', len(used), 'predicates,', sum(used.values()), 'tests')
        for k, v in sorted(hits.items()):
            fault += k not in KNOWN
            print('   known ' if k in KNOWN else '   FAULT ', k, '| by', len(v), 'of them:', ' '.join(list(v)[:12]), '| first:', next(iter(v.values()))[0], '|', KNOWN.get(k, ''))
    print('faults:', fault)
    sys.exit(bool(fault))

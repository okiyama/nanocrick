"""Copies of model A that know what the slots do not tell, to name the cause of a run that ends away from the same records without the
refunds that were taken back.  Nothing here is a rule: the copies keep, outside the table, the order in which refunds were credited and
disputes ended (S) and what was posted to the purchase when a dispute ended (P).
  P    cures the limit of CD26 (two verdicts, and then more is posted)
  S    cures the limits of CD20 (a verdict and a refund of one day) and CD27 (a late step credits refunds and lets a dispute lapse)
  PS   both
name(rows, judge, **kw) -> the first of 'CD26', 'CD20 or CD27', 'CD20 or CD27 with CD26' whose copy ends right, or 'UNNAMED'."""
import cured
import joined_a
KEEP = [('            r.posted_then = self.at(r.approval_slot).posted\n',
         '            r.posted_then = self.at(r.approval_slot).posted\n            self.__dict__.setdefault("SEQ", {})[r.o] = len(self.__dict__.setdefault("SEQ", {}))\n'),
        ('        d.state, d.closed_cycle = state, led.cycles_closed\n',
         '        d.state, d.closed_cycle = state, led.cycles_closed\n        self.__dict__.setdefault("SEQ", {})[d.o] = len(self.__dict__.setdefault("SEQ", {}))\n'
         '        self.__dict__.setdefault("POSTED", {})[d.o] = self.at(d.approval_slot).posted if d.approval_slot else 0\n')]
VERDICT = 'posted = min([x.posted_then for x in rs if x.credited_day > at] + [self.at(r.approval_slot).posted])'
P_ = [(VERDICT, 'posted = min([x.posted_then for x in rs if x.credited_day > at] + [self.POSTED[o]])')]
ORDER = ('        amounts, won, out = 0, 0, {o: [0, 0] for o in ds}\n', '        plays = sorted(plays, key=lambda x: self.SEQ[x[4]])\n        amounts, won, out = 0, 0, {o: [0, 0] for o in ds}\n')
BEFORE = ('(d.state == DISPUTED or at <= day(d))', '(d.state == DISPUTED or self.SEQ[e.o] < self.SEQ[n])')
S_ = [ORDER, BEFORE, (VERDICT, 'posted = min([x.posted_then for x in rs if self.SEQ.get(x.o, -1) > self.SEQ[o]] + [self.at(r.approval_slot).posted])')]
PS_ = [ORDER, BEFORE, (VERDICT, 'posted = self.POSTED[o]')]
P, S, PS = (cured.make(*KEEP, *e) for e in (P_, S_, PS_))


def name(rows, judge, **kw):
    keep = joined_a.Model
    try:
        for what, model in (('CD26', P), ('CD20 or CD27', S), ('CD20 or CD27 with CD26', PS)):
            joined_a.Model = model
            if judge(rows, **kw)[0] != 'wrong':
                return what
    finally:
        joined_a.Model = keep
    return 'UNNAMED'

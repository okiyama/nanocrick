"""h14.py JOINED: choice 5 of step 19 on a copy of model A in which a request through the wrong bank is limited like a routed one."""
import sys, os
sys.path.insert(0, sys.argv[1]); os.environ['PYTHONDONTWRITEBYTECODE'] = '1'
import joined_a, joined_cases as c, joined_misread as mr
from joined_cases import KEYED, DROPPED, EMITTED
OPEN = '31 Dec 23:00', lambda k: k.open(0, 100_000, 15), DROPPED
def case(second, log, points, held):
    return (dict(R=20, ENTRY_POINTS=3), None, [OPEN,
        ('1 Jan 10:10', lambda k: k.via(2, k.ask(0, 0, 10_000, KEYED)), DROPPED),
        ('1 Jan 10:15', lambda k: k.ask(0, 1, 10_000, KEYED), second),
        ('1 Jan 10:20', {('AUTH', 0, 'decision_log'): log, ('AUTH', 0, 'entry_points'): points, ('AUTH', 0, 'holds_window'): held})])
old = 'asked = f.routed and (f.good or f.cls == CARD)'
text = open(os.path.join(sys.argv[1], 'joined_a.py'), encoding='utf-8').read()
assert text.count(old) == 1
print('as the text has it   ', c.play(lambda p: joined_a.Model(**p), case(EMITTED, 0x14, 2, 10_000)))
old = 'f.limited = asked and not f.late and claimed'
assert text.count(old) == 1
module = type(sys)('other')
module.__file__ = os.path.join(sys.argv[1], 'joined_a.py')
exec(compile(text.replace(old, 'f.limited = (asked or u(r, 78, 2) == 1 + a % self.I and (f.good or f.cls == CARD)) and not f.late and claimed'), 'joined_a.py', 'exec'), module.__dict__)
other = lambda p: module.Model(**p)
print('the other reading, on the case as the text has it', c.play(other, case(EMITTED, 0x14, 2, 10_000)))
print('the other reading, second request refused: code 11, 2 points, nothing held', c.play(other, case(c.DEAD, 0xB4, 2, 0)))

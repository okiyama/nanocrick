import sys; sys.path.insert(0, '..')
import j13
from j13 import J, Model, u
import joined_examples as ex, joined_cases
def make(par):
    p = dict(par); p['R'] = 13 if p['R'] == 12 else p['R']
    return Model(**p)
for page in ('tokens', 'stand-in-complete', 'entry', 'card'):
    name = next(p for p in ex.PAGES if p.startswith(page))
    got = ex.play(name, make); bad = [g for g in got if g[2]]
    print(name, len(got), 'played', sum(g[1] for g in got), 'values', len(bad), 'differ', [(g[0], str(g[2][:2])[:200]) for g in bad][:6])
got = joined_cases.played(make); bad = [g for g in got if g[2]]
print('cases', len(got), len(bad), [(g[0], str(g[2][:2])[:200]) for g in bad][:6])

"""Runs the invariant lines over every example run, after every effective TICK (first violation per example)."""
exec(open('score.py').read().split("total = bad = 0")[0])
from inv import check
CS = cases()
for name, body in CS.items():
    if "| Statement |" not in body: continue
    card, recs, at, T = build(body); c = Card(**card); first = None; last = {}
    for r in recs:
        c.push(r)
        if r["k"] == "tick" and r["ts"] % DAY_NS in (0, H):
            for b in check(c):
                last[b[:3]] = b
    if last: print(name, list(last.values()))

#!/usr/bin/env python3
"""Which wrong expiries do the 32 examples notice?  (names: cardrules/model.py, x-...)"""
import re, stated_v4 as s
D = '/home/julian/Projects/nanocrick-v4-text/docs/intent/gym/card-year'
names = sorted(set(re.findall(r"'(x-[^']+)' (?:not )?in m", open(s.__file__.replace('stated_v4.py', 'cardrules/model.py')).read())))
if __name__ == '__main__':
    for n in names:
        t, bad, c = s.main(D, (n,), True)
        print(f'{n:36} {len(c):2} examples notice: {" ".join(c)}')

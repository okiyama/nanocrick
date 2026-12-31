import re,os
root='/home/julian/Projects/nanocrick-v14-text/docs/intent/gym/card-year'
pat=re.compile(r"7,? (and|or) 9\b|above (7|9)\b|, 7, 9\b|versions? (7 and )?9\b|for all (six|seven|eight)|`R`? ?(=|is) 9\b|`R = 9`|9 alone|(is|be) 9\b|(is|at) version 9|[Vv]ersion 9 (stream|world|manifest)|(six|seven|eight|nine) (rules )?versions",re.I)
for d,_,fs in os.walk(root):
    for f in fs:
        if not f.endswith('.md') or f in('refunds-examples.md','refunds-interest-examples.md','credit-balance-design.md','credit-balance-specs.md','credit-balance-examples.md','credit-balance.md'): continue
        for n,l in enumerate(open(os.path.join(d,f)),1):
            for s in re.split(r'(?<=[.;])\s',l):
                if pat.search(s) and '14' not in s: print(f'{f}:{n}: {s.strip()[:330]}')

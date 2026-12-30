"""My wrong numbers and words in the worked examples: which program notices? (author's examples check with both models, my reading)"""
import sys, os; D = sys.argv[1]
sys.path[:0] = [D + '/my', D + '/tree/gym/card-year/third-model/front-of-path']
import re, random, stated_v10 as S, cardrules.model as M
import front_check as fc, front_examples as ex
text = open(D + '/tree/docs/intent/gym/card-year/rules/front-of-path-examples.md').read()
g = random.Random(4711)
# numbers in table rows and result lines of sections F01.. ; words proven/claimed/refused etc.
spots = [m.span() for m in re.finditer(r'(?<![\w.:-])\d[\d,]*(?![\w:-])', text) if m.start() > text.index('## ')]
g.shuffle(spots); spots = spots[:int(sys.argv[2])]
silent = 0
for a, b in spots:
    old = text[a:b]; new = str(int(old.replace(',', '')) + 1); t = text[:a] + new + text[b:]
    try: mine = len(S.judge(t, M.Model)[2])
    except Exception as e: mine = type(e).__name__
    line = text[text.rfind('\n', 0, a) + 1:text.find('\n', b)]
    if not mine: silent += 1; print('SILENT for me', old, '->', new, '|', line[:200])
print(len(spots), 'numbers raised by one,', silent, 'not noticed by my reading')

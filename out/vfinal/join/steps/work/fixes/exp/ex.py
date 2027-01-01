import sys
sys.path.insert(0, '/tmp/claude-1000/s/932045526554/scratchpad/join/wfix/gym/card-year/third-model/joined')
import joined_check as c, joined_examples as ex
which = sys.argv[1]
for page in sys.argv[2:]:
    g = ex.play(page + '-examples.md', c.MODELS[which])
    print(page, which, len(g), [str(x)[:330] for x in g if x[2]][:6])

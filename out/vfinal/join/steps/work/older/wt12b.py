import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/wt12.py').read().split("T='gym")[0])
d='docs/intent/gym/card-year/'; E='NC-GYM-CARD-ENGINE-'
sub(d+'engine/engine-specs.md',(f"\n| `{E}RUN-304`, `{E}RUN-321` | `{E}RUN-351` |\n| `{E}RUN-306`, `{E}RUN-322` | `{E}RUN-352` |\n| `{E}RUN-323` | `{E}RUN-353` |",""))
sub(d+'world/world-specs.md',("| `NC-GYM-CARD-WORLD-815` | `NC-GYM-CARD-WORLD-164` |\n",""))
T='gym/card-year/third-model/tokens/tokens_docs.py'
sub(T,("('WORLD-507',)),               # which has ended at version 10 already","('WORLD-507', 'WORLD-509', 'WORLD-510', 'WORLD-511', 'WORLD-535')),   # which hold at version 6 alone"),
("the lines of version 10, and (\\w+) more\\. The (\\w+) settings","the lines of version 10, and (\\w+) more, so that a well-formed one has 128 lines\\. The (\\w+) settings"))
print(bad)

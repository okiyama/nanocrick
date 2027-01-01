exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/wt12.py').read().split("T='gym")[0])
G='gym/card-year/third-model/'; d='docs/intent/gym/card-year/'
sub(d+'engine/engine-specs.md',("TICK-091** — Where `R` is 9, 10 or 11,","TICK-091** — Where `R` is 9 to 11,"),("TICK-092** — Where `R` is 9, 10 or 11,","TICK-092** — Where `R` is 9 to 11,"))
sub(G+'tokens/tokens_docs.py',("ENDS = r'`R` is (6 to 11|8 to 11|9 to 11|9, 10 or 11|10 or 11|11 or lower)'\nBELOW = r'`R` is (9 to 11|9$|10$|6 to 9|6 to 11|8 to 11|9, 10 or 11|10 or 11|11 or lower)'","ENDS = r'`R` is ([689] to 11|10 or 11|11 or lower)'\nBELOW = r'`R` is (6 to 9|[689] to 11|10 or 11|11 or lower)'"))
sub(G+'front-of-path/front_docs.py',("r'and a version 10 manifest (","r'a version 10 manifest ("),("so that a well-formed one has (","so that a well-formed one of version 10 has ("))
sub(G+'stand-in/standin_docs.py',
("    for f, mark, i, text in all_:\n        if i in new:\n","    replaced = {'RULES-' + i for row in re.findall(r'^\\| (`.*?) \\| `TOKEN-', docs['rules/tokens-specs.md'], re.M) for i in re.findall(r'STANDIN-\\d+', row)}   # they end below version 12\n    for f, mark, i, text in all_:\n        if i in new:\n"),
("' + (',' if i in ended else ' or higher')","' + (',' if i in ended else ' to 11,' if i in replaced else ' or higher')"),
("r'RULES_VERSIONS: RangeInclusive<u32> = 1\\.\\.=(\\d+);'","r'RULES_VERSIONS: \\[u32; \\d+\\] = \\[([\\d, ]+)\\];'"),
("    from_six = [str(v) for v in range(int(higher), int(top) + 1)]\n","    from_six = [v for v in top.split(', ') if int(v) >= int(higher)]\n    top = from_six[-1]\n"))
print(bad)

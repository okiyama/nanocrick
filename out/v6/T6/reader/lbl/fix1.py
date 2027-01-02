import re
p='make.py'; s=open(p,encoding='utf-8').read()
def rep(a,b,n=1):
    global s
    assert s.count(a)==n, (a, s.count(a))
    s=s.replace(a,b)
rep("""('code, test', '145, 146, 148: edge, as above. 202, 207, 209:""", """('code, test', '145, 146, 148: edge, as ENGINE-RUN-036 below. 202, 207, 209:""")
rep("""BOTH = ('marker', 'O6 and the pipeline lane named in section 4, neither before the other')""", """BOTH = ('marker', 'O6, and W6 or E6 as section 4 says')""")
rep("""        if sec in ('WIRE: run parameters', 'LIFE: run parameter'):
            return ('marker; code and test for RULES-WIRE-013, RULES-WIRE-143, RULES-LIFE-003', BOTH[1] + '. The three named lines bind no oracle: G6 first (defaults of `Rules::of(6)`, the line `rules_version`), then the command line')
""", """        if sec.endswith('(no oracle)'):
            return ('code, test', 'G6 first (the defaults of `Rules::of(6)`, the line `rules_version` of the manifest), then the command line')
""")
rep("""    groups.setdefault((r['holder'], r['file'].replace('-specs.md', ''), r['sec'], r['sub']), []).append(r)""",
    """    groups.setdefault((r['holder'], r['file'].replace('-specs.md', ''), r['sec'] + (' (no oracle)' if r.get('kind') == 'command' else ''), r['sub']), []).append(r)""")
rep("""w('1. **World leaf:** G6, all 106. Every one is cited in `src/world` and nowhere outside it.')""", """w('1. **World leaf:** G6, all 106. Every one is cited in `src/world`, and outside it only in the `tests/world-*` files.')""")
rep("""20 of the 22 the author lists under "Not opened, but false for a time" in `T6/REOPENED.md` that are not among those, and two found""", """20 of the 23 the author lists under "Not opened, but false for a time" in `T6/REOPENED.md` (two of the 23 are among the 25, one names a version), and two found""")
rep("""`oracle/src/plan.rs:47` (`1..=5`, the only place that refuses 6)""", """`oracle/src/plan.rs:47` (`1..=5`, the place that refuses 6)""")
rep("""With W6 alone `RunConstants::new` takes `R` = 6, and `assemble` and `start` still refuse it.""", """With W6 alone `RunConstants::new` takes `R` = 6, but no `Manifest` can state the parameters of version 6, and `start` refuses the version.""")
rep("""w('| Line | What it asks for | oracle | pipeline | checker, report, command | marker | to |')""", """w('| Line | What it asks for | oracle | pipeline or world | checker, report, command | marker | to |')""")
rep(""""pipeline": the lane that shows it on the pipeline.""", """"pipeline or world": the lane that shows it on the pipeline (W6, E6), or G6 where the world's manifest maker is the program bound.""")
rep(""" 'J6a': 'Holds {h} lines. For 150 of them it sets the marker only. It writes code and tests for six proof lines and three rules lines, and proves four version-less lines (section 6).',""", """ 'J6a': 'Holds {h} lines. For 150 of them it sets the marker only: a line gets it when the `MARKS.txt` of O6 and that of W6 or E6 each name a test at version 6 and a plant for it. Neither of the two lanes waits for the other. It writes code and tests for six proof lines and three rules lines, and proves four version-less lines (section 6).',""")
open(p,'w',encoding='utf-8').write(s)

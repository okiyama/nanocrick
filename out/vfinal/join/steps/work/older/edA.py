import sys,re
sys.path.insert(0,'..')
from ed import *
from ed import T,D
P=open('/home/julian/Projects/nanocrick-notes/out/vfinal/join/model-task/PART-2.md',encoding='utf-8').read()
s=P[P.index('## 7. Texts for the joining agent'):P.index('## Not verified')]
blocks=re.split(r'^In `(docs/intent/gym/card-year/[^`]+)`, ',s,flags=re.M)[1:]
for f,b in zip(blocks[::2],blocks[1::2]):
    f=f[len('docs/intent/gym/card-year/'):]
    if b.startswith('after'):
        at=re.match(r'after `NC-GYM-CARD-([A-Z]+-\d+)`',b)[1]
        new=[x for m in re.finditer(r'^- \[ \] \*\*NC-GYM-CARD-([A-Z]+-\d+)\*\* — (.*)$',b,re.M) for x in m.groups()]
        assert new; after(at,*new)
    else:
        old=re.search(r'^> (.*)$',b,re.M)[1]; new=b[b.index('\nwrite\n')+7:].strip()
        new=new.replace('silent issuers, and purchases','silent issuers, and purchases')
        txt(f,old,new)
V='The file is made with the two joined models of `gym/card-year/third-model/joined/`, which hold every rules version of this text up to 21, and its `params` name every parameter.'
txt('proof/proof-design.md','The file in the tree was made before the versions were joined, by programs without versions 7 to 9 and 11. Its tables are not true of this text, and it is made again with a model of all versions up to 12 before a test uses it.',V)
txt('proof/proof-design.md','The file in the tree was made before the versions were joined, by programs without versions 7 to 9, 11, 13 and 17. Its tables are not true of this text, and it is made again with a model of all versions up to 20 before a test uses it.',V)
txt('proof/proof-design.md','The file in the tree was made before the versions were joined, by programs without versions 7 to 9, 11, 13, 17 and 20. Its tables are not true of this text, and it is made again with a model of all versions up to 21 before a test uses it (`NC-GYM-CARD-PROOF-2497`)','The file is made with the two joined models, as that of `tokens` is (§22), and a test holds the pipeline and the oracle to its tables (`NC-GYM-CARD-PROOF-2497`)')
whole('PROOF-2482','The fixture `numbers-aimed` shall have the records and parameters of the vector `aimed` of `gym/card-year/third-model/card-numbers/vectors.json`.')
whole('PROOF-2439','When `card-year attack oracle` runs, it shall also run each of the examples W01 to W11 and M8 of `../rules/versions-together-examples.md` at rules version 20, as one stream with the CHECKPOINTs that NC-GYM-CARD-PROOF-2410 gives an entry case, require of it what NC-GYM-CARD-PROOF-2411 and NC-GYM-CARD-PROOF-2412 require of an entry case, and fail if it did not run every one of them.')
after('PROOF-1510','PROOF-1511','Where the rules version 7, 8, 9 or 17 of an example M1 to M7, T1 to T14 or U1 of `../rules/versions-together-examples.md` is one that the tree has, when `card-year attack oracle` runs, at every scale, it shall run the example as one stream with the run parameters of the example and a CHECKPOINT directly after each TICK, at each row of state and after the last record, never two in a row, and require of `card-year run` and the oracle, each by itself, every value that the example states, equal sinks and, at every barrier, equal slots, and of the invariant checker no violation, and fail if it did not run every one of them.')
txt('proof/proof-design.md','The examples W01 to W11 of `../rules/entry-limits-waiting-examples.md` are cases of `attack oracle` as well, run and judged as entry cases and counted apart from the 44 (`NC-GYM-CARD-PROOF-2439`). Version 20 is not built without them: a program that gives a virtual card too much back after a reversal passes all 44, and the card can then be spent twice. *Open:* their streams have to be worked out from the tables with a model that has versions 7 and 20 together.',
'The examples W01 to W11 and M8 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well, run and judged as entry cases and counted apart from the 44 (`NC-GYM-CARD-PROOF-2439`). Version 20 is not built without them: a program that gives a virtual card too much back after a reversal passes all 44, and the card can then be spent twice.')
t='In the others no request is late.'
txt('proof/proof-design.md','comes before the advice. In the others no request is late.','comes before the advice. In the others no request is late.\n\n**Examples where versions meet.** `../rules/versions-together-examples.md` has the cases that need the rules of more than one version, each at the version it names. M1 to M7, T1 to T14 and U1 are run from that version on (`NC-GYM-CARD-PROOF-1511`), W01 to W11 and M8 with version 20 (`NC-GYM-CARD-PROOF-2439`). M1 to M8 are there because a program with one sentence misread passed every example of its own version.') if 'comes before the advice. In the others no request is late.' in T[D+'proof/proof-design.md'] else ERR.append('p')
txt('rules/rules-design.md','those of version 20 in `entry-limits-examples.md` and `entry-limits-waiting-examples.md`, those of version 21 in `card-numbers-examples.md`.','those of version 20 in `entry-limits-examples.md`, those of version 21 in `card-numbers-examples.md`. Examples that need the rules of more than one version are in `versions-together-examples.md`.')
txt('rules/stand-in-complete-design.md','is worked out in `stand-in-complete-examples-waiting.md` |','is worked out in `versions-together-examples.md`, T1 to T14 |')
txt('rules/stand-in-complete-design.md','cases with a reversal or a failed check, worked by hand: `stand-in-complete-examples-waiting.md`','cases with a reversal or a failed check: `versions-together-examples.md`')
txt('rules/entry-limits-examples.md','Examples with a reversal or with a charge in parts are in `entry-limits-waiting-examples.md`.','Examples with a reversal or with a charge in parts are in `versions-together-examples.md`.')
txt('rules/entry-limits-design.md','those with reversals and clearing in parts, which wait for a model of both: `entry-limits-waiting-examples.md`','those with reversals and clearing in parts: `versions-together-examples.md`')
txt('rules/entry-limits-design.md','`entry-limits-waiting-examples.md` has the case.','W07 of `versions-together-examples.md` has the case.')
save()

import sys
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
h=open(S+'9-head.md',encoding='utf-8').read()
R={'HEAD':sys.argv[1],
'LINES':'3,373 requirement lines before, 3,627 after. None of either text is missing and no marker `[x]` or `[ ]` changed. 14 are new: `REFUND-084` to `-095`, `ENGINE-TICK-097`, `WORLD-837`.',
'READER':'''## Findings of the fresh reader of step 7

`steps/7-READER.md` says that step 7 holds and has six items.

| Item | State |
|---|---|
| 3. `approval-parts-design.md` §10 excluded B19 | corrected: no part and no further reversal follows; the advice can |
| 4. A purchase taken back in full before its advice and then charged | §9 says that it has `NO_APPROVAL` alone, with the case; the row *Disputes* of §11 names the flag |
| 5. `rules-design.md` §4.6, `OPEN` | "from version 7 on what is left of it to clear" |
| 6. Slips of page 7 | the page is corrected |
| 1. A set of streams with network approvals cleared in parts or taken back | **open**, for the model task after step 10. The lines and sentences are drafted in `/home/julian/Projects/nanocrick-notes/out/vfinal/join/model-task/standin-parts-lines.py` (`WORLD-675` to `-682`, `PROOF-1508` to `-1510`). They wait for a generated stream that shows the floors |
| 2. No landed program checks P24 and B19 | **open**, for the same task. The joined models and the check stand in `/home/julian/Projects/nanocrick-notes/out/vfinal/join/model-task/`; they are not on the line |''',
'JC':'no errors; 30 lists and 7 sentences read, all right as they stand',
'CHECKS':'''| `refunds_check.py examples` | 67 of 67 in both models, 2,639 values. The number was 2,637: RX4 has one row less that these models can play, RX6 three rows more |
| `refunds_check.py vectors`, `planted`, `raised` | 130 vectors, 0 differences; planted ok; raised: @@RAISED@@ |
| `refunds_interest.py` | 12 examples, 208 values, right |
| `refunds_prose.py`, `parts_prose.py`, `interest_prose.py` | right; every raised number is noticed (392, 693, 441) |
| `standin_docs.py lines`, `facts`, `planted`; `change_docs.py lines`, `facts` | ok |
| `interest_check.py examples` | 69 of 69 in both models |
| `parts_check.py examples`, `vectors` | 47 of 47 in both models; 170 vectors, 0 differences |''',
'RUST':'not run on this head. Step 8 (`2734a70b`) passed today at 12:00, after the suspend: 234 and 74 tests, 2 ignored',
'FORKS':'''**Two consequences to look at.** The recount of version 9 works out the new parts of refunds from the ingress and not from the REFUND slot (`REFUND-095`), since no other invariant bounds `new_part` from below. A checker that has the ingress therefore finds some wrong programs that `refunds-design.md` §9 lists as unseen from tables alone. `PROOF-1649` asked that no invariant finds any of these programs; it now says "and no ingress", and proof §19.4 says why (changed for meaning, by me). And `refunds_interest.py` took the fresh amount wrongly on the days after a cycle close inside one late step; it follows `REFUND-086` now. No example has the case; one is worth adding.

**Changes to scripts.** `refunds_examples.py` plays RX3 at 7 and passes over the rows of RX4 for 6 and 8, which its models do not have. `standin_docs.py` counts 48 allocation cases. `refunds_a.py` and `vectors.json` say in words that they have nothing of stand-in or interest.''',
'CLOCK':sys.argv[2]}
for k,v in R.items(): assert h.count('@@'+k+'@@')==1,k; h=h.replace('@@'+k+'@@',v)
h=h.replace('@@RAISED@@',sys.argv[3])
a=open(S+'reports/9-rules.md',encoding='utf-8').read().split('\n',1)[1]; b=open(S+'reports/9-world-proof.md',encoding='utf-8').read().split('\n',1)[1]
a=a[:a.index('## Errors found and left')]+'## Errors it found\n\nFive small ones outside its list, in `rules-design.md` §3.2, §4.1, §6.5 and §6.6 and `interest-design.md` §15. All five are corrected.\n'
d=lambda t:'\n'.join('#'+l if l.startswith('#') else l for l in t.split('\n'))
open(J+'steps/9.md','w',encoding='utf-8').write(h+'\n## Annex: `rules/`, the list of the helper\n'+d(a)+'\n## Annex: `world/` and `proof/`, the list of the helper\n'+d(b))

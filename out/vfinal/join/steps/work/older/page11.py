import re
S='/tmp/claude-1000/s/932045526554/scratchpad/join/'; J='/home/julian/Projects/nanocrick-notes/out/vfinal/join/'
R=dict(re.findall(r'^(\S+) exit (\d+)',open(S+'reports/11-checks/ALL').read(),re.M))
assert all(R[k]=='0' for k in R if k not in ('tokens-facts','numbers-older')),R
h=open(S+'11-head.md').read()
old="109 runs in all, 0 wrong values; 61 predicates, 371,612 tests."
checks='''| Check | Result |
|---|---|
| `joined_check.py --landed 1,…,12,17,20,21 --read` | no errors; 62 lists and 7 sentences, all read |
| `disputes_check.py examples`, `raised`, `planted`, `twins`, `idle` | 97 of 97 in both models, 4,739 values; 4,053 numbers raised, each noticed; every planted image named by its invariant; `idle`: 64 claims taken out, 0 change a slot that is not a dispute's |
| `disputes_check.py compare 400`, `misreadings` | 0 differences and 0 violations in the first 950 of about 1,400 streams, then I stopped it for time; every planted misreading shows |
| `disputes_check.py write 40`, `vectors` | 132 vectors (was 129), 27,407 records; 0 differences |
| `disputes_refunds.py`, `runs 600` | the 17 runs of RD1 to RD11; 600 streams, 0 broken |
| `disputes_prose.py`, `mutants` | 844 facts changed one at a time, each noticed; @@MUT@@ |
| `disputes_world.py` | version 11 without claims makes the stream of version 8; the floors of the set are met |
| Scripts of the other versions | `tokens_docs.py lines`, `planted`, `tokens_check.py`, `tokens_world.py`; `front_docs.py facts`, `planted`, `front_check.py examples`; `interest_prose.py`; `standin_docs.py planted`, `standin_check.py examples`; `complete_docs.py` and `complete_check.py`; `entry_docs.py lines`, `facts`, `planted`, `entry_check.py examples`, `planted`, `vectors`, `raised`, `entry_world.py`; `numbers_docs.py lines`, `numbers_check.py examples`, `raised`, `planted`, `vectors`; `numbers_kills.py`: all right |
| `numbers_docs.py facts`, `planted` | ok |
| `tokens_docs.py facts` | **Fails at `@@HEAD@@`** for one name: the script expects the three counts of version 12 behind `requests_forged_claimed`, the text has them behind `disputes_most_per_account`, version 11's last. The text is right; the script is set right in step 13 and passes there |
| `numbers_check.py older` | Fails at this commit with a missing name, as it did at step 21. Not repaired |
| Rust | One run for 11 and 13, at the end: `13.md` |'''
mut=open(S+'mut11.txt').read().strip()
moved='''## Numbers moved

DISP 1–154 keep their numbers. OPS 97–103 → 191–197, TICK 53–58 → 111–116, SETTLE 98–99 → 171–172, RUN 240–246 → 331–337, PROOF 1427–1460 → 1761–1794, WORLD 604–628 → 941–965. New on the line: `DISP-155` to `-166`, `WORLD-966` to `-975`, `PROOF-1795` to `-1797`, 25 in all, in Annex 1. 4,585 requirement lines before, 4,845 after; none of the line's is missing. Mutation kinds 106 to 115, draw concerns 25 to 27, world properties W29 and W30.

'''
h=h.replace('@@OLDLINES@@',old).replace('@@CHECKS@@',checks).replace('@@MUT@@',mut).replace('@@HEAD@@','19c2eed3').replace('## Pieces settled by hand',moved+'## Pieces settled by hand')
assert '@@' not in h
open(J+'steps/11.md','w').write(h.rstrip()+'\n\n## Clock\n\nBegun 31 December, 17:26; commit 18:24. The long checks ran until '+open(S+'end11.txt').read().strip()+'. No suspend in between.\n\n'+open(S+'11-annex.md').read())

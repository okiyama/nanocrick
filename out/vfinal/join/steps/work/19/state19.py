import re,sys,os
N=os.path.expanduser('~/projects/nanocrick-notes/out/vfinal/'); J=N+'join/'; M=sys.argv[1]; CONF=sys.argv[2]
bad=0
def ed(f,*p):
    global bad
    t=open(f,encoding='utf-8').read()
    for a,b in p:
        if t.count(a)!=1: print('!!',f[-20:],t.count(a),a[:90]); bad+=1; continue
        t=t.replace(a,b)
    open(f,'w',encoding='utf-8').write(t)
S=J+'STATE.md'; t=open(S,encoding='utf-8').read()
a=t.index('## 1. What is on the line'); b=t.index('## 2. What is left')
t=t[:a]+f'''## 1. What is on the line

Head of `cc/line`: **`{M}`**. On it: versions 1 to 21, and the year change. **Next: step 22.**

| Commit | What | Page | Read by a fresh reader |
|---|---|---|---|
| up to `442f1bf1` | steps to 15, without 16, 18, 19 | `steps/7.md` … `15.md`, `17.md`, `20.md`, `21.md` | yes (`*-READER.md`); the answers are in `*-FIXES.md` |
| `fdccdfd1`, `19f04640`, `edda259c`, `215c190d` | step 16; corrections to 11, 14, 15; step 18; `PAY-219` | `steps/16.md`, `14-15-FIXES.md`, `18.md` | yes, `steps/16-18-READER.md`; corrected in `7d935085` |
| `6a00c67e`, `7d935085` | the exception for `IN_OFFER`; the corrections of call 42 (take-backs, a fee charged again) | `steps/18.md`, `steps/call-42/REPORT.md` | **being read** (`steps/call-42-reader/`); corrections come as a commit after step 19 |
| `e2607b14` | `SWITCH-032`; B-106 to B-116 in `BREAKS.md` | `steps/19.md` | no |
| `{M}` | step 19, the banks on the merchants' side; B-117 to B-123 | `steps/19.md` | **no** |

What was checked at the head, and what not: `steps/19.md`, "Checks" and "Not verified".

**Errors go into `gym/card-year/BREAKS.md`** from step 19 on: one entry for each error found in a text or a model, in the form of proof-design §12.1. The next free number is **B-124**. The lane that joins the line with the build renumbers them.

'''+t[b:]
open(S,'w',encoding='utf-8').write(t)
t=open(S,encoding='utf-8').read()
a=t.index('**What to expect at 19.**'); b=t.index('**Before each step, read:**')
t=t[:a]+CONF+'\n\n'+t[b:]
a=t.index('### For step 19'); b=t.index('### For step 22'); t=t[:a]+t[b:]
open(S,'w',encoding='utf-8').write(t)
ed(S,('| 19 acquirers | `cc/acq-text` | `aabfb6c0` | version 9 | `out/acquirers/text/FOR-INSPECTOR.md` |\n',''),

 ('## 4. What is in this folder','**On the main PC (WSL2)**, where step 19 was made: `REPO=~/projects/nanocrick`, `LINE=~/projects/nanocrick-line`, `NOTES=~/projects/nanocrick-notes`, `WORK` a folder of your own under `~/projects/cy-scratch/`; the remote is `github`, so `export REMOTE=github` before `start.sh`. Python runs of models and checks go through `~/projects/light.sh CMD` (four at once; ask once for a whole list), never `slot.sh`; cargo and `card-year` through `~/projects/slot.sh` (ten minutes at most), or, for a run that counts, alone under `flock ~/projects/turnstile.lock flock ~/projects/machine.lock`. `REMOTE` in `tools/start.sh` is new with step 19. Give `LOCK` a file of your own.\n\n## 4. What is in this folder'),
 ('In this order. All four texts are final','In this order. All three texts are final'),
 ('`v18` is the best pattern for 19','`v19` is the best pattern for 22'),
 ('| `steps/work/18/` | the scripts that made step 18, as they ran. **The pattern for 19** |','| `steps/work/19/`, `18/` | the scripts that made these steps, as they ran. **19 is the pattern for 22**: `mk19.sh` makes the clone, `pool.sh` with `g1.txt` to `g5.txt` runs the checks |'),
 ('Write `steps/checks/old_lines_v19.py` from `old_lines_v18.py`','Write `steps/checks/old_lines_v22.py` from `old_lines_v19.py`'),
 ('| `steps/checks/old_lines_v18.py <absolute clone>` | 600 | old lines against version 18 |','| `steps/checks/old_lines_v18.py <absolute clone>`, `old_lines_v19.py` | 600 | old lines against versions 18 and 19 |\n| `joined/joined_acquirers.py 800`, `below 200` | see `19.md` | wrong banks, take-backs, disputes, silent issuers together; the positions judged from the records; 18 against 19 where every bank is right |\n| `acquirers/acquirers_check.py` `examples`, `compare`, `beside`, `misreadings`, `raised`, `dropped`, `planted`, `clauses`, `vectors`; `acquirers_world.py`, `judged`; `acquirers_prose.py` | see `19.md` | version 19 alone |'),
 ('### For step 22\n','### For step 22\n\n- From 19 on a correction that moves an amount between accounts or cardholders moves positions of banks too; a cut statement moves none (`ACQUIRER-039`).\n- Examples and streams of every later version name a bank in record bytes 100 and 101. In `versions-together-examples.md` the row says "bank 2" only where it is not the merchant\'s.\n',),
 ('### For step 23\n','### For step 23\n\n- **Dispute credits, and what stays after a take-back, move no position** (`19.md`, rows 1 and 2, and "For the owner"). Chargebacks are what moves them.\n- PARTY is the last kind of slot, from `PARTIES` on. A CHARGEBACK slot goes before it or behind it; `ACQUIRER-008` and `-014` say "last".\n'),
 ('16. **All checks at exit 0','17. **Two lists look alike.** A list of record kinds has no 18 and 19; a list of versions has (B-117).\n18. **Known bytes and "first address that does not exist"** change with each kind of slot: `card-numbers-examples.md` N18 (`domain_id` 227) and N22.\n\n16. **All checks at exit 0'))
ed(J+'ID-PLAN.md',('| 19 | `acq-text` (being written) | `aabfb6c0` |',f'| 19 | `acq-text` | `aabfb6c0`, landed as `{M}` |'),('1430–1479 → **2311–2360** (to 2390)','1430–1479 → **2311–2360**, 2361 new (to 2390)'),('| 19 | `acq-text` | `RULES-ACQUIRER` | 1–60 | 1–60 |','| 19 | `acq-text` | `RULES-ACQUIRER` | 1–60 | 1–60 without 15 and 22, and 61–63 new (to 100) |'))
t=open(N+'ALLOCATION.md',encoding='utf-8').read().split('\n')
i=next(k for k,l in enumerate(t) if l.startswith('| REFUND `36..40` | `stays`'))
t[i+1:i+1]=['| REFUND `2` | `wrong_bank` (`u8`) | 19 | 1 when the refund came through another bank than that of its merchant (`ACQUIRER-028`) |',
 '| APPROVAL `40..42` | `acquirer` (`u16`) | 19 | the bank that is owed, set at the first posting by settlement (`ACQUIRER-030`, `-031`). `42` stays free: no mark for a charge of another merchant |',
 '| PARTY `0..28` | `position`, `day_net`, `last_net` (`i64`), `last_day` (`u32`) | 19 | `I + Q + 1` slots, the last ones of the table |',
 '| record `100..102` | `acquirer` (`u16`) | 19 | on the kinds 2, 3, 4, 8 and 11 |']
open(N+'ALLOCATION.md','w',encoding='utf-8').write('\n'.join(t))
ed(N+'ALLOCATION.md',('Still free and held: REFUND `2..4` (byte 2, bit 0 is the wrong-bank mark of version 19) and `40..48`','Still free and held: REFUND `3` and `40..48`'))
print('bad',bad)

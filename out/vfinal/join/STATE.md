# The joined line: where it stands, and how to go on

For an agent that starts cold on another machine. Written on 1 January 2027 on the laptop, by the joining agent.

The task: eighteen design texts for the card year were written side by side, each on an older version. They are being brought onto one line, branch `cc/line`, one version at a time, so that one set of documents and one pair of models says everything. Nothing here is Rust code; no step has changed `crates/`, `conformance/`, `gym/card-year/src`, `tests` or `oracle`.

Short ids stand for `NC-GYM-CARD-…` (`PAY-213` is `NC-GYM-CARD-RULES-PAY-213`). `$J` is this folder, `$LINE` the worktree on `cc/line`, `$WORK` a folder for clones and outputs (see "Paths").

## 1. What is on the line

Head of `cc/line`: **`5cd61a91`**. On it: versions 1 to 21, the year change, and the corrections of calls 43 and 44. **Next: step 22.**

| Commit | What | Page | Read by a fresh reader |
|---|---|---|---|
| up to `442f1bf1` | steps to 15, without 16, 18, 19 | `steps/7.md` … `15.md`, `17.md`, `20.md`, `21.md` | yes (`*-READER.md`); the answers are in `*-FIXES.md` |
| `fdccdfd1`, `19f04640`, `edda259c`, `215c190d` | step 16; corrections to 11, 14, 15; step 18; `PAY-219` | `steps/16.md`, `14-15-FIXES.md`, `18.md` | yes, `steps/16-18-READER.md`; corrected in `7d935085` |
| `6a00c67e`, `7d935085` | the exception for `IN_OFFER`; the corrections of call 42 (take-backs, a fee charged again) | `steps/18.md`, `steps/call-42/REPORT.md` | `steps/call-42-READER.md`: `6a00c67e` holds, `7d935085` holds with corrections. **They are not on the line yet** and come as a commit of their own |
| `e2607b14` | `SWITCH-032`; B-106 to B-116 in `BREAKS.md` | `steps/19.md` | no |
| `495191fe` | step 19, the banks on the merchants' side; B-117 to B-123 | `steps/19.md` | a reader was reading it on 1 January (`reader19`); his page was not there when call 43 ended |
| `76e6a964` | call 43: what the reader of call 42 found (take-backs played again, a claim from before a returned payment, lines that call 42 made false), eight examples (CD24 to CD30, PB21), B-124 to B-138 | `steps/call-43/REPORT.md` | **no** |
| `ed28d56a`, `c96d3c0a`, `11bcd1bf` | call 44, Part 2: what the reader of step 19 found (lines that did not know the banks, `WORLD-905` with both readings, BQ9, the merge compared with both parents), B-139 to B-146 | `steps/call-44/PART2.md` | **no** |
| `5cd61a91` | call 44, Part 1: `PAY-201` takes every payment that has come back; examples CD31, PB22 to PB26; B-135, B-138, B-147 to B-151 | `steps/call-44/REPORT.md` | **no** |

The Rust run at `5cd61a91`: 234, 74 (2 ignored) and, in `proof-evidence`, 114 (3 ignored) passed (`$LINE/target/line-call-44.txt`). What was checked at the head, and what not: `steps/call-44/REPORT.md`, sections 9 and 10; for step 19 itself `steps/19.md`, "Checks" and "Not verified". `versions-together-examples.md` has 121 examples (`joined_rows.py` asserts the count).

**Errors go into `gym/card-year/BREAKS.md`** from step 19 on: one entry for each error found in a text or a model, in the form of proof-design §12.1. The next free number is **B-152**. The lane that joins the line with the build renumbers them.

## 2. What is left

In this order. All three texts are final (`../FOR-FIX-ROUNDS.md`, last table); each head is on `origin`.

| Step | Branch | Head | Written on | Page of the author |
|---|---|---|---|---|
| 22 the statement | `cc/statement-text` | `eeabad44` | version 8 | `out/statement/text/FOR-INSPECTOR.md` |
| 23 chargebacks | `cc/cb-text` | `89e4048e` | version 11 | `out/chargebacks/text/FOR-INSPECTOR.md`, `NEED-OF-DISPUTES.md` |
| 24 account changes | `cc/changes-text` | `495d6b45` | version 7 | `out/account-changes/text/FOR-INSPECTOR.md` |
| The last join | | | | the questions between texts, section 7 below |

**Done ahead, 1 January.** `id-plan.json` and `ID-PLAN.md` hold the numbers of these four, made from the heads above. Three blocks were too small and are larger now. Each branch was renumbered and verified in a clone: no id twice, every citation as before. Not one of the renumbered branches (`join/…`) has to travel: `renumber.py` gives the same commit again from the same plan and head (`9c187223`, `d179143c`, `c6e74851`, `dc22963b`).

**What to expect at 22.** Merged on the head with step 19 for a count and thrown away: 11 files in conflict, 68 conflicts (`rules-design.md` 19, `interest-specs.md` 11, `world-design.md` 8, `rules-specs.md` 8, `proof-specs.md` 6, `engine-design.md` 4, `card-year-design.md` 4, `world-specs.md` 3, `proof-design.md` 3, `engine-specs.md` 1, `regulation-z-gaps.md` 1). `renumber.py` changes 1,116 places and leaves 13 to read. The text was written on version 8, so every line of 9 to 21 that bounds a line of 8 has to be read against it; 22 is the top version, and nothing landed stands on it.

**Before each step, read:** the row of the version in `MERGE-ORDER.md` ("The steps"); every paragraph that names it in `../FOR-FIX-ROUNDS.md` and `../CALLS-IN-MESSAGES.md`; `../ALLOCATION.md` for its bytes; and the questions in section 7 that wait for it.

## 3. Paths

Only these belong to the laptop.

| On the laptop | Variable | Where it is written down |
|---|---|---|
| `/home/julian/Projects/nanocrick-notes` | `NOTES` | `tools/paths.sh` |
| `/home/julian/Projects/nanocrick` | `REPO` | same |
| `/home/julian/Projects/nanocrick-line` | `LINE` | same |
| `/home/julian/Projects/machine.lock` | `LOCK` | same. Every lane on the machine must use the same file |
| `/tmp/claude-1000/s/932045526554/scratchpad/join` | `WORK` (default `~/join-work`) | same. **Everything under `steps/work/` has the old path in it** |

On WSL `REPO`, `LINE`, `WORK` and the lock belong on the Linux disk and not under `/mnt/c`. The worktree: `git -C $REPO fetch && git -C $REPO worktree add $LINE cc/line`. The scripts need Python's standard library only. They ran on 3.12.3; I tried no other version.

`renumber.py` refuses a repository with linked worktrees. Give it a clone. The laptop has the git identity (`user.name`, `user.email`) in the repository's own configuration, not globally; a new clone needs it set. `start.sh` was tried on a repository that holds `origin` branches only, as a fresh clone from GitHub does.

**On the main PC (WSL2)**, where step 19 was made: `REPO=~/projects/nanocrick`, `LINE=~/projects/nanocrick-line`, `NOTES=~/projects/nanocrick-notes`, `WORK` a folder of your own under `~/projects/cy-scratch/`; the remote is `github`, so `export REMOTE=github` before `start.sh`. Python runs of models and checks go through `~/projects/light.sh CMD` (four at once; ask once for a whole list), never `slot.sh`; cargo and `card-year` through `~/projects/slot.sh` (ten minutes at most), or, for a run that counts, alone under `flock ~/projects/turnstile.lock flock ~/projects/machine.lock`. `REMOTE` in `tools/start.sh` is new with step 19. Give `LOCK` a file of your own.

## 4. What is in this folder

| Path | What |
|---|---|
| `renumber.py`, `id-plan.json`, `ID-PLAN.md` | the numbers of each text on the line |
| `merge_help.py`, `joined_check.py` | sorts the conflicts of a merge; looks for what a merge leaves behind |
| `MERGE-ORDER.md`, `NAMESPACES.md` | the order, the kinds of conflict, where two texts can take one number |
| `tools/` | the scripts of a step that hold for every version: `paths.sh`, `start.sh`, `run.sh`, `rust.sh`, `lines_check.py`, `sections_check.py`, `annex.py`, `play.py` |
| `steps/checks/old_lines_vN.py` | the old lines against version N. `v19` is the best pattern for 22 |
| `steps/work/19/`, `18/` | the scripts that made these steps, as they ran. **19 is the pattern for 22**: `mk19.sh` makes the clone, `pool.sh` with `g1.txt` to `g5.txt` runs the checks |
| `steps/work/16/`, `fixes/`, `older/` | the same for 16, for the corrections, and for the earlier steps. A record; they fit their own commit only |
| `steps/work/results/` | the one-line results of the checks of 16, the corrections and 18, and the lists of wrong readings |
| `steps/N.md` | the page of each step |
| `steps/call-43/` | the report of call 43 with its hand sheets and scripts: fresh draws on one purchase (`dense43.py`), the invariants DV8, VR1, VR7 and VC10 as predicates (`lines43.py`), the check lists of section 6 in one file (`checks43.sh`; on a busy main PC the whole list took about 100 minutes in two light slots) |
| `steps/call-44/` | the report of call 44 (`REPORT.md`) and of its Part 2 (`PART2.md`, scripts in `part2/`), the hand sheets (`HAND.md`, `part2/HAND2.md`), the draw with several returns in separate steps and the readings of `PAY-201` beside each other (`ret44.py`), the built cases (`wrong44.py`), the cures of B-138 on copies (`cure44.py`), the eight wrong runs read record by record (`WRONG8.md`, `wrong8_*.py`) |

The joined models and their scripts are not here; they are committed: `$LINE/gym/card-year/third-model/joined/`.

## 5. A step, in the order I do it

Step 18 took about three hours, with its checks and a part of the corrections to 11, 14 and 15 beside it.

**1. Start.**

```
cd $J/tools && . ./paths.sh
python3 $J/renumber.py plan --repo <a clone> --only acq-text     # only if the branch has moved since 1 January
bash start.sh c19 acq-text                                       # clone, renumber, verify, merge; the conflicts stay (10 s)
python3 $J/merge_help.py $WORK/c19 --report $WORK/19.merge.md    # counts only; --write settles the easy ones
```

`$WORK/acq-text.renumber.md` ends with places "to read by hand", mostly counts of kinds.

**2. Read the text whole**, its design before its lines, and write down for each version above the one it was written on what the two do to each other. The author's page has a list "shared files"; the inspector's page has one "what collides".

**3. Write the merge as scripts, not by hand in the clone.** One script for each area, each taking the clone as its argument and stopping when a text it wants to replace is not there exactly once. `steps/work/18/mk18.sh` makes the clone and runs them in this order:

| Script | What it does |
|---|---|
| `res.py` | settles the conflicts: the line's side everywhere, then what the new version adds |
| `rules.py`, `design.py` | the rules files: bounds of old lines, counterparts for the new version, the text's own lines on their new base |
| `model.py` | `joined_a.py` and `joined_b.py` learn the version |
| `docs.py`, `lists18.py` | world, engine and proof documents; the new number in every list of versions |
| `joined.py`, `lane.py` | the scripts of `joined/`; the folder of the text itself |
| `flags.py`, `together.py` | values on the example pages that the joined models change; new examples in `versions-together-examples.md` |
| `facts.py` | counts that only the scripts of other folders check |

When something is wrong, correct the script and make the clone again (one minute). A clone that checks are running on is never touched; make a second one.

**4. Each old line that the version makes false** gets a bound ("is 9 to 18, 20 or 21") and a counterpart. Two checks look for them. Write `steps/checks/old_lines_v22.py` from `old_lines_v19.py`: it evaluates old lines on the tables of the version's examples, and plants a wrong table for each predicate to show that the predicate can fail.

**5. Examples where versions meet** go into `versions-together-examples.md` with a prefix of their own (OA for 18), worked from the lines before the models run. `joined_rows.py` counts the examples: change the number there.

**6. A wrong reading for each rule that is new or changed** goes into `joined_misread.py`, for model A and for B. Each must be noticed by an example; if none does, write the example.

**7. Checks**, the quick ones first (section 6). Read the lists they print, not only the exit codes.

**8. Commit** the merge in the clone, with both lines of the session's trailer, then bring it over:

```
git -C $LINE fetch -q $WORK/c19 cc/line && git -C $LINE merge -q --ff-only FETCH_HEAD
```

**9. Rust**, once, at the end: `bash rust.sh 19`. It builds first and then waits for the machine's lock.

**10. The page.** `steps/work/18/18-head.md` is the written part, `page18.py` puts the results in, and the annexes come from `python3 annex.py $WORK/c19 19 <head before> join/acq-text <merge> > 19-annex.md`. Sections: what the texts do not decide, what the reader should look at first, settled as asked, old lines, examples, numbers, checks, not verified, clock, annexes. In `ID-PLAN.md` the row then says "landed as"; in `ALLOCATION.md` the bytes.

**Where the texts do not decide, the line gets the reading that follows from the words, and the page a question with the smallest case and both values.** It is never ruled in the step. Stop after a step; a fresh reader reads each one or two.

## 6. The checks

`run.sh` runs a list of them, two Python processes at a time, and writes one line for each:

```
CLONE=c19 OUT=19 bash run.sh 1 "examples joined/joined_check.py examples" "cases joined/joined_check.py cases"
```

Names are free. Paths start at `gym/card-year/third-model/`. Seconds are from the laptop, on a busy machine.

| Check | s | What it shows |
|---|---|---|
| `$J/joined_check.py <absolute clone> --landed 1,2,…,18,19,20,21 --read` | 6 | numbers twice, conflict marks, lists of versions with a hole. Wants "errors: none" |
| `BASE=<head before> CLONE=c19 python3 tools/lines_check.py`, `sections_check.py` | 4, 1 | lines lost, twice, without one `shall`; sections that do not exist |
| `joined/joined_check.py cases`, `joined/joined_hand.py` | 9–19, 8 | cases worked by hand |
| `joined/joined_rows.py` (`raised`) | 70–190 (430) | the examples of `versions-together-examples.md` |
| `joined/joined_check.py examples [PAGE]` | 264–481 | every example of every page, both models |
| `joined/joined_check.py compare` | 40–80 | both models on the streams of every folder |
| `joined/joined_check.py later` | 660–1180 | the older pages at every later version |
| `joined/joined_payouts.py 200 0 R`, R = 14, 15, 17, 20, 21 | 30–110 each | payouts, disputes, returns; invariants of money |
| `joined/joined_payouts.py without 1000 0 15` | 133 | returned payments against the same run without them. **Run 1,000, not 200** |
| `joined/joined_rate.py runs 200 0 R`, R = 16, 21; `lane` | 85, 16 | offers |
| `joined/joined_openings.py 200`, `below 200` | 35–64, 49 | late openings |
| `joined/joined_least.py`, `joined/joined_check.py raised`, `beside` | 167, 18, 26 | wrong readings without an example; values raised; refunds beside disputes |
| `joined/joined_kills.py lives 6`, `joined/joined_world.py` | 75, 1218 | kills; worlds with silent issuers |
| `joined/joined_vectors.py check` (`write FOLDER`, `against REV`) | 105–310 | the vector files, made again and compared |
| `joined/joined_misread.py A [FIRST LAST]`, `B` | 4,800; 640 | wrong readings. At a step, only the new ones of A (20–60 each) and all of B |
| `steps/checks/old_lines_v18.py <absolute clone>`, `old_lines_v19.py` | 600 | old lines against versions 18 and 19 |
| `joined/joined_acquirers.py 800`, `below 200` | see `19.md` | wrong banks, take-backs, disputes, silent issuers together; the positions judged from the records; 18 against 19 where every bank is right |
| `acquirers/acquirers_check.py` `examples`, `compare`, `beside`, `misreadings`, `raised`, `dropped`, `planted`, `clauses`, `vectors`; `acquirers_world.py`, `judged`; `acquirers_prose.py` | see `19.md` | version 19 alone |
| The folder's own: `openings/openings_check.py examples`, `planted`, `compare 200`; `openings_world.py attacks`; `openings_prose.py` | 27, 1, 209, 156, 3 | the version alone |
| `*_prose.py` of every folder | 0–7 | numbers in the prose, each raised by one |
| `*_docs.py lines` and `facts` of `tokens`, `entry-limits`, `card-numbers`, `stand-in-complete`, `stand-in`, `front-of-path`, `year-change`; `approval-kinds/kinds_lines.py` | lines 1, kinds 30; facts 9–47 | lists and counts of the **whole** line. They fail at nearly every step: the document is wrong, or the script's number is old. **Run all of them;** two that I left out had an error of step 16 |

**Known and not an error:** `payments/pay_check.py misreadings` ends with 1 (53 of 60 noticed); `pay_prose.py` names five numbers that nothing notices. `acquirers/acquirers_check.py dropped` ends with 1 (two rows of RQ37). `joined_misread.py A` has 157 plants and `B` 38 since call 44; call 44 ran plants 152 to 156 of A and all of B (`steps/call-44/` has `checks44.sh` in the scratch folder named in its `STATE.md`). Three of A (version 16: `OFFER-122`, `OFFER-124`, *Words*) were noticed by nothing when they were last run, as `16.md` says.

## 7. Open questions, by page and item

None of these is ruled, unless the row says so. "Owner" means that Julian has not seen it.

### For step 22

- From 19 on a correction that moves an amount between accounts or cardholders moves positions of banks too; a cut statement moves none (`ACQUIRER-039`).
- Examples and streams of every later version name a bank in record bytes 100 and 101. In `versions-together-examples.md` the row says "bank 2" only where it is not the merchant's.

- `steps/11.md`, "Open, for step 22", 1 to 4: a moved payment (`DISP-145`, case J1: right 50,000; −50,000 or 54,942 as worded); a late payment on a corrected statement; `late_sum` against `DISP-079`, one has to go; the order between disputes and "places".
- `steps/15.md` item 3: a corrected payment that comes back; HISTORY too short for a payment moved three days or more.

### For step 23

- **Dispute credits, and what stays after a take-back, move no position** (`19.md`, rows 1 and 2, and "For the owner"). Chargebacks are what moves them.
- PARTY is the last kind of slot, from `PARTIES` on. A CHARGEBACK slot goes before it or behind it; `ACQUIRER-008` and `-014` say "last".

- **Charges that no hold covers** (`steps/14.md` item 1, call 38): 5,000,000 owed on a limit of 100,000. Nothing is designed until the owner has seen it.
- `CHARGEBACK-129` needs a form of `DISP-066` and `-130` at 23. Its readers of the old DISPUTE slot are listed in `NEED-OF-DISPUTES.md`. **DISPUTE `36..40`, which the text calls not granted, was given to disputes** (`refunded`, call 39).
- `REFUND.debit`, bytes 28 to 31, is written from version 11 on; the text has it from 23.
- Byte 32 and up of REFUND: `32..36` `raised`, `36..40` `stays` are taken since `19f04640`.

### For step 24

- The payout after a cut of the limit (calls 34, 35): only holds from before the cut count. Carried by the text. The decision page should give the figure for extensions of version 13. Two words in `CHANGE-070` are swapped.

### For the last join

- **A returned payment beside an offer has no place** (`steps/16.md` item 1). The twelve bytes it counted on are taken; in the PAYMENT slot byte 1 alone is free.
- A dispute beside an offer (`16.md` item 2). Both models stop there with `Undecided`.
- `16.md` items 3 to 6: accrued interest on goods that went back; which amount of an estimate meets the least amount; where a surplus goes when a refund is taken back; a refund above its purchase. Also carried there: 6,266 or 0 of deferred interest on a late purchase.
- `18.md` items 1 to 3: an offer (OA5) and a dispute (OA6) on an account that opens on its own cycle day; what the generator does with a draw from before the opening (`WORLD-1512`, my line).
- `14-15-FIXES.md` item 2: two refunds that only together return what was disputed, the earlier taken back. Against the cardholder. Left to the next reader (call 41). Also `credit-balance-design.md` §17 item 11.
- `payments-design.md` §8.6: a claim of a late step, when the return changes the test. Named, no case known.
- `13.md` item 2 (`11-13-FIXES.md`, 13-2): a block whose extension joins outside it is marked as broken with no report lost. Needs a place for the amount.
- `7.md`, "Errors found and left": proof §13.1, §13.2 count streams wrongly; version 7 lacks counterparts of `WORLD-368`, `-430`, `-506`, `-431`, `-504`. I have not looked whether a later step closed them.
- `12-21-FIXES.md`, "What the two project-level pages should say": `docs/high-level-design.md` and `hld-gym.md` are not touched by any step.
- `WORLD-1805` (`21.md` item 5): how the kinds of 7, 8, 9, 11, 13, 17 and 20 read on a numbered leg. Mine; the author of version 21 should confirm it, and no model has played each kind once.
- `PROOF-2439` asks for the eleven cases W01 to W11 in the oracle suite. Their streams are not worked.

### For the owner

- `payments-design.md` §19 item 5 (call 41): whether `DISP-092` reads the days from 15 on. 4 of 104 drawn endings change, by up to 117,110 cent-days, against the cardholder. Since call 43 the item has the other direction too (B-136): 171 and 45 cents for the account with the return.
- **Open from call 44** (`steps/call-44/REPORT.md`, sections 0 and 7): the condition of `PAY-201` as ruled in item 44 is wrong where a payment came and went before the claim, 482 cents against the cardholder and 438 against the issuer (B-147, PB24, PB25, `payments-design.md` §19 item 7, with a cure); a closed day below 0 where a return forms a cycle anew (B-148, B-150, B-151, §19 item 8); a claim that stays set aside when the late payment that gave grace back comes back, 1,734 cents, two readings of `PAY-201` (B-149, §19 item 9); three drawn runs with a late fee that are wrong and not explained; `WORLD-905` (B-144); the plants N2, N8 and the reader's 8, 15, 17 have no example.
- **Open from call 43** (`steps/call-43/REPORT.md`, sections 5 and 9): two payments that come back in two steps are corrected (B-135, PB22); a refund that costs a dispute more than its own amount, 50,000 against the cardholder (B-138, `credit-balance-design.md` §17 item 13); the named limits CD20, CD26, CD27 (item 11) and CD28 (item 7), B-124, B-126, B-131.
- The day of the first statement (`18.md`, "Carried"), with its three costs.
- A late yes from the issuer uses no points (`20.md` item 2): up to 25,499.90 dollars for a thief.
- HR-D15, the step takes a surplus back by itself (`11.md`).
- The rulings of calls 39 to 41 were made by the coordinator. The owner has not seen them.

The remaining items of `11.md`, `13.md`, `14.md`, `17.md`, `20.md` and `21.md` are kept as joined; prices stand beside them.

## 8. Traps I fell into

1. **A script that puts a version into lists also finds amounts.** `17, 20,000` was read as versions 17 and 20, and spoilt seven rows of two pages. Read the whole diff of such a script.
2. **Renumbered draws give another world.** The draw number 16 became 39, and 102 accounts open late, not 91. Counts and floors have to be taken again.
3. **200 streams were not enough.** An error of mine in `PAY-201` showed first at run 544.
4. **A lower version that adds bytes changes the vectors of those above.** After 18 I had to write `entry-limits` and `card-numbers` again. For 19 expect the same two.
5. **Rows that name "a version that does not exist"** (`X4`, `S119`) become false when it lands. They say 25 now.
6. **Short patterns in scripts:** three digits for ids, one digit for versions, `1|2|5` for days. They see nothing and report success.
7. **`slot_count` and every address** behind the first new kind of slot change with 19. Examples with worked slot numbers change too.
8. **A lane's own model does not know the versions below it on the line** and stops with `Refused: R`. Its folder script has to say which version it stands for.
9. **A new block of numbers** is made larger in `id-plan.json`; `ID-PLAN.md` is only its picture.
10. **Evidence on wrong readings counts only when the page it was compared with is right.** One wrong row made every plant look noticed.
11. **Two queues started at the same moment both start**, and the same queue started twice runs twice. Start the second some seconds later, and look first.
12. **A run across a suspend does not count:** `journalctl -k | grep 'PM: suspend'`.
13. **No `.pyc` in a commit.** `paths.sh` sets `PYTHONDONTWRITEBYTECODE`.
14. **A clause on the wrong counterpart.** A text adds an exception to an old line; on the line that old line has ended, and its counterpart needs the exception (`PROOF-186`, `-1507`, `-2222`). For each `[x]` line that a text changes, look at which version it ends and where the clause has to go.
15. **Both joined models are by one author, me.** Their agreement guards against slips, not against a misreading. Only hand cases and a fresh reader do.

17. **Two lists look alike.** A list of record kinds has no 18 and 19; a list of versions has (B-117).
18. **Known bytes and "first address that does not exist"** change with each kind of slot: `card-numbers-examples.md` N18 (`domain_id` 227) and N22.

16. **All checks at exit 0 and the lines still wrong.** The three errors the reader found passed every script: `joined_payouts.py without` sets runs with another late fee aside, both models had the same mistake, and 1,000 runs were too few again (the reader names run 2924).

## 9. Better on a second machine

- `joined_misread.py A` whole (80 minutes) at the head; I ran only the new ones after step 16's.
- The joined worlds and the floors of every set on the Rust generator. None has been run there; all floors are counted in Python.
- The Rust document tests at the head (section 1): three minutes, `bash rust.sh head`.

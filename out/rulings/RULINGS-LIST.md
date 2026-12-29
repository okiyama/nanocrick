# What is waiting on your ruling

**Ruled, 28 December 2026.** Julian accepted every recommendation below ("Go ahead with your recommendations, and keep working"), and lifted the no-push rule ("And push ... Follow standard development practices"). The bold answer in each item is the ruling.

28 December 2026. "The line" is `claude/card-year-next` (`edda667f`: the `f37b083` you named, plus the cargo repair of the mutants suite and four new entries in `BREAKS.md`). Items 1 to 5 were written by reading at `f37b083` and nothing was built or run for them; the two commits since change nothing they rest on. Item 6 is what this session's four steps left for you. The end says what nobody verified.

| Item | Question | My answer |
|---|---|---|
| 1 | Take the B-072 repair? | Yes, with conditions |
| 2.0 | Finish rules version 3 first? | Yes |
| 2.1 to 2.5 | The five provisional rules texts | Four accepted with changes; disputes sent back |
| 2.6 | Build order | Expiry, request limit, stand-in, reversal and parts, interest, disputes |
| 3.1 | The seven Regulation Z gaps | Repair one, name the fee and the place, state the rest |
| 3.2 | Merge `claude/rules-cite-fixes`? | No; port its two commits |
| 4.1 to 4.3 | The three decision drafts | Front of path and wire edge now; tokens later |
| 5 | Number collisions | One version per area, numbered as each lands |
| 6.1 | Fast-forward `cc/card-year`? | Yes, to the head of `cc/readme-truth` |
| 6.2 | Land fix-export? | Yes, as its own small lane on the line |
| 6.3 | Merge `cc/lid-workflow` into `main`? | Yes |
| 6.4 | Two sentences for `AGENTS.md` | Take both |
| 6.5 | Choices I made that you can reverse | Keep all six |
| 6.6 | What the reference machine still owes | Measurements, then the long tier overnight |
| 6.7 | Two texts step 4 left stale | Fix both inside the fix-export lane |

## What decides the order of everything

- **Rules version 3, the late fee, is not built.** The line accepts versions 1 and 2. Version 3 is design and requirement lines on `cc/m-a6` (`cea9fd6`), with an unfinished oracle (`claude/a6-oracle` `237f4ec`) and one untested pipeline commit (`cc/m-a6-pipe` `075b00b`).
- **All five rules texts stand on it.** Each is "version 3 and ...", and each branch carries `cea9fd6`.
- **Three of the seven Regulation Z questions (3, 5, 6) matter only if it lands.** The gaps document writes of version 3 as if it ran, including the 3,000 fee in its question 1 example.
- **`claude/rules-cite-fixes` cannot merge as it stands.** It sits on `cc/m-a6` and would bring all of version 3's unbuilt text. Porting its own two commits is the alternative (item 3.2).
- **The B-072 repair depends on none of the other items.** It is engine work for `main`; its one tie to the card year is that a suite on the line goes red when it arrives.
- **No recommended answer here needs an engine change beyond item 1, or moves a pinned digest of versions 1 or 2.** A changed outcome takes a new rules version.
- **Numbers (item 5) block building, not ruling.**

---

## 1. Take the B-072 repair into `main`?

`claude/prop-first-commit` `c2087f2`

**The case.** A commit overwrites the older of the two savepoint images, which is safe only while the newer one is on the disk. After a kill or a failed sync the newest image may exist only in the kernel's memory, so the first commit of the next run cuts the only durable one; a power loss then leaves none and the next start refuses with `NC-E-SAVEPOINT-INVALID`. The repair writes an image of unknown content to `B.x.tmp`, syncs it, renames it over the target and syncs the directory. It is small, removes a code path and changes no format. It was reproduced broken on the old engine and whole on the proposal. Weak: the branch has never passed the gate for `main`, its last corrections are uninspected, its CHANGELOG promises more than its design, and by the card year's stricter model it repairs only two of three B-072 cases. Everything about real power loss is reasoned or modelled.

**Recommendation.** Take with these conditions: you rule (a) on 1.2, the whole gate passes here (including the packaging dry run and one complete `proof-sim`), a short fresh inspection reads the three test-only commits, the merge commit and CHANGELOG say what is below, and the card-year follow-up is done before the merge into the line is called green.

### The two things you would be accepting

**1.1 A restart needs room for three images. Accept?** **Yes.** With room for only two, every restart fails its first commit with `NC-E-IO` (no space left) until there is room; both images are untouched and nothing is lost, but the run cannot go on, where before the repair it could.
- A run that never restarts needs two, so the shortage first shows during recovery from a crash. An image is about 64 bytes per slot (64 MiB at 1M slots): negligible for the card year, real for large tables on tight volumes or quotas.
- The failed attempt leaves a partial `.tmp` until the next run deletes it, and sinks on that disk have no room meanwhile. A migrating restore needs the room for two commits. The error does not mention a third image.
- If this is unacceptable, option D of the decision needs one page and no third image, but writes to the newest image. It is not built.

**1.2 A later directory sync is relied on to cover a failed one. Accept (a), or close it (b)?** **(a).** On ext4 a journal that cannot be written is aborted and later syncs fail, and (b) can be added later with no format change.
- It is held to be sound on journalled ext4, XFS, btrfs and F2FS, and not guaranteed on ext2, ext4 without a journal, FAT, exFAT, FUSE, 9p or network file systems. That is kernel knowledge, unmeasured, and no test can see it because the test storage implements it. The design says only "journaling file system"; the CHANGELOG says power loss "leaves a savepoint" with no condition.
- Under WSL2, `/mnt/c` is 9p: a savepoint there has no power-loss guarantee before or after. `kill -9` safety is unaffected.
- **The two branches assume opposite things.** The proposal says the later sync writes the lost names (`state-design.md` §5.1, pinned by `a_later_directory_sync_covers_a_failed_one`). The line's loss model forgets them for good (`proof/errors/files.rs`, pinned by its own test; `proof-design.md` §16, request 4). Under the line's rule the third case stands: the second commit lands in a file with no durable name and the third overwrites the only named image. A small protocol model agrees: 4 cuts that leave no image, all after a failed directory sync, against 20 to 22 on `main`.
- **Found after the ruling, 29 December (inspection of `cc/b072-followup`, `out/b072-followup/INSPECT.md`):** under the line's stricter model the remaining loss is larger than this item said. It is not one window in the third commit: the file never gets a durable name in that run, so every second commit from the third on overwrites the only named image. Seen at the third and fifth commits of a six-commit run (calls 73, 74, 109, 110); beyond that it is reasoning. Under the engine's own assumption nothing is lost, as before. The ruling (a) was given on the smaller description, so it is put to Julian again.
- **Further, 29 December (closure check, `out/b072-followup/INSPECT-2.md`):** the danger can outlive the run. When a run ends with the nameless image as the newest, the next run, with no new failure, loses both images in its own third commit (seen with a probe: calls 72 and 73). So under the stricter model one failed directory sync leaves a danger that returns until the nameless file is itself replaced. Option (b) is what would end it at the next restart. The author's own probe then carried the loss through four restarted runs into a fifth; after a run that ends on an odd number of commits it is gone. It ends when a commit replaces the nameless file and syncs the directory, and no number of restarts ends it by itself. Also seen: a kill inside a losing commit leaves neither image whole on the device until the next run's first commit completes. The decision document on `main` (`743265c3`) and B-072 on the line say all of this.
- **(a)** means: keep the card year's stricter model and its third case, describe that case as the accepted limit, do not mark B-072 plainly fixed, and have the README or HLD say which file systems the power-loss claim covers. Do not loosen the model to get green; B-095 rests on the same rule.
- **(b)** means: treat the restored image as unknown too, so two commits after a restart go through a temporary file. No more peak disk space than the proposal, one more whole-image write per restart, and new requirement lines, simulator and kill predictor. The model supports it; the engine has not been tried.

### What else you would be accepting, or need first

- **The inspection's first line is "DO NOT MERGE".** Two `proof-sim` tests still described the old commit. It says it would merge once they were corrected and `proof-sim` ran to its end. Both are corrected (`fbdc04a`, `b2429ab`, `c2087f2`), no inspection has read the corrections, and no complete run exists at the head (the pieces cover all but three tests).
- **Gate.** `cargo publish --workspace --dry-run` has never been run, although public items change. `cargo test --workspace` never ran as one command; eleven `nc-gym-card` targets and the oracle never ran; no long simulation run is recorded; the ants window tests and the wasm build were unavailable where it was checked.
- **1.3 A public API goes. Accept?** **Yes**, the crate is unreleased. `CommitStats::truncated` is removed and `created` now includes replacing a file. `AGENTS.md` wants the commit message to say what a consumer must change, and the commit that does it (`27c2523`) is titled "WIP ... not tested", so the merge commit must carry it.
- **Two downstream repositories**, `murmuration` and `quantum-bio`, are pinned, so nothing reaches them until they move. The decision says neither reads the field; neither is on this laptop, so that is unchecked. They inherit the disk-space need. No ABI change.
- **The image is a new file after each restart:** mode and owner reset, a symbolic link at `B.a`/`B.b` becomes a plain file, a hard link keeps the old image, and (by reasoning only) a bind-mounted single image file would fail at the rename. The CHANGELOG does not say this.
- An own `Storage` must let `rename` replace a file. Only the first commit after a restart, a migration or a failed commit changes speed; not measured.
- Still open after it: the names of the egress and DLQ files after a power cut. The HLD's crash-safety text still says commits are written in place.
- A passenger: `96926b4`, your 24 December wording of `NC-CORE-RT-083`, documents only, not yet on `main`.

### What goes red on the card-year line when `main` is merged into it

- One text conflict, in `proof-design.md` (both sides add rows to one table; keep both).
- **`attack errors` fails by design**, because it passes only while B-072 exists: by prediction, cases one and two report "does not show B-072" and case three reports a failure "not as that entry of BREAKS.md has it". To change: `tests/proof-errors.rs:103`, `:114`; `tests/proof-errors/unsynced.rs:55`; `NC-GYM-CARD-PROOF-954`, `1111`, `1118`, `1119`; the table in `proof-design.md` §6.6; the B-072 entry.

**If you say no:** the loss is the savepoint, not correctness (the next start refuses cleanly), and it needs a kill or failed sync in the last milliseconds of a commit followed by a power loss during the next run's first commit (an estimate: rare). Still owed then: documentation that a host must make both images durable before restarting, which `nc-rust` does not do.

---

## 2. The five provisional rules texts

None changes `crates/`, `conformance/`, Rust under `gym/` or `BREAKS.md`, and by their designs none needs an engine change. Each went through an inspection, two models and 240 vectors. Two cautions apply to all. The model agreement is weaker than it sounds: findings were folded into the texts by someone who had both models in hand, and for interest, disputes and the mid-year rule model code changed too. Apart from the mid-year rule (inspected twice, changed again after), no corrected text has been freshly inspected, so every "accept" assumes one inspection of the renumbered text before code.

### 2.0 Finish rules version 3 before any of the five?

`cc/m-a6` `cea9fd6`, with `claude/a6-oracle` `237f4ec` and `cc/m-a6-pipe` `075b00b`

**The case.** The late fee is written and inspected as text; the oracle is unfinished and the pipeline is one untested snapshot. Merging `cc/m-a6` into the line conflicts in six documents (design and specs of the engine, proof and world leaves). Going without it means rewriting all five texts.

**Recommendation.** Do it as step 0, with Regulation Z answers 3 and (if you fold it) 1 inside it.

### 2.1 Accept approval life (expiry; then reversal and clearing in parts)?

`claude/sk-approval-life` `2d4b60e`

**The case.** Today a purchase that is never submitted holds the cardholder's credit for the rest of the run. Expiry ends that with one parameter, one state and one flag bit, and is the first card-year work that falls due because time passed, so a handler that forgets something across a restart shows. Reversal and parts add a record kind, APPROVAL `24..32`, a state and three `legs` bits. Weak: the "no renewal" rule rests on Mastercard rules 2.8 to 2.10, never read as text (the public link answered 403), and that a part leaves the term alone is an inference; six planted misreadings pass every invariant; the 13 new examples' expected values came from a model and were read through, not worked by hand.

**Recommendation.** Take expiry as written apart from version bounds; take reversal and parts with these conditions: you open Mastercard 2.8 to 2.10.1.1 in a browser first, it gets a new version, record kind and `legs` bits, and the 13 examples are worked by hand.

- L1. May a run never forget an approval? **Yes.** Reusing slots needs a generation byte, running totals and a rewrite of four sections.
- L2. Expiry alone first, reversal and parts later? **Yes.** Expiry claims nothing another area wants; the two versions need not be adjacent.
- L3. Seven days for every merchant? **Yes.** It is a run parameter; 30 days for estimates (which the manual is reported to give) needs a mark on the record and a second parameter.
- L4. Is a clearing after expiry posted in full, even over the limit? **Yes**, flagged `AFTER_END`. The goods are sold; not posting loses the money from the books.
- L5. Do merchant refunds get their own entry in the landing order, before disputes? **Yes.** No area has them today.
- L6. No timer library in the engine first? **Yes.** The rules say when an approval expires, not how a program finds it.
- L7. Does a part or partial reversal leave the term as it is (against the draft)? **Yes, once you have read the source.** It matters only in the second version, and switching later needs no new byte.
- L8. Does one step that posts several parts count as one purchase? **Yes.** One approval is one purchase, however it clears.
- L9. At most 32 parts and 2,047 approvals per account? **Yes.** `32 x 2,047` is the largest purchase count that fits 16 bits; the set `year` has `N = 2,048` and the second version would refuse it (use 1,024).

### 2.2 Accept the mid-year rule (a request limit added to a running year)?

`claude/sk-mid-year-rule` `5835ebf`

**The case.** "A savepoint survives a changed pipeline" is one of nanocrick's three public ideas and the proof leaf lists it (R4) as not attacked; this is the only area that attacks it with a rule that changes money. The rule is tiny (AUTH `40..46`, one record kind, one code); half of its 101 lines specify the comparison. Weak: it cannot observe which version ran, because before the first limit the two versions write the same bytes and the header holds no version, so that is attested by the life's own record, and two forgeries it names still pass; the comparison judge, its lines and its stream have one author and nothing has run on nanocrick; the harness needs work to start every life from one executable with fixed arguments; the chain has four operators and eight partitions from this version on, a lasting cost in the test matrix.

**Recommendation.** Take with these conditions: new ids in a facet of its own, "version 3" as the old version becomes "the version before", R4 is worded as "attested" wherever claimed, a test on the assembled chain shows a life of the old version has three operators, a hold open at the change that expires after it becomes a floor, and the successor manifest stays the named next step.

- M1. Limit requests, not money? **Yes.** A money limit needs four bytes each for limit and sum and leaves none to stop a repeated leg counting twice.
- M2. Begin by a record per account, not on a date? **Yes.** It leaves every byte comparable before the first record.
- M3. One manifest for the year? **Yes.** Two manifests force an eight-byte mask in the comparison; the cost is that the first half knows a rule is coming.
- M4. May the new rule touch edge, issuer and settlement by a few lines? **Yes.** Otherwise a refused request leaves no log entry and can end with no response.
- M5. Need the area not wait for its place in the landing order? **Yes.** It depends on no other area.
- M6. May a leg repeated from before the limit use it up? **Yes.** Preventing it needs a starting number on the record.
- M7. May a program refuse a harmless change after any record of kind 6? **Yes.** Judging acceptance first needs the new version's checks before the program starts.
- M8. Must a pass have every floor, every kill kind and all five runs that must differ? **Yes.** Anything less and what is missing is no longer noticed.
- M9. Must a year-long stream have a hold and a late fee at its July change? **Yes.** Otherwise the year's claim has to be narrowed.
- M10. Are the refusals switched off in all runs of a comparison? **Yes.** All runs then differ only in version and range, though not one is made quite as a user makes it.

### 2.3 Accept stand-in (the network answers for a late issuer)?

`claude/sk-stand-in` `73c6fcf`

**The case.** The only area in which two parties hold different books and a kill must bring both back. It needs no new slot kind or operator: seven AUTH bytes already in the network's mask, one bit, two codes, one record kind; a lost, repeated or late advice is an edit of the input file, so each can be attacked. Weak: the Mastercard and Visa rules were read only through a summarising tool (no value rests on them); in a well-formed stream every checkpoint follows the midnight reset, so only checkpoints inside a day test the counters; no model covers its seven manifest lines; nothing says what a generator draws; it rereads the most existing lines (26 of the rules specs and many in world and proof).

**Recommendation.** Take with these conditions: new numbers with "`R` is 4" read as "or higher" (97 places), a rule for a late request on an account with a request limit, and world lines for answer times, silences and advice mutations before the generator is written.

- S1. House values and a house advice, on a public shape read only as a summary? **Yes.** The values are run parameters and no value rests on the summary.
- S2. Is comparing an answer time with the timer enough of a race? **Yes.** An answer record needs a second log and two more kinds; the cost is that "both answered" is excluded by construction and never attacked.
- S3. May the network approve for an account with no credit, or not open? **Yes.** It cannot see the issuer's books, which is the point of the area.
- S4. Does a lost advice stay lost until the clearing? **Yes.** The clearing still posts in full and is flagged.
- S5. 2,000 ms, $200, $500 and five approvals as defaults? **Yes.** They are run parameters (Visa's reported timer is 10 s).
- S6. May a late request that a higher number overtook be declined though nobody answered it? **Yes.** Approving it needs a list of numbers and more bytes than AUTH has free there.
- S7. Do limits end with the settlement step, so a missing midnight TICK gives a UTC day up to two sets? **Yes.** Storing the day instead lets a false timestamp reset the limits.
- S8. Does the manifest count advices? **Yes.** It counts payments the same way.

### 2.4 Accept interest?

`claude/sk-interest` `2893348`

**The case.** Daily balances with new purchases, grace lost at the due day and regained with the next cycle, basis points with one truncating division, one balance. It has the strongest check of the five: the sum in cent-days must equal a sum of exact fractions, no tolerance, and every kill must preserve a sum that lives a whole cycle. Weak: with one rate, payment allocation (1026.53) is not exercised; only one invariant (V30) recomputes a sum, needs the ingress and judges cut statements only; one planted misreading (of `STMT-120`) is exposed by no example, and only three statements in the vectors regain grace; it takes STATEMENT `56..64`, the last free bytes; statement text needs new code. **It breaks under clearing in parts**, although its design says the rule needs no change: `SETTLE-093` and `094` take a step's postings from approvals whose `posted` changed from 0, so a second part is missed, and `INV-048` dates all of `posted` by the last part.

**Recommendation.** Take with these conditions: a facet of its own (33 ids are the mid-year rule's too), you settle the refund (3.1, question 2) first, an example exposes `STMT-120`, and if parts land first it uses the amount the step added to `posted`, with V30 taking posting days from the ingress.

- I1. Does an account that pays in full pay no interest? **Yes.** Without grace four invariants and the 1026.54 handling go.
- I2. Do purchases cost interest from posting while a balance is carried? **Yes.** It is the daily-balance method with new purchases; the other reading charges only the unpaid part.
- I3. One balance and one rate for now? **Yes**, and nothing may then claim that 1026.53 is met. A second rate needs a second LEDGER slot, a second statement slot and a new id plan.
- I4. Does the minimum become 1% plus interest? **Yes.** Without it an account paying every minimum can owe more each month; it also raises the late-fee cap (3,784 against 2,834 in one example).
- I5. Any rate from 0 to 100%, fixed at opening, with invented generator bands? **Yes.** One run-wide rate would free AUTH `6..8` and give less to test.
- I6. Does the cardholder keep the part of a cent? **Yes.** Carrying it needs four more LEDGER bytes.
- I7. Is a purchase posted by a step after midnight owed on none of the days it closes (against the draft)? **Yes.** It arises only when a TICK is missing.
- I8. Do unpaid interest and late fees bear interest? **Yes.** Regulation Z does not forbid it (other law may), and excluding them needs a second balance.
- I9. Does a statement without grace say there is no interest-free date? **Yes.** Saying nothing is the only alternative.
- I10. May interest take the last eight free bytes of STATEMENT? **Yes.** A later refund then has to be derived from other figures or take a second statement slot, which this text rejected.

### 2.5 Accept disputes (issuer's side only)?

`claude/sk-disputes` `e54ee8e`

**The case.** A block of DISPUTE slots per account, deadlines stored as days, the disputed amount kept in the balance but out of the due test, silence crediting. Its rules come mostly from published text, its deadlines differ by single days that move money, and the stored deadline lets a checker judge a barrier without the stream. Weak: the first text let a fee on a fee survive a fully upheld dispute, against 1026.13(e)(1); the repair is a recursion over statements, the hardest text of the five, uninspected. It breaks under clearing in parts (one byte per approval cannot name two statements) and under interest (credits must include interest, withholding must not cost grace, the date of a credit must be stored); its design lists these and does not write them. It changes `slot_count`, so no run can switch into it mid-year.

**Recommendation.** Send back: accept the decisions below, have the text reworked once against parts and interest, inspect it afresh, and build it last; building it now means writing the fee recursion twice.

- D1. Leave the network out, and never say "chargeback"? **Yes.** The rules stand either way; row 8 of the landing order names chargebacks and needs an edit.
- D2. Disputes before interest? **No.** The draft's reason was to put the late fee after disputes, and the late fee is already version 3.
- D3. Does silence credit in full? **Yes.** A lapse would need another ending.
- D4. Is the minimum of the balance without the item still owed? **Yes.** The other reading takes the whole amount off the minimum and reworks some twenty examples.
- D5. May an item be disputed before a statement shows it? **Yes.** Refusing it needs its own code and protects nothing.
- D6. May disputes take APPROVAL byte 51 and a STATEMENT flag bit? **Not as designed.** The byte cannot name parts, and bit 1 is interest's too.
- D7. May unauthorized use be claimed at any time? **Yes.** The 60-day limit then binds billing errors only.
- D8. One dispute per purchase? **Yes.** Allowing more needs a common bound on the disputed amounts.
- D9. Does a payment after the due day, up to the next cut, count when a fee is judged again? **Yes.** It favours the cardholder.
- D10. Does a fee credited in full not make the next one a repeat? **Yes.** It favours the cardholder, though comment 52(b)(1)(ii)-1.i would allow the repeat.
- D11. May all that is owed of an earlier related fee be withheld? **Yes.** Otherwise a claim of one cent and a claim of everything must be told apart.
- D12. May all of a later repeat fee above the first amount be withheld? **Yes.** Same reason.
- D13. Does the past-due mark stay after a credit shows the smaller minimum was met? **Yes, for now.** It is the one reading against the cardholder and is harmless only while nothing reports from the mark.

### 2.6 Build in which order?

**Blocker for all five:** version 3 (2.0).

| Step | Version | Lands | Lines | Why here |
|---|---|---|---|---|
| 0 | 3 | Late fee | | All five stand on it |
| 1 | 4 | Expiry | up to 49 of 128 | Least text, claims nothing another area wants, does not wait for the unread source |
| 2 | 5 | Request limit | 101 | Attacks the public claim nothing attacks today; after expiry the second half-year must also find holds that fall due |
| 3 | 6 | Stand-in | 98 | Independent; shares 15 replaced lines with the limit, so the decision path is settled once |
| 4 | 7 | Reversal and parts | 79 of 128 | After you have read the source, and before disputes, which must know what an item is |
| 5 | 8 | Interest | 77 | Its posting lines and V30 change under parts, so write them once |
| 6 | 9 | Disputes | 84, to be reworked | Must be rewritten for parts and interest; last means once |

**Recommendation.** Take this order; if you want the public claim before anything else, swap steps 1 and 2, which costs only the extra case. Merchant refunds (L5), which have no text yet, go between interest and disputes.

- The recorded digests of versions 1 and 2 should not move at any step. If one moves, that is a defect. Each new version needs its own.
- Pairs that need a rule nobody has written, not only numbers: the limit and stand-in (count the request, and let the network's answer stand, since it does not know the limit); stand-in and expiry (an approval never advised has no hold and stays `PENDING`); parts and interest (the step's own additions, days from the ingress); parts and disputes (a dispute names the posting); interest and disputes (written with disputes); expiry, interest and disputes (one combined order for a closed day, restated by each as it lands).

---

## 3. The Regulation Z gaps

`claude/rules-cite-fixes` `1fcc25b`, `decisions/regulation-z-gaps.md`

### 3.1 How do you answer the seven questions?

**The case.** The gaps document lists where the card year does less than the regulation. Most are honest to state and leave: nothing is lost. One is not (question 1): a payment that arrives after a higher-numbered one is dropped with no trace, so money disappears and the account can be marked past due for it. Only hostile streams do this. None of the answers below moves a pinned digest. The legal readings rest on audit reports; no official text was opened for them here.

**Recommendation.** Take the document's answers to 3 to 7, but answer question 1 with five spare bits and not its 32-number map, and question 2 with "not now" and not its "yes".

| # | Question | Recommended | The deciding fact |
|---|---|---|---|
| 1 | Credit an overtaken payment? | **Yes, with 5 bits in LEDGER `32..38`** (document: a 32-number map) | The map cannot be built: it gives LEDGER `28..32` to the network, and masks hold on every slot kind, where `28..32` is the issuer's `holds_window` on AUTH |
| 2 | Refund a credit balance held six months? | **Not now; state it, including that the ordinary set `year` reaches the case** (document: yes, by settlement) | Nothing is lost: the balance stays on the ledger and statements |
| 3 | Name the possible late fee on the statement text? | **Yes, the higher parameter, as part of version 3** | One line of output, no slot byte, no digest; cheapest before version 3 golden text exists |
| 4 | Say where payments are received? | **Yes: a place that keeps UTC** | Every day is already UTC, so one house rule meets the clause; the place is an invention |
| 5 | Keep stream position as the moment of receipt, with no fee reversal? | **Yes** | Reversal would make money depend on a stamp nothing can check, and needs a due day on LEDGER |
| 6 | Keep $30 and $41 as defaults? | **Yes** | They are parameters; the printed $8 and $32/$43 come from a vacated rule. That $30/$41 are in force is an inference |
| 7 | Leave seller names, single payments, the dispute address and the repayment warning off? | **Yes, and list each omission** | None moves money |

- **Question 1, fold into version 3 or give it its own version?** **Fold it in:** version 3 is unbuilt, so it costs no extra version to keep forever; vectors with an overtaken payment need rerunning. The design: bit k says payment `payment_next - 2 - k` is still owed; a well-formed stream leaves all bits 0. It is free because the sum stays below 2^43 in a 48-bit field. A payment overtaken by more than five is still lost and the text must say so. Not built or inspected. If you would rather not touch version 3, rule yes now and build it later as its own version.
- Question 2 later: a refund may need only one STATEMENT flag bit (the amount follows from the other figures; untested idea). That would be bit 3 under item 5, since bit 2 goes to disputes. With version 3 and interest, STATEMENT has no free byte.
- Question 7 and interest: the interest text also leaves out the repayment estimates of 1026.7(b)(12), which the gaps document assigns to that area. Its minimum of 1% plus interest is what keeps the warning for a growing balance (b)(12)(ii) from falling due; taking the minimum without interest (I4) would make it due.

### 3.2 May `claude/rules-cite-fixes` merge?

**The case.** Its own two commits (`b7313a4`, `1fcc25b`) are corrections plus the gaps document, in 5 files. The branch sits on `cc/m-a6`, so merging it conflicts in six documents and brings the whole unbuilt version 3 design, about 1,000 lines and 342 requirement lines left unticked. Porting the two commits conflicts in one file (`rules-design.md`, 10 hunks), but sentences about the late fee must be edited out, and the text has had no inspection. It also writes answer 5 into the rules as fact, so merging it rules on question 5. The line meanwhile still says statement contents follow Regulation Z and does not mention the gaps under 1026.10 and 1026.11.

**Recommendation.** Send back: port the two commits, edited for versions 1 and 2, as a documents-only change with one inspection, and keep the version 3 sentences for the version 3 landing.

---

## 4. The three decision drafts

No recommended option needs a change under `crates/` or `conformance/`, non-synthetic data or a member-only document. All three were written before version 3 and the provisional texts, and none has had a second reading beyond this one.

### 4.1 Rule the front of the path (how a card was presented) now, and build it after stand-in?

`claude/sk-front-of-path` `463002b`

**The case.** A request says nothing today about chip, stripe or typed number, and nothing in it can be forged. The draft has the generator play outcomes and attach a keyed value that `card.edge` recomputes, using payload `20..32` and APPROVAL byte `1` (both free), one response code and one version; no record kind, slot or AUTH byte. Costs: two HMACs per authorization in the pipeline (unmeasured), a change to `NC-GYM-CARD-ENGINE-OPS-003` (`card.edge` declares no scratch), and a hand-written SHA-256 in the dependency-free oracle. Weak: **as drafted, a forged request on a late issuer would be approved**, because only `card.issuer` refuses it and under stand-in the network decides without reading the verdict; the draft's invariant would not see it. The keyed value does not cover `mcc`, issuer or timestamp.

**Recommendation.** Take with these conditions: the refusal test for stand-in is in the first slice, `secondary_value` goes into the keyed message now (so tokens need no second layout), the key is a named constant and not a run parameter, and the acquirers are split off with both documents saying so. Build after stand-in and before disputes.

- F1. Outcome model with evidence, no card commands or authentication messages? **Yes.** Labels alone cannot be wrong in a way a comparison sees, and a protocol simulator sits outside the kills and the oracle.
- F2. May the hot path check a house-made keyed hash, not just a flag? **Yes**, labelled as neither EMV nor secure, cost measured. A flag could never be wrong.
- F3. May a request without proof be approved on credit alone? **Yes**, recorded as "claimed". Limits by entry mode can follow as a version.
- F4. Move ahead of disputes and tokens, leaving acquirers last? **Yes to the move, no to "last as the parent has it".** The parent (§6) and world leaf (§10) tie acquirers to this area, so ruling it as written changes both.
- F5. Does a failed online authentication send no request? **Yes**, counted in the manifest.
- F6. Take payload `20..32` and APPROVAL byte `1`? **Yes.** No other draft uses them; approval life then cannot reopen slot reuse with that byte, and one bit is left for tokens.

The order of declines (route, credential, open account, presentation, request limit, credential control, funds) has to be written down once. A card counter becomes close to impossible later, since interest takes the only free issuer bytes of AUTH.

### 4.2 Leave tokens and virtual card numbers until the front of the path and stand-in are done?

`claude/sk-tokens-vcn` `d3dcc9c`

**The case.** Two tokens and one virtual card per account, with domains, controls and expiry, for the failures they bring (a number used outside its domain, a single-use card used twice, a mapping lost by a kill). No engine change, but it takes the last 16 held bytes of AUTH (3 free bytes remain after it), one record kind, two codes and a version. It widens masks over every outcome field of APPROVAL and part of LEDGER, so the engine stops guarding them and a test must, and it reverses the recorded choice of one chain for all versions (`engine-design.md` §7). Its "chain keeps three operators" is false in the order of 2.6, where the request limit lands first. EMVCo's framework was not opened, so every number rule is a house rule.

**Recommendation.** Send back for now: rule it after the front of the path, on which its channel, domain test and cryptogram hang; nothing waits on it.

- T1. Is checking number against account enough, while the stream already names the account? **Yes, said plainly.** The engine finds the slot before any operator runs, so a true swap needs a stage in front of it.
- T2. Two tokens and one virtual card to start? **Yes, if you accept AUTH is then full.** The failures are the same at any number; keep earlier versions' masks as they are and widen only for the new one.
- T3. When the issuer is late, may the network approve a virtual card whose controls it cannot see? **No, it declines.** Approving lets a single-use number appear in two approvals. Which code it logs is unsaid.
- T4. Is what a virtual card approved gone for good? **Yes in the first slice.** Giving it back needs one bit, which is still free.
- T5. Front of the path first? **Yes.** Its entry mode replaces the channel byte.

Unanswered by the draft, to settle before specs: ending and reissuing the card's own number; whether every authorization leg must then carry a number; what `CREDENTIAL` does on an account that is not open, and its payload offsets; whether the last block of AUTH is worth more kept.

### 4.3 Rule the wire edge now, documents only?

`claude/sk-wire-edge` `453bcc7`

**The case.** The card year speaks its own records and no published format. The first slice is a mapping table to ISO 20022 (ATICA) and ISO 8583: no bytes, version or digest, and it tells later areas what a message will ask of them; each then owes rows. Weak: the ATICA names rest on a generated Rust copy until the schemas are fetched (the site refused a scripted download); the draft's round trip in its third slice fails past 999,999 messages unless the message number is carried as well as year and milliseconds; nothing says where a reader of messages gets the run parameters, what the side file for openings and payments looks like, or what carries the provisional fields that have no message home.

**Recommendation.** Take with these conditions: rule W1 and W3 now and leave the format order open until code is due, after tokens and the acquirers exist.

- W1. Is a documented mapping enough for now? **Yes.** Code today would have to invent card number, acquirer and entry mode.
- W2. Which format first? **Leave open, leaning ATICA** (the draft says ATICA). ATICA is the project's published source; ISO 8583 is what engineers recognise, and either goes through the same middle form.
- W3. A live listener? **No.** A run is a function of one finished file, and a listener weakens the claim the card year exists to prove.
- W4. May an open-source project stand in the source registry for ISO 8583? **Yes**, marked secondary, with its commit.
- W5. Will you fetch the three schemas and the ATICA report by hand? **Yes, if it is little work**; otherwise land slice 1 graded "names from a generated copy". They stay out of git.

---

## 5. How are the colliding numbers settled?

**The case.** The five texts were written side by side, and each took the next free number. Nothing collides in slot bytes, layout or profile ids, break numbers or section numbers. **The choice that is yours: one rules version per area, or several areas sharing one?**

**Recommendation.** Take one version per area: each area can then be compared with the one before it, which most texts require and the request limit cannot do without; the cost is six versions to keep running, and sharing loses the ability to say which area broke a digest.

| Collision | Who claims it | Proposed |
|---|---|---|
| Rules version 4 | all five (approval life also 5) | 4 to 9, in landing order |
| Record kind 6 | stand-in `ADVICE`, approval life `REVERSAL`, request limit `LIMIT_SET`, disputes claim (disputes also 7) | limit 6, advice 7, reversal 8, disputes 9 and 10 |
| Response code 5 | stand-in (an **approval**), request limit (a **decline**) | limit 5; stand-in 6 approved, 7 declined |
| APPROVAL `legs` bit 2 | stand-in, approval life | stand-in 2; approval life 3, 4, 5 |
| STATEMENT `flags` bit 1 | interest `NO_GRACE`, disputes `IN_DISPUTE` (the base design holds it for the rest of the account) | interest 1, disputes 2 |
| Requirement ids, 33 equal (`WIRE` from 148, `AUTH` from 055, `SETTLE` from 092, `STMT` from 102, `INV` from 039) | interest, request limit | both move to new facets, `INTEREST` and `LIMIT` (`SWITCH` stays) |
| Invariant names V26 to V30 | interest, request limit | VI1 to VI6 and VL1 to VL5 |
| House rules HR-37 to 43 | interest, request limit | HR-I and HR-M (others keep HR-L, HR-S, HR-D) |
| APPROVAL byte 51, in meaning only | disputes, against parts posted over several cycles | rework of disputes (2.5) |
| Order of the decline tests | request limit, front-of-path draft ("after open, before funds") | the order in 4.1 |

LEDGER `40..48` is not a double claim (interest writes it at settlement, the limit writes only AUTH there), but the limit's operator mask covers those bytes on every slot kind, so a test must show it writes AUTH only.

| | Expiry | Request limit | Stand-in | Reversal, parts | Interest | Disputes |
|---|---|---|---|---|---|---|
| Version | 4 | 5 | 6 | 7 | 8 | 9 |
| Record kind | | 6 | 7 | 8 | | 9, 10 |
| Response code | | 5 | 6, 7 | | | |
| `legs` bits | | | 2 | 3, 4, 5 | | |
| STATEMENT `flags` | | | | | 1 | 2 |

The drafts follow on: the front of the path takes code 8, tokens codes 9 and 10 and kind 11 (codes 11 to 14 stay free), and each takes the next free version when it lands. An overtaken-payment version, if you do not fold it into 3, does the same.

- N1. One version per area? **Yes** (above).
- N2. May approval life be split, with other areas between its halves? **Yes.** Its text allows it.
- N3. Number by landing order, not reserve now? **Yes.** Reserved gaps are versions every checker has to refuse.
- N4. Do interest and the request limit move to facets of their own? **Yes.** The other three did and have no id collisions.

Renumbering is not search and replace: a record's kind is under its CRC, so known-answer records change and the 240 vectors per area must be regenerated from the models; "`R` is 4" must become "or higher"; lines that say "differs from version 3" must name the version before.

---

## 6. What this session's four steps left for you

Nothing here was pushed. Every branch named is local to the laptop until you say otherwise.

### 6.1 Fast-forward `cc/card-year`?

`cc/readme-truth` `0a9ee75c` (the line `edda667f` plus two commits that touch only the README and `RESULTS.md`)

**The case.** The gate is green on this laptop at `edda667f`: all nine legs, 3,102 tests in the workspace leg and 2,481 in the card-year leg, none failed. The one failure at `f37b083` was real and is repaired: cargo 1.100 moved its fingerprint files, so the mutants suite judged a stale build; `cc/mutants-clean` fixes it, was inspected (merge) and is merged. A zero-context inspection of the whole merged tree says fast-forward, with no blocking finding. `cc/readme-truth` adds two documents on top: the README that says what is true and the `RESULTS.md` rows. Weak: at the `cc/readme-truth` head only the card-year leg was rerun (2,481 passed, none failed, 17 ignored, at `0a9ee75c`), not the other eight legs (the difference is two documents under `gym/card-year/`); GnuCOBOL is unavailable here, so the conformance leg's COBOL comparison did not run; four breaks found by the inspection are open (B-098 to B-101); 34 requirement lines are implemented but still marked `[ ]`; the test named for `RUN-175` does not fail when its behaviour is broken (a sister test holds it).

**Recommendation.** Fast-forward `cc/card-year` to the head of `cc/readme-truth`, so it moves once. If you would rather move only what the full gate ran on, fast-forward to `edda667f` and take the two documents after.

### 6.2 Land fix-export?

`claude/fix-export` `69f3dbac`

**The case.** Three inspectors refused it; the fourth refused it again for two losses through mounts and `/proc`; the fifth says merge, no blocking finding. Finding 1 is closed in code (a link in `DIR` to a directory above it), the mount and `/proc` family in text (nothing is promised where a mount or a `/proc` link makes the path text differ from what the system reads). The mount test runs on this laptop and prints "unavailable" where `unshare` is refused. It is not on the line: merging it conflicts in five files (`proof-design.md`, `proof-specs.md`, `src/proof/common.rs`, `src/proof/epochs.rs`, `tests/proof-core/support.rs`), `OWN_FILES` must gain `digest.txt.tmp` and its length change, and the merged tree has never been built. Landing it would close B-098.

**Recommendation.** Take it as a small lane of its own after 6.1: merge, resolve, check the other three `.tmp` names of B-098, gate, one zero-context inspection of the merge.

### 6.3 Merge `cc/lid-workflow` into `main`?

`cc/lid-workflow` `17ac6a31`

**The case.** One file, `docs/lid/workflow.md`, byte for byte the LID v1.4.0 workflow document you asked for. `AGENTS.md` points at it and it was missing. Documents only.

**Recommendation.** Fast-forward `main` to it.

### 6.4 Two sentences for `AGENTS.md`?

**The case.** Both come from things that went wrong here; I did not edit `AGENTS.md`.
- The gate text should say the bind-mount test is reported unavailable where `unshare` or `mount` is missing or the system refuses an ordinary user a mount namespace.
- The advice `rm -rf target/release/build/nc-cli-*` does nothing on cargo 1.100 and later, so stale C code stays linked; `cargo clean --release -p nc-cli` works on both the old and the new cargo.

**Recommendation.** Take both, in one documents-only commit on `main`.

### 6.5 Choices I made that you can reverse

- **The mutants repair removes the copy's whole `target`** and not `cargo clean -p`. You confirmed this one.
- **fix-export, mounts and `/proc`: closed in text, not code.** The alternative is to refuse such paths in code; `export --out /proc/<pid>/root/...` then stops being a stated limit.
- **"Unavailable" is a printed line** and Cargo still counts the test `ok`, as the zoo GPU tests do. The alternative is `#[ignore]`, which hides it from the default run.
- **Worktrees are under `~/Projects`**, not `~/projects` as `AGENTS.md` writes it, because that is where you cloned.
- **Commits are authored as `okiyama`** with your address, matching the repository's history.
- **`RESULTS.md` holds attack rows from this laptop only**; the Measurements sections still describe `92e99d8` on the reference machine and say so. You ruled this; it is here because 6.6 follows from it.

**Recommendation.** Keep all six.

### 6.6 What the reference machine still owes

**The case.** The laptop recorded every suite at `fast` and `release` and `kills`, `oracle` and `external` at `long`. Not run anywhere at the new head: the measurements (`rerun.sh`), the rest of the long tier, the full packaging dry run, the long `nanocrick-dst` property suite. The reference machine has cargo 1.99.1, so the repaired mutants suite has run there only as one test target on the laptop's copy of that toolchain.

**Recommendation.** After 6.1, run `gym/card-year/rerun.sh` on the desktop, then the long tier overnight.

### 6.7 Two texts step 4 left stale

**The case.** The README now says the suites ran on two machines, and two other texts still describe one. I left both, because one is design text that would need its own inspection and the other is not false.
- `proof-design.md` §13.2, row "R9, in part", gives as the reason native Linux is not covered that "the reference machine is one WSL2 machine". The suites have now run on native Linux and the README's pinned digests came out the same there. Proposed: "The suites ran under WSL2 and on native Linux, both on Intel processors, with the default allocator; no other allocator is covered".
- `BREAKS.md`, "Surviving mutants", cites the run at `8bbba11` (52 killed, 0 survived). Still true; the two runs at `e95ce4820f36` ended the same and could be named beside it.

**Recommendation.** Take both in the fix-export lane (6.2), which edits `proof-design.md` anyway and ends in an inspection.

### Changes to your laptop, for the record

- `rustup`: target `wasm32-unknown-unknown` and toolchain `1.99.1` added; component `rust-src` added to `stable` by mistake (`rustup component remove rust-src` undoes it).
- `/etc/systemd/logind.conf.d/10-lid.conf`: lid does nothing on mains, suspends on battery (you asked for it).
- Scratch worktrees that can go: `nanocrick-merge-plants`, `nanocrick-fix-export-inspect`, `nanocrick-mutants-inspect`, and the read-only LID clone `ref-lid`.

---

## What nobody verified

- **Nothing was built.** No test, model, vector, scorer or comparison judge was run. Every pass and fail quoted comes from recorded logs or reports, and every count of streams and misreadings from the authors. The one thing run is a small two-page-image model of the commit protocol, which is not the engine.
- **B-072:** no real file system or disk under power loss; the predicted `attack errors` results come from reading code and the model, not from a merged build; option (b) is untried in the engine; `murmuration` and `quantum-bio` are not on this machine; whether any version is on crates.io (the CHANGELOG says unreleased).
- **Law:** no official text of Regulation Z, its comments or the court orders was opened; the clauses and the late-fee amounts in force are as the branches' texts and audit reports give them.
- **Card networks:** Mastercard rules 2.8 to 2.10 have not been read as text; other Mastercard and Visa points were read through a summarising tool or not at all.
- **Other sources:** EMVCo's overview, RFC 2104 and 4231, the W3C drafts, `moov-io` and the ATICA names and schema hashes were not opened for this list.
- **Proposed designs:** the 5-bit payment encoding and the one-bit refund are ideas from reading, with no requirement lines, model or inspection. The 225 accounts and 186 days of credit balance and the overtaken-payment example were not rerun.
- **Reading depth:** not every requirement line of the five texts was read, nor their examples; cost lists come from searching for field names and may miss places; "no engine change" comes from the designs and a look at the masks, not from code.

# Cold reader: the card year against the HLD

Read on `origin/cc/card-year` at `71529fc` (`/home/claude/nc/wt/card-year`), 25 December 2026. Nothing in the repository was changed.

## What this rests on

**Read in full:** `AGENTS.md`, `docs/high-level-design.md`, `docs/intent/gym/hld-gym.md`, `card-year-design.md`, `decisions/intake-and-settlement.md`, `rules/rules-design.md`, `gym/card-year/README.md`.

**Read in part:**

- `engine/engine-design.md`: §1 to §4, §5.2 to §5.5, §7, §8. The Rust interface of §5.1 and §5.6 only skimmed.
- `proof/proof-design.md`: §1, §5.1 to §5.3, §13, §14, §15. Its Decisions table was searched, not read. §2 to §4, §6 to §12 not read.
- `world/world-design.md`: §1, §2.1, §4.5, §9 and the notes under §8.3. The rest not read.
- The four spec files: preambles, searches for permissive wording, the longest lines, and a mechanical cross-check. They were not read line by line (1,723 lines).
- `BREAKS.md`: every title, class and status; seven entries in full. `RESULTS.md`: January, the year's P1 and P3, and *Attack runs*.
- Code: `src/ops/issuer.rs`, `src/ops/network.rs`, `src/run/assemble/addressed.rs` in full; the assertions of `src/settle/settlement.rs`. They do what the designs say.

**Run by me:**

| Command | Result |
|---|---|
| `/home/claude/nc/target/release/card-year run --dir /home/claude/nc/scratch/cold-reader/jan` | exit 0, digest `fd486ba3…193c`, as `RULES.md` states. Output in `evidence/january-run.out` |
| `python3 -I evidence/idcheck.py /home/claude/nc/wt/card-year` | 1,723 requirement lines, all `[x]`, each cited in code. Output in `evidence/idcheck.out` |
| `git log`, `git diff --stat` between `92e99d8` and the head | `evidence/revision-and-breaks.txt` |

**Not verified:** I built nothing and ran no `cargo test`, no attack suite and no year. The binary above was built by someone else; an earlier note says from `71529fc`, and I did not check that. Regulation Z citations were not checked. Every statement below about what a suite covers is taken from the designs, `BREAKS.md` and `RESULTS.md`, not from a run.

## The items, most serious first

Tags: **HLD** a mechanism against a tenet, goal or non-goal beyond the three of §9. **DEC** a questionable decision without a record. **DOC** a document that needs its history. **REQ** a requirement two implementers could read differently. **README** a claim that reads stronger than its proof.

### 1. HLD: the two accepted costs of §9 multiply, the year's numbers measure the commit, and the next step of the landing order cannot be taken

- **Where:** `card-year-design.md` §9 rows 1 and 2; `RESULTS.md`, *Measurements, year*; HLD milestone P7.
- **What it says:** §9 lists the full-table commit and the pre-allocated approval slots as two separate strains on *bounded memory and atomic crash safety*, each "accepted" and "measured". P7 calls growth in accounts "a gap".
- **Why it is a problem:** together they decide everything the year shows.
  - The year's table is 2,062,001 slots, 126 MiB. Of its 2,048,000 approval slots the year uses 252,812, about 12 %.
  - All 367 commits write and hash the whole table: about 48 GB written for a 98 MB input stream.
  - Median commit 163 ms × 367 is 59.8 s; the whole process took 58.7 s in the P1 run. The year's 4,304 authorizations per second, against January's 33,405, is a commit figure. It says nothing about operators or settlement (median settlement call: 0.29 ms).
  - Memory and commit bytes grow with accounts × `N`, and `N` is set by the busiest account. At 100,000 accounts a commit would write about 13 GB.
  - §9 does not name the tenet this strains most, *scale up before scale out* ("making one core and one NVMe do more"), and `RESULTS.md` states neither bytes written nor the commit's share of the run.
- **Ask Julian:** rule on dirty marking after a tick (engine request 3) or on the block directory (`rules-design.md` §16, question 1) before anyone works on growth. Should `RESULTS.md` state bytes committed and the commit's share of wall time beside every throughput figure?

### 2. HLD: the exhibit proves the tick handler, and its topology evidence is thin by construction

- **Where:** `engine-design.md` §3 (operator table), §4.3; HLD §5 ("shows engineers whether the first two public ideas hold"); goal *one observable behavior across topologies*.
- **What it says:** three operators, every partition, a topology matrix; R3 in `proof-design.md` §13.1.
- **Why it is a problem:**
  - `card.edge` owns no byte and writes nothing. `card.network` writes one scratch byte, and eight LEDGER bytes on a payment. `card.issuer` makes every other intake write. For any record exactly one operator writes its slot, and the only data passed between operators is one scratch byte.
  - Everything that joins entities (confirm, post, credit, statement, due test) runs in the tick handler: one thread, no masks, the whole table marked dirty afterwards.
  - So the matrix shows that ordering, tombstones and the scratch byte survive a split. It cannot show two writing operators on one slot in different stages, which is what disjoint ownership exists for.
  - The decision document weighs the handler's commit cost (C7) and never this. §9 does not list it.
- **Ask Julian:** is that the exhibit you want for public idea 1? If so, should HLD §5 say that the card year exercises the handler path and ordering, and leave ownership under partition to the conformance matrix? If not, which later area puts a second writing operator on AUTH or APPROVAL (stand-in counters are the obvious one)?

### 3. HLD: the result is a statement about the engine plus a guard layer, and three engine breaks that touch HLD wording are open

- **Where:** `engine-design.md` §5 and §8 (ten requests to the engine); `BREAKS.md` B-001 to B-012, B-072, B-088; HLD goal *crash safety at any instruction*, key decision *multi-stage determinism*, milestone P7; gate G2 of `decisions/intake-and-settlement.md`.
- **What it says:** the HLD goal reads "never loses a committed epoch and never goes undetected". P7 reads "implemented and attacked". G2 fails any option that needs recovery machinery outside the engine, "because the exhibit's claim is the engine's crash safety".
- **Why it is a problem:**
  - The digest equality is reached through `start`: lock, run tag, image checks, epoch-0 refusal, sink creation, end checks. Eleven of fifteen engine-class breaks are marked mitigated with the engine unchanged, most of them by `start`. A user of the crate without `gym/card-year/src/run/` has none of it.
  - B-003 is open: damage to committed egress is continued without an error.
  - B-072 is open: a kill before a commit's closing sync, then a power cut in the next run, leaves no valid savepoint.
  - B-088 is open: safe Rust reaches undefined behaviour and data races through the state table, "one of them by an operator of a second stage that reads a field it does not own". The HLD says "disjoint ownership means stage threads never race".
  - Neither the HLD nor P7 mentions any of this.
- **Ask Julian:** narrow the HLD goal and P7 to what was shown, or take the proposals? And should the README's first paragraph say that the claim tested is the engine's under the card year's start checks?

### 4. README: "all nine suites passed" beside a power-cut break that is open

- **Where:** `README.md`, *The attack suites* and *What was not attacked*.
- **What it says:** `power` checks "the same for power cuts in a model that forgets unsynced writes"; "All nine suites passed". The list of holes names B-041 to B-044 and B-069 to B-071.
- **Why it is a problem:** a first-time reader concludes that modelled power cuts are survived. B-072 (open, class engine) is a loss of every savepoint in exactly that model. The suite cannot see it, because no case cuts twice (`proof-design.md` §13.2). The README names neither B-072 nor B-088.
- **Ask Julian:** should the README list open engine breaks by number, ahead of the harness's own holes?

### 5. README: the recorded evidence is for a revision 31 commits behind the head

- **Where:** `RESULTS.md`, *Attack runs* and both measurement headers: every row is revision `92e99d8`. The head is `71529fc`.
- **Why it is a problem:** nine non-merge commits after `92e99d8` touch `gym/card-year/src` (21 files, 348 insertions; none touches the oracle or `crates/`), among them the memory and thread check, the handling of standard output and the manifest's own hash, all in the start path every run takes. The README sends the reader to `RESULTS.md` for "the recorded runs … with their scale, revision and outcome" and gives no warning that none is for this tree. The README's own fast run has no row.
- **Ask Julian:** is a suite row for the merged head a condition for merging to `main`?

### 6. README: "kill it 25 times" and "killed at any point" rest on a process that kills itself at chosen calls

- **Where:** `README.md` step 2; R1 in `proof-design.md` §13.1; §5.2.
- **What it says:** "Each death is a `SIGKILL`." R1: "killed with `kill -9` at any point".
- **Why it is a problem:** the life blocks every seam, then signals itself at a planned storage, source, sink or tick call. That is the right design, and its decision row is recorded. But the only suite that kills from outside at an arbitrary instant, `external`, is not in `all` and has no row in `RESULTS.md`. "At any point" is therefore shown for seam calls only. The README never says the process ends itself.
- **Ask Julian:** one sentence in step 2, and one recorded `external` run?

### 7. README: step 5 lets the reader carry step 3 over to the year

- **Where:** `README.md` steps 3 and 5; `proof-design.md` §13.2 ("The state of `year` is right at every barrier").
- **Why it is a problem:** step 3 shows `check` and `compare --epochs all` on January. Step 5 says the year's two commands "end in the digest that `RESULTS.md` states". No invariant is evaluated at any barrier of the year, and the oracle is compared at its last barrier only, at scale `long` only. The README says the second half of that only in its last section, *Rules version 2*. Equal digests are not rightness, as the README itself explains for January.
- **Ask Julian:** move that sentence into step 5?

### 8. README and decision record: 61 requests of the demo get no decision, and the reader is not told

- **Where:** `README.md` step 1 (the `responses` line ends in "…"); `decisions/intake-and-settlement.md`, criterion C4; `world-design.md` §2.2 (`burst_size_max = 20`).
- **What happens:** my January run prints `UNLOGGED:61`. Sixty-one authorization requests of the well-formed default stream are never decided, because the account's log holds 16 decisions per hour and a burst holds up to 20. They count as declined.
- **Why it is a problem:**
  - The README's elision hides the one response code that exists because of the slot layout.
  - The decision document marks option B down on C4 because "a cap on open approvals is not something a cardholder has", and marks the chosen option A "strong" on C4, although A caps decisions at 16 per account and window. The cap appears only as an obligation, never as a cost against C4.
  - Nowhere is it said that the default bursts exceed the log on purpose.
- **Ask Julian:** is a silent decline at the seventeenth request in an hour acceptable in the showcase run, and should C4 for option A read "partial"?

### 9. DEC: the gaps are in prose only; all 1,723 requirement lines are `[x]`

- **Where:** the four `*-specs.md`; HLD P7; `card-year-design.md` §6; `proof-design.md` §13.2.
- **Why it is a problem:** `AGENTS.md` defines `[ ]` as an active gap and `[D]` as deferred, and the rest of the repository uses `[D]`. The card year has neither marker anywhere, while P7 lists growth and areas 4 to 10 as gaps and §13.2 lists 67 claims as not attacked or false. A reader who searches the specs for what is left finds nothing. No document records the choice to keep gaps out of the specs.
- **Ask Julian:** should each intended and unmet claim of §13.2 (a second power cut, version 2 under `barriers`, `sim` and `power`, the year at every barrier) become a `[ ]` or `[D]` line?

### 10. DEC: the oracle's independence is a statement about who wrote it, and nothing in the repository holds it

- **Where:** `card-year-design.md` §3; `hld-gym.md` §3; `AGENTS.md`, the card-year row; `README.md` ("written from the rules text alone").
- **Why it is a problem:**
  - The package has no dependency, which I checked. That is all the repository can show. `AGENTS.md` has no rule that keeps a later agent who has read `src/ops` and `src/settle` out of `oracle/`.
  - Both sides, and the inspectors, are one model family reading one very explicit text. Of 90 breaks, one is class oracle (a wrong message) and none is a rules misreading caught by the comparison. The only evidence that the comparison finds anything is the planted mutants.
  - The same oracle shapes the stream (it is the generator's model), supplies the barrier list for hostile streams, and is the judge.
- **Ask Julian:** do you want an `AGENTS.md` rule for editing `oracle/`, and a third reading of `rules-design.md` §5 and §6 by a different model or by you?

### 11. DEC: no document says who the adversary is

- **Where:** `engine-design.md` §5.4 and §7; `proof-design.md` §13.2; `BREAKS.md` B-013, B-074, B-076 to B-079 (open).
- **Why it is a problem:** the binding tag is eight bytes because "forgery is not a threat here". The same leaf locks the directory as well as the lock file against a program that removes `lock` mid-run, resolves symbolic links once against a link turned later, and treats a dangling link as a missing sink. B-013 (a program exchanging files during the checks) is "open, not defended". The claims table judges a closed standard output, `ulimit -f` and lost writes to `RESULTS.md`. Without a stated threat model nobody can say which of these is a break. 57 of 90 breaks are class harness, 15 engine, and two of ten areas have landed.
- **Ask Julian:** which is it: accident, a careless operator, or a hostile local program? One paragraph in `engine-design.md` §1 would close or delete a dozen open entries.

### 12. DEC: one well-addressed leg can end an account for the run, and the hostile streams are bounded so that none does

- **Where:** `rules-design.md` §5.2 row 2 and §6.2 step 1; `world-design.md` §8.3, mutation 18 ("the bound of 31 keeps the damage to the account's later requests local").
- **What it says:** an `AUTH_DECIDE` beyond the log sets `window_next = n + 1`, and the window close gives every number below it a code for good.
- **Why it is a problem:** a single leg with request number `N − 1` passes every check and turns all of the account's remaining numbers into `UNLOGGED`. Every later request is dropped without an answer. The behaviour is defined, so it is no break. But the consequence has no decision row and no open question, and mutation 18 jumps by 16 to 31 only, so no suite shows it.
- **Ask Julian:** accepted as a house rule (then add the row, and one stream that does it), or should a forward jump be bounded?

### 13. DEC: every later area is a new rules version kept for ever

- **Where:** `rules-design.md` §1 and §12 ("a new rules version, which contains the ones before it"); `engine-design.md` §2; `world-design.md` §1 ("A version 1 stream is the same whether or not the program also knows version 2").
- **Why it is a problem:** the Decisions row covers switching payments on. It does not weigh the policy. By area 10 the program carries about nine versions, each with conditional code in the operators and the handler, its own invariants and its own streams. The cost already shows: five of eleven suites run no version 2 stream. The stated motive is to keep January's manifest, tag and digest unchanged, a compatibility promise to nobody that the HLD does not ask for.
- **Ask Julian:** is the January digest a promise? If not, one current version and regenerated goldens per area would remove the mechanism.

### 14. HLD: the settlement index is unchecked in the builds that need it

- **Where:** `engine-design.md` §4.1 and §4.2; `src/run/assemble/addressed.rs:139` (`COMPARED_WITH_THE_SCAN = cfg!(debug_assertions)`).
- **What it says:** settlement visits only approvals that the source wrapper noted; a debug build compares that with a full scan at every step.
- **Why it is a problem:** you have ruled on the reading of `NC-CORE-RT-083`; this is what remains.
  - It is process memory outside the table that decides which slots are written, against the leaf's own "nothing outside the table matters" and the card year's "resilience comes before performance".
  - The index exists for the year, and the year runs only in release, where the check is off. There a miss would show only at the last barrier's comparison, or through a restart's full scan changing the digest.
  - One known defect of the index has no mutant (`proof-design.md` §13.2).
  - §9 does not list it.
  - The requirement edit, and a Decisions row in the engine's runtime design that names the card year, travel on the card-year branch.
- **Ask Julian:** a release-mode check at every `k`-th step, or one debug run of the year in the long tier? Should the RT-083 change reach `main` as its own engine commit?

### 15. HLD and DOC: "no verdict depends on speed" is false, and its own break says so

- **Where:** `proof-design.md` §15; `BREAKS.md` B-086 and B-090 (open); tenet *local deterministic proof*.
- **Why it is a problem:** B-086 names that sentence as the false claim: a life has a fixed 60 seconds. B-090: `attack sim` fails under load because a stall held nothing back. The sentence still stands in the design, and §13.2 has no row for it. The same section calls the tier limits "budgets … not measurements", so the five-minute fast tier that §9 offers as "the proof the goal asks for" has no measured time.
- **Ask Julian:** replace the fixed limit with a limit on time without progress, or strike the sentence?

### 16. HLD: §9 row 3 says the fast tier "attacks every claim … at reduced scale"; it does not

- **Where:** `card-year-design.md` §9 row 3; `proof-design.md` §13.1 (R11) and §15.
- **Why it is a problem:** the fast tier leaves out `external` and `mutants`. The year under kills and against the oracle is "at the scale `long` only". The HLD's success metric for the card year at year scale is therefore not a `cargo test`, which is more than row 3 admits.
- **Ask Julian:** reword row 3, or add a reduced year (fewer accounts, all 366 days) to the fast tier?

### 17. REQ: `WIRE-121` allows two outcomes for one input

- **Where:** `rules-specs.md` line 106; `rules-design.md` §3.3.
- **What it says:** on a partial last record the card year "shall apply every complete record before the run fails; a program may instead refuse such an input before it applies the first record".
- **Why it is a problem:** one implementer writes egress, the other writes none. The leaf's first principle is "every stream has one outcome".
- **Ask Julian:** choose one, or say that a byte string that is not a whole number of records is not a stream.

### 18. REQ: `WIRE-008` says "shall accept", and the pipeline refuses part of that range

- **Where:** `rules-specs.md` line 24 and the paragraph *Who is bound* (line 5, 1,780 characters).
- **What it says:** the card year "shall accept" the stated ranges. The preamble then exempts the pipeline, whose manifest reader "accepts narrower ranges".
- **Why it is a problem:** an implementer who reads the line and not the preamble builds the oracle's behaviour. For parameters in between, one program runs and the other refuses, and nothing compares them. A requirement that binds "every program but the one this repository ships" belongs in the line.
- **Ask Julian:** move the narrowing into `WIRE-008`, or widen the reader?

### 19. REQ: two permissions that let a conforming checker or program do less

- **Where:** `rules-design.md` §7 ("a checker may evaluate them at fewer barriers than the clean ones, never at more"); `rules-specs.md` line 13 ("a program may stop there").
- **Why it is a problem:** by the first, a checker that evaluates V14 to V16 and V21 at no barrier conforms; only the floors of the proof leaf prevent it. The second leaves a damaged table with two behaviours.
- **Ask Julian:** bind the first to "every clean barrier the checker is told of"?

### 20. DOC: places that need more than the page

- **Engine internals in a gym design.** `proof-design.md` §5.3 cites `crates/nanocrick-core/src/savepoint.rs` "line 959" and "line 1038", and restates the private call order of `Store::commit` (11, 13 and 11 calls). Line numbers rot with the next edit. The call order sits oddly beside the engine leaf's principle "the contract, not the implementation", and I found no decision row for depending on it.
- **Size.** `proof-design.md` is 218 KB in one leaf, with a table of 67 unproven claims and lines of 1,500 characters; its specs are 794 lines, more than rules and engine together (596). `AGENTS.md` says a component that outgrows one document becomes a sub-HLD. Nobody reads this one cold.
- **Reviewers named as people.** `BREAKS.md` says "three people attacking from outside", "a person following the README", "two readers of the engine independently". The run notes call them the session's red team. If they were agents, a first-time reader is misled about how independent the review was.
- **Claim ids.** Entries of `BREAKS.md` say "none of R1 to R10" and "none of R1 to R14". R4, R6 and R12 to R14 are defined only inside the table of what was not attacked.
- **Process notes in a design.** `proof-design.md` §13.2 has "in 27 of 2,000 trials of a small program" and "A row leaves this table in the change that adds its attack"; the README has "the run made for this README".
- **A sentence that needs its history.** `engine-design.md` §2 ("Two groups of lines hold this; …") and `world-design.md` §1 (the five points that keep a version 1 stream unchanged) make sense only to someone who knows that version 1 shipped first and its digest was pinned. See item 13.

## Looked at and found sound

- How a seeded kill is delivered has a decision row with its alternatives, and it is what makes a kill replayable.
- The oracle package has no dependency. The generator encodes with the engine side's codecs and the oracle decodes with its own.
- Every requirement id is cited in code or tests.
- The manifest and the run directory hold no wall-clock time, host name or process id.
- `issuer.rs` and `network.rs` follow `rules-design.md` §5.1 to §5.6 row for row, including exact comparison in a wider type.
- The design documents carry almost no narration of how they changed. The Decisions tables of rules and engine are unusually complete, which is why this list is short on missing records.
- `proof-design.md` §13.2 is more candid than the README. Most README items above ask only that the README repeat it.

## Breaks

None new. No `breaks.md` was written. Item 12 is defined behaviour, and item 8 is a count from a passing run.

## Decisions made for Julian

None. Nothing was changed.

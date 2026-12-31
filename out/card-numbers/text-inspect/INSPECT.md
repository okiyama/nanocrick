# Inspection: card numbers resolved in front of the engine (card year, rules version 21), text

Inspected: branch `cc/numbers-text`, `ace46660..35c0a5a0`, 30 December 2026. Paths below are relative to `docs/intent/gym/card-year/` in that branch unless they begin with `gym/` or `crates/`.

## Verdict: DO NOT MERGE as it stands

The rules themselves are sound. A model that I wrote from the text alone agrees with all 22 worked examples and with both of the author's programs, and I found no wrong value anywhere. The way the list of numbers follows the slot table through kills holds in my own kill model too.

What stops the merge is the text around the rules. In four places a line that stays in force contradicts version 21, or a list that a code lane works from lacks what version 21 adds. Lanes that start from the text as it is would build against those lines. All four are changes of words. No rule, byte or example changes.

## Blocking

### B1. The 75 older mutation kinds have no reading at version 21

*Place.* `world/world-specs.md` WORLD-670, WORLD-151, WORLD-675; `world/world-design.md` §17.6; `proof/proof-specs.md` PROOF-1489.

*What is wrong.* WORLD-670 offers the kinds 1 to 84 of version 12 at version 21. WORLD-151, which stays in force, wants the checker to report every property that the "Breaks" column names for a kind. At version 21 a request may not name its account: one that does finds none. §17.5 says that W11, W14, W15, W19, W21 and W22 pass over such a request. The design gives new readings for 76 to 84 only.

- Kinds 14, 15 (on a request), 16 and 19 write a slot into `domain_id` or a foreign approval into a leg. The request then finds no account, and the property that the column names is not reported.
- Kinds 17 and 18 change the request number "and `domain_id` of the `AUTH_RECORD` leg with it", which makes the request name a slot. Kinds 20 and 61 address a clearing or advice to the `approval_slot` of a request, which now holds a request number and no slot. None of the four edits can be made as it is written.
- Kinds 31 and 65 to 74 can draw one of the 149 requests of `resolved` that find no account, and there they break nothing that W11 or W22 sees.

*How I know.* I applied kind 14 to `resolved` with my own judge: W11 was reported in 0 of 4 cases, and W9, W22 and W24 instead. The others I read. `hostile-resolved` applies every kind (PROOF-1489), so the first run of that fixture meets this. The author's world program plays kinds 76 to 93 only.

*Smallest change.* A table in §17.6 for kinds 14 to 20, 31, 61 and 65 to 75, as there is one for 76 to 84: targets are requests that find their account, how the account is named, what is reported. Extend WORLD-675 to them, and bound WORLD-151 by it.

### B2. The wrappers of a run are called once each, and version 21 calls one twice

*Place.* `engine/engine-specs.md` ENGINE-RUN-121 `[x]`, and the paragraph "Wrappers" in `engine/engine-design.md` §5.1, against ENGINE-RUN-251.

*What is wrong.* RUN-121 and §5.1 say that `start` calls each method of `Wrappers` once, in a fixed order. RUN-251 wants a second call of `storage`. Neither old sentence is bounded, and the place of the second call in the order is not said. The code relies on the old sentence: `gym/card-year/src/proof/compare_cmd.rs`, `Taps::storage`, takes its value out with `expect("asked for once")`, so `card-year compare` panics on the second call. `gym/card-year/tests/run-start.rs`, about line 1713, asserts the five calls. The author's list for the builders does not have `compare_cmd.rs`.

*Smallest change.* Bound RUN-121 at version 20, say for 21 "`source`, `egress`, `dlq`, `storage`, `storage`, `tick`", change the sentence in §5.1, and add the two Rust places to the list.

### B3. "Return the source's result unchanged" stands in a second line, which was not bounded

*Place.* ENGINE-RUN-129 `[x]`, and ENGINE-RUN-069 `[x]`.

*What is wrong.* The author ended SETTLE-078 at version 20, because the wrapper no longer returns records unchanged. RUN-129 says the same of the whole path from the caller's source to the engine, and names `sidecar_offset`: every call is forwarded, and the source's own result returned. At version 21 the resolver answers `sidecar_offset` itself, holds records back and changes legs. The two lines cannot both be met.

*Smallest change.* End both at version 20, with SETTLE-095 to 101 as counterparts. This brings the lines that end from 13 to 15, and RUN-121 makes 16.

### B4. `numbers.bin` is missing from the lists of names of a run directory

*Place.* PROOF-983, PROOF-984, PROOF-985 and PROOF-058, all `[x]`; the definition of *result entry* above WORLD-328 in `world/world-specs.md`; the lists in `proof/proof-design.md` §2.3.

*What is wrong.* PROOF-983 lists what `compare.tmp/` may hold, and PROOF-733, 997 and 998 refer to it for `compare`, `reference/` and `killed/`. A `compare` that was killed at version 21 leaves a `numbers.bin` there. The next `compare`, `run --fresh` or repeated kill run then refuses its own leftovers with `CARD-E-FOREIGN-FILE`. PROOF-984 and WORLD-328 do not see a lost stream whose only trace is `numbers.bin`. PROOF-985 does not check its kind. That `--fresh` removes the file stands only as a half sentence at the end of PROOF-1484, without a "shall", while PROOF-058 gives a complete list without it.

*Smallest change.* One new line: "Where the rules version is 21 or higher, `numbers.bin` belongs to the names of PROOF-058, 983, 984 and 985 and to the result entries." Where a directory has no manifest, the version is not known, so 984, 328 and 329 need the name whatever the version. PROOF-1483 does not forbid this, since it speaks of a manifest below 21, but it should be said.

## Not blocking

1. **The table of mutants is wrong in five rows about VN1 to VN6.** `proof/proof-design.md` §19, rows "The file is not cut" to "An entry without a number binds it after a restart", say "VN1 to VN6 miss it". They do not. The author's program (`numbers_check.py`, `judged`) plays each stream in one life, so these faults never get to act before the invariants look. I ran the same misreadings, streams and invariants with a restart after every CHECKPOINT: all five are reported, each on every stream that shows it. *Change:* strike the remark in the five rows and give `judged` a restart.
2. **Hard place 3, cheap checks.** See the section on the 16 misreadings. Two small additions are worth having.
3. **PROOF-1499 and §19 "The flood" differ.** The design wants the file to have the same bytes as at the end of `resolved`; the line exempts record indexes and checksums. The line is right, since ten more requests move every index.
4. **SETTLE-102 and SETTLE-104 cannot both be met** for a file that is too long and also has a damaged entry in its first `L` bytes. 102 cuts first and then reads; 104 leaves the file as it is. *Change:* read and check first, then cut. `start` hides this (RUN-249), but `assemble` without `start` does not.
5. **OPS-140 is circular.** It defines rejection by the twin of NUMBER-027, and NUMBER-027 defines a twin for accepted records and says of a rejected one only that it is rejected alike. For a creation with a good number and another fault, the text gives no twin to ask. *Change:* let NUMBER-027 define the replaced number for every record whose own number has the right form.
6. **RUN-045 gives the closed order of start errors** and is not bounded. The new checks of RUN-247 to 249 stand only in the table of `engine/engine-design.md` §13.4, by step, and not in their order within a step.
7. **`rules/rules-design.md` §3.5** points twice to `card-numbers-design.md` §5.3; the passage is §5.4.
8. **WIRE-083** is hard to read after its change, and PROOF-1435 says "other than 12 and 21" where the design says it another way.
9. **`tokens_docs.py`.** With the three changed patterns, version 12's own check passes in `lines` and fails in `facts` on version 12's own text: the pattern "the first 84 for 12" is only in the new text. So the changed tool belongs to this branch and must not be carried back to `cc/v12-text`.
10. **PROOF-1513** speaks of "the call" that the target interval makes. An interval with a rejected CHECKPOINT makes more than one.
11. **`world/world-design.md`, glossary:** "version 12 stream" means 12 alone, and there is no entry for 21.

**Faults of the base, `cc/v12-text`, not of this branch:** ENGINE-OPS-080 against OPS-129; WORLD-509 against WORLD-640; W11 and a `CREDENTIAL` in a wrong slot; PROOF-1462 tests less than it says; the paragraph on `CARD-E-MANIFEST` in the proof design is out of date.

## Hard places

### 1. The four claims about staying outside the engine

I read the code before the author's page. All four hold, at the same lines.

| Claim | Where |
|---|---|
| The engine sees only what `pull` returns, and validates after it | `crates/nanocrick-core/src/pipeline/exec.rs:333`, `:355` |
| The slot is chosen from the record that `pull` returned | `crates/nanocrick-core/src/pipeline/mod.rs:331` |
| The engine asks `sidecar_offset` once for each valid CHECKPOINT, before its next pull, and commits it in the header | `exec.rs:380`, `:512`; `crates/nanocrick-core/src/savepoint.rs:326` |
| A restart cuts both sinks and then calls `restore_sidecar` with the committed length, or 0 | `exec.rs:699` to `:701`; trait at `mod.rs:377` to `:399` |

One detail matters to a builder: `crates/nanocrick-core/src/restore.rs:23` seeks to the record before the offset, pulls it, and seeks again, all before `restore_sidecar`. SETTLE-101 covers this. The record index after a restart is the target of that last `seek`. The text does not say so; a builder who starts again at 0 writes wrong entries (I planted this, and it shows).

Sketch against the real trait. `batch` has the length of the largest `buf`, `list.take` gives the resolved record and appends 32 bytes to `fresh` for a new entry.

```rust
impl<S: Source, N: Storage + Send> Source for Resolver<S, N> where N::File: Send {
    fn pull(&mut self, buf: &mut [WireRecord]) -> Result<usize, NcError> {
        if self.at == self.n {
            let want = buf.len().min(self.batch.len());
            self.n = self.inner.pull(&mut self.batch[..want])?;
            self.at = 0;
        }
        let mut out = 0;
        while self.at < self.n && out < buf.len() {
            let r = self.batch[self.at];
            buf[out] = if self.live { self.list.take(r, self.index, &mut self.fresh) } else { r };
            self.at += 1; self.index += 1; out += 1;
            if self.live && r.status_flag == status::CHECKPOINT { break; }
        }
        if !self.fresh.is_empty() {
            self.numbers.write_at(&mut self.file, self.length, &self.fresh).map_err(|e| NcError::io("numbers.bin", e))?;
            self.numbers.sync_data(&mut self.file).map_err(|e| NcError::io("numbers.bin", e))?;
            self.length += self.fresh.len() as u64; self.fresh.clear();
        }
        Ok(out)
    }
    fn seek(&mut self, i: u64) -> Result<(), NcError> { self.at = 0; self.n = 0; self.index = i; self.inner.seek(i) }
    fn len_records(&self) -> Option<u64> { self.inner.len_records() }
    fn sidecar_offset(&self) -> u64 { self.length }
    fn restore_sidecar(&mut self, l: u64) -> Result<(), NcError> { self.cut_and_read(l)?; self.live = true; self.inner.restore_sidecar(l) }
}
```

By reading, it should compile: `WireRecord` is `Copy`, `Source` needs `Send` and gets it, the borrows are of separate fields, and `NcError::io` takes these arguments. I did not build it. It needs the bound `N::File: Send`, which `Storage` does not give and the text does not mention.

### 2. Kills and power cuts

My model, from the text alone: 6,000 runs with up to four kills each, 2,000 of them with power cuts, 0 wrong. The author's: 19,144 runs, 0 wrong, 13 planted defects all shown (rerun). Of 14 defects in my own model 13 show. The one that does not, a short file taken as it is, is harmless while the entries are synced before the commit.

Of 14 defects that I tried to plant in the author's model, 8 show. The rest:

- *Places without a number are forgotten at a restart:* a real fault that his kill streams do not show. Example N16 does.
- *The cut is not synced; entries behind an END; a short file taken as it is; two writes instead of one:* harmless as far as I can see, since the length in the image decides.
- *Checksums are not checked:* not in his kill model at all; N17 has it.

So the restart as designed loses nothing.

### 3. The misreadings that VN1 to VN6 miss

I reran all 50 on the final streams: 50 shown by a stream and by an example, 16 called silent, as the author says. The third column is the same 16 judged with restarts.

| Misreading | Example | VN1 to VN6 with restarts | A cheap check |
|---|---|---|---|
| The file is not cut | N15, N17 | VN5 | none needed |
| The last entry is not read | N15, N16, N17 | VN2 to VN6 | C1 as well |
| A restart begins with an empty list | N15, N16 | VN2 to VN6 | C1 as well |
| A place without a number is free after a restart | N16 | VN2, VN3, VN6 | C1 as well |
| An entry without a number binds it after a restart | N16 | VN2, VN3, VN6 | none needed |
| The check digit is of no matter | N19 | silent | C2 |
| A number has to be the one that version 12 computes | nearly all | silent | C2 |
| A damaged request is resolved | N18 | silent | C3 |
| The record leg goes to the account's own slot | N10 and 14 more | silent | version 12's own checks on resolved records |
| The value is judged on the record as it came | N01 and 6 more | silent | the same |
| The card's own number is a token | N09 and 11 more | silent | the same |
| A short file is taken as it is | N17 | silent | the start refuses (RUN-249); no matter of a stream |
| A missing file is an empty one | N17 | silent | the same |
| The checksum is not looked at | N17 | silent | the same |
| The last four bytes of an entry are not looked at | N17 | silent | the same |
| Version 12 reads drawn numbers | N20 | silent | the comparison of 12 and 21 |

The three checks, which I ran against these misreadings and against the right program, where none gave a false alarm on 11 streams:

- **C1, on file against table, at a barrier and at a start:** committed length / 32 = the accounts with `status` 1 plus the credential words that are not 0. It follows from VN2 and needs no ingress, so `start` can do it in one pass before the engine runs. I recommend it for the start.
- **C2, with the ingress, the counterpart of VN5 for creations:** no accepted `ACCOUNT_OPEN` or `CREDENTIAL` has a number of a wrong form, and none that is right in everything is a dead letter with reason 11. I recommend it as a part of VN5.
- **C3, with the ingress:** a dead letter that the host refused is the input record, but for bytes 45 to 47.

### 4. The four settled statements

- *The wrapper returns records unchanged:* SETTLE-078 is bounded. **RUN-129 and RUN-069 are not (B3).** The sentence on calling each wrapper once is a fifth settled thing that was reopened without being named (B2).
- *Nothing outside the table matters:* `engine/engine-design.md` §1 names the exception. In order.
- *Egress and dead letters repeat the input:* `rules/rules-design.md` §3.5 is bounded (with the wrong section number, item 7).
- *A `CREDENTIAL` is judged once:* OPS-140 and 143 say it. In order, but for item 5.

By script: 3,174 lines became 3,335; none is gone, no marker changed, 128 were reworded. 98 of these only add 21 to a list of versions, 10 turn "or higher" into "to 20", and I read the other 20. Each only bounds or corrects. The 13 lines that end at 20 are right to end, and each has a counterpart.

### 5. Unknown number: a dead letter, no answer

This is less of a departure than the text makes it. In the card year no declined request is ever answered on egress: only approvals are written there, and a decline is remembered in the account's log. What a stranger's request lacks is the memory, not a message.

An answer would need four things. A place that remembers it, since a repeated request must get the same answer. An operator that owns this place: `card.edge` can only reject and owns no byte. The response code 14, the last free one, which the coordinator holds. And an exception to V17, which counts egress against approvals.

In life a stranger who is told "invalid card number" learns that the number is not in use, and one who is told anything else learns that it is. Silence tells him the same thing here, since a known number is always decided. So the fork gives a stranger nothing more and nothing less. What is lost is the count: nobody sees how often numbers were tried.

The flood is bounded where it matters. A request adds no entry, and the file never exceeds 128 × A bytes. Dead letters grow by two records for each request, as with any rejected record.

### 6. Tokens under it

`lines` passes on both texts with the changed patterns. `facts` passes on this branch (138 places, 230 numbers and names) and fails on version 12's text at one of the three patterns (item 9). Drawn numbers can collide by chance only among one issuer and class, in 10^8 numbers. The world draws again when a number is taken (WORLD-657), and a collision that an attacker makes is N07: the first account keeps the number.

### 7. W1 to W23 on a version 21 stream

I judged `resolved` (3,919 records, 1,504 requests, 149 without an account) with my own judge: W2 to W24 all hold. W1, which is about the bytes of the generator itself, I could not judge without the generator.

### 8. No change into version 21 in mid-year

The reason is sound: accounts opened before the change would have no number, and nobody could pay with them. It agrees with the decision page of `cc/year-change-text` (14d2f2ed), whose table has the row "Card numbers, no" with the same reason, and with its criterion.

### 9. Meeting the neighbours

The author's table leaves out four of the five branches that were asked for. Computed on the heads of 30 December, 19:26; all five conflict in at least nine files.

| Branch | Ids in both | Also taken twice |
|---|---|---|
| `cc/entry-text` 8f05f75f | 90: PROOF 46, WORLD 31, RUN 5, OPS 4, SETTLE 4 | mutation kinds 85 to 90; draw concerns 22 and 23; defective subject D40; sections engine §13, world §17, proof §19 |
| `cc/year-change-text` 14d2f2ed | 9 RUN, 245 to 253 | |
| `cc/v13-text` c73777bb | 6 SETTLE | |
| `cc/standin2-text` f0e62f16 | 3 SETTLE | |
| `cc/openings-text` 752a3bb9 | 2 SETTLE | |

`cc/entry-text` stands on the same base, so whichever goes second has to renumber more than half of its lines. It should be decided before code lanes write `@spec` comments.

## Places where the text is silent

- Where `numbers.bin` lies when `assemble` is called without `start`, who opens it and when, and what happens if it is missing there. SETTLE-104 speaks of a file that is shorter.
- That the record index continues from the last `seek`.
- The bound `File: Send`.
- The order of the new start checks within a step (item 6), and the place of the second `storage` call (B2).

## Forks, for somebody who knows payments

1. **A second issue with another number: the first counts.** Follows version 12. A specialist will object that a reissue normally replaces a number. The text says so, and entries that never change are what makes the restart simple. I would keep it.
2. **An end with another number of the class ends the token.** Defensible, since the message names account and token. A specialist would rather see a mismatch reported. The cheap half-way is a count in the `run` summary.
3. **One number for two accounts: the first keeps it.** It cannot happen at a real issuer. The second holder's purchase is charged to the first (N07), which a specialist will find alarming. It should be read as an attack, and the text says that.
4. **An unknown number uses up nothing.** Right: there is no account to charge the try to. It follows the ruling.
5. **A short file is refused, not rebuilt.** Right, and cheap to reverse. Rebuilding would hide a missing sync.

The four main decisions (drawn digits, own file, entries never change, dead letter without an answer) follow the rulings. The most expensive to reverse is the last, because it needs a place for strangers.

## What I ran

| Check | Result |
|---|---|
| My model against N01 to N22 | 385 comparisons, 0 differ |
| My model against version 12's 40 examples | 1,073 comparisons, 0 differ |
| The author's two models against mine, 240 random streams of my own | 58,604 records, 6,785 barriers, 2,166 entries, 0 differ |
| My kill model | 6,000 runs, 0 wrong |
| Author's `examples`, `raised`, `twelve`, `bits`, `planted`, `vectors` | as the author states |
| Author's `compare 60` | 0 differences, 0 violations, 5,348 restarts |
| Author's `numbers_kills.py 6` | 19,144 runs, 0 wrong |
| Author's 50 misreadings | 50 of 50 shown |
| Author's `numbers_docs.py` | `lines` and `facts` ok; `planted`: 93 changed, 0 not noticed |
| Author's `numbers_world.py` | kinds 76 to 93 behave as §17.6 says for W24 |
| `tokens_docs.py` on the branch | `lines` and `facts` ok |
| My judge, W2 to W24 on `resolved` | all hold |

**How independent are the author's two models?** The list, the settling of places and the file are written twice, in different ways. Everything behind the resolver is version 12's pair of models, so a fault there would be in both. My model shares nothing with either. The kill model reuses model A's resolver.

**My planted errors: 48 in the author's work** (13 in model A, 14 in the kill model, 21 in the documents) and 14 in my own model. In model A, 7 of the 13 were noticed. One of the other six, resolving after the END, is harmless, because the engine applies nothing there. What nothing of the author's noticed, and is a real fault:

- *The issuer in a number is read modulo 100.* `I` may be 65,535. No example, vector or stream has more than 4 issuers.
- *Only the low 32 bits of a number are compared.* No test has two numbers that agree in them.
- *Settled places are mixed up between accounts 7 apart,* and *an opening settles the next account when there are more than 9.* Vectors and streams have at most 9 accounts; my own streams missed these too. `resolved` has 16, but no model test of the author's uses it for this.
- *A creation with a time outside the year settles its place,* though it is rejected. N08 and N19 have other rejected creations, not this one.

One row in N19 with an issuer above 100, one pair of numbers equal in the low 32 bits, one creation outside the year, and one stream with 20 accounts would close all five.

Of 21 changed facts in the documents, his checks report 9. Unnoticed: the version count in a table row, the exit code of `CARD-E-NUMBERS` in the engine design, "read from offset 0", "above `128 × A`" and "32 times the number of entries" in the engine lines, the limits 50,000,000 and 49,999,999 in the world leaf, "at least five numbers", "becomes `N`" in kind 88, "`d2 mod 24`", a case number in the proof table, and the figure in fork 4. The requirement lines on the file length are the ones worth adding.

## Rust

No test was run by me: see below. Two tests read a document, `tests/proof-errors.rs:164` and `tests/proof-core/versions.rs:606`, as the author says; I found no third. To the author's list of places for the builders I add:

- `gym/card-year/src/proof/compare_cmd.rs:307` to `:325` (`Taps`, panics at a second call), `src/run/options.rs:65` (the comment "once"), `tests/run-start.rs:1713`.
- `gym/card-year/src/proof/rundir.rs:176` and `:192` (`RESULT_FILES`, `RESULTS`), `src/run/start.rs:23` (`WRITTEN`).
- `gym/card-year/src/proof/compare.rs:692`: the table of header fields. `slab_write_offset` is compared there already and stops being 0.
- `gym/card-year/src/proof/life.rs:223`: builds `Seams` as well. The other places that do are in the author's list.

## Outside sources

- *Confirmed:* response value 14 means an invalid card number, among the values in rule 2.7.1 of the network's transaction rules of 9 June 2026.
- *Confirmed:* the section on declined purchases without a card lists 14 among the values after which the merchant may not send the same purchase again with the same number and expiry date.
- *Confirmed:* the network's own service maps a token to the card number (Appendix C of the same rules).
- *Silent:* everything about the list, its file and its refusals. The text rightly calls these house rules.

## What I did not verify

- **`cargo test --test proof-core --test proof-errors` did not run.** The tests were built, and my run waited for the machine lock from 18:59 behind about twenty others. I stopped my own waiting job when the rest was done.
- The wrapper sketch was not compiled.
- W1; and of the mutation kinds in B1 only 14 was run, the others were read.
- The framework in which the networks describe tokens was not opened, by the author or by me.
- The machine was under a load of 45 to 57 throughout. Nothing here is a timing.

My model and the programs for every figure above are in `model/`, with a `README.md`.

## Second look

31 December 2026, head `98b5c0b0` (three commits after `35c0a5a0`). The programs are in `model/second-look/`; laid over `model/`, they run. Everything here ran on 31 December after 13:50, and no suspend fell into it.

### Verdict: MERGE

Code lanes may start from this text **once it is joined over the final versions 10 and 12** (`cc/fop-text` `7d730d73`, `cc/v12-text` `e80b6235`), and not from the branch as it stands. On the branch, version 12 still answers a wrong value with code 8, so `NUMBER-004`, `NUMBER-028` and `OPS-140`, which rest on version 12, contradict the new `NUMBER-050`. The author says so, and the join removes it. The join also has to add one sentence (below) and to renumber two lines.

### The blocking findings

| | State |
|---|---|
| B1 | **Closed.** World §17.6 gives each of the 75 kinds a reading, `WORLD-676` binds it, and `WORLD-151` is in the table of exceptions |
| B2 | **Closed.** `RUN-121` ends at 20, `RUN-256` gives the order with the second `storage`, engine §5.1 says it, and `compare_cmd.rs` is in the builders' list |
| B3 | **Closed.** `RUN-069` and `-129` end at 20. `RUN-257` says what still holds on each side of the resolver |
| B4 | **Closed.** `PROOF-1535` and `-1536` and `WORLD-678` put the name into every list, and at every version where no manifest is there. `PROOF-1484` lost its half sentence |

**B1, my sample.** I wrote the edits of twelve kinds from the words of the text, without the author's program, and judged them with my own judge: 5, 14, 16, 17, 18, 19, 20, 31, 61, 66, 70 and 74, twelve targets each. All 144 applications break every property that the table names. My counts of targets are plausible beside the text's conditions (for example 1,355 requests that find their account, 494 of them cleared). `resolved` itself breaks none of W2 to W24 and has 3,922 records, 149 requests without an account, 107 refused and 512 dead letters, as the text says.

### The changed rule: a wrong value is a dead letter with its account

I changed one line of my model from the text. All 23 examples then agreed at the first run: 421 comparisons, 0 differ, with the reworked N09, N16, N18 and N19 and the new N23 among them. The number of dead letters that `run` expects (`PROOF-1538`) is exact, because `WORLD-667` counts no request twice.

**The order is right, and it is the only possible one.** The value covers the account, and without the number there is no account to compute it for.

**What a sender without the key learns** (`model/second-look/closed21.py`):

| He sends | Nobody's number | A number that exists |
|---|---|---|
| any wrong value | dead letter | dead letter |
| a claim (typed, online) | dead letter, no answer | an answer: approved, or a code |

- *From a wrong value he learns nothing.* Reason and operator are the same, and neither case sends anything out. This is the answer of the tokens text.
- *From a claim he learns more than at version 12.* There a wallet token gets 9 whether or not it was ever issued, and tokens §5.3 concludes that he learns nothing about it. At 21 a token that was issued gets 9 and one that nobody has gets silence, so he learns that it exists. He cannot use it. **Here the two texts answer differently, and neither says why.** It follows from "no account, no answer" and is no fault of the rule. *Smallest change:* one sentence in `card-numbers-design.md` §5.3 or §9, and "at version 12" in the sentence of `tokens-design.md` §5.3.

**What "with its account" gives away.** Nothing to the sender. Whoever reads the dead letters sees which account a tried number belongs to, and by `domain_id` whether a number exists. The input, egress and `numbers.bin` hold the same pairs, and §9 says that the numbers are no secret there. In return the bank can see whose card is being tried. I would keep it.

### The five model faults

| Fault | In model A, my program | In model B, the author's planted misreading |
|---|---|---|
| Only the low 32 bits compared | N18, a vector, two streams | N18, stream `wide` |
| Places seven apart mixed up | N23, two vectors, a stream | N23, `wide` |
| An opening settles the next account | N23, two vectors, a stream | N23, `wide` |
| A creation outside the year settles its place | N19, a vector | N19, `wide` |
| The issuer read modulo 100 | nothing | N19, `wide` |

**All five are noticed now.** The last one shows nothing in model A because my plant is harmless there: the same line builds the number again with the full issuer and compares. The author is right, and I had called it a fault wrongly for that model. The gap in the tests was real and is closed.

### The order of the author's runs

**VN5's last condition could not change a kill or a mutation result.** `numbers_kills.py`, `numbers_mutations.py` and `numbers_world.py` never call the invariants: the first compares outputs, the others judge W2 to W24. The condition can only add a report. By reading, none of the ten misreadings called silent leaves a dead letter that it would report, so the table of mutants stands as well. I did not run the misreadings again.

My own runs at the final head:

| Run | Result |
|---|---|
| Kill model, new seeds | 1,000 runs, 333 with power cuts, 0 wrong. 1,149 restarts found a tail |
| The author's two models against mine, 100 new streams | 21,691 records, 2,340 barriers, 955 entries, 0 differ |

### The other findings and the forks

| Finding | |
|---|---|
| 1, five wrong rows | accepted; the judge plays with restarts now |
| 2, C2 and C3 in VN5 | accepted |
| 2, C1 at the start | **refusal accepted.** VN2 says the same at every barrier, and the checksums catch a damaged file |
| 3, 4, 5, 6, 7, 10, 11 | accepted as fixed |
| 8, `WIRE-083` | accepted; still a long line, but it says one thing |
| 9, changed patterns of `tokens_docs.py` | accepted; they belong to this branch |
| Checksums in the kill model | **refusal accepted.** A kill damages no synced byte |
| Silent places (index, `File: Send`, `assemble` alone, order of checks) | accepted: `SETTLE-108`, `-109`, `RUN-256`, `-258`, engine §13.4 |
| Changed facts that nothing noticed | accepted on the author's word; I did not plant them again |
| Fork 1, a second issue: the first counts | keep |
| Fork 2, an end with another number | keep; the middle way is named |
| Fork 3, one number for two accounts | keep, as an attack |
| Fork 4, no answer to an unknown number | keep; still the one to show a specialist, now with the point on wallet tokens above |
| Fork 5, a short file is refused | keep |

### For the joining step: the leap of sixteen numbers

The entry-limits text (`3282300a`, version 20) drops a request without a proof whose number is 16 or more above `network_next`, and leaves no trace of it (`ENTRY-059`). At version 21 two kinds of request take a number and never reach that count: those that find no account, and those that are refused for their value. Sixteen of them in a row would put the account's next honest claim out of reach, until a proven request comes. The join must decide four things. First, whether this price is accepted at 21 and stated beside the sixteen lost requests of the entry text, or whether the resolver's dead letters should count for something. Second, whether a well-formed stream may contain such a gap: the entry text says that no request of one is out of reach because the numbers follow each other (W10), and version 21 loosens W10. If not, the generator has to prevent it; the author found two drawn streams, seeds 3 and 28, that have one. Third, what kind 18 names: it moves a request 16 to 31 numbers up, and one without a proof is then dropped, so W10 still breaks but the outcome and the counts change. Fourth, which version the twin of `NUMBER-004` and `-028` belongs to: with 20 below 21 it can no longer be 12.

**Ids at the join.** `WORLD-645` and `-646` are now taken by the final version 12 text as well. With `cc/entry-text` there are 95 ids in both, with `cc/year-change-text` 9.

### Not verified in this second look

- No Rust was run. No `.rs` file changed, and the two passages that Rust tests read, proof §6.6 and the world lines on the scale `release`, are the same bytes as in the base.
- I did not build the joined tree. The verdict rests on reading the final lines of versions 10 and 12 that bear on this rule.
- Of the 75 kinds I sampled twelve. I did not judge W23, and W15 and W1 not at all.
- The seeds 3 and 28 and "at most 10 above" are the author's figures.

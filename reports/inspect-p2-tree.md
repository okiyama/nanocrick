# Inspection, Phase 1 and 2: the card-year subtree as a whole

Read: the sub-HLD, the decision doc, the four leaves, the uncommitted edits to `docs/high-level-design.md`, `docs/intent/gym/hld-gym.md` and `AGENTS.md`, and the upstream documents. Paths below are relative to `docs/intent/gym/card-year/` unless they start with `docs/` or are `AGENTS.md`.

**Result: 8 blocking, 16 non-blocking, 4 forks.** Seven of the eight blocking findings involve `world/world-design.md`. That leaf is written against a different id plan, leg payload and oracle interface from the one the rules leaf states. Rules, engine, sub-HLD and decision doc agree with each other on every shared fact checked except those listed.

## 1. Shared facts

"—" means the document is silent. **Bold** marks a statement that contradicts the owner.

| Fact (owner per sub-HLD) | sub-HLD | decision doc | rules | engine | world | proof |
|---|---|---|---|---|---|---|
| Record kinds (rules) | not enumerated | messages only | 4: `ACCOUNT_OPEN`, `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING` | the same 4 | opening, request, clearing; same meaning | "authorization, approval leg", "clearing, final"; compatible |
| Legs per authorization (rules) | 2 | 2 | 2, decide first | 2 | "the rules leaf's order"; account leg, then approval leg | "several records" |
| Request number and its slot (rules) | "next `A × N`", one per request | — | per account: `approval(a, n)`, `n` in `0..N-1` (§2.4) | the account's block of `N` slots (§3.1, §4.1) | **global index `h = 0..H-1` over the whole stream** (§1.1, §4.4, W10) | by the rules layout |
| `slot_count` (rules) | `1 + 2A + A·C + A·N` by its table | — | `1 + A × (2 + C + N)` | the id plan's | **`1 + 2·A + A·C + H`** (§5.2, §9) | from the manifest |
| Window ordinal on a leg (rules) | — | — | none; rejected in §15 | none | **a leg field** (§1.1, W10, mutations 17 and 18) | — |
| `issuer` on `AUTH_DECIDE` (rules) | "an issuer number, checked" | — | payload 14, `1 + (a mod I)` | test 1 of the decision | **never mentioned** | — |
| Run parameters (rules for the run, world for the generator) | `A`, `C`, `N` | — | `A`, `START_DAY`, `DAYS`, `N`, `I`, `RUN_TAG`; `C` derived | the same set | `accounts`, `start_date`, `end_date`, `P`; **no approvals per account, no issuers; `N` = candidates per day** | named world sets |
| Range (rules) | — | — | `DAYS` 1 to 3,660 | per rules | **up to 2000-01-01 to 2099-12-31** | — |
| Settlement period | 1 virtual hour | 60 min | `P`, a generator parameter | — | `settlement_period_s` = 3600 | — |
| Timestamp unit | — | — | ns since 1970 | ns | ns through rules codecs; draws in ms | — |
| TICK placement and number (rules §9) | per virtual hour | — | `START_NS + k·P`, `sequence_id = k + 1` | tick id unused | same instants; "consecutive", "the rules leaf's numbering of windows" (rules numbers TICKs, not windows) | — |
| CHECKPOINT placement and number | — | — | after each 00:00 TICK, 1, 2, 3, … | same | same, `1 … D+1` | `sequence_id = g` |
| Request beyond the decision log | "at most 16 decisions per window" | "limited by the log" | dropped, later `UNLOGGED` (15) | per rules | suppressed, never written | — |
| Window (rules) | between two steps | same | records between effective TICKs; "never its timestamp" | per rules | **an interval of time; "a timestamp alone decides its window"** | — |
| Well-formed stream (rules §9; checks in world §7) | owner named | — | each clearing names an *approved* request | — | W14 cannot check approval, and says so | per rules |
| Manifest file name | `ingress.bin`, "manifest" | — | — | **`manifest`** | **`NAME.manifest`** | **`ingress.manifest`** |
| Who writes / checks the manifest | world owns / engine binds | — | — | checks, exit 65 (§5.4) | writes; **regenerates on mismatch** (§5.4) | `run` refuses, 65 (§2.2) |
| Stream identity / run tag | run tag: engine | — | `RUN_TAG` in WORLD | first 8 bytes of SHA-256 of the manifest, in the WORLD slot | identity = SHA-256 of the manifest, **recorded beside the savepoint; "a savepoint does not itself record which stream it came from"** | identity = SHA-256 of the manifest |
| Oracle constructor | — | — | — (targets `oracle/`, states no interface) | — | **`new(accounts, statements_per_account, settlement_period, approval_capacity)`** | **"from the slot plan and parameters of the manifest"** |
| Oracle `push` result | — | — | — | — | `Outcome { egress, dead_letter }` | the same content |
| Oracle slot access | "predicts every slot" | — | — | — | — (area "account" reads "the model's statement slots") | `slots`: whole region as bytes |
| Oracle ownership | package table only, no leaf | — | in Targets | — | states an interface | states an interface |
| Exit codes | — | — | — | 0, 1, 64, 65, 66, 70, 74, 78 | 64, 70 | the same **plus 2** |
| Stream not ending CHECKPOINT, END_OF_STREAM | — | — | valid, outcome defined | accepted; "every stream must be resumable, hostile ones included" | valid | **refused, exit 65** |
| Expected epochs of a mutated stream | — | — | — | **from the oracle** (§5.5) | manifest counts | **from the manifest** (§1, §2.2) |
| Digest | SHA-256 over egress, dead letters, export | — | — | — | — | the same, with length framing |
| Layout / profile ids | `0xA0` / `0x8020` | — | `0xA0` | `0xA0` / `0x8020` | "the card year's layout id" | — |

`hld-gym.md`, `AGENTS.md` and the HLD agree with the sub-HLD on packages, binary, ids, prefixes and digest.

## 2. Findings

### Blocking

**B1. Two id plans.** `world/world-design.md` §1.1, §3.2, §4.4, §5.2, §6, §7 W10, §8, §9.
World: "The number of an authorization request, `0, 1, 2, …` in stream order … It selects the request's approval slot"; "`slot_count = 1 + 2·A + A·C + H`". Rules §2.4: "`approval(a, n) = 1 + 2A + A × C + a × N + n`", "`slot_count = 1 + A × (2 + C + N)`"; rules §15 lists the dense range as rejected. A generator built to world §5.2 addresses slots that `card.edge` rejects. The statement in world §8 that a stream from another seed "nearly always has another `H`, so restore already refuses it for its `slot_count`" is also false under the rules plan: two seeds with equal parameters have the same `slot_count`, so only the run tag separates them.
Owner: rules. Fix in world: number requests per account, use the rules formula, and correct the "Wrong stream on resume" paragraph, the scale formulas and W10.

**B2. World gives legs a window ordinal and leaves out the issuer.** `world/world-design.md` §1.1, §4.4, W10, mutations 17 and 18.
Rules §3.2 lists the payload: `account_slot`, `approval_slot`, `merchant`, `mcc`, `issuer`, then zeros. There is no ordinal, and §15 rejects "a window ordinal on both legs". Mutations 17 and 18 edit a field that does not exist. World never says which issuer a request carries; a zero would be declined as `DECLINED_NO_ROUTE` (rules §5.3, test 1). No mutation produces a request beyond the log (rules §5.2, row 2) or a wrong route.
Owner: rules. Fix in world: state the issuer value `1 + (a mod I)`, drop the ordinal as a field, and replace mutations 17 and 18 by edits of `approval_slot` (beyond the log; repeated number) and one of `issuer`.

**B3. The manifest cannot supply the run parameters.** `world/world-design.md` §2.1, §2.2, §6.
Rules §2.1 needs `N` (256) and `I` (4). Engine §5.2 says the manifest holds "every run parameter", and engine §5.4 step 3 derives the slot plan from the manifest's parameters. World has neither parameter and uses the symbol `N` for `candidates_per_day`. World also says `year` "differs only in `end_date`". With `N` = 256, its highest activity class (4,000 purchases per 1,000 account-days, about 1,460 a year) exceeds the block, and world does not say what then happens. World accepts any range from 2000 to 2099; rules accepts at most 3,660 days.
Fix in world: add both parameters, with a value of `N` for `year`; rename its own `N`; say what happens to an attempt when an account's block is full; restrict the range to the rules' bounds.

**B4. The oracle has two interfaces and no owner.** `world/world-design.md` §4.5, `proof/proof-design.md` §9, `rules/rules-design.md`, `card-year-design.md` §3.
World: "`Model::new(accounts, statements_per_account, settlement_period, approval_capacity)`". Proof: "a `Model` made from the slot plan and parameters of the manifest … and `slots`". Neither passes `RUN_TAG`, which the model needs to predict WORLD bytes 0 to 8. World's list lacks `START_DAY`, `DAYS`, `N` and `I`, and contains a settlement period that no rule reads. While the generator runs, the manifest does not exist, so `RUN_TAG` is not yet known; no document says what the generator passes. The sub-HLD assigns the package to no leaf; only the rules leaf's Targets line names it.
Fix in rules (Targets already include `oracle/`): one short section with constructor (`A`, `START_DAY`, `DAYS`, `N`, `I`, `RUN_TAG`), `push`, `Outcome` and `slots`, and a sentence that any non-zero tag serves the generator because the tag influences no outcome. World and proof then refer to it, and sub-HLD §3 names the owner.

**B5. Three names for the manifest file.** `engine/engine-design.md` §5.3 ("`ingress.bin`, `manifest`") and §5.4 ("`manifest` and `ingress.bin` exist", exit 66); `proof/proof-design.md` §2.1 ("`ingress.manifest`"); `world/world-design.md` §5.4 ("`NAME.bin` … `NAME.manifest`").
An engine built to its own text exits 66 on every directory proof writes. World with `NAME` = `ingress` matches proof.
Engine §5.3 and proof §2.1 both define the run directory, and the sub-HLD does not say which leaf owns it. Fix in engine: use `ingress.manifest`.

**B6. World denies the binding that engine specifies.** `world/world-design.md` §6.
World: "A run records the identity beside its savepoint and refuses to resume under another one. A savepoint does not itself record which stream it came from". Engine §5.2: "Settlement writes `RUN_TAG` into the WORLD slot … A savepoint therefore names its stream itself, wherever its files are copied"; engine §7 rejects "a file beside the savepoint".
Owner: engine. Fix in world: delete the two sentences and refer to engine §5.2.

**B7. The coverage floor of `hostile` cannot be met.** `proof/proof-design.md` §3 against `world/world-design.md` §8.
Proof: a test asserts "that `hostile` contains every DLQ reason the rules define". Rules §3.3 and §3.4 define reasons 1 to 11. World's mutations reach three: 4 (the three `corrupt_…` kinds keep a stale CRC, and the CRC is checked first), 8 (`slot_out_of_plan`) and 11. Nothing produces 1, 2, 3, 5, 6, 7, 9 or 10 with a valid CRC. Claim R10 ("with the right reason") rests on this.
Fix in world: add resealed mutations for status, reserved fields, layout, control-record zero rule and repeated CHECKPOINT number. The alternative of narrowing proof's sentence would leave eight reasons unattacked and would need a row in proof §13.2.

**B8. Engine accepts a stream that proof refuses (fork 1).** `engine/engine-design.md` §5.4, §7; `proof/proof-design.md` §2.2, §16 request 6.
Engine §5.4 lists the start checks in order without any check on the end of the stream, and says "Every stream must be resumable, hostile ones included". Proof §2.2: `run` "refuses with exit 65 when … the last two ingress records are not a CHECKPOINT followed by END_OF_STREAM". Rules §1: "Any sequence of 128-byte records is a valid input". Proof request 6 concedes that world's `split_by_checkpoint` can produce such a stream.
Reading (a): the refusal is a guard of the command, and the engine leaf's library function still accepts the stream. Reading (b): every start obeys engine §5.4, and proof adds a refusal that engine excludes.
Smallest fix, in proof §2.2: say which reading holds. Under (a), also say that `run` is narrower than the pipeline and how such streams are still tested. World must in either case answer request 6.

### Non-blocking

**N1. Words defined twice.** Sub-HLD §7 says each word is "defined once". World §1.1 defines *message*, *leg* and *window* again, and its *window* is an interval of time where rules §1.1 says "Position in the stream decides a record's window, never its timestamp". World §11 says "a timestamp alone decides its window". The two coincide only on well-formed streams. Fix in world: remove the three rows and qualify the §11 sentence.

**N2. The word table is incomplete.** Sub-HLD §7. *Stream identity* is missing, and world §6 and proof §2.1 both define it. *Barrier* is assigned to proof, which never defines it; rules §7 defines "every barrier" and relies on it. *Resume point* is assigned to engine §5, which uses it in §5.5 without a definition. Fix in the sub-HLD: add stream identity (world), move barrier to rules. Fix in engine: define resume point in one clause.

**N3. Two exit code lists.** Engine §5.6 (its facet `RUN` owns "exit codes") lacks code 2, which proof §2 defines. Fix in engine §5.6: say the table covers a run and that proof §2 adds 2 for the attack suites.

**N4. Start checks in two leaves (fork 2).** Engine §5.4 gives an ordered list; proof §2.2 repeats two of its checks and adds two. World §5.4 adds: a stream whose length or SHA-256 does not match its manifest "is generated again". Reading (a): that applies to `generate` only. Reading (b): it applies to `run` too, which "generates when needed" (proof §2), so a damaged ingress is silently replaced and not refused with exit 65. Fix in world §5.4: name the command it applies to.

**N5. Expected epochs of a mutated stream.** Engine §5.5: "come from the oracle". Proof §1 and §2.2: from the manifest, "less the `corrupt_checkpoint` mutations applied". Both should give the same number. Fix in engine: refer to proof.

**N6. Landing order and world §10 differ (fork 3).** World adds "eight acquirers" with stand-in (area 2). Sub-HLD §6 brings acquirers in area 9 and says settlement positions "land with the first area that needs a second party". Reading (a): positions land with area 2. Reading (b): acquirers in area 2 are only labels. World also lists "four issuers" as new, although `I` = 4 is in the slice, and has no row for areas 6 and 9 or for "more accounts" in area 5. Fix in world §10.

**N7. The tension with incremental commits is stated but not tied to its tenet.** See §3, tenet 3. Fix in the decision doc: name the tenet at C7 and in Selection ("taken against …").

**N8. "Proof on a laptop" and the long tier.** See §3, goal 6. Fix in the sub-HLD §1 or §9: one sentence saying which claims the fast tier carries and which rest on the long tier.

**N9. Option C omits a precedent in this repository.** Decision doc, option C, fails G2 because a log-first source is "an exactly-once protocol of the application's own". `docs/intent/zoo/zoo-design.md` §2.5 specifies a log-backed source that is synced before each CHECKPOINT and replayed on restore, and calls it restorable. The distinction exists: the zoo logs viewer commands, while option C would log consequences that a replayed TICK derives again. A cold reader who knows the zoo would reopen the question. Fix: one sentence in option C.

**N10. The 60-minute limit (fork 4).** Decision doc, "What it obliges": "A 60-minute limit … is reported for Mastercard's Transaction Processing Rules, rule 2.11.2, a source not opened in this work." Sub-HLD §8 says such sources are cited "never for wording, field paths or numbers presented as the source's"; its table then lists this very use. Reading (a): "is reported" makes it a hedged report, which is allowed. Reading (b): a rule number and a figure are what the grade forbids. Not counted as an over-claim, because the passage states its grade. Fix: remove the sentence from the decision doc, or add the exception to the grade's definition in the sub-HLD.

**N11. Facts without a registry entry.** Sub-HLD §8. (a) World §4.2 uses real merchant category numbers (5411 grocery, 4511 air travel); the standard behind them is not registered. (b) Sub-HLD §8.2 states that a court vacated the 2024 late-fee rule, with a docket number but no link or grade. Fix in the sub-HLD: two rows.

**N12. Proof's sample report contradicts the rules layout.** Proof §9 shows "`remaining_hold` bytes 24..32" on an approval. Rules §4.6 has `hold`, a `u32` at 52; bytes 24 to 32 are reserved. With the `golden` parameters (A = 40, C = 1, N = 256), slot 1207 belongs to account 4, not 12. Fix in proof.

**N13. Scope of the egress count.** Proof §8 gives the relation between approvals and the egress offset for "a well-formed stream". Rules V17 holds at every barrier of any stream, so proof would skip a check on hostile streams that the rules provide. Fix in proof.

**N14. HLD §5 and its diagram.** `docs/high-level-design.md`. (a) "`gym/` measures the crate in isolation" stands directly before a proving ground that does not; `hld-gym.md` now has two kinds. (b) "an attack on every claim" overstates proof §13.2, which lists claims with no attack yet. (c) The Approach now says `gym/` depends on `conformance/`, but the diagram has only `CORE --> GYM`. Fix: "`gym/fraud-velocity` measures …"; "an attack for each claim it makes"; add `DST --> GYM`.

**N15. `hld-gym.md`.** (a) The column head "Milestone (HLD P4 Gym)" now covers a P7 row. (b) The fraud row says "topological-upgrade benchmark gap" while HLD P4 says "implemented"; this predates the edit but is stale in an edited file. (c) §3: "The leaves are drafted, inspected and implemented by different hands" tells who drafted what. Fix: "Milestone"; correct the status; keep only the separation that the design requires, that the oracle's author does not read the engine side.

**N16. Wording that depends on a moment.** "Not opened in this work" (sub-HLD §8, rules §13, decision doc) refers to an effort the reader cannot see; "not opened" is enough. Proof §13.2, "Every run so far is on one WSL2 machine", reports history before any run is recorded; "The reference machine is one WSL2 machine" says the same as design.

Outside the inspected files: `README.md` line 107 describes `gym/` as "benchmarks of the crate in isolation".

### Forks

1. B8: does `card-year run` refuse a stream the pipeline accepts, or must it accept every stream?
2. N4: does world's "generated again" apply to `run`?
3. N6: do acquirers, and so settlement positions, arrive with stand-in or with area 9?
4. N10: may a source graded "not opened" carry a reported figure?

## 3. Tenets, goals, non-goals

"Acknowledged" means the subtree itself states the tension.

| Tenet | Result |
|---|---|
| Mechanical sympathy over schema flexibility | Holds. 128-byte legs, 64-byte slots, decision on one slot. The cost, two records per authorization, is acknowledged (sub-HLD §2, decision A). |
| Bit-exact determinism over runtime ergonomics | Holds. Integer rules, disjoint masks, a static input file. |
| Bounded memory and atomic crash safety over in-place convenience | Tension. The tenet asks for *incremental* Merkle commits, and the HLD's integrity decision promises a barrier cost of `O(dirty)`. Here every commit after a TICK writes the whole table. The mechanism is acknowledged four times (sub-HLD §2, C7 and Selection, engine §4.4 and §8). That it cuts against this tenet is said nowhere (N7). |
| Hot-path isolation over integrated convenience | Holds. No strings; reports are rendered from the export. |
| Scale up before scale out | Holds. One process; option D is rejected. |
| Local deterministic proof over cloud-scale evidence | Holds, and drives the selection. The one attack that does not replay (`external`) is labelled so. |

| Goal | Result |
|---|---|
| One observable behavior across topologies | Holds and is tested. Engine also allows partition `1,2`, which the runtime's definition of a partition covers. |
| Applications bring their own records and state | Holds; the card year exercises it. |
| Zero steady-state hot-path allocation | Holds by design: engine §3.4 and §4.3. |
| Crash safety at any instruction | Holds as a target. Limits, power loss and altered sinks, are acknowledged (proof §6.4, §13.2, N2 of its §10). |
| Zero-ETL ingress | Not exercised; acknowledged in HLD §5, not in the sub-HLD. |
| Proof on a laptop ("every reliability claim is a `cargo test` that runs in minutes") | Partial tension. The fast tier meets it for each attacked claim at reduced scale. The full exhaustive sweep, external kills and mutants need `cargo run --release` with a budget of 2 hours. Proof §15 describes the tiers but not the departure from the goal (N8). |

| Non-goal | Result |
|---|---|
| Dynamic schemas on the hot path | Respected |
| Floating point; clock, host name or PID in engine files | Respected; enforced by proof's source scan. The manifest holds no time, path or host. |
| Live `mmap`, `fork()`, commit at EOF | Respected |
| Clusters, brokers, orchestration | Respected |
| Other language runtimes | Respected |

No tenet or goal is contradicted outright.

## 4. Remaining questions of the brief

- **Tree shape.** The sub-HLD carries architecture, ownership, landing order, sources and requests, and no requirement lines. Gaps in ownership: the oracle's interface (B4), the run directory (B5), the start checks (N4).
- **Decision doc.** The judgment can be re-run: gates and weighted criteria are stated, six options are described with consequences, the selection follows from them, and three triggers reopen it. Weak points are N7 and N9.
- **Source registry.** Every source has title, version, link and grade; hashes are given or marked as not obtained. No leaf cites an unopened source for more than message names; the exception is N10. The hashes of 1026.2, 1026.5, 1026.7 and 1026.52 were recomputed from the eCFR for the issue of 2026-12-22 and match. The text of 1026.5(b)(2) and 1026.7(b)(1), (2), (10), (11)(i)(A) supports the use the rules leaf makes of it.
- **Project-level edits.** Accurate and in the style of their surroundings, apart from N14 and N15.
- **Form.** No real bank, network or brand is a party, and no measured performance number appears. Proof's tier limits are labelled as budgets. The remaining points are N15(c) and N16.

## 5. Coverage

I looked hardest at the id plan, the leg payload, the oracle interface, stream binding and the mutation table, since the leaves meet there. I did not compare the engine contract the leaves rely on with `crates/` beyond reading the cited requirement lines, did not check proof's kill arithmetic or the known-answer CRC, and did not recompute the other ten regulation hashes. Skeleton code under `gym/card-year/` and edits to `Cargo.toml` and `Cargo.lock` appeared in the worktree during the inspection; I did not inspect them.

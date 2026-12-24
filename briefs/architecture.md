# Card year: architecture brief (coordinator's decisions, 23 Dec 2026)

This is the coordinator's design input for the subagents that draft the arrow. It is NOT an arrow
document and must never be cited from one. What the design needs from here is rewritten into the
HLD / sub-HLD / LLDs / EARS / decision doc as present intent, read cold.

## 0. Facts the design must respect (verified by recon, see ~/projects/card-year-run/recon/)

- Engine v1 (`engine-api.md`): one pipeline = one layout, one profile, one table of 64-byte slots.
  A record touches exactly the slot `domain_id` names. Operators read the record and the slot bytes
  they own, write owned slot bytes and one scratch byte, and return PASS / EMIT (last operator) /
  DROP / REJECT (operator 0, before any write; DLQ reason is always 11). Egress is the unmodified
  input record (status 0x02): one output bit per record. No record emission (ABI v2 is deferred).
- Only a TickHandler may read and write the whole table. A handled TICK is a full drain point; after
  it the whole table is marked dirty, so the next two commits write every page. The handler's writes
  must be a function of (tick id, tick timestamp, table bytes) only (NC-CORE-RT-083); continuity
  across a restore lives in slot bytes. Derived in-memory indexes are allowed if they equal a rebuild
  from the table; a hint from the source naming slots to re-read is allowed.
- CHECKPOINT records come only from the ingress stream; EOF never commits. `slot_count` and
  `profile_id` are the only things restore compares; restore does not bind a savepoint to the
  ingress content (recon finding: a different stream with a CHECKPOINT of the same epoch at the same
  position is accepted silently).
- `nc-rust`, `nc-conformance crash|matrix` and `nc_dst::scenario` are hard-wired to the reference
  chains. Reusable through public API: `Pipeline::builder()` with custom `Source`/`Sink`/`Storage`,
  `nc_dst::{SimWorld, SimStorage, SimSource, SimSink, FaultPlan, Trigger}`, `nc_conformance::cell`
  process helpers, `nanocrick::savepoint::export`.
- No engine change is made in this work. Anything the card year needs from `crates/` or
  `conformance/` is recorded as a cross-segment request in the owning card-year LLD (Open Questions)
  and in the night's report; the edit is left to the core lane (AGENTS.md, Parallel Agent Sessions).

## 1. The decision: intake operators + settlement tick, static seeded stream

A card payment touches more than one entity (the account's open-to-buy and the approval's own
record; later the ledger, the statement, settlement positions). Engine v1 gives a record one slot
and no output. The card year therefore splits the path the way card issuing itself is split,
real-time authorization and batch posting:

1. **Intake (operators, per record, real time).** Every message is one or more *legs*; each leg is
   one 128-byte record keyed to exactly one slot. The operator chain validates the leg, records it
   in that slot, and makes the one decision that must be immediate and causal: the credit decision
   on an authorization, taken on the account's authorization slot from fields that slot holds.
2. **Settlement (TickHandler, at TICK records, the batch window).** All cross-entity work: confirm
   approvals against the account's decision log, release holds, post clearing to the ledger,
   expire holds, accrue daily balances, cut statements, later settlement positions and dispute
   clocks. TICK records are part of the stream (virtual time; default one per virtual hour, with a
   CHECKPOINT after the TICK that closes each UTC day). The settlement step is a domain concept
   ("effects apply at the next settlement step"), not an engine detail: the rules state for every
   message what happens at intake and what happens at settlement.
3. **Provisional accumulators, authoritative ledgers.** Operators keep per-window provisional
   fields in the slot they are given (for example `holds_window`, a 16-entry nibble decision log
   indexed by the request's per-account window ordinal); settlement reconciles them against the
   authoritative per-approval slots and clears them. Invariant after every settlement step:
   an account's confirmed hold total equals the sum of its open approvals' remaining holds.
   A duplicate or orphan leg can therefore distort an account only until the next settlement step.
4. **Outputs.** Egress = the approved authorization legs, in ingress order (the one bit is
   "approved"). DLQ = malformed records (host validation reasons, and reason 11 for every
   application format check by operator 0). Everything else is state: each authorization request's
   approval slot ends with its response code and terminal state; each (account, cycle) has a
   statement slot. `savepoint export` of the final image is the result set; the statement and
   decision reports are renderings of it. **The digest** is SHA-256 over egress, DLQ and export.
5. **Static stream from a seeded world model.** Merchants react to responses and cardholders to
   statements, so a realistic stream needs the path's outputs. The generator therefore carries a
   plain reference model of the rules in its loop and writes the whole ingress file up front
   (plus a manifest: seed, parameters, slot plan, record counts, SHA-256 of the ingress). The engine
   run is then a pure function of that file. The generator's model only shapes realism: any stream
   is a valid input and the rules define the outcome of every stream, well formed or not.
6. **Independent oracle.** A separate crate with no dependency on any nanocrick crate implements
   the rules naively (hash maps, its own record decoding, its own CRC, its own calendar and money
   arithmetic) from the rules spec alone, and predicts egress membership, DLQ membership and
   reasons, and the full slot table at every barrier. Comparison with the engine is byte for byte on
   the slot region of the export. The generator uses this crate as its world model.
7. **Binding.** The run directory holds a manifest; a run refuses a savepoint whose manifest hash
   (seed, parameters, ingress SHA-256) differs. Control records carry CRCs. The run asserts
   `epochs_committed` and, after every kill, the resume offset.

Alternatives considered (record them in a decision doc `docs/intent/gym/card-year/decisions/`,
because a cold reader will re-litigate this):
- **Everything in one account slot with a bounded hold table.** Rejected: Regulation Z state alone
  fills 64 bytes; a cap of a few open approvals would distort every active account.
- **Closed loop: derived records fed back through a log-first source** (the handler publishes, the
  source logs and returns advices, releases, statement lines, responses). Gives real output
  records; rejected for now: most complex, new exactly-once surface that is the application's, not
  the engine's.
- **A chain of pipelines joined by files** (network, issuer, ledger, each with its own table).
  Rejected: issuer decision and hold release are mutually dependent in time, so the chain needs
  the same feedback, plus an adapter and no common commit.
- **All business logic in the tick handler** (operators only copy messages into slots). Rejected:
  loses the per-record decision path, which is what the latency claims measure.
- **Engine changes**: record-emitting operators (ABI v2, deferred) or operator access to a second
  slot with dirty tracking. Not this segment's to make; recorded as cross-segment requests. The
  `apply_batch(&StateTable)` loophole that reaches other slots without marking them dirty is a
  contract violation and is not used.

Consequences to state plainly in the design: hold release and posting lag by up to one settlement
period (default 60 virtual minutes, the bound in Mastercard rule 2.11.2); an authorization takes
two legs; per-account authorization attempts per window are capped by the decision log (16), which
doubles as a velocity rule; every commit after a tick is a full-table commit (measured, not hidden).

## 2. Tree and crates

Design tree (card-year is a sub-HLD under `docs/intent/gym/`, prefix `NC-GYM-CARD`, owning no EARS):

| Leaf | Prefix | Owns |
|---|---|---|
| `rules/` | `NC-GYM-CARD-RULES` | The WHAT, independent of the engine: record kinds and byte layouts, slot kinds and byte layouts, id ranges, time and money conventions, and the payment rules by area (facets: WIRE, AUTH, SETTLE, STMT; later STIP, LIFE, ACCT, DISP, TOKEN, CLEAR). The oracle is written from this leaf alone. |
| `engine/` | `NC-GYM-CARD-ENGINE` | The HOW on nanocrick: operator chain and which operator owns which bytes (one table-wide mask per operator), the settlement TickHandler and how it finds work, pipeline assembly, manifest binding, resume. |
| `world/` | `NC-GYM-CARD-WORLD` | The seeded generator and its manifest: accounts, cardholder and merchant behaviour, issuer latency, calendar, well-formed stream guarantees, adversarial fixture kinds. |
| `proof/` | `NC-GYM-CARD-PROOF` | The evidence: `card-year` commands, the digest, the seeded kill schedule, simulator fault sweeps, topology matrix, invariants at every barrier, oracle comparison, BREAKS.md and RESULTS.md conventions. |

Crates (all `publish = false`):
- `gym/card-year` — package `nc-gym-card`, binary `card-year`: modules `wire` (codecs of the rules
  leaf's layouts, config), `ops` (operators), `settle` (tick handler), `world` (generator),
  `run` (pipeline assembly, manifest, digest), `proof` (kill wrappers, sim sweeps, matrix, compare).
- `gym/card-year/oracle` — package `nc-gym-card-oracle`: the independent model. Depends on no
  nanocrick crate and on no module of `nc-gym-card`.
Application layout id `0xA0`, application profile id `0x8020`.

## 3. Slot plan (direction; the rules leaf fixes the bytes)

One table. Suggested id ranges, all sized from the manifest because `slot_count` is fixed for a run:
- slot 0: WORLD (settlement cursors: last settled window, virtual day; nothing an operator writes).
- account a: AUTH slot (real time: limit, open-to-buy base, confirmed holds, window accumulators,
  decision log, later network stand-in counters, credential table, fraud counters, and reserved
  slack for an operator added mid-year) and LEDGER slot (batch: balances per rate bucket, average
  daily balance sums, cycle and due fields, payments pending).
- statement (a, cycle c): one slot per account per cycle, written once at cycle close.
- approval h: one slot per authorization request of the fixture, dense in stream order.
Because an operator's byte mask is the same for every slot, design the slot kinds on a common
zoning (for example an issuer zone, a network zone, a fraud zone, a slack zone at the same offsets
in every kind); bytes no operator owns belong to settlement.

## 4. The slice (first thing built; attacked before anything is added)

One month (January 2028), 1,000 accounts by default, scale by parameters. Messages: authorization
(two legs), clearing (one final presentment per approval). Rules: approve when the account is open
and the amount fits limit minus posted balance minus confirmed holds minus this window's provisional
holds; settlement confirms approvals, posts clearing, releases the hold, and on an account's cycle
day writes a statement (previous balance, purchases, new balance, closing date, due date). No
payments, interest, fees, reversals, expiry, stand-in, tokens or disputes in the slice: each lands
later together with its attack. Slice attacks: kill schedule (R1), topology matrix (R3), invariants
at every barrier (R5), determinism (R9), oracle comparison.

Later areas in order: stand-in (network operator; issuer latency is a field of the request leg),
life of an approval (reversal, partial clearing, expiry), the account (payments, interest, minimum
payment, late fee, Regulation Z), full year and scale, mid-year operator added on slack bytes (R4),
disputes, tokens and virtual card numbers (a bounded credential table in the account's AUTH slot),
front of the path as generator fields.

## 5. Sources: what was verified, how to cite

- Tier 3 Regulation Z: opened at eCFR (issue 2026-12-22) and verified, with corrections, in
  `recon/regz-a.md` and `recon/regz-b.md`. Cite the clause (for example `12 CFR 1026.5(b)(2)(ii)`).
- Tier 0 ISO 20022 ATICA and tier 2 Mastercard Transaction Processing Rules: the publishers' sites
  refuse automated clients and were NOT opened in this run. What is known is the catalogue listing
  (message names and identifiers, `~/projects/card-year-handoff/sources/atica-messages.md`) and a
  close paraphrase of Mastercard rules 2.2 to 2.11 made in an earlier session
  (`sources/mastercard-rules.md`, `sources/stand-in.md`). The design may name the ATICA message a
  record kind corresponds to (cain.001 authorisation initiation, cain.003 financial initiation,
  cain.005 reversal initiation) and cite a Mastercard rule number for a structural requirement, but
  the leaf's source registry must grade each such citation "reported, not opened" and no EARS line
  may claim an element path or a quoted rule text. Every number those sources do not give is a
  house rule: a named configuration value, labelled as the card year's own.
- House rules start from `~/projects/card-year-handoff/HOUSE-RULES.md`; adopt or change each one the
  area needs and record which in the leaf's Decisions table.
- Third-party documents are never copied into the repository; the registry records title, version,
  link, retrieval date and SHA-256 (or "not obtained").

## 6. Conventions (see `recon/gym-leaf-anatomy.md` §3 for excerpts)

- Docs carry current intent, read cold: no narration of how the design was reached, no mention of
  a handoff, a chat session, an overnight run or an agent.
- Decisions table columns: `Decision | Chosen | Rejected | Why`. EARS ids are followed by an em
  dash; markers `[ ]` active gap, `[x]` implemented, `[D]` deferred. Frontmatter `parent:`.
- No performance number in EARS (AGENTS.md invariant 8): measurements go to
  `gym/card-year/RESULTS.md` with the platform declared.
- Money is integer minor units; arithmetic that could wrap is bounded at the edge (operator 0
  rejects amounts outside the bound) so wrapping is unreachable; division truncates toward zero.
- Synthetic data only. Card numbers begin with 9. No real bank, network or brand name appears as a
  party of the simulation (sources are cited by their real titles).

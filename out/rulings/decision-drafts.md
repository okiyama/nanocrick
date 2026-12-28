# The three decision drafts: what is Julian's to rule

27 December 2026. Read: `origin/claude/sk-tokens-vcn` (`d3dcc9c`), `origin/claude/sk-front-of-path` (`463002b`),
`origin/claude/sk-wire-edge` (`453bcc7`), checked against the design on `origin/claude/card-year-next` and against the
five provisional areas (`claude/sk-stand-in`, `-interest`, `-disputes`, `-approval-life`, `-mid-year-rule`). Reading
only; nothing built or run beyond a check-digit script.

## Summary

| Draft | Rule it | Questions | My answers |
|---|---|---|---|
| Front of the path | **now**, with three amendments; build after stand-in | depth; where evidence is checked; unproven requests | outcomes with evidence; in `card.edge`; approve on credit |
| Tokens and virtual card numbers | **after the front of the path** (and stand-in) | mapping is only checked; capacity; late issuer | yes; two plus one; decline |
| Wire edge | **now** (documents only); leave the format order open | mapping only; which format first; listener | mapping only; ATICA, decided later; no |

The documents end in five, six and five questions, not three each. The three taken here are the ones each authoring
report picks as mattering most; the others are answered under each draft. No second pass was made over these drafts
before this one.

No recommended option in any of the three needs a change under `crates/` or `conformance/`, data that is not synthetic,
or a member-only network document. No digest of rules versions 1 or 2 moves.

### Version numbers, before any of the three

Version 3 is the late fee (on `claude/rules-cite-fixes`, not on `card-year-next`). All five provisional texts take
version 4 (approval life takes 4 and 5). Versions are cumulative: each contains the ones before it. So tokens and the
front of the path get later numbers, the order they land in is the order of their numbers, and whatever lands before
them is inside them. All three drafts were written against `cc/card-year`, which has neither version 3 nor the
provisional texts.

## 1. Front of the path (how a card was presented)

Today a request says nothing about whether a chip was read, a stripe swiped or a number typed, and nothing in it can be
forged. The area adds those facts, so that the card year can be attacked with contradictory and forged entry data, which
the parent design names as area 10's attack.

### F1. How deep is the model?

Options: **1A** leave out; **1B** labels only; **1C** generator plays outcomes and attaches a keyed evidence value,
pipeline checks it; **1D** protocol simulator. Draft recommends 1C.

- **Existing design, accurate:** the two parent rows are absent; payload `20..32` of the authorization legs is held
  for stand-in (`16..32`), whose draft uses `16..20`; APPROVAL byte `1` is held for the life of an approval; the engine
  never parses variable-length data.
- **Cost:** payload `20..32` (10 bytes used, 2 reserved) and 7 bits of APPROVAL byte `1`, all free today; one response
  code; one rules version; a merchant kind and new concern numbers in the generator; a key as a run parameter (manifest
  line, `RunParams` and oracle `Params` fields). No new record kind.
- **Forecloses:** APPROVAL byte `1` is the one the approval-life draft keeps "free for a generation number" if slot
  reuse is ever reopened. With stand-in's 4 bytes, the held payload range `16..32` is full.
- **Recommendation: 1C.** 1B cannot be wrong in a way a comparison sees; 1D lives outside the kills and the oracle.

### F2. May `card.edge` check a house-made keyed hash, or does the hot path see only a flag?

Options: **2A** generator writes the verdict; **2B** an adapter before `ingress.bin` writes a flag; **2C** `card.edge`
recomputes; **2D** network and issuer each recompute. Draft recommends 2C.

- **Existing design, accurate:** chain index 0 may own scratch byte 0 and does not; the host zeroes `op_scratch` before
  egress, so egress stays byte for byte; `card.edge` reads no slot.
- **Cost:** two HMAC-SHA-256 per request in the pipeline (one per authorization leg), unmeasured. Not stated in the
  draft: `NC-GYM-CARD-ENGINE-OPS-003` says `card.edge` declares `owned_scratch_bytes = 0` and must change; the oracle
  has no dependencies today, so it needs a hand-written SHA-256 and HMAC. `nc-gym-card` already has `sha2`.
- **Forecloses:** the message layout. It covers label, entry mode, account slot, approval slot, amount and merchant. It
  does not cover `mcc`, issuer or timestamp, so altering those is not detected.
- **Recommendation: 2C, with two changes.** (1) Put `secondary_value` in the message now (it is zero until tokens), so
  tokens need no second layout. (2) Make the key a named constant of the rules, not a run parameter: the draft says it
  is no secret, and a constant needs no manifest line and no new interface field. The 8-byte value is shorter than the
  80 bits RFC 2104 section 5 advises, as the draft says; keep it, since the check claims no security.

### F3. May a request without proof (swiped, keyed, on file, online without authentication) be approved on credit alone?

Options: yes and recorded as "claimed"; or refuse, or set limits per entry mode (**3C**). Draft recommends yes (3B).

- **A gap the draft must close first.** It adds its refusal test to `card.issuer` only and places the area after
  stand-in; "stand-in that refuses what `card.edge` refused" is listed as a later version. Under the provisional stand-in
  text the network decides a late request without reading scratch byte 0, and the issuer logs its answer. **A forged
  request on a late issuer would be approved**, and the draft's invariant would not notice, since the code is
  `STANDIN_APPROVED`, not `APPROVED`. The stand-in text already says that the area bringing these checks "adds a test to
  §5.1, before the limits". The test belongs in the first slice.
- **Cost:** one response code (`DECLINED_PRESENTATION`). Codes 5 to 14 are free today; stand-in claims 5 and 6, the
  mid-year rule also claims 5, so this is 7 or 8 in practice.
- **Forecloses:** nothing; per-mode limits can follow as a version.
- **Recommendation: yes**, with the stand-in test in the slice. The order of declines has to be written down once for
  route, credential, open account, presentation, request limit, credential control and funds.

### The other three in the document

- **Landing order (move ahead of disputes and tokens).** Recommend yes, but the draft is wrong that acquirers stay last
  "as the parent has it". The parent (§6) says acquirers land at the latest with area 10, which is this area, and the
  world leaf (§10) says they come with "clearing positions, or the front of the path, whichever comes first". Ruling the
  draft as written changes both. Recommend: split them off, and say so in both documents.
- **A failed online authentication sends no request.** Recommend yes, counted in the manifest.
- **Take payload `20..32` and APPROVAL byte `1`.** Recommend yes.

### What it did not ask

Where acquirers go; whether stand-in must test the presentation in the same slice; constant or run parameter for the
key; that 4A (no card counter) becomes close to permanent, because the only free issuer bytes of AUTH (`6..8`) are
claimed by the provisional interest text.

### The draft as a whole: rule now, build after stand-in

The three questions do not depend on anything unbuilt, and tokens cannot be ruled well until this is: its channel byte,
its domain test and its cryptogram all hang on the entry modes. It is the cheaper of the two in scarce bytes (nothing on
AUTH) and needs no new record kind or slot. The amendments are the stand-in test, `secondary_value` in the message, and
a home for the acquirers.

## 2. Tokens and virtual card numbers

Today an account is its number; this area adds tokens and virtual card numbers with their domains, controls and expiry.
The card year wants it for the failures it brings (a number used outside its domain, a single-use card used twice, a
mapping lost by a kill).

### T1. Is it enough that the pipeline checks number against account, while the stream already names the account?

Options: yes, said plainly; or wait for a stage in front of the engine that can really swap (or leave the area out,
1D). Draft recommends yes, with a 16-digit number that contains its account (2A).

- **Existing design, accurate:** the engine finds the slot from `domain_id` before any operator runs. Card numbers
  beginning with 9 are HR-23; `secondary_value` and payload `32..64` are held and zero today. The two example numbers
  pass the mod-10 check.
- **Cost:** `secondary_value` of both authorization legs and payload byte `32`. Acceptance changes in the new version,
  since `secondary_value` must be 0 today. The egress and ingress bytes of the new version differ from older ones.
- **Forecloses:** nothing structural. The numbers hide nothing, and no result may say the pipeline "swaps" a token.
- **Recommendation: yes.**

### T2. Are two tokens and one virtual card per account enough to start?

Options: **1A** in AUTH `48..64` now; **1B** a constant directory plus state bits; **1C** a slot kind per credential,
which waits for the engine to open a second slot (request 5); **1D** leave out. Draft recommends 1A.

- **Existing design, mostly accurate:** AUTH `48..64` is held and free; 1C does need request 5. Three things are not
  as stated or are understated:
  - "The masks grow, in runs of this version only" reverses a recorded decision: `engine-design.md` §7 rejects "a mask
    for each version" in favour of one chain for every run. It needs no `crates/` change (`info()` is per instance), but
    the engine leaf has to change its mind in writing.
  - The wider masks cover every slot kind. The draft names "settlement's bytes of APPROVAL and LEDGER"; that is every
    outcome field of APPROVAL (`state`, `response`, `flags`, `hold`, `posted`, `settled_s`) and LEDGER's
    `cycle_payments` and `past_due`, plus the version 3 late-fee field. The engine's ownership check stops guarding all
    of them. A test has to.
  - "The chain keeps its three operators" holds only if tokens land before the mid-year rule, whose draft adds a fourth
    operator from its version on.
- **Cost:** all 16 held bytes of AUTH; one record kind (`CREDENTIAL`; 6 is claimed by four provisional texts); two
  response codes; one rules version. No new slot, no engine change. EMVCo's framework was not opened; only its public
  overview, so every number rule is a house rule.
- **Forecloses:** this is the last block of AUTH. With stand-in (`32..39`), the mid-year rule (`40..46`) and interest
  (`6..8`), 3 bytes of AUTH remain (`39`, `46..48`). A fourth credential, a replaced card or a suspension sequence
  number then needs 1C.
- **Recommendation: yes, start with two and one**, if Julian accepts that AUTH is then full. The failures are the same
  at any number. Keep the earlier versions' masks as they are and widen only for the new version, so their guard is not
  lost.

### T3. When the issuer is late, may the network approve a virtual card whose controls it cannot see?

Options: decline; or approve within stand-in limits. Draft recommends decline.

- **Existing design:** accurate in that the control words lie in the issuer's bytes. Stand-in is not built or ruled;
  the question assumes the provisional stand-in shape (network stands in blind).
- **Cost:** no bytes. Unsaid: which code the network's refusal logs (`STANDIN_DECLINED` or a credential code), and how
  scratch byte 1, which already carries the route result and would carry the stand-in result, also carries the
  credential verdict.
- **Forecloses:** nothing; approving could be a later version.
- **Recommendation: decline.** Approving breaks "a single-use number stands in at most one egress record".

### The other two in the document

- **What a virtual card approved is gone for good.** Recommend yes. The draft says APPROVAL holds no byte for giving it
  back; one bit is enough ("this used the virtual card"), and bit 7 of byte `1` is left after the front of the path.
- **Front of the path lands first.** Recommend yes.

### What it did not ask

- May the card's own number be ended (lost, stolen) and reissued? Class 0 has no state, and no other area gives it one.
- Must every authorization leg of this version carry a number, or is `secondary_value = 0` still accepted?
- What does `CREDENTIAL` do on an account that is not open? Its payload offsets are also not given.
- Is spending the last block of AUTH on three credentials worth more than keeping it?

### The draft as a whole: rule after the front of the path

It is area 9, it takes the last block of AUTH and it removes a guard over settlement's bytes. Nothing waits on it. Its
channel byte disappears if the front of the path lands first, and its late-issuer question has no footing until
stand-in is ruled. The design itself is sound and needs no engine change.

## 3. Wire edge (published message formats)

The card year speaks records of its own and no published format. The area says how far to go toward ISO 20022 (ATICA)
and ISO 8583 messages, which is what a payments engineer would recognise.

### W1. Is a documented field mapping enough for now?

Options: **1A** say nothing is spoken; **1B** a mapping table, no code; **1C** an ATICA-shaped converter; **1D** an ISO
8583 adapter; **1E** a live listener. Draft recommends 1B now, 1C after areas 9 and 10, then 1D.

- **Existing design, accurate:** the rules leaf names two correspondences and claims no element path (§3.2, §13); the
  parent's table of hops has no row for this; egress holds approvals only; the ingress crate yields one record per
  source unit and computes no slot id. Generated timestamps have millisecond resolution and both legs share a message
  number, so the round trip it describes is possible for ATICA. One misattribution: "what runs is Rust" is not in
  `AGENTS.md` (the HLD says nanocrick ships no other language runtime).
- **Cost:** documents only. No bytes, no version, no digest. Every later area owes rows. The ATICA names rest on a
  generated Rust copy until the schemas are fetched; the site refused a scripted download.
- **Forecloses:** nothing.
- **Recommendation: yes.** Code now would have to invent card number, acquirer and entry mode.

### W2. Which format goes first?

Options: ATICA (the project's published source) or ISO 8583 (what engineers recognise). Draft recommends ATICA.

- **Cost:** ATICA needs the schemas by hand and `xmllint`; ISO 8583 needs Go for the outside codec, which the
  authoring session says it has already run. Missing tools report "unavailable".
- **A flaw in slice 3:** the private field carries only the year and milliseconds. Field 11 also wraps after 999,999
  message numbers, which the draft notes in its table, so byte-for-byte round trip fails on a larger run unless the
  message number is carried too.
- **Forecloses:** nothing; both go through one middle form.
- **Recommendation: leave open until code is due**, leaning ATICA.

### W3. Is a live listener part of the showpiece?

Options: no; or yes, with its own decision document. Draft recommends no.

- **Existing design, accurate:** a run is a function of one finished file; a listener needs a TICK writer, a log-first
  source (the zoo design §2.5 has one) and answers held until commit; declines as messages need engine request 4.
- **Cost of no:** nothing. **Forecloses:** nothing.
- **Recommendation: no.** It would weaken the claim the card year exists to prove.

### The other two in the document

- **An open-source project may stand in the registry for ISO 8583.** Recommend yes, marked secondary; the registry's
  table is ordered by tier and needs a place for it.
- **Julian fetches the three schemas and the report by hand.** Recommend yes, before slice 1 if it is little work;
  otherwise land slice 1 with the grade "names from a generated copy, not opened". They stay out of git.

### What it did not ask

- Where a reader of messages gets the run parameters. A manifest needs all of them, and kind `edited` needs a base
  manifest.
- The format of the side file that carries openings, payments and control records.
- What "after areas 9 and 10" means if acquirers are split from area 10, as the front draft does.
- What carries the provisional fields that have no message home: the answer time, the evidence value, the credential
  records, stand-in advices, the request limit.

### The draft as a whole: rule now

Slice 1 costs a table and binds no byte, and it tells the later areas what a message will ask of them. Rule W1 and W3;
leave W2 and the converter for when the front of the path and tokens exist.

## 4. Interactions

**One decision settles another**

| Ruling | Settles |
|---|---|
| Front of the path before tokens | Tokens' channel byte becomes the entry mode; its domain test reads that; its last question |
| Stand-in's "network stands in blind" | The ground of tokens T3, and the need for the presentation test in F3 |
| Acquirers split from the front of the path | When the wire converter can start; changes parent §6 and world §10 |
| Tokens 1A and interest's rate in AUTH `6..8` | The front draft's card counter (4B) has no slot home |
| Front takes APPROVAL byte `1` | Approval life can no longer reopen slot reuse with it; one bit left for tokens' give-back |

**Shared supplies**

| Supply | Claims |
|---|---|
| Rules version | 3 late fee; 4 all five provisional texts; 5 approval life's second slice; the three areas after |
| Response codes, 5 to 14 free today | stand-in 5, 6; mid-year rule 5 (collision); front +1; tokens +2; four left after all |
| Record kinds, 6 on | stand-in, approval life, mid-year rule and disputes all claim 6 (disputes also 7); tokens takes a later one |
| Authorization payload | stand-in `16..20`; front `20..32`; tokens byte `32`; `33..64` left |
| AUTH | interest `6..8`; stand-in `32..39`; mid-year `40..46`; tokens `48..64`; `39` and `46..48` left |
| APPROVAL | front byte `1`; approval life `24..32` (second slice); disputes `51` |
| Scratch byte 1 | route result today; stand-in's result; tokens' credential verdict |

The provisional disputes text does not use how the card was presented. A later rule on unauthorized use would read
byte `1`, which is a reason to land the front of the path before disputes is built.

## Not verified

- Nothing was built or run, so no option's feasibility or cost in time is shown.
- No external source was opened here: EMVCo's overview, RFC 2104 and 4231, the W3C drafts, `moov-io`, the
  `rust_iso20022` names and schema hashes are the authoring sessions' word.
- The provisional texts were read by their decision drafts and by searching their leaves for bytes, codes and kinds,
  not in full.
- The engine and world leaves were read in the parts these drafts touch, not in full.

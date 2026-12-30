## 13. The Version with a Second Rate

A second rate is the rules of `../rules/second-rate-design.md`. `RV` is the number of that version, which stands in its §1, and `OFFERS` its run parameter. Apart from one record at intake everything it adds is work of settlement. The chain, the partitions, the masks and the scratch bytes are those of version 8, and nothing is asked of the engine. In a run with `OFFERS = 0` nothing of this section happens but the refusals of §13.4.

### 13.1 Operators

`card.edge` checks a `RATE_OFFER` (`NC-GYM-CARD-ENGINE-OPS-097`), and `card.issuer` writes it into `0..10` of the OFFER slot when that has none (`NC-GYM-CARD-ENGINE-OPS-098`). Its verdict is a drop (`NC-GYM-CARD-ENGINE-OPS-099`). A later offer changes nothing (`NC-GYM-CARD-ENGINE-OPS-100`). For every other record the four operators do what they do at `R = 8` (`NC-GYM-CARD-ENGINE-OPS-101`).

- **Bytes that a mask covers and no operator may write.** On an OFFER slot settlement's fields `10..18` and `24..32` lie in the mask of `card.issuer`, `32..40` in that of the network's operator, and `offer_balance` at `40..48` in that of `card.limit`. Ownership verification sees no write there, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-102`).
- **An OFFER_STATEMENT slot** is addressed by no accepted record. `card.edge` rejects one that names it.

### 13.2 Settlement

A step follows the order of `../rules/second-rate-design.md` §6.1 (`NC-GYM-CARD-ENGINE-TICK-053`). What a step posts is *fresh* as in §12.2, now as two sums, one for each balance, and neither is state (`NC-GYM-CARD-ENGINE-SETTLE-099`).

| Slot | Also written with `OFFERS = 1` |
|---|---|
| APPROVAL | bit 4 of byte 50 |
| OFFER | `10..18`, `24..32`, `40..64` |
| OFFER_STATEMENT | `0..42` |

No other byte is added (`NC-GYM-CARD-ENGINE-TICK-054`), and with `OFFERS = 0` none of the new slots exists (`NC-GYM-CARD-ENGINE-TICK-055`).

- **A second slot on both sides.** A step reads and writes the OFFER slot of every account, and at a cut an OFFER_STATEMENT slot beside the STATEMENT slot. Both lie behind the approvals, so a step touches one page range more. The pages it writes are marked like any other.
- **Every account on every closed day.** An account with a running offer is not skipped for want of records (`NC-GYM-CARD-ENGINE-TICK-056`).
- **The accrued interest** can need more than 64 bits before its division, as every product of a sum with a rate (`NC-GYM-CARD-ENGINE-TICK-057`).
- **Noted approvals.** Whether a step visits every approval or the noted ones changes no byte of the new slots (`NC-GYM-CARD-ENGINE-SETTLE-100`).
- **Damaged tables** within the bounds give no panic (`NC-GYM-CARD-ENGINE-TICK-058`).
- **Restarts.** Both balances, their sums and marks and the terms of the offer are in slots. A run resumed on any day of an offer goes on as one that never stopped, also when the sum that it must bring back is charged months later (`NC-GYM-CARD-ENGINE-SETTLE-098`).

### 13.3 Interface

```rust
// consts, for rules version RV and higher
pub const RULES_VERSION_OFFERS: u32; // RV: the number of ../rules/second-rate-design.md §1, in this one place
pub const OFFERS_DEFAULT: u32 = 1;
pub mod offer_state { pub const RECEIVED: u8 = 0; pub const RUNNING: u8 = 1; pub const ENDED: u8 = 2;
                      pub const REFUSED_NOT_OPEN: u8 = 3; pub const REFUSED_RATE: u8 = 4; }
pub mod offer_kind { pub const PROMOTIONAL: u8 = 1; pub const DEFERRED: u8 = 2; }
pub mod approval_flags { /* 1, 2, 4 */ pub const IN_OFFER: u8 = 16; }

pub enum RecordKind { /* those of version 8 */ RateOffer }      // code 16, addressed to SlotKind::Offer
pub enum SlotKind { /* those of version 8 */ Offer, OfferStatement }
/// The terms of an offer, as the record and the slot hold them.
pub struct OfferTerms { pub kind: u8, pub rate: u16, pub least_amount: u32, pub window_cycles: u8, pub further_cycles: u8 }
/// The sealed `RATE_OFFER` record.
pub fn rate_offer(sequence_id: u64, timestamp_ns: u64, account_slot: u32, offer_slot: u32, terms: OfferTerms) -> WireRecord;

impl RunConstants { pub fn offers(&self) -> u32;
                    pub fn offer_slot(&self, a: u32) -> Option<u32>;             // None with OFFERS = 0
                    pub fn offer_statement_slot(&self, a: u32, c: u32) -> Option<u32>; }
pub struct OfferSlot<S>(S);          // a reader for every field of ../rules/second-rate-design.md §4.4, and a writer `set_…`
pub struct OfferStatementSlot<S>(S); // the same

// settle
/// What of `paid` the standard and the offer part of a statement get. `turned`: one of the last two cycles of deferred interest.
pub fn divide(paid: i64, standard: i64, offer: i64, minimum: i64, turned: bool) -> (i64, i64);
```

- **The division** is asked every small case and compared with a program that places the cents one by one (`NC-GYM-CARD-ENGINE-TICK-059`).
- **Kinds.** Code 16 is `RATE_OFFER` in a run with `OFFERS = 1` and no kind in any other (`NC-GYM-CARD-ENGINE-RUN-243`). The other codes are those of version 8.
- **Slots.** The kind of a slot follows from its id and the run constants (`NC-GYM-CARD-ENGINE-RUN-242`). `fields`, `field`, `reserved` and `byte_name` know the two new kinds and `IN_OFFER` (`NC-GYM-CARD-ENGINE-RUN-244`).

### 13.4 Parameters and start

`OFFERS` comes from the line `offers_per_account` of the manifest (`NC-GYM-CARD-ENGINE-RUN-240`). `RunConstants::new` refuses another value than 0 and 1, and a table that does not fit (`NC-GYM-CARD-ENGINE-RUN-241`). `OFFERS` decides `slot_count`, so an image made with the other value has another size and is refused at start like every image of another run (§5.4).

No change of version to or from `RV` is defined. Under a manifest that names it every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-245`), and it is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-246`). `unchecked_change` switches off neither refusal: a table of version 8 has no slot for an offer, and a year cannot grow one in the middle.

### 13.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes the offer** | `card.issuer`, in its own zone | An operator of its own | The offer is an act of the issuer, and an operator more changes every partition. |
| **Settlement's fields in the zones of operators** | Lines that forbid the operators to write them | Fields only in `48..64` | The slot holds four sums of 64 bits. LEDGER has the same sharing (§12.1). |
| **Where the division is made** | One function without a table | In the loop over the accounts | It is the place where a cent can go wrong without a sum showing it, and it can be asked every small case. |
| **The two kinds of slot with `OFFERS = 0`** | Not in the table | There and empty | A run without offers has the size and the image of version 8. |

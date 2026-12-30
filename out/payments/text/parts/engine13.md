## 13. The Version with a Place for Each Payment

`PV` is the number of the version of `../rules/payments-design.md`, which stands in its §1, and `PLACES` its run parameter. Payments leave the window of numbers in the LEDGER slot and get slots of their own, and a payment can be taken back. At intake that is one record more and other bytes; the rest is work of settlement. The chain, the partitions, the masks and the scratch bytes are those of version 8, and nothing is asked of the engine.

### 13.1 Operators

`card.edge` checks a `PAYMENT` and a `PAYMENT_RETURN` ({edge}). `card.issuer` writes both into `0..32` of the PAYMENT slot ({issuer}), and the chain drops them ({drop}). The network's operator, which writes the window of payment numbers up to the version before, has no payment at `PV` ({network}). For every other record the four operators do what they do at `R = 8` ({others}).

- **Bytes that a mask covers and no operator may write.** On a PAYMENT slot settlement's `held` at `32..36` lies in the mask of the network's operator and `interest_added` at `40..48` in that of `card.limit`; on a HISTORY slot the masks cover the bytes up to 48. Ownership verification sees no write there, so a line forbids it ({nowrite}).
- **One slot is enough.** What `card.issuer` decides, whether a record fits the place, needs the bytes of that slot and of the record. It cannot know whether a payment has been credited, and does not ask.

### 13.2 Settlement

A step follows the order of `../rules/payments-design.md` §6.1 ({table}).

| Slot | Also written at `PV` |
|---|---|
| LEDGER | `32..40`, as `returned_interest` |
| PAYMENT | `32..36`, `40..60` |
| HISTORY | all |

No other byte is added ({bytes}).

- **Which places a step visits.** A payment is credited once and can come back once, so most places need nothing at a step. The open-to-buy needs the held money of the last 60 days, and a return the payments of the statement it touches. A step may read every place or keep a list; the table is the same ({visits}), also in the first step after a restart, when no record of the process has touched a place ({first}).
- **The kept figures are in the table alone** ({nothing}). A handler that keeps them beside it gives every right number until a process ends.
- **Every account on every closed day.** The two figures of a day are written also for an account that nothing has touched ({everyday}).
- **Interest of a closed cycle** is formed with one division from a product that can need more than 64 bits, as in version 8 ({wide}).
- **Damaged tables** within the bounds give no panic ({damaged}).
- **Restarts.** A run resumed on any day between a credit and its return goes on as one that never stopped ({resume}).

### 13.3 Interface

```rust
// consts, for rules version PV and higher
pub const RULES_VERSION_PLACES: u32; // PV: the number of ../rules/payments-design.md §1, in this one place
pub const RETURN_DAYS: u32 = 60;
pub const KEPT_DAYS: u32 = 92;
pub const KEPT_STATEMENTS: u32 = 4;
pub const HISTORY_SLOTS: u32 = 24;
pub mod payment_state { pub const NOT_CREDITED: u8 = 0; pub const CREDITED: u8 = 1; pub const RETURNED: u8 = 2; }
pub mod payment_marks { pub const TOO_LATE: u8 = 1; pub const MINIMUM_MISSED: u8 = 2; }

pub enum RecordKind { /* those of version 8 */ PaymentReturn }   // code 20, addressed to SlotKind::Payment like a PAYMENT
pub enum SlotKind { /* those of version 8 */ Payment, History }
/// The sealed records of version PV. `place` is the PAYMENT slot.
pub fn payment_to(sequence_id: u64, timestamp_ns: u64, place: u32, account_slot: u32, number: u16, amount: i64) -> WireRecord;
pub fn payment_return(sequence_id: u64, timestamp_ns: u64, place: u32, account_slot: u32, number: u16, amount: i64, paid_ns: u64) -> WireRecord;

impl RunConstants { pub fn places(&self) -> Option<u32>;                                // None below PV
                    pub fn payment_slot(&self, a: u32, number: u16) -> Option<u32>;    // the last place for a number from PLACES on
                    pub fn history_slot(&self, a: u32, k: u32) -> Option<u32>; }
pub struct PaymentSlot<S>(S);   // a reader for every field of ../rules/payments-design.md §4.4, and a writer `set_…`
pub struct HistorySlot<S>(S);   // balance(d), purchases(d), missing(c), charged(c), next_charged(c), and their writers
```

- **Kinds.** Code 20 is `PAYMENT_RETURN` at `PV` and no kind at a lower version ({code}).
- **Slots.** The kind of a slot follows from its id and the run constants ({kindof}). `fields`, `field`, `reserved` and `byte_name` know the two new kinds and the other meaning of `32..40` of a LEDGER slot ({fields}).

### 13.4 Parameters and start

`PLACES` comes from the line `payment_places` of the manifest ({places}). `RunConstants::new` refuses a value outside its range, and a table that does not fit ({refuse}). `PLACES` decides `slot_count`, so an image made with another value has another size and is refused at start like every image of another run (§5.4).

No change of version to or from `PV` is defined. Under a manifest that names it every other `apply_version` is refused ({noleave}), and it is refused under every other manifest ({noenter}). `unchecked_change` switches off neither refusal: a table of version 8 has no slot for a payment, and a year cannot grow one in the middle.

### 13.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who writes a payment** | `card.issuer`, in its own zone | The network's operator, which wrote the window | The fields need 32 bytes in a row. That operator has eight. |
| **Both records at one operator** | They write the same bytes | One operator each | Two writers of one byte are what the zones exclude. |
| **Refused payments** | Counted by the operator, in the slot of their number | A dead letter from a later operator | The first operator reads no slot, and an operator behind it cannot dead-letter (§3). |
| **The kept figures** | Slots | A structure of the handler, filled from the ingress at a restart | A restart reads the table and goes on; the ingress before it may be gone. |

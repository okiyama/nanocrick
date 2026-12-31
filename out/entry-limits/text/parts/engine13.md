## 13. Rules Version 20

Limits by entry method, and giving back to a virtual card, are the matter of `../rules/entry-limits-design.md`. A run of version 20 has the operators of version 12, in the same order, with the same slot masks and the same scratch bytes (`NC-GYM-CARD-ENGINE-OPS-140`). Five things differ: `card.network` tests one more kind of request and drops one, `card.issuer` knows one note more and sets one bit more, and settlement writes two AUTH fields that it left alone. The engine is as it is.

### 13.1 `card.network`

**First it drops what is out of reach.** For an `AUTH_DECIDE` whose `op_scratch[0]` is not 1 and whose request number is `network_next + 16` or more, it returns `DROP` before it writes a byte (`NC-GYM-CARD-ENGINE-OPS-149`). The operators behind it skip the record, so `window_next`, the log and the count of the request limit stay as they were (`../rules/entry-limits-design.md` §2.4). The sum is formed in 32 bits (`NC-GYM-CARD-ENGINE-OPS-150`). It is the only record that `card.network` does not pass on.

**It cannot say so.** `REJECT`, which makes a dead letter, is valid for the first operator alone and before any write. `card.edge` is first and owns no byte of the slot, so it cannot compare the number. An operator at a later place that could reject a record it has not written for would turn the drop into a dead letter.

For an `AUTH_DECIDE` that is routed, in time and claimed, with no token or a good one, it makes the entry test of `../rules/entry-limits-design.md` §2.2 on `entry_points` (byte 39) and `network_next`, both in its own zone. Whether the request is claimed it reads from `op_scratch[0]`, where `card.edge` has put the result (§11.2). Its note has one value more (`NC-GYM-CARD-ENGINE-OPS-141`):

| `op_scratch[1]` | Meaning |
|---|---|
| 1 | routed and in time, and the entry limits let it pass or do not look at it |
| 2 to 6 | as at `R = 12` (§12.3) |
| 7 | routed and in time, and the entry limits refuse it |

A request that passes adds its cost to `entry_points` before the operator returns; nothing else changes the byte at intake (`NC-GYM-CARD-ENGINE-OPS-142`). The sum is formed in 32 bits or more (`NC-GYM-CARD-ENGINE-OPS-143`).

**It does not know whether a request is fresh, and need not.** Only the decision log says that, in the issuer's zone. But every `AUTH_DECIDE` that it passes on raises `network_next`, routed or not. So a number that has been answered, or that lies below the window, is always below `network_next`. While points are limited such a request fails without a cost. While they are not, nothing is recorded. The note that it leaves is of no effect: `card.issuer` drops a repeat before it reads it.

### 13.2 `card.issuer`

For an `AUTH_DECIDE` that it logs, the order is virtual card good, open account, presentation, request limit, entry limit, controls of the virtual card, funds. On 7 it makes the first four of these tests as on 1, and where none refuses it logs code 11 (`NC-GYM-CARD-ENGINE-OPS-144`). Code 11 leaves `holds_window`, `card_left` and `card_word` alone (`NC-GYM-CARD-ENGINE-OPS-145`).

With the first `AUTH_RECORD` it sets bit 7 of `presentation` when the leg carries the virtual card's number and `posted` is 0 (`NC-GYM-CARD-ENGINE-OPS-146`). `posted` lies in its own zone of the slot. It reads the field and never writes it (`NC-GYM-CARD-ENGINE-OPS-136`).

`card_left` is read and compared as a signed number (`NC-GYM-CARD-ENGINE-OPS-147`). A compiler does not object to the unsigned reading, and it approves everything once the amount is below 0.

### 13.3 Settlement

The step that closes a cycle of an account sets `entry_points` of its AUTH slot to 0, where it sets `cycle_requests` to 0 already (`NC-GYM-CARD-ENGINE-TICK-049`). It is a write of one byte and not one of the network's eight.

`card_left` follows `../rules/entry-limits-design.md` §5.2. The step has the changes of an approval's use at hand when it changes `hold` and `posted`. It gathers the sum for each marked approval and applies them after the window close, in the order of the approval slots (`NC-GYM-CARD-ENGINE-SETTLE-096`). An amount that a window close gives back is applied at the close, before any of them. The sum is formed in 64 bits, and only the result is held between the two stops (`NC-GYM-CARD-ENGINE-SETTLE-097`): one change can be larger than the field.

The handler needs no memory for this beside the table (`NC-GYM-CARD-ENGINE-SETTLE-098`). A marked approval that is closed already when its decision arrives is found through the window, as the write of its `response` finds it. Approvals with code 11 are due as those with 10 are (`NC-GYM-CARD-ENGINE-SETTLE-095`).

### 13.4 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 9] = [1, 2, 3, 4, 5, 6, 10, 12, 20];
pub mod response { pub const DECLINED_ENTRY: u8 = 11; } // from rules version 20 on
/// Bit 7 of `APPROVAL.presentation`: the approval was made with the virtual card. From rules version 20 on.
pub const PRESENTATION_VIRTUAL_CARD: u8 = 0x80;

pub struct EntryLimits { pub max_swiped: u32, pub max_keyed: u32, pub max_on_file: u32, pub max_online: u32, pub points: u32 }
impl RunConstants { /// `None` below rules version 20.
    pub fn entry_limits(&self) -> Option<EntryLimits>; }

impl<S: SlotRead> AuthSlot<S> { // from version 20 on
    pub fn entry_points(&self) -> u8;       // 39
    pub fn card_left_signed(&self) -> i32;  // 56, the bytes of `card_left`
}
```

- **Kinds.** `RecordKind::all(20)` is `RecordKind::all(12)` (`NC-GYM-CARD-ENGINE-RUN-245`).
- **Slots.** `fields`, `field`, `reserved` and `byte_name` know `entry_points` at version 20 and call byte 39 reserved below it. Bytes `56..60` keep the name `card_left` and get the type `i32` (`NC-GYM-CARD-ENGINE-RUN-246`).
- **Parameters.** Those of version 12 and the five of `../rules/entry-limits-design.md` §2.1, each refused outside its range under its own name (`NC-GYM-CARD-ENGINE-RUN-247`).
- **Versions.** No change of version to or from 20 is defined (`NC-GYM-CARD-ENGINE-RUN-248`, `NC-GYM-CARD-ENGINE-RUN-249`). `unchecked_change` switches off neither refusal.
- **Restart.** Points, mark and amount left stand in the table (`NC-GYM-CARD-ENGINE-OPS-148`).

### 13.5 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who counts the points** | `card.network` | `card.issuer`, which knows the answer | Bytes `0..32` and `56..64` of AUTH are full |
| **How the refusal travels** | A value of the note that is there | A scratch byte of its own | `card.issuer` reads the note for every request already |
| **Where a request out of reach is stopped** | `card.network` | `card.edge`; `card.issuer` | `card.edge` sees no slot. When `card.issuer` stopped it, `network_next` and the count of the request limit would have moved already |
| **Two readers of one field** | `card_left_signed` beside `card_left` | One reader with an `i64` for every version | The reader of version 12 stays as it is, and a caller has to say which version it means |
| **Where amounts are gathered** | One sum for each approval, applied after the postings | At each of the five changes of `hold` and `posted` | A step that confirms and posts would show an amount in between, and the stops would act on it |

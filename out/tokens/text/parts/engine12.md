## 12. Rules Version 12

Tokens and virtual card numbers are the matter of `../rules/tokens-design.md`. A run of version 12 has the operators of version 10 in the same order and with the same scratch bytes. Three things differ: two slot masks are wider, one record kind is new, and settlement ends numbers whose last month is over. The engine is as it is; no operator reads a second slot.

### 12.1 Two wider masks

| Operator | `R <= 11` | `R >= 12` | Line |
|---|---|---|---|
| `card.edge` | none | none | |
| `card.network` | `32..40`, `0x0000_00FF_0000_0000` | `32..40` and `48..56`, `0x00FF_00FF_0000_0000` | `NC-GYM-CARD-ENGINE-OPS-123` |
| `card.limit` | `40..48`, `0x0000_FF00_0000_0000` | the same | `NC-GYM-CARD-ENGINE-OPS-125` |
| `card.issuer` | `0..32`, `0x0000_0000_FFFF_FFFF` | `0..32` and `56..64`, `0xFF00_0000_FFFF_FFFF` | `NC-GYM-CARD-ENGINE-OPS-124` |

A chain of a lower version declares what it declared, so nothing changes for it. The four masks stay disjoint, and at version 12 they cover all 64 bytes.

**What the engine no longer guards.** A mask holds for every slot of the table. Bytes `48..64` are held for numbers on AUTH alone. On every other slot they are settlement's, or reserved:

| Slot | `48..56`, open to `card.network` | `56..64`, open to `card.issuer` |
|---|---|---|
| APPROVAL | `state`, `response`, `flags`, reserved byte 51, `hold` | `posted`, `settled_s` |
| LEDGER | `cycle_payments` | `past_due`, reserved byte 57, `cycle_late_fee`, reserved `60..64` |
| STATEMENT | `payments` | reserved |
| WORLD | reserved | reserved |

Up to version 11 ownership verification reports an operator that writes there. At version 12 it cannot, so lines forbid it (`NC-GYM-CARD-ENGINE-OPS-135`, `NC-GYM-CARD-ENGINE-OPS-136`), and a test hands single records to each operator alone and compares the whole slot (`../proof/proof-design.md` §18.3).

**What each operator reads.** `card.network` answers for a token from its own two words and cannot see whether the account is open, whether the virtual card has ended or what is left on it (`NC-GYM-CARD-ENGINE-OPS-137`). `card.issuer` cannot see the tokens (`NC-GYM-CARD-ENGINE-OPS-138`). No rule asks either for a byte of the other: `../rules/tokens-design.md` §5.2 has the network test a token before anybody asks for the account, and decline a virtual card for a late issuer.

### 12.2 `card.edge`

It lets a number pass that belongs to the account of the leg and rejects every other one, and it judges the form of a `CREDENTIAL` (`NC-GYM-CARD-ENGINE-OPS-126`). It rejects a refused leg as at `R = 10`, whatever number the leg carries. For both it computes the number from the account and compares, one division and a check digit. It never computes an account from a number. The number stands inside the message of the evidence value already, so nothing about §11.3 changes.

### 12.3 `card.network`

For a `CREDENTIAL` with a number of class 1 or 2 it applies `../rules/tokens-design.md` §4.2 to the word of that class and returns `PASS`. One of class 3 it passes on untouched (`NC-GYM-CARD-ENGINE-OPS-127`).

For an `AUTH_DECIDE` that is routed it looks at the token first, before it looks at the answer time (`NC-GYM-CARD-ENGINE-OPS-129`). Its note has one value more:

| `op_scratch[1]` | Meaning |
|---|---|
| 1 to 4 | as at `R = 6` (§3.2) |
| 6 | routed, in time or late, and the network refuses the token |

5 is not in use. A virtual card with a late issuer gets the note 4. With 4 for that reason, and with 6, `card.network` raises `network_next` and leaves its two sums alone (`NC-GYM-CARD-ENGINE-OPS-130`).

### 12.4 `card.issuer`

For a `CREDENTIAL` with a number of class 3 it applies §4.2 of the rules to `card_word` and `card_left`. It returns `DROP` for every `CREDENTIAL` (`NC-GYM-CARD-ENGINE-OPS-128`).

For an `AUTH_DECIDE` that it logs (`NC-GYM-CARD-ENGINE-OPS-131`):

- on 6 it logs code 9;
- on 1 it decides itself, in the order virtual card good, open account, request limit, controls of the virtual card, funds;
- on 2 to 4 it does what it does at version 10.

When it logs code 1 for a virtual card it lowers `card_left` and ends a single-use card before it returns (`NC-GYM-CARD-ENGINE-OPS-132`). Every other way out of the operator leaves both fields alone, a request beyond the log and a repeat among them (`NC-GYM-CARD-ENGINE-OPS-133`). What an approval changes, `decision_log` and `holds_window` among it, is all in one slot, and so in one page of one image.

`card.limit` does nothing for a `CREDENTIAL` and counts a request with a number like any other (`NC-GYM-CARD-ENGINE-OPS-134`).

### 12.5 Settlement

At every effective TICK the step visits the AUTH slot of every account to close its window. At version 12 it looks at the three words in the same visit and ends an active one whose last good month is over (`NC-GYM-CARD-ENGINE-TICK-047`). The month of the TICK is computed once for the step, from its timestamp and the month of `START_DAY`, a run constant (`NC-GYM-CARD-ENGINE-TICK-048`). There is no shortcut by the turn of the month: a number can be issued when its month is over, and it has to end at the next step.

Approvals with code 9 or 10 are due as those with 7 are (`NC-GYM-CARD-ENGINE-SETTLE-094`).

### 12.6 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 8] = [1, 2, 3, 4, 5, 6, 10, 12];
pub mod response { pub const DECLINED_CREDENTIAL: u8 = 9; pub const DECLINED_CONTROL: u8 = 10; } // from rules version 12 on

// record
#[repr(u16)] pub enum RecordKind { /* 1 to 7 */ Credential = 12 } // from rules version 12 on
/// The number of an account, by its class. `None` for an account that needs a ninth digit.
pub fn number(account: u32, class: u8, issuers: u32) -> Option<u64>;
/// The class of the number that a leg or a `CREDENTIAL` carries, 0 for none, `None` when it is not one of this account.
pub fn class_of(secondary_value: u64, account: u32, issuers: u32) -> Option<u8>;

// layout
#[derive(Clone, Copy, PartialEq, Eq)] pub struct CredentialWord(pub u32);
impl CredentialWord { pub fn kind(self) -> u8; pub fn state(self) -> u8; pub fn last_month(self) -> u8; pub fn merchant(self) -> u32;
    pub fn issued(kind: u8, last_month: u8, merchant: u32) -> Self; pub fn ended(self) -> Self; }
impl<S: SlotRead> AuthSlot<S> { // from version 12 on
    pub fn token_1(&self) -> CredentialWord;   // 48
    pub fn token_2(&self) -> CredentialWord;   // 52
    pub fn card_left(&self) -> u32;            // 56
    pub fn card_word(&self) -> CredentialWord; // 60
}
```

- **Kinds.** `RecordKind::all(12)` has the seven of version 6 and `Credential`; code 12 names nothing at a lower version (`NC-GYM-CARD-ENGINE-RUN-240`).
- **Slots.** `fields`, `field`, `reserved` and `byte_name` know the four fields at version 12 and call their bytes reserved below it (`NC-GYM-CARD-ENGINE-RUN-241`).
- **Parameters.** Those of version 10, and `RunConstants::new` refuses an `A` and an `I` for which `number` would be `None` (`NC-GYM-CARD-ENGINE-RUN-242`).
- **Versions.** No change of version to or from 12 is defined (`NC-GYM-CARD-ENGINE-RUN-243`, `NC-GYM-CARD-ENGINE-RUN-244`). `unchecked_change` switches off neither refusal.
- **Restart.** All that a number is stands in the table. A run resumed between issue and use, or between two uses, gives what an uninterrupted one gives (`NC-GYM-CARD-ENGINE-OPS-139`).

### 12.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **When the masks widen** | From version 12 on | At every version | Ownership verification keeps finding what it finds in chains of lower versions |
| **An operator for the numbers** | None; the two parties that answer test their own | `card.credential` with all sixteen bytes | It could not spend an amount at the approval, which only `card.issuer` knows. Five stages instead of four |
| **A bad token** | A note to `card.issuer`, which logs 9 | `card.network` returns `REJECT` | A dead letter has no approval, no log entry and no count, and the acquirer waits for an answer |
| **Two notes for a virtual card and a late issuer** | One: 4, as for the network's limits | A note of its own | The answer is the same, and a note that nobody reads differently would hide that |
| **The turn of the month** | Three words read in each step | A queue of numbers by their last month | A memory beside the table would have to be rebuilt after a restart, for twelve bytes that the visit has loaded anyway |

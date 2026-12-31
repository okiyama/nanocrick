## 11. Rules Version 10

How a card was presented is the matter of `../rules/front-of-path-design.md`. A run of version 10 has the chain, the slot masks, the settlement and the interface to the engine that a run of version 6 has. Three things differ: `card.edge` computes a keyed value and rejects a leg that is refused, it owns a scratch byte and says there what a leg that passes proves, and `card.issuer` writes one byte more of an approval. Settlement does the same at both (`NC-GYM-CARD-ENGINE-TICK-046`), and which approvals are due does not change (`NC-GYM-CARD-ENGINE-SETTLE-093`).

### 11.1 `card.edge` rejects, and owns a scratch byte

| | `R <= 9` | `R >= 10` |
|---|---|---|
| Owned slot bytes | none | none |
| Owned scratch bytes | none | byte 0 |

The declaration depends on the run constants the operator is built with (`NC-GYM-CARD-ENGINE-OPS-003`, `NC-GYM-CARD-ENGINE-OPS-100`); the rest of the chain is declared as at version 6 (`NC-GYM-CARD-ENGINE-OPS-120`). Below version 10 it is what it was, so a chain of a lower version is the same chain. Every operator has a scratch byte of its own index now but the last.

**A refused leg is a `REJECT`.** `card.edge` makes all checks of `rules-design.md` §3.4 and of `../rules/front-of-path-design.md` §2 first. A leg that passes them is well formed and has its value computed. When the leg is refused by §3 there, `card.edge` returns `REJECT`, as for a malformed one, and the host writes the record to the dead letters with reason 11 and operator index 0 (`NC-GYM-CARD-ENGINE-OPS-101`, `NC-GYM-CARD-ENGINE-OPS-106`). A malformed leg costs no hash.

The engine needs nothing new for it. `REJECT` is valid at operator index 0 before any write to a slot or a scratch byte (`NC-CORE-ABI-053`), the record travels on as a tombstone that no later operator is called for (`NC-CORE-RT-014`), and `card.edge` writes its scratch byte only on a leg that passes (`NC-GYM-CARD-ENGINE-OPS-103`). So `card.network` counts nothing, `card.limit` counts nothing and `card.issuer` logs nothing: none of them is called.

On an authorization leg that passes, `card.edge` leaves the result in `op_scratch[0]`:

| `op_scratch[0]` | Meaning |
|---|---|
| 1 | proven |
| 2 | claimed |

It does so on both legs, `AUTH_DECIDE` and `AUTH_RECORD` (`NC-GYM-CARD-ENGINE-OPS-102`). On every other record it writes nothing (`NC-GYM-CARD-ENGINE-OPS-104`), and the operators after it write no byte of a record but their own scratch byte (`NC-GYM-CARD-ENGINE-OPS-121`). It reads no slot, at this version as at any other (`NC-GYM-CARD-ENGINE-OPS-105`).

**Why at the first operator.** The value is a statement about the record, like the CRC and the address, and needs no slot. It is also the one place where a request can be refused before it has cost the account anything: `card.network` raises `network_next`, `card.limit` counts, and `card.issuer` takes a log entry, each before the next one is asked.

### 11.2 The operators after it

**`card.network`, `card.limit` and `card.issuer` treat an `AUTH_DECIDE` as they do at version 6**, whatever `op_scratch[0]` holds (`NC-GYM-CARD-ENGINE-OPS-113`). A later version that has a rule for claimed requests finds the byte there.

**`card.issuer`** writes for an `AUTH_RECORD` also `presentation`, byte 1 of the approval, with the other fields of the leg and under the same condition, that bit 0 of `legs` was clear (`NC-GYM-CARD-ENGINE-OPS-112`, `NC-GYM-CARD-ENGINE-OPS-122`). The byte is `entry_mode` and the authentication code from the record and the result from `op_scratch[0]`.

**A missing note shows.** `op_scratch` is 0 when a record comes from the source. Where the byte is neither 1 nor 2, `card.issuer` stores the result 3, which no correct chain ever stores, and VF1 reports the approval. A chain in which `card.edge` does not write its byte is found by the first record leg.

Byte 1 of an APPROVAL slot lies in the mask of `card.issuer` at every version. Ownership verification does not see a write there below version 10, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-115`).

### 11.3 The key and the hash

HMAC-SHA-256 begins with two blocks that hold nothing but the key. They are hashed once, when the operator is built, and the two states of 32 bytes each are run constants like the others (`NC-GYM-CARD-ENGINE-OPS-116`). A value then takes two blocks: one for the message with its padding, one for the outer hash. No allocation is made for it (`NC-GYM-CARD-ENGINE-OPS-117`), and no panic is possible, whatever the record holds (`NC-GYM-CARD-ENGINE-OPS-118`).

- **The hash** is that of the crate `sha2`, which the package has already for the digests of files. The keyed construction is written out in module `wire`, since the two saved states are the point of it and no crate for it is in the workspace.
- **The comparison** takes all eight bytes at once. It needs no constant time: the key is printed in the rules, and nothing here is a secret.
- **The oracle** has a hash of its own, written from RFC 6234, because it may depend on no crate (`card-year-design.md` §3).
- **The platform.** `sha2` picks the instructions of the processor when the program runs. The result is the same on each, and a measurement names the machine (`../proof/proof-design.md` §17.6).

**What it costs is not known.** An approved request has four data legs at most, and two of them now take two blocks each. `gym/card-year/RESULTS.md` has a median of 200 ns for one decision, over the streams `slice` and `year`, at the revision and on the machine that it names. Beside that, four blocks of SHA-256 are not a small part. No figure is given here, because none was measured. `../proof/proof-design.md` §17.6 says what is to be measured and where the result goes.

### 11.4 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 7] = [1, 2, 3, 4, 5, 6, 10]; // a list, since versions are left out
pub const EVIDENCE_KEY: [u8; 32] = *b"nanocrick card year evidence key";
pub mod entry_mode { pub const CHIP: u8 = 1; pub const CONTACTLESS: u8 = 2; pub const SWIPE: u8 = 3;
    pub const KEYED: u8 = 4; pub const ON_FILE: u8 = 5; pub const ONLINE: u8 = 6; }
pub mod evidence { pub const PRESENT: u8 = 1; pub const NO_RESULT: u8 = 1 << 1; pub const CONFIRMED: u8 = 2 << 1; }

// record
#[repr(u8)] pub enum Proof { Proven = 1, Claimed = 2, Refused = 3 } // `Refused` is never written
/// The two states of HMAC-SHA-256 after the blocks of `EVIDENCE_KEY`.
pub struct EvidenceKey { /* private */ }
impl EvidenceKey { pub fn new() -> Self;
    /// The evidence value of an authorization leg, whatever the leg carries.
    pub fn value(&self, record: &WireRecord) -> [u8; 8];
    /// What a well formed authorization leg proves.
    pub fn judge(&self, record: &WireRecord) -> Proof; }

// layout
impl<S: SlotRead> LegPayload<S> { // of an authorization leg, from version 10 on
    pub fn entry_mode(&self) -> u8;        // 20
    pub fn evidence(&self) -> u8;          // 21
    pub fn evidence_value(&self) -> [u8; 8]; // 24
}
impl<S: SlotRead> ApprovalSlot<S> { pub fn presentation(&self) -> u8; } // 1, from version 10 on
```

- **Versions.** The versions a program knows are a list with gaps. What is asked of a version is `R >= 10`, never a position in the list. The kinds of version 10 are the seven of version 6 (`NC-GYM-CARD-ENGINE-RUN-235`).
- **Response codes** are those of version 6. Code 8 is free.
- **Slots.** At version 10 `fields`, `field`, `reserved` and `byte_name` know `presentation` as a field, and at every lower one byte 1 of APPROVAL as reserved (`NC-GYM-CARD-ENGINE-RUN-236`).
- **Payload.** `reserved_is_zero()` of a `LegPayload` looks, for an authorization leg at version 10, at payload bytes 22, 23 and 32 to 63. What a mode, an evidence byte and a value may hold is a check of its own.
- **Parameters.** Version 10 has the parameters of version 6 and refuses the same values (`NC-GYM-CARD-ENGINE-RUN-237`). The key is none of them.

### 11.5 A process that applies another version

No change of version to or from 10 is defined. Under a manifest that names 10 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-238`), and 10 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-239`). `unchecked_change` switches off neither. A life resumed between the two legs of a request, or between a refused request and a genuine one with its number, does what an uninterrupted one does, since all it needs is in the table (`NC-GYM-CARD-ENGINE-OPS-119`).

### 11.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where the value is computed** | `card.edge`, into a scratch byte | `card.issuer` and `card.network`, each for itself; an operator of its own before the network | Computing it twice doubles the cost and gives the two parties a way to disagree. An operator of its own would move the indexes of all others and own no slot byte either |
| **When the byte is declared** | From version 10 on | At every version | A declaration that a chain does not use would hide a write there from ownership verification |
| **What a refused leg becomes** | `REJECT` at `card.edge` | `PASS` with a note, and a decline by `card.network` and `card.issuer`; `DROP` | A note reaches operators that count before they decide, so that a forger uses up what belongs to the cardholder. A `DROP` leaves no trace |
| **A scratch byte that was not written** | Stored as the result 3 | Stored as claimed | 3 is no value of a correct chain, so VF1 finds it |
| **The states after the key** | Kept as run constants | Hashed for each leg | Half of the blocks |
| **A cache of values for the second leg** | None | The value of the `AUTH_DECIDE` kept for its `AUTH_RECORD` | An operator remembers nothing (§3.4), and in a hostile stream the second leg is another record |
| **`presentation` and the record leg** | Written by `card.issuer` with the other fields | Written by `card.edge` | `card.edge` owns no slot byte, so that a rejection can never follow a write to one |

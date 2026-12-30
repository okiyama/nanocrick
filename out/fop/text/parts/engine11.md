## 11. Rules Version 10

How a card was presented is the matter of `../rules/front-of-path-design.md`. A run of version 10 has the chain, the slot masks, the settlement and the interface to the engine that a run of version 6 has. Four things differ: `card.edge` computes a keyed value and owns a scratch byte, `card.network` and `card.issuer` read that byte, and `card.issuer` writes one byte more of an approval. Settlement does the same at both (`NC-GYM-CARD-ENGINE-TICK-046`), and which approvals are due does not change (`NC-GYM-CARD-ENGINE-SETTLE-093`).

### 11.1 `card.edge` owns a scratch byte

| | `R <= 9` | `R >= 10` |
|---|---|---|
| Owned slot bytes | none | none |
| Owned scratch bytes | none | byte 0 |

The declaration depends on the run constants the operator is built with (`NC-GYM-CARD-ENGINE-OPS-003`, `NC-GYM-CARD-ENGINE-OPS-100`); the rest of the chain is declared as at version 6 (`NC-GYM-CARD-ENGINE-OPS-120`). Below version 10 it is what it was, so a chain of a lower version is the same chain. Every operator has a scratch byte of its own index now but the last.

The rule that a rejection precedes every write (`NC-CORE-ABI-053`) still holds by the order of the work: `card.edge` makes all checks of `rules-design.md` §3.4 and of `../rules/front-of-path-design.md` §2 first, and only a leg that passes them has its value computed and its byte written (`NC-GYM-CARD-ENGINE-OPS-101`, `NC-GYM-CARD-ENGINE-OPS-103`). A malformed leg therefore costs no hash.

On an authorization leg that passes, `card.edge` finds the result by `../rules/front-of-path-design.md` §3 and leaves it in `op_scratch[0]`:

| `op_scratch[0]` | Meaning |
|---|---|
| 1 | proven |
| 2 | claimed |
| 3 | refused |

It does so on both legs, `AUTH_DECIDE` and `AUTH_RECORD` (`NC-GYM-CARD-ENGINE-OPS-102`). On every other record it writes nothing (`NC-GYM-CARD-ENGINE-OPS-104`), and the operators after it write no byte of a record but their own scratch byte (`NC-GYM-CARD-ENGINE-OPS-121`). It reads no slot, at this version as at any other (`NC-GYM-CARD-ENGINE-OPS-105`).

**A refused leg is no `REJECT`.** `card.edge` returns `PASS` for it, since the request reaches the right account and is answered there (`NC-GYM-CARD-ENGINE-OPS-106`). A `REJECT` would make it a dead letter, which no approval, no counter and no log would show.

**Why at the first operator.** The value is a statement about the record, like the CRC and the address, and needs no slot. The two operators that can answer a request both need the result, and neither may compute it for the other: `card.issuer` stands after `card.network`, and a value found there would come too late for the counters of the network.

### 11.2 The operators that read it

**`card.network`.** For an `AUTH_DECIDE` that is routed and late it looks at `op_scratch[0]` before it looks at anything else (`NC-GYM-CARD-ENGINE-OPS-107`). Its note for the issuer has one value more:

| `op_scratch[1]` | Meaning |
|---|---|
| 1 to 4 | as at `R = 6` (§3.2) |
| 5 | routed and late, and the network refuses the presentation |

With 5 it raises `network_next` as for any request and leaves `standin_sum` and `standin_count` alone (`NC-GYM-CARD-ENGINE-OPS-108`). A request that is not routed or in time has the note that it has at version 6, whatever `op_scratch[0]` holds (`NC-GYM-CARD-ENGINE-OPS-109`).

**`card.issuer`.** For an `AUTH_DECIDE` that it logs (`NC-GYM-CARD-ENGINE-OPS-110`):

- on 5 it logs code 8;
- on 1 it decides itself, in the order open account, presentation, request limit, funds. It takes the presentation from `op_scratch[0]`, and logs code 8 when that byte is neither 1 nor 2;
- on 2, 3 and 4 it does what it does at version 6.

For code 8 it returns `DROP` and adds nothing to `holds_window` (`NC-GYM-CARD-ENGINE-OPS-111`).

For an `AUTH_RECORD` it writes `presentation`, byte 1 of the approval, with the other fields of the leg and under the same condition, that bit 0 of `legs` was clear (`NC-GYM-CARD-ENGINE-OPS-112`, `NC-GYM-CARD-ENGINE-OPS-122`). The byte is `entry_mode` and the authentication code from the record and the result from `op_scratch[0]`, where a value other than 1 and 2 is stored as 3.

**`card.limit`** does not look at the byte. It counts a refused request as it counts one that is not routed (`NC-GYM-CARD-ENGINE-OPS-113`).

**A missing note is a refusal.** `op_scratch` is 0 when a record comes from the source, and any value but 1 and 2 means refused to both readers. A chain in which `card.edge` does not write its byte therefore refuses every request, and does not approve every one (`NC-GYM-CARD-ENGINE-OPS-114`). The first genuine request shows it.

Byte 1 of an APPROVAL slot lies in the mask of `card.issuer` at every version. Ownership verification does not see a write there below version 10, so a line forbids it (`NC-GYM-CARD-ENGINE-OPS-115`).

### 11.3 The key and the hash

HMAC-SHA-256 begins with two blocks that hold nothing but the key. They are hashed once, when the operator is built, and the two states of 32 bytes each are run constants like the others (`NC-GYM-CARD-ENGINE-OPS-116`). A value then takes two blocks: one for the message with its padding, one for the outer hash. No allocation is made for it (`NC-GYM-CARD-ENGINE-OPS-117`), and no panic is possible, whatever the record holds (`NC-GYM-CARD-ENGINE-OPS-118`).

- **The hash** is that of the crate `sha2`, which the package has already for the digests of files. The keyed construction is written out in module `wire`, since the two saved states are the point of it and no crate for it is in the workspace.
- **The comparison** takes all eight bytes at once. It needs no constant time: the key is printed in the rules, and nothing here is a secret.
- **The oracle** has a hash of its own, written from FIPS 180-4, because it may depend on no crate (`card-year-design.md` §3).
- **The platform.** `sha2` picks the instructions of the processor when the program runs. The result is the same on each, and a measurement names the machine (`../proof/proof-design.md` §17.6).

**What it costs is not known.** An approved request has four data legs at most, and two of them now take two blocks each. On a chain that spends a few hundred nanoseconds on a request, four blocks of SHA-256 are not a small part. No figure is given here, because none was measured. `../proof/proof-design.md` §17.6 says what is to be measured and where the result goes.

### 11.4 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 7] = [1, 2, 3, 4, 5, 6, 10]; // a list, since versions are left out
pub const EVIDENCE_KEY: [u8; 32] = *b"nanocrick card year evidence key";
pub mod response { pub const DECLINED_PRESENTATION: u8 = 8; } // from rules version 10 on
pub mod entry_mode { pub const CHIP: u8 = 1; pub const CONTACTLESS: u8 = 2; pub const SWIPE: u8 = 3;
    pub const KEYED: u8 = 4; pub const ON_FILE: u8 = 5; pub const ONLINE: u8 = 6; }
pub mod evidence { pub const PRESENT: u8 = 1; pub const NO_RESULT: u8 = 1 << 1; pub const CONFIRMED: u8 = 2 << 1; }

// record
#[repr(u8)] pub enum Proof { Proven = 1, Claimed = 2, Refused = 3 }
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
- **Slots.** At version 10 `fields`, `field`, `reserved` and `byte_name` know `presentation` as a field, and at every lower one byte 1 of APPROVAL as reserved (`NC-GYM-CARD-ENGINE-RUN-236`).
- **Payload.** `reserved_is_zero()` of a `LegPayload` looks, for an authorization leg at version 10, at payload bytes 22, 23 and 32 to 63. What a mode, an evidence byte and a value may hold is a check of its own.
- **Parameters.** Version 10 has the parameters of version 6 and refuses the same values (`NC-GYM-CARD-ENGINE-RUN-237`). The key is none of them.

### 11.5 A process that applies another version

No change of version to or from 10 is defined. Under a manifest that names 10 every other `apply_version` is refused (`NC-GYM-CARD-ENGINE-RUN-238`), and 10 is refused under every other manifest (`NC-GYM-CARD-ENGINE-RUN-239`). `unchecked_change` switches off neither. A life resumed between the two legs of a request, or between a refused request and its genuine repeat, does what an uninterrupted one does, since all it needs is in the table (`NC-GYM-CARD-ENGINE-OPS-119`).

### 11.6 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where the value is computed** | `card.edge`, into a scratch byte | `card.issuer` and `card.network`, each for itself; an operator of its own before the network | Computing it twice doubles the cost and gives the two parties a way to disagree. An operator of its own would move the indexes of all others and own no slot byte either |
| **When the byte is declared** | From version 10 on | At every version | A declaration that a chain does not use would hide a write there from ownership verification |
| **A scratch byte that was not written** | Read as refused | Read as claimed | A fault in the chain should stop approvals, not grant them |
| **The states after the key** | Kept as run constants | Hashed for each leg | Half of the blocks |
| **A cache of values for the second leg** | None | The value of the `AUTH_DECIDE` kept for its `AUTH_RECORD` | An operator remembers nothing (§3.4), and in a hostile stream the second leg is another record |
| **`presentation` and the record leg** | Written by `card.issuer` with the other fields | Written by `card.edge` | `card.edge` owns no slot byte, so that a rejection can never follow a write to one |

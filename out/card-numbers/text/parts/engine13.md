## 13. Rules Version 21

Card numbers that are resolved in front of the engine are the matter of `../rules/card-numbers-design.md`. A run of version 21 has the operators, masks, scratch bytes and settlement of version 12. `card.edge` asks another form of a number (`NC-GYM-CARD-ENGINE-OPS-140`), and asks it by the function that the resolver uses (`NC-GYM-CARD-ENGINE-OPS-143`). It computes the evidence value of a leg from the resolved record, so the account comes first and the value second, and a leg that it rejects for its value has the account in its dead letter (`../rules/card-numbers-design.md` §5.3). What the other three do with a resolved record is what they do at version 12 with its twin (`../rules/card-numbers-design.md` §7.1; `NC-GYM-CARD-ENGINE-OPS-141`, `NC-GYM-CARD-ENGINE-OPS-142`). What is new stands between the source and the engine: a **resolver**, which gives each request its account, and its file `numbers.bin`. The engine is as it is; `../rules/card-numbers-design.md` §2 names the places in it that this rests on.

### 13.1 The order of the wrappers

```
engine → addressed approvals (§4.1) → resolver → the observer of start (§5.4) → the caller's source → ingress.bin
```

`assemble` puts the resolver around the source it is given, and the wrapper of §4.1 around the resolver (`NC-GYM-CARD-ENGINE-SETTLE-095`). That wrapper reads the approval's slot in `domain_id` of the record legs. In front of the resolver this field is 0 in every one of them, and no approval would ever be found due. At `R <= 20` there is no resolver (`NC-GYM-CARD-ENGINE-SETTLE-107`).

`SETTLE-078` said that the source which `assemble` builds returns the caller's records unchanged. It ends at version 20. From 21 on the outer wrapper still changes nothing, and the resolver changes the four fields of the rules on the two kinds of leg, and no other byte (`NC-GYM-CARD-ENGINE-SETTLE-096`). `RUN-069` and `RUN-129` end with it: they promised that each call of the engine reaches the caller's wrapper and brings back that wrapper's own result. At version 21 this holds between the resolver and what the caller gave, for the source as for the storage of the file (`NC-GYM-CARD-ENGINE-RUN-257`). The engine gets the records, the length and the errors of the resolver.

§1 says that nothing outside the table matters. At version 21 one thing does: the list of numbers. Like the table it is brought back from what a commit counted, and from nothing else.

### 13.2 A pull

The resolver has a buffer of one batch, allocated once. In `pull`:

1. When nothing is held back, it pulls the inner source once, for as many records as it was asked for.
2. It takes the records one after the other: judges a creation, resolves a leg, hands on.
3. It stops behind the first record whose `status_flag` is `0xFF`, whether or not the engine will accept it, and holds back the rest.
4. Behind such a record it writes and syncs the entries that are new, and returns (`NC-GYM-CARD-ENGINE-SETTLE-099`).

It never pulls the inner source while something is held back (`NC-GYM-CARD-ENGINE-SETTLE-097`, `NC-GYM-CARD-ENGINE-SETTLE-098`). So `sidecar_offset()` always speaks of exactly the records that were handed on (`NC-CORE-RT-074`). It returns 32 times the number of entries that are written and synced (`NC-GYM-CARD-ENGINE-SETTLE-100`).

A CHECKPOINT that the engine rejects also ends a pull and may write. That costs a sync and does no harm: the next commit counts the entries.

After an END_OF_STREAM that the engine accepts the resolver changes and writes nothing more (`NC-GYM-CARD-ENGINE-SETTLE-105`). The engine asks for nothing then, but a source must not rely on it.

A write or a sync that fails ends the pull with that error. No record of the pull is handed on, and the engine ends the run (`NC-GYM-CARD-ENGINE-SETTLE-103`).

*No write during a commit.* The first stage sends the barrier and waits until it is committed before it pulls again (`NC-CORE-RT-074` and the engine's barrier). `numbers.bin` and an image are never written at the same time.

### 13.3 A restore

Before `restore_sidecar` the engine calls `seek` and pulls one record, to compare it with the image. Until then the resolver hands records on as they come, and calls nothing on its file. `seek` drops what is held back (`NC-GYM-CARD-ENGINE-SETTLE-101`).

**The index of a record** is what an entry holds, so the resolver has to know where in the input it stands. After a restart that is not 0. The engine seeks to the record before the offset, pulls it, and seeks to the offset itself; on a fresh start it seeks to 0 alone. So the first record behind `restore_sidecar` has the index that the last `seek` named, and each record handed on after it one more (`NC-GYM-CARD-ENGINE-SETTLE-108`). A resolver that begins again at 0 finds every account and writes wrong entries (N16).

`restore_sidecar(L)` then does, in this order (`NC-GYM-CARD-ENGINE-SETTLE-102`):

1. open the file and ask for its length, and refuse when it is below `L`;
2. when `L` is not 0, read `L` bytes from offset 0, check each entry, and fill the list;
3. when the file is longer than `L`, `set_len(L)` and `sync_data`;
4. call `restore_sidecar(L)` on the inner source.

A file that is refused is left as it was, tail included, because nothing is cut before every entry has passed.

The call to the inner source is the last, because the probe of the proof leaf takes it for the end of the restore (`NC-GYM-CARD-PROOF-078`).

The sinks are cut before. A kill between the two leaves sinks that are cut and a file that is not. The next restore chooses the same image and cuts what is left. What a stopped and resumed run gives is what one gives that was never stopped (`NC-GYM-CARD-ENGINE-SETTLE-106`).

### 13.4 The file in the start sequence

`numbers.bin` is reached through a `Storage`, the engine's interface for the savepoint, and not through `std::fs`. It has a seam of its own, since the savepoint's storage is moved into the engine: `Seams::numbers`. The file lies in the directory of the savepoint's base path, beside the images. Whatever wraps the one can wrap the other, and that is how the fault injection of the proof leaf reaches it (`NC-GYM-CARD-ENGINE-RUN-251`).

The steps of §5.4 at `R >= 21`:

| Step | What is added |
|---|---|
| 7 | `numbers.bin`, when it exists, is a plain file (`NC-GYM-CARD-ENGINE-RUN-247`). A valid image whose `slab_write_offset` is no multiple of 32 or above `128 × A` is refused |
| 8 | When an image is valid, `numbers.bin` exists as the sinks do (`NC-GYM-CARD-ENGINE-RUN-248`) |
| 9 | `numbers.bin` is at least as long as the newest valid image counts, and its entries up to there pass the check of §13.3. Nothing is cut (`NC-GYM-CARD-ENGINE-RUN-249`) |
| 10 | Nothing: the sum stays a lower bound, and the list is not in it |
| `create_sinks` | creates `numbers.bin` with the two sinks by the same rule, and syncs the directory after all three (`NC-GYM-CARD-ENGINE-RUN-250`) |

These checks come before any wrapper is called and any sink is cut, like all others. The resolver makes them again, since `assemble` can be called without `start` (`NC-GYM-CARD-ENGINE-SETTLE-104`).

Among several refusals the first is given, as in §5.4. The new ones take these places in the order of `RUN-045` (`NC-GYM-CARD-ENGINE-RUN-258`): the kind of `numbers.bin` directly behind that of `dlq.bin`; the length that a valid image counts directly behind the check of the images; a missing `numbers.bin` directly behind a missing `dlq.bin`; its length and its entries directly behind the checks of the restore. A directory of that name, or a file that cannot be opened to be read and written, is `NC-E-IO` as for a sink (`NC-GYM-CARD-ENGINE-RUN-259`).

**Without `start`.** `assemble` opens no file. The resolver opens `numbers.bin` in `restore_sidecar`, to be read and written, and never creates it: that is the part of `create_sinks`, or of a caller that does without it. A file that is not there is refused, at length 0 as well (`NC-GYM-CARD-ENGINE-SETTLE-109`).

At `R <= 20` no step looks at the name, and a file that has it is left alone (`NC-GYM-CARD-ENGINE-RUN-255`).

**At the end of a run** the file may be longer than the last commit counts: entries behind the last accepted CHECKPOINT. `stream_digest` and every comparison take the first `slab_write_offset` bytes of it, as the sinks are read up to the counts of the image (`NC-GYM-CARD-ENGINE-RUN-252`). `Begun::check` (§5.5) therefore asks that it is there and not shorter than that, and does not ask for an exact length as it does of the sinks (`NC-GYM-CARD-ENGINE-RUN-260`).

### 13.5 Refusals

| Code name | Exit code | Refusal |
|---|---|---|
| `CARD-E-FILE-KIND` | 65 | `numbers.bin` is not plain |
| `CARD-E-SINK-MISSING` | 65 | `numbers.bin` is gone and a valid image counts it |
| `CARD-E-NUMBERS` | 65 | `numbers.bin` is shorter than a valid image counts, one of its entries is damaged or belongs elsewhere, or the image counts a length that no run writes |
| `CARD-E-VERSION` | 64 | 21 is to be applied to a run of another version, or another to one of 21 (`NC-GYM-CARD-ENGINE-RUN-253`, `NC-GYM-CARD-ENGINE-RUN-254`) |

`CARD-E-NUMBERS` is a new name.

### 13.6 Interface

```rust
// consts
pub const RULES_VERSIONS: [u32; 9] = [1, 2, 3, 4, 5, 6, 10, 12, 21];
pub const NUMBERS_FILE: &str = "numbers.bin";
pub const NUMBERS_ENTRY: usize = 32;

// record, from rules version 21 on
/// The number of this class and issuer with these eight drawn digits. `None` for a class above 3 or digits above 99,999,999.
pub fn drawn_number(class: u8, issuer: u16, digits: u32) -> Option<u64>;
/// The class of a number that has its form and this issuer.
pub fn drawn_class(number: u64, issuer: u16) -> Option<u8>;
/// What `card.edge` lets through as a creation, and the resolver enters: the one test of both.
pub fn creation(rec: &WireRecord, constants: &RunConstants) -> Option<Creation>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Creation { pub account_slot: u32, pub class: u8, pub number: u64, pub binds: bool }

// numbers
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry { pub number: u64, pub account_slot: u32, pub class: u8, pub bound: bool, pub record_index: u64 }
impl Entry { pub fn to_bytes(&self, run_tag: u64, place: u64) -> [u8; 32]; pub fn from_bytes(b: &[u8; 32], run_tag: u64, place: u64) -> Option<Self>; }
/// The list and the file, without a source: what the resolver and the image check share.
pub struct Numbers { /* private */ }
impl Numbers {
    pub fn read(bytes: &[u8], constants: &RunConstants) -> Result<Self, NcError>;
    pub fn account(&self, number: u64) -> Option<u32>;
    pub fn enter(&mut self, c: Creation, record_index: u64);
}
pub struct Resolver<S, Nu: Storage> { /* private */ }
impl<S: Source, Nu: Storage + Send> Source for Resolver<S, Nu> where Nu::File: Send { /* 13.2, 13.3 */ }

// run
pub struct Seams<S, E, D, St, Nu> { pub source: S, pub egress: E, pub dlq: D, pub storage: St, pub numbers: Nu }
```

A `Source` has to be `Send`, and the resolver keeps the open file. `Storage` asks nothing of its `File`, so `assemble`, `start` and `Wrappers` have to ask for `File: Send`, as `std::fs::File` is.

`Wrappers::storage` is called a second time for `numbers`, directly after the first (`NC-GYM-CARD-ENGINE-RUN-256`), so a caller that wraps the storage of the savepoint wraps this one without another method, and is told by the path which file a call concerns.

The parameters are those of version 12 (`NC-GYM-CARD-ENGINE-RUN-245`), and so are the record kinds and the names of the fields (`NC-GYM-CARD-ENGINE-RUN-246`).

### 13.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Where the swap is made** | In a wrapper around the source | In `card.edge` | An operator is called when the slot is taken already, and is handed this one slot |
| | | A stage of the engine | A contract, a file format and a restore rule for every application, for one that needs it |
| **What ends a pull** | Every record with status `0xFF` | A CHECKPOINT that the engine will accept | The resolver does not know the last epoch. A pull that ends too often is right |
| **When the file is synced** | In the pull that ends with the CHECKPOINT | In a call of its own by the engine | The engine has none. The length must stand before `sidecar_offset` is asked |
| **How the file is reached** | A second `Storage` | `std::fs`; a `Sink` | Writes that the proof leaf cannot delay, tear or forget would be out of its reach. A `Sink` cannot be read back |
| **What the restore does with a bad file** | Refuses | Rebuilds the list from the ingress | Whoever damages a run should hear of it, as with a short sink |
| **When the file is cut** | After every entry has passed | Before it is read | A file that is refused would have lost its tail |
| **When the start looks at the file** | In step 9, before anything is changed | Only in `restore_sidecar` | The sinks would be cut by then |
| **The list in memory** | A hash map from number to slot, and two bits to a place | A sorted file that is searched | Four numbers to an account fit in memory where the slot table does |

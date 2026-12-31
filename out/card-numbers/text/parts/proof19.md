## 19. Rules Version 21: Card Numbers Resolved in Front of the Engine

What this document says of a version-12 stream or image holds for one of version 21 as well, with what this section adds. A *version-21 stream* is one whose manifest gives rules version 21 (`../rules/card-numbers-design.md`). *Number*, *creation*, *bound*, *entry*, *tail* and *resolved record* are the words of §1 there, *the number file* is `numbers.bin`, and the *numbers cases* are the worked examples of `../rules/card-numbers-examples.md`.

One question is new: **does a run bring back what stands beside the table, in step with it?** The list of numbers is the first such thing. A run whose file is never cut, or never read, gives right results on almost every stream. So the streams, the kills and the floors here are made for the few places where it does not.

### 19.1 Commands and files

- `--rules-version 21` makes a stream of version 21 (`NC-GYM-CARD-PROOF-1480`). `--early-number-permille` is a usage error at every other version (`NC-GYM-CARD-PROOF-1481`).
- `run` prints after the line `credentials` one line `numbers` with the entries that the last commit counts, those of them without a number, and the requests that found no account (`NC-GYM-CARD-PROOF-1482`). A well-formed stream has dead letters here, two for each request that finds no account and two for each that is refused for its presentation. The manifest says how many there are of each, and `start` is given the sum (`NC-GYM-CARD-PROOF-1538`). Below version 21 no text has this line, the name of the file or one of VN1 to VN6 (`NC-GYM-CARD-PROOF-1483`).
- `numbers.bin` belongs to the run directory (§2.1) and is treated there as `dlq.bin` is (`NC-GYM-CARD-PROOF-1535`): `--fresh` removes it, a `compare.tmp/`, `reference/` or `killed/` that an earlier command left may hold it, and it has to be a plain file. Without a manifest nobody knows the version, so there its name alone tells of a lost stream. `check` wants it as it wants the sinks (`NC-GYM-CARD-PROOF-1536`).
- The digest of a run (§4) has one line more, `numbers`: length and SHA-256 of the committed part (`NC-GYM-CARD-PROOF-1484`). An epoch line of `epochs.tsv` has the committed length and the hash of the file up to it as further fields (`NC-GYM-CARD-PROOF-1485`), so two lives that commit the same epoch are compared in it.
- `compare` compares the file with the oracle's, entry by entry, and names the first that differs with its account, class and record index (`NC-GYM-CARD-PROOF-1486`).
- `--apply-rules` with another version is refused over a version-21 stream, and 21 over any other (`NC-GYM-CARD-PROOF-1487`).

### 19.2 Streams in the suites

| Name | Stream |
|---|---|
| `resolved` | The world leaf's set `resolved`, its small world of rules version 21. Well formed (`NC-GYM-CARD-PROOF-1488`) |
| `hostile-resolved` | `resolved` with every mutation kind of version 21 applied once (`NC-GYM-CARD-PROOF-1489`) |
| `hostile-resolved-<kind>` | `resolved` with one of the nine kinds that version 12 does not have, applied three times (`NC-GYM-CARD-PROOF-1490`) |
| `numbers-aimed` | The stream `aimed` of `gym/card-year/third-model/card-numbers/vectors.json`: 30 records and five CHECKPOINTs. In its second and in its third interval a number is used before it is created, and used again in the interval after that (`NC-GYM-CARD-PROOF-1491`) |
| `numbers-flood` | `resolved`, and behind each of its requests ten more by numbers that nobody has, each number another one (`NC-GYM-CARD-PROOF-1492`) |

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `resolved`, `hostile-resolved`, `numbers-aimed`, every barrier; the numbers cases; the comparison of versions 12 and 21 (§19.3) (`NC-GYM-CARD-PROOF-1493`) | `numbers-flood` and each `hostile-resolved-<kind>` |
| `invariants` | `resolved`, `hostile-resolved` (`NC-GYM-CARD-PROOF-1494`) | each `hostile-resolved-<kind>` |
| `kills` | `numbers-aimed`: 3 seeds with 12 kills each, and the plans of §19.4 | `resolved`: 3 seeds with 25 kills each (`NC-GYM-CARD-PROOF-1495`) |
| `barriers` | `numbers-aimed`: every call of every commit, restore and write of the number file (`NC-GYM-CARD-PROOF-1496`) | — |
| `matrix` | `resolved`, 25 cells (`NC-GYM-CARD-PROOF-1497`) | `resolved` in full |
| `power` | `numbers-aimed` (§19.5) | — |
| `errors` | `numbers-aimed` (§19.5) | — |
| `determinism` | — | `resolved` (`NC-GYM-CARD-PROOF-1498`) |

**The flood.** At the end of `numbers-flood` the file must have the entries that it has at the end of `resolved`, but for the record indexes, which ten more requests move, and the checksums over them; and every barrier must have its table (`NC-GYM-CARD-PROOF-1499`). The dead letters are what grows, by two for each request, as for any rejected record.

**What the suites count.** Each count is over the version-21 streams of the suite, and one that is 0 fails it:

| Suite | Count |
|---|---|
| `oracle` | requests that find no account and would find one if the list of the end of the stream were asked; approved requests without an evidence value, by class (`NC-GYM-CARD-PROOF-1500`) |
| `kills`, `barriers` | restarts that found a tail, by whole entries and torn; restarts after which a request came whose number a committed entry had brought; restarts after which a request came, found no account, and used a number that stood in the tail (`NC-GYM-CARD-PROOF-1501`) |

The third count of `kills` is the one that matters: without it no kill has shown that a file is cut.

### 19.3 Numbers cases

Each of N01 to N16, N20 and N23 is one stream, N20 at rules version 12 and all others at 21, so the suite has **18 numbers cases** and fails when it ran another number (`NC-GYM-CARD-PROOF-1502`). They are run and judged as the credential cases are (§18.3), with the number file beside the slots (`NC-GYM-CARD-PROOF-1503`, `NC-GYM-CARD-PROOF-1504`). N17, N18, N19, N21 and N22 are tables of files, legs, records, parameters and bytes, and are asked of the two programs directly; N17 of the pipeline alone, since the oracle has no file (`NC-GYM-CARD-PROOF-1505`). The streams, tables and files of `vectors.json` are given to both (`NC-GYM-CARD-PROOF-1506`).

**Versions 12 and 21.** For `resolved` and `hostile-resolved` the suite writes the twin stream (`../rules/card-numbers-design.md` §7.1) with a function of its own, runs it at version 12, and requires equal tables at every barrier (`NC-GYM-CARD-PROOF-1507`). Everything that was shown for version 12 is held against version 21 that way. The check is shown able to fail with one number of the twin stream exchanged for that of another account (`NC-GYM-CARD-PROOF-1508`).

**The resolver alone.** Tests call it with a source and a storage of their own, without an engine. They hold it to one order of calls for every batch size from 1 to the length of `numbers-aimed` (`NC-GYM-CARD-PROOF-1509`): nothing behind a `0xFF` record, the write and the sync before the return, no call on the file before `restore_sidecar`, the inner source's `restore_sidecar` last.

**One test for two.** For every `ACCOUNT_OPEN` and `CREDENTIAL` of the version-21 streams a test asks the resolver whether it entered the record and `card.edge` whether it let it pass, and requires the same answer (`NC-GYM-CARD-PROOF-1510`).

### 19.4 Kills around the file

**The probe** sees the number file through the second storage that `Wrappers::storage` gives (`../engine/engine-design.md` §13.4). It has to tell the two apart by the path, because a read at offset 0 and a write at offset 0 mean a savepoint header on one file and an entry on the other (`NC-GYM-CARD-PROOF-1511`). Calls on the number file during a restore belong to the restore, and stand between the cut of the sinks and the last call (`NC-GYM-CARD-PROOF-1537`): `open` and `len`; `read_at` when the committed length is not 0; `set_len` and `sync_data` when the file is longer. During the run they are in no phase that §5.2 knows, so there is a new kill class.

For a version-21 stream (`NC-GYM-CARD-PROOF-1512`, `NC-GYM-CARD-PROOF-1513`):

| `d0 mod 16` | Class |
|---|---|
| 0 to 4 | `commit` |
| 5 to 7 | `restore`, with the index `d2 mod 24`, since a restore can have five calls more, 22 in all |
| 8, 9 | `source` |
| 10, 11 | `numbers` |
| 12 | `egress` |
| 13 | `dlq` |
| 14, 15 | `tick` |

A `numbers` kill lands on the first write of the target interval when `d2` is even and on the first sync when it is odd. An interval has one of each at most, but for one with a CHECKPOINT that the engine rejects, which ends a pull too. A write is whole when `d3` is even and torn after `(d3 >> 1) mod length` bytes when `d3` is odd. An interval without a new entry has no such call, and the kill becomes a `source` kill.

Below version 21 the schedule is what it was, number for number.

**`N15-aimed`.** At every scale `attack kills` makes a run of explicit plans over the stream of N15, with these lives killed in this order (`NC-GYM-CARD-PROOF-1514`):

| Kill | On disk | What the next life must do |
|---|---|---|
| inside the write of the token's entry, after 17 bytes | half an entry in the tail | cut it, and dead-letter the request that stands before the issue |
| right after the sync of that entry | a whole entry in the tail | the same |
| inside the second commit, before its header is written | the same | the same |
| right after that commit | the entry, counted | approve the request that stands behind it |

Each life that is to find a tail must have found it, by the length of the file before the restore, or the kills have shown nothing (`NC-GYM-CARD-PROOF-1515`). The kills over version-21 streams are counted on lines of their own (`NC-GYM-CARD-PROOF-1516`).

### 19.5 Storage that loses, tears and fails

The number file goes through the engine's `Storage`, like the savepoint. So everything that §6 does to one it can do to the other. What each part has to learn:

| Part | What it does to the number file | What has to be added |
|---|---|---|
| `proof::power` | forgets writes and names that were not synced | a file of its own in the model, created with the sinks and its directory synced. The order of calls is compared between partitions for each file by itself: the first stage writes the number file while a later stage may still write to a sink (`NC-GYM-CARD-PROOF-1517`) |
| `proof::errors` | lets each call fail, without effect, after it, or half done | its calls are counted as kinds of their own. The requirement is that of the savepoint: the run ends with the error, no later commit follows, the next run on working storage gives the right result (`NC-GYM-CARD-PROOF-1518`) |
| `attack barriers` | a kill at every call | the calls of §19.4 |
| `attack sim` | — | nothing: its crashes are kills between calls of the savepoint, and those of this file are in `barriers` |

**A sync that is missing** shows only in `power`: a kill leaves what was written, with or without a sync. After a power cut that loses it, the savepoint counts entries that are not there, and the start refuses with `CARD-E-NUMBERS`. A control run with a resolver that does not sync must end that way at least once (`NC-GYM-CARD-PROOF-1519`).

**A file that somebody changed.** Over the run directory of a stopped run a test puts each file of N17 in the place of `numbers.bin`, and a symbolic link, a second name and a file of a run with another `RUN_TAG`. It requires the refusal of `../engine/engine-design.md` §13.5, before any other file changes (`NC-GYM-CARD-PROOF-1520`). One bit at a time, every bit of a committed file of three entries is changed as well: 768 starts, each refused (`NC-GYM-CARD-PROOF-1521`).

### 19.6 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VN1, VN2 | the number file and one image | at every barrier of any version-21 stream (`NC-GYM-CARD-PROOF-1522`) |
| VN6 | two of them | wherever V18 is (`NC-GYM-CARD-PROOF-1523`) |
| VN3, VN4, VN5 | the file, the ingress and both sinks | at every barrier, for a run directory (`NC-GYM-CARD-PROOF-1524`) |

The invariants of the lower versions read resolved records, which the checker makes from the ingress with the committed file (`NC-GYM-CARD-PROOF-1525`). What cannot be judged is named as skipped, and below version 21 none of the six is named (`NC-GYM-CARD-PROOF-1526`).

Each row below takes the run directory at the end of N16 and changes one thing. A changed entry gets the checksum that belongs to it, as a wrong program would write it, but for the first row. The checker must report the invariants of the row and no other (`NC-GYM-CARD-PROOF-1527`):

| Planted | Judged with | Reported | The wrong rule behind it |
|---|---|---|---|
| Byte 40 of the file, which is in the second entry, is one more | egress | VN1, VN2, VN4 | a damaged entry is taken as it is |
| The second entry stands there twice | egress | VN1, VN2 | a repeated issue makes an entry |
| The last entry is missing | egress | VN2, VN4 | the length is taken too early |
| An entry for a token of account 1 that nobody issued | egress | VN2 | a rejected creation is entered |
| `token_2` of account 0 was never issued | egress | VN2 | table and file are of two barriers |
| The entry of the second token binds its number | egress | VN2 | an end binds |
| The same | egress, ingress | VN2, VN3 | |
| The first token has other digits | egress | VN4 | a second issue replaces the first |
| The entry of account 1 names another record | egress | nothing | records are counted otherwise |
| The same | egress, ingress | VN3 | |
| The virtual card has other digits | egress, the image before | VN4, VN6 | an entry is written over |

### 19.7 Claims

| Id | Claim | Attacks |
|---|---|---|
| N1 | At rules version 21 every request is charged to the account that the records before it gave its number to, or to none; the list of numbers survives a kill at any point and a power cut in step with the slot table; the number file never has more than four entries for an account; and behind the resolver a year is what version 12 makes of its twin | the numbers cases; `resolved`, `hostile-resolved` with their floors; `numbers-aimed` under kills at every call, power cuts and failed calls; `N15-aimed`; `numbers-flood`; the twin streams; VN1 to VN6 |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | A number that nobody has is answered | **False** by rule: it is a dead letter |
| — | Numbers are secret, or cannot be guessed | **False**. The input holds them beside their accounts, and eight digits can be tried |
| — | A clearing, a payment or an advice under a wrong account is noticed | **False**. They name the account by slot |
| — | Trying numbers is limited | **False**. No counter belongs to a number |
| — | A number given to two accounts is reported | **False**. The entry without a number shows it to whoever looks |
| — | A number file of another input with the same `RUN_TAG` is refused | **False**, as for the images: `RUN_TAG` is all that is compared |
| — | A year that changes into version 21 or out of it | Not claimed: a program refuses it |
| — | What the resolver costs | **Not measured**. What there is to measure is in `../rules/card-numbers-design.md` §12 |
| — | Version 21 under kills from outside, and in the engine attacks | **Not attacked**. `external` and `engine` run no version-21 stream |

**How a pass could mean nothing.** Six ways are new:

| The empty pass | Prevention |
|---|---|
| The file is never cut. The replay writes the same entries again, and nothing shows | requests before the creation of their number, in the interval of a kill, and the count of §19.2 |
| The list is lost, and no number is used again | the count of requests after a restart whose number an earlier life committed |
| A wrong account is hidden by the evidence value: the request is a dead letter, as a forged one would be | the floor of approved requests without a value |
| Resolver and `card.edge` share a wrong test | the oracle, which has it written again, and N08 and N19 |
| Pipeline and oracle hold back alike | the oracle has no batches |
| The file is compared with itself | the oracle makes its bytes from the input |

### 19.8 Mutants and allocations

The mutants are made in the resolver, the number file, the function for numbers and `card.edge` (`NC-GYM-CARD-PROOF-1528`). "N" names a numbers case:

| Mutant | Caught by |
|---|---|
@@MUTANTS@@

These need a kill or a batch, and are caught by `attack kills`, `barriers` or `power` over `numbers-aimed` (`NC-GYM-CARD-PROOF-1529`):

| Mutant | Shows after |
|---|---|
| The list is read from the whole file, which is cut afterwards | a kill between write and commit |
| Nothing is held back behind a CHECKPOINT | no kill: the committed length is another |
| The length is taken after the next pull | no kill: the same |
| The entries are written with the next pull | no kill: the same |
| The entries are synced after the commit, or never | a power cut |
| At length 0 the file stays as it is | a kill before the first commit |
| The list learns a number one pull later | no kill, with a batch of one record |

The rows marked as missed are run on the checker with ingress and file at hand, and it is expected to stay silent (`NC-GYM-CARD-PROOF-1530`).

The allocation test of §11.4 also runs `resolved` (`NC-GYM-CARD-PROOF-1531`). The resolver allocates when a creation comes, for its entry and for the list, and at no request. One defective subject is added to its table (`NC-GYM-CARD-PROOF-1532`):

| Id | Defect | Finding |
|---|---|---|
| D40 | The resolver allocates once, at the first request that finds no account, over `resolved`; in both partitions, verification on | one allocation, of the resolver, at that record |

### 19.9 The oracle

The oracle accepts `R = 21` with the parameters of version 12 (`NC-GYM-CARD-PROOF-1533`). It keeps a list of its own and no file. Beside the slots it gives the bytes that the number file must have (`NC-GYM-CARD-PROOF-1534`):

```rust
impl Model { /// The committed number file: empty below version 21, and before the first accepted CHECKPOINT.
    pub fn numbers(&self) -> Vec<u8>; }
```

It judges a creation, makes check digits, checksums and the evidence value with code of its own.

### 19.10 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **The kill class** | One of its own from version 21 on | `source` with a higher index | A drawn `source` kill lands behind the write of the file only by luck, and never between write and sync |
| **The schedule of lower versions** | Unchanged | One schedule for all | Every recorded kill list would change |
| **The stream for power cuts and failed calls** | `numbers-aimed` | `resolved` | These suites run a stream once for every call. `resolved` has 76 barriers |
| **The twin** | Written by the test | Written by the resolver under a switch | A mistake of the resolver would be in both |
| **What the digest covers** | The committed part | The whole file | Entries behind the last commit belong to no commit |

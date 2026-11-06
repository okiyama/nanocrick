---
parent: high-level-design
prefix: NC-INGRESS
---

# Ingress — Leaf LLD (`NC-INGRESS`)

Parent: `docs/high-level-design.md` (§3, Zero-ETL ingress and the coat check)
Depends on: `NC-CORE-ABI` (`WireRecord`, CRC-32/ISO-HDLC, layout ids), `NC-CORE-STATE` (`slab_write_offset`, the barrier record form, savepoint validation, the `Storage` seam), `NC-CORE-RT` (the `Source` trait and its sidecar cursor, the CLI exit-code convention)
Specs: `ingress-specs.md`
Targets: `crates/nanocrick-ingress/` (lib `nc_ingress`, bin `nc-ingest`)

## 1. Context and design philosophy

Production data arrives as JSONL logs, Parquet dumps and JSON message streams. The engine accepts only 128-byte `WireRecord`s (ABI LLD §3): a 64-byte envelope (`sequence_id`, `timestamp_ns`, `domain_id`, `category_code`, `status_flag`, `layout_id`, `primary_value`, `secondary_value`, CRC and dead-letter fields, `op_scratch`) and a 64-byte payload. `nanocrick-ingress` is the boundary between the two. It turns each source object into one `WireRecord` through a declarative `mapping.yaml`, so no user writes Rust to get data in.

Four rules shape the crate:

- **Variable-length data stops at the boundary.** A string becomes a fixed-width integer (xxHash64 or a dense interner, §4), or its whole source object is coat-checked: appended to an append-only `slab.bin` and replaced in the record by a 16-byte ticket (§5). The engine routes, windows and checkpoints the 128-byte record and never opens the slab. Only the claim-ticket egress adapter (§6) reads blobs back, one positional read per alert.
- **Every output is a pure function of the input bytes and the configuration.** The ingress `.bin`, `slab.bin`, `interner.bin` and `rejects.jsonl` depend only on the source bytes, the mapping and the barrier options. The adapter reads no clock, environment, host name or random source. A restore therefore re-derives the adapter's position from the source instead of storing it (§7).
- **The adapter allocates; the engine does not.** Parsing JSON and Parquet, building interner tables and buffering blobs allocate at the boundary. The records the adapter hands the engine land in the engine's pre-allocated batch buffer (`Source::pull`).
- **Bad input is rejected, not crashed on.** A source object that cannot become a valid record is written to `rejects.jsonl` with a reason and never becomes a `WireRecord`. A record that is a valid `WireRecord` but fails host validation (a `domain_id` beyond `slot_count`, for example) is the engine's to dead-letter (ABI LLD §5), with its exact reason code.

Terms used throughout:

- **Source unit**: one JSONL line, one Parquet row, or one Kafka message value. Its **source index** is its 0-based position in the source (every line counts, blank or not).
- **Record index**: the 0-based position of a `WireRecord` among all records the adapter yields from the start of the source, control records included. It is the runtime's `ingress_index` (runtime LLD §2) and the savepoint's `ingress_record_offset` counts in it.
- **Accepted unit**: a source unit that becomes a data record. A **rejected unit** becomes a line of `rejects.jsonl` instead.
- **Whitespace**: the four JSON whitespace bytes SP (0x20), HT (0x09), CR (0x0D) and LF (0x0A), and only those, wherever this LLD trims or tests for whitespace.
- **Position `k`**: the adapter has returned records `0..k−1`, and its next pull returns record `k`.

## 2. Mapping language (`mapping.yaml`)

### 2.1 Document

A mapping is one YAML document with these keys:

| Key | Required | Value |
|---|---|---|
| `layout` | yes | The record's `layout_id`: a catalogue data layout name (`fraud_auth`, `lob_order`, `ecs_command`, `clearing_auth`, `clearing_settle`), its id `1..5`, or an application layout id `128..255` (ABI LLD §7.1), as a decimal or `0x` hexadecimal integer. |
| `slot_count` | when `intern` is used | Integer `1..=2^32`: the pipeline's slot count, the interner's capacity (§4.2). |
| `coat_check` | no (default `false`) | `true` coat-checks every accepted unit (§5). |
| `fields` | no | A map from envelope target to source expression (§2.2). |
| `payload` | no | An ordered list of payload entries `{ offset, width, from, as | hash }` (§2.4). |

### 2.2 Targets and expressions

| Target | Type | Expressions allowed | When unmapped |
|---|---|---|---|
| `sequence_id` | `u64` | `as: u64`; `sequence: auto` | `sequence: auto` |
| `timestamp_ns` | `u64` | `as: u64`; `timestamp: rfc3339 \| epoch_ms \| epoch_s \| epoch_ns` | `0` |
| `domain_id` | `u32` | `as: u32`; `intern: dense` | `0` |
| `category_code` | `u16` | `as: u16` | `0` |
| `primary_value` | `i64` | `as: i64`; `hash: xxh64` (the hash's bit pattern as `i64`) | `0` |
| `secondary_value` | `u64` | `as: u64`; `hash: xxh64` | `0` |
| payload entry of width `w` | `w` bytes, little-endian | `as:` the integer type of width `w` (`u8`/`i8`, `u16`/`i16`, `u32`/`i32`, `u64`/`i64`); `hash: xxh64` when `w = 8` | zero bytes |

An expression is a YAML map. Every form except `sequence` names a source path with `from:` and carries at most one transform key:

- `{ from: PATH }` — integer coercion into the target's type (the same as `as:` with the target's type).
- `{ from: PATH, as: T }` — integer coercion (§2.3); `T` must be the target's type.
- `{ from: PATH, timestamp: UNIT }` — timestamp conversion (§2.3).
- `{ from: PATH, hash: xxh64 }` — edge hash (§4.1).
- `{ from: PATH, intern: dense }` — dense interner (§4.2).
- `{ sequence: auto }` — no source field: the number of data records the adapter has yielded before this one, counted from the start of the source (`0` for the first). Because it counts from the source start, a restored adapter continues the same numbering (§7).

**Paths.** `PATH` is a dot path: segments separated by `.`, each a key of a JSON object, evaluated from the unit's top-level object (`merchant.name` is key `name` of the object at key `merchant`). Arrays are not indexed. A path whose value is absent or JSON `null`, or whose intermediate value is not an object, is the reject reason `missing_field`. For a JSON object with a repeated key, the last occurrence is the key's value.

### 2.3 Value rules

**Integer coercion** (`as`, and the integer read of `epoch_*` timestamps). The adapter classifies a JSON number by its raw text as written in the source (`serde_json` `RawValue` / arbitrary-precision numbers), never through a floating-point value. A value is an integer of the target type `T` when it is either a JSON number written as an integer literal (`-?(0|[1-9][0-9]*)`, no fraction, no exponent) or a JSON string of ASCII decimal digits (`[0-9]+`, or `-[0-9]+` when `T` is signed), and its value lies in `T`'s range. A number written with a fraction or an exponent is `not_an_integer` whatever its value (`1.5`, `1.0`, `1e3`), as is any non-number non-string value and any string of another form (`true`, `"12a"`, `""`). A value of either integer form outside `T`'s range is `out_of_range`, however many digits it has (`-1` or `"70000"` into `u16`; `18446744073709551616` into `u64`).

**Timestamps** (target `timestamp_ns`, nanoseconds since 1970-01-01T00:00:00Z):

| Unit | Source value | Result |
|---|---|---|
| `rfc3339` | A JSON string `YYYY-MM-DD(T\|t)HH:MM:SS[.F](Z\|z\|+HH:MM\|-HH:MM)`, `F` one to nine digits, every field in its calendar range (leap years honoured, second `00..59`), offset hour `00..23` and offset minute `00..59` | The instant in nanoseconds; a fraction shorter than nine digits is right-padded with zeros |
| `epoch_s` | An integer of type `u64` | value × 10⁹ |
| `epoch_ms` | An integer of type `u64` | value × 10⁶ |
| `epoch_ns` | An integer of type `u64` | value |

A string that does not match the `rfc3339` grammar or its ranges, or a non-string value under `rfc3339`, is `bad_timestamp`. An instant before 1970, or a product beyond `u64`, is `out_of_range`. Under `epoch_*`, the integer read follows integer coercion and its reasons.

### 2.4 Payload entries

Each `payload` entry writes `width` bytes (`1`, `2`, `4` or `8`) at payload offset `offset`, little-endian, from `from` through `as:` (an integer type of that width; `u` of that width when omitted) or `hash: xxh64` (width `8`). Entries lie within the 64 payload bytes and do not overlap one another. With `coat_check: true`, payload bytes `0..15` hold the ticket (§5), so no entry may start below offset 16. Payload bytes no entry writes are zero.

Under a catalogue layout, payload bytes keep their catalogue names (ABI LLD §7), but no host check and no catalogue operator reads a payload byte (ABI LLD §5), so a mapping may fill them, and with `coat_check: true` the ticket takes bytes `0..15` whatever the layout names there.

### 2.5 Validity

Loading a mapping fails with `NC-E-MAPPING` (exit 64 in the CLI, §8) when any rule below is broken; the error names the rule broken by the first offending item in document order (the first YAML node, in the order the document is written, that breaks a rule). The rules:

1. the document is not valid YAML, or a value has the wrong YAML type;
2. a key is unknown at any level (top level, `fields`, an expression, a payload entry);
3. `layout` is absent, or neither a catalogue data layout name, an id `1..5`, nor an id `128..255`;
4. `slot_count` is outside `1..=2^32`;
5. an expression has no `from` (other than `{ sequence: auto }`), `sequence` with any other key, or more than one transform key;
6. a transform is not allowed for its target (§2.2 table), or an `as:` type is not the target's type or the payload entry's width;
7. `intern` is used and `slot_count` is absent;
8. a payload entry's width is not `1`, `2`, `4` or `8`, it ends past payload byte 63, or it overlaps another entry;
9. `coat_check` is `true` and a payload entry starts below offset 16;
10. a path has an empty segment (`a..b`, `.a`, `a.`).

`slot_count` serves the interner only. Every other domain range check belongs to host validation, which dead-letters `domain_id ≥ slot_count` with `DOMAIN_OUT_OF_RANGE` (ABI LLD §5).

### 2.6 Evaluation and the record form

The adapter evaluates every non-blank unit in a fixed order: the unit check, then the targets `sequence_id`, `timestamp_ns`, `domain_id`, `category_code`, `primary_value`, `secondary_value`, then the payload entries in list order, then the blob length (§5). The **unit check** is, for JSONL, that the unit is a JSON object (§3.2), and for Parquet, the conversion of the whole row to canonical JSON (§3.3), whatever columns the mapping names: a row with any unconvertible value is rejected with that value's reason. The first failure decides the unit's single reject reason and target. A rejected unit has no effect beyond its reject line: it consumes no `sequence: auto` value, assigns no interner id and appends nothing to the slab. An interner lookup that would need a new id is checked for capacity at `domain_id`'s turn, and the id is assigned only once the unit is accepted.

An accepted unit becomes one data record:

| Field | Value |
|---|---|
| `sequence_id`, `timestamp_ns`, `domain_id`, `category_code`, `primary_value`, `secondary_value` | From the mapping (§2.2), or the unmapped default |
| `status_flag` | `0x01` (NORMAL) |
| `layout_id` | The mapping's `layout` |
| `record_flags` | `0x01` (`CRC_PRESENT`) |
| `record_crc32` | CRC-32/ISO-HDLC over the 128 bytes with bytes `40..43` taken as zero (ABI LLD §3) |
| `dlq_op_index`, `dlq_reason`, `op_scratch` | Zero |
| `payload` | The ticket at `0..15` when coat-checking (§5), the payload entries, zero elsewhere |

### 2.7 Example

A card-authorization event log, one JSON object per line:

```json
{"event_id":"e-000001","ts":"2026-11-06T09:15:02.250Z","account_uuid":"4f1c2b9e-7d1a-4e55-9a51-0c8a9f2d3e10","mcc":"5411","amount_cents":1299,"merchant":{"name":"Corner Grocer","city":"Leeds"}}
```

The mapping interns the account into the dense slot index, hashes the merchant name into `secondary_value`, coerces the amount and the merchant category code, converts the timestamp, numbers records automatically, and coat-checks the whole line so the alert can be emitted in full:

```yaml
layout: fraud_auth          # catalogue layout 1, the layout of the fraud chain
slot_count: 1000000         # pipeline slot count; capacity of the account interner
coat_check: true            # payload[0..16] = ticket into slab.bin
fields:
  sequence_id:     { sequence: auto }
  timestamp_ns:    { from: ts, timestamp: rfc3339 }
  domain_id:       { from: account_uuid, intern: dense }
  category_code:   { from: mcc, as: u16 }
  primary_value:   { from: amount_cents, as: i64 }
  secondary_value: { from: merchant.name, hash: xxh64 }
```

As the first line of a fresh source, the event becomes record 0 with `sequence_id = 0`, `timestamp_ns = 1793956502250000000`, `domain_id = 0` (the first account seen), `category_code = 5411`, `primary_value = 1299`, `secondary_value = xxh64("Corner Grocer", 0)`, `status_flag = 0x01`, `layout_id = 1`, and the ticket `slab_offset = 0`, `slab_len` = the line's length without its newline, `slab_crc32` = the CRC-32 of those bytes. In layout 1, `fraud.geo` reads `secondary_value` as the location hash (ABI LLD §7), so under this mapping a change of merchant counts as a change of location. An application layout (`layout: 0x81`) with its own operators gives the hash a meaning of its own, and its payload entries can carry more fields:

```yaml
layout: 0x81
coat_check: true
fields:
  domain_id:     { from: device_id, as: u32 }
  timestamp_ns:  { from: t_ms, timestamp: epoch_ms }
payload:
  - { offset: 16, width: 4, from: reading.channel, as: u32 }
  - { offset: 24, width: 8, from: reading.sensor_name, hash: xxh64 }
```

## 3. Adapters

### 3.1 The `Source` contract

`JsonlSource` and `ParquetSource` implement the core `Source` trait (runtime LLD §5, §6.1), so a program passes either to `PipelineBuilder::source`, exactly like `FileSource`.

```rust
pub struct Mapping;               // Mapping::from_yaml(&str) -> Result<Mapping, NcError>
pub struct IngressConfig {
    pub slab: Option<PathBuf>,    // required when the mapping coat-checks
    pub interner: Option<PathBuf>,// required when the mapping interns
    pub rejects: Option<PathBuf>, // rejected units are only counted when absent
    pub barrier_every: Option<u64>,
    pub barrier_bytes: Option<u64>,
}
pub enum JsonlInput { File(PathBuf), Stdin }
impl JsonlSource   { pub fn open(m: Mapping, input: JsonlInput, cfg: IngressConfig) -> Result<Self, NcError>; }
impl ParquetSource { pub fn open(m: Mapping, path: &Path, cfg: IngressConfig) -> Result<Self, NcError>; }
impl Source for JsonlSource   { /* pull, seek, len_records, sidecar_offset, restore_sidecar */ }
impl Source for ParquetSource { /* same */ }
```

- **`pull(buf)`** fills the front of `buf` with the next records in record-index order and returns how many. A pull ends right after a CHECKPOINT it returns, so `sidecar_offset` read at that barrier covers exactly the records up to it (runtime LLD §5). Before a pull returns a CHECKPOINT, the adapter `fdatasync`s every sidecar it writes (slab, interner, rejects), so the committed savepoint never names a sidecar byte that is not durable. After END_OF_STREAM it returns `0`.
- **`seek(k)`** makes the next pull return record `k` (§7).
- **`len_records()`** returns `None`: the record count of a JSON or Parquet source is known only after reading it.
- **`sidecar_offset()`** returns the slab's length covering every record returned so far (`0` without coat check).
- **`restore_sidecar(c)`** cuts every sidecar back to the adapter's current position and checks that position against `c` (§7).

What the adapter relies on from the runtime (not requirements of this node): stage 0 reads `sidecar_offset` after it validates a CHECKPOINT and before its next pull, and the committer writes that value into the header of that CHECKPOINT's savepoint (`NC-CORE-RT-064`, `NC-CORE-RT-065`); restore calls `restore_sidecar` exactly once, after the egress and DLQ sinks are truncated, with the selected image's `slab_write_offset` or `0` (`NC-CORE-RT-066`, `NC-CORE-RT-067`). The runtime places no barrier of its own into any source's stream, so every CHECKPOINT the pipeline commits over an ingress adapter is one the adapter placed (§3.5).

### 3.2 JSONL

A source unit is the bytes before each line terminator (`\n`, or `\r\n`, which counts as one terminator) of a file or of standard input, plus the bytes after the last terminator when there are any. A UTF-8 byte-order mark (`EF BB BF`) at the start of the first line is removed from that unit. A unit that is empty or made only of whitespace is blank: it yields no record and no reject, and it occupies its source index. A unit that is not valid JSON (including invalid UTF-8) is rejected `invalid_json`; valid JSON that is not an object is rejected `not_an_object`.

Standard input cannot be read twice, so a `JsonlSource` over standard input supports only position 0 (§7).

### 3.3 Parquet

A `ParquetSource` reads one Parquet file with the `parquet` crate, one row group at a time in file order and the rows of each row group in order, so its memory holds at most one row group's decoded rows. Each row is converted to its **canonical JSON** object, and mapping paths evaluate against that object exactly as against a JSONL object: the top-level keys are the schema's top-level columns in schema order, and nested groups are nested objects in field order. Canonical JSON is `serde_json`'s compact serialization (no whitespace) of that object, keys in schema order.

A logical annotation, when present, decides the value; the physical type decides only for an un-annotated column:

| Logical annotation (any physical type that carries it) | Canonical JSON value |
|---|---|
| `STRING`, `ENUM`, `JSON` | string (a value that is not valid UTF-8 rejects the row `invalid_utf8`) |
| `UUID` | string `xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx`, lowercase |
| `INT(bits, signed)` | integer (unsigned annotations read as unsigned) |
| `DECIMAL(p, s)` | string in plain decimal notation with exactly `s` fraction digits (`"-12.34"`; no point when `s = 0`) |
| `DATE` | integer, days since 1970-01-01 |
| `TIME(unit)`, `TIMESTAMP(unit)` | integer, the stored count in its unit (map it with `timestamp: epoch_ms`, `epoch_ns`, …) |
| `LIST` | array |

| Physical type, un-annotated | Canonical JSON value |
|---|---|
| null value (any type) | `null` |
| `BOOLEAN` | `true` / `false` |
| `INT32`, `INT64` | signed integer |
| `FLOAT` | the shortest decimal text that round-trips the `f32` value (`0.1`, not `0.10000000149011612`) |
| `DOUBLE` | the shortest decimal text that round-trips the `f64` value |
| `BYTE_ARRAY`, `FIXED_LEN_BYTE_ARRAY` | string of lowercase hexadecimal digits |
| group (struct) | object |

For `FLOAT` and `DOUBLE`, the digits are the fewest that round-trip the value, spelled as `serde_json` 1.0.154 writes them: plain notation for moderate magnitudes, a value with no fraction keeping `.0` (`1.0`), and exponent notation for very large and very small ones, with an explicit `+` on a positive exponent (`1e+21`, `1.5e-7`). Negative zero prints `-0.0`, and NaN and ±infinity are `null`.

A file whose schema holds any other annotation or type (`MAP`, `INT96`, `INTERVAL`), a legacy `repeated` field without a `LIST` annotation, a compression codec the build does not include, or no top-level column named by the first segment of a mapping path, fails at open with `NC-E-INGEST-SCHEMA` (exit 65) before the adapter writes anything. The build includes the Snappy, Gzip, Zstandard and LZ4 codecs.

### 3.4 `[D]` Kafka / Redpanda JSON

A `KafkaSource` reads one topic-partition of a Kafka or Redpanda cluster, a source unit being one message value parsed as a JSONL unit (§3.2), in partition-offset order. One partition per source keeps the order a function of the log; merging partitions would make it a function of arrival timing. `sequence_id` takes `sequence: auto`, the coat-check blob is the message value, and the source index is the partition offset. The adapter commits its consumer-group offset only after the nanocrick CHECKPOINT that covers the message has committed, so the broker never forgets a message the savepoint has not absorbed. A restore needs the partition offset that follows `ingress_record_offset`, which neither the header's single sidecar cursor nor a re-read of the log (bounded by broker retention) supplies; the adapter would keep its own barrier journal of `(record index, partition offset)` pairs, synced like the other sidecars. The adapter is deferred: it needs `librdkafka` (a C library and build dependency for every user of the crate) and that journal's design.

### 3.5 Barriers

The adapter is a barrier injector in the sense of the state LLD (§8): it places CHECKPOINT records in the record stream it produces. Its records take the injected-barrier form of `NC-CORE-STATE-040` with a starting epoch of 1. Its due rule counts records and bytes, never time, because the adapter reads no clock:

- **Record count** (`barrier_every = N`): a CHECKPOINT follows the `N`-th data record yielded since the previous CHECKPOINT (or since the start of the source).
- **Byte budget** (`barrier_bytes = B`): a CHECKPOINT follows the first data record at which the bytes of the accepted units since the previous CHECKPOINT (or the start) reach `B`. An accepted unit's bytes are, for JSONL, its raw bytes as read, terminator included (and a removed byte-order mark included); for Parquet, its row's canonical JSON length. Blank and rejected units count nothing.
- With both set, whichever is due first places the CHECKPOINT and both counters restart. With neither, the adapter places no CHECKPOINT.

The `k`-th CHECKPOINT from the start of the source (`k ≥ 1`) has `sequence_id = k`, `timestamp_ns` = the `timestamp_ns` of the data record before it, every other field zero and no CRC. At the end of a finite source the adapter yields one END_OF_STREAM: `timestamp_ns` = the last data record's (`0` when none), every other field zero, no CRC. A CHECKPOINT is never placed after END_OF_STREAM, and none is added before it; a run that ends at END_OF_STREAM commits nothing for the records after its last CHECKPOINT (runtime LLD §4). Barrier positions and epochs are functions of the source and the options alone, so a restore re-derives them (§7).

### 3.6 Rejects file

With `IngressConfig::rejects` (`--rejects`), each rejected unit is one line of compact JSON followed by `\n`, keys in this order:

```json
{"source_index":17,"reason":"out_of_range","target":"category_code"}
```

`target` is the target or payload entry (`"payload[1]"`, its 0-based list index) whose evaluation failed, or `null` for a unit-level reason. The reasons, in evaluation order (§2.6): `invalid_json`, `not_an_object`, `invalid_utf8` (unit level); `missing_field`, `not_an_integer`, `out_of_range`, `bad_timestamp`, `not_a_string`, `interner_full` (per target); `blob_too_long` (unit level, last). The file carries no raw source bytes: `source_index` locates the unit in the source.

## 4. Edge hashing

### 4.1 xxHash64

`hash: xxh64` is XXH64 with seed `0`, as `xxhash_rust::xxh64::xxh64(bytes, 0)` computes it. The input bytes are a JSON string's decoded UTF-8 bytes, or a JSON integer literal's raw text as written (which JSON already keeps free of leading zeros), with `-0` taken as `0`, so `"12"` and `12` hash alike. Any other value (object, array, boolean, fractional number) is `not_a_string`. Known answers: `xxh64(b"", 0) = 0xEF46DB3751D8E999`, `xxh64(b"a", 0) = 0xD24EC4F1A98C6E5B`. Into `primary_value`, the 64-bit result is stored as the `i64` of the same bits.

A hash is not invertible and can collide; it suits targets the engine compares (a location or merchant change) but not `domain_id`, which indexes state and must be dense and collision-free. `domain_id` therefore takes `intern`, never `hash` (§2.2).

### 4.2 Dense interner

`intern: dense` maps each distinct input (the same bytes as §4.1) to a `u32` id: the first distinct input seen from the start of the source gets `0`, the next new one `1`, and so on, in record-index order of the accepted units that first carry them. Ids stay below `slot_count`; a unit that needs a new id when `slot_count` ids are already assigned is rejected `interner_full`. An id is assigned only to an accepted unit (§2.6). Lookup uses a hash table at the boundary; the table's iteration order never reaches an output, so ids depend only on first-seen order.

**`interner.bin`.** The interner is persisted as a flat file of entries in id order, one entry appended when an id is assigned, with no file header:

| Off (in entry) | Width | Field |
|---|---|---|
| 0 | u32 | `id` (equal to the entry's position in the file) |
| 4 | u64 | `first_seen`: the record index of the record that first carried the input |
| 12 | u32 | `len`: the input's byte length |
| 16 | `len` bytes | the input bytes |
| `16 + len` | u32 | CRC-32/ISO-HDLC over the entry's bytes `0 .. 16 + len` |

All integers are little-endian. Because ids are assigned in record-index order, the entries with `first_seen < k` are exactly the file's prefix of the entries assigned before record `k`, so a reader can cut the interner back to any record index without the source (§7). A downstream consumer maps `domain_id` back to the original string by reading entry `domain_id`.

## 5. Coat check

With `coat_check: true`, every accepted unit's **blob** is appended to `slab.bin`:

- for JSONL (and Kafka), the unit's bytes without its terminator, exactly as read;
- for Parquet, the row's canonical JSON (§3.3).

The slab is the blobs concatenated in record-index order with no framing: a blob's `slab_offset` is the sum of the lengths of the blobs before it. A blob longer than `u32::MAX` bytes is rejected `blob_too_long`. The record's **ticket** fills `payload[0..16]`, little-endian:

| Payload off | Width | Field |
|---|---|---|
| 0 | u64 | `slab_offset` |
| 8 | u32 | `slab_len` |
| 12 | u32 | `slab_crc32`: CRC-32/ISO-HDLC of the blob bytes |

The record CRC covers the ticket like every other byte, and neither the DLQ form nor the egress form changes a payload byte (ABI LLD §6, §7.1), so an egress record still carries its ticket. `nc_ingress::CoatTicket` is the ticket as a 16-byte `#[repr(C)]` `Pod` struct with `CoatTicket::read(&WireRecord)` and `CoatTicket::write(&self, &mut WireRecord)`.

**Durability.** The slab is appended as records are produced and synced (`fdatasync`) before every CHECKPOINT leaves the adapter (§3.1). The runtime reads `sidecar_offset` at the barrier and commits it as the header field `slab_write_offset` (runtime LLD §5, state LLD §4), so a savepoint names only durable slab bytes, and restore cuts the slab back to that length (§7). The adapter performs every operation on `slab.bin` and `interner.bin`, and `ClaimTicketEgress` (§6) every read of `slab.bin`, through the `Storage` trait of the state LLD (§9), `FsStorage` by default, so the simulation harness (`NC-DST-SIM`) can tear, flip or fail them like savepoint writes and reads.

**Transcoded ingress.** When `nc-ingest transcode` writes an ingress `.bin` for `nc-rust run` (§8), the slab is complete before the run starts and the run's `FileSource` has no sidecar: the run commits `slab_write_offset = 0`, never writes the slab, and every ticket in its egress points into the finished slab.

## 6. Claim-ticket egress

`ClaimTicketEgress` (`nc-ingest emit`) turns an egress file into the alerted originals. It reads the egress `.bin` front to back, 128 bytes at a time, and for the record at egress index `i` writes exactly one line, to the alerts output or to `unclaimed.jsonl`. It never panics on a record's bytes.

**Checks, in order.** The first that fails sends the record to `unclaimed` with that reason:

1. `not_alert`: `status_flag ≠ 0x02` (ALERT, the egress form of ABI LLD §6).
2. `record_crc_mismatch`: `CRC_PRESENT` set and `record_crc32` wrong.
3. `empty_ticket`: `slab_len = 0` (a record ingested without coat check, or a zeroed payload).
4. `ticket_out_of_range`: `slab_offset + slab_len` (computed without overflow; an overflow fails the check) exceeds the slab's length.
5. `blob_crc_mismatch`: the CRC-32/ISO-HDLC of the `slab_len` bytes read at `slab_offset` differs from `slab_crc32`. The blob is read by one `Storage::read_at` call of exactly `slab_len` bytes at `slab_offset` (`read_exact_at` semantics); the slab is never mapped into memory and never read whole.
6. `blob_not_object`: the blob, with trailing whitespace removed, does not end with `}`.
7. `reserved_key`: the blob's top-level object has a key `nanocrick`, which the alert line reserves.
8. `domain_out_of_range` (only with `--savepoint`): `domain_id ≥` the savepoint's `slot_count`.

**Alert line.** Let `H` be the blob with its trailing whitespace and then its final `}` removed. When `H` with whitespace removed from both ends is exactly `{` (an empty original object), the line is `{`, then `"nanocrick":`, the enrichment object, `}` and `\n`: the member is spliced right after the opening brace of the trimmed object. Otherwise the line is `H`, then `,"nanocrick":`, the enrichment object, `}` and `\n`, so the original bytes `H` are reproduced byte for byte as the line's prefix, which is what the zero-ETL round trip checks (HLD Success Metrics).

**Enrichment object** (compact, keys in this order, integers in decimal). It consists of exactly these six fields; `--savepoint` is its only extension:

```
{"sequence_id":0,"timestamp_ns":1793956502250000000,"domain_id":0,"category_code":5411,"primary_value":1299,"secondary_value":H}
```

for the example of §2.7, `H` being the decimal value of `xxh64("Corner Grocer", 0)`. These are the egress record's envelope fields. The egress form zeroes `op_scratch` (`NC-CORE-ABI-040`) and an operator writes no other record byte, so per-rule results live in the state slot, not in the record. With `--savepoint B`, the adapter also reads them from the latest valid committed image: it validates `B.a` and `B.b` as restore does (state LLD §6 steps 3–5) without writing, renaming or deleting any file, requires `profile_id` 1 (`ACCOUNT`) or 3 (`ACCOUNT_WINDOWED`), whose bytes `32..34` are the three risk flags (ABI LLD §8), and appends `"epoch":E,"risk_flags":[f0,f1,f2]` to the enrichment object, `E` being the image's `epoch_id` and `f0..f2` the bytes `32..34` of `StateSlot[domain_id]`. The flags are the slot's state at that epoch, not at the record's time: a sticky flag set after the record shows up on it.

**Unclaimed line** (compact, keys in this order):

```json
{"egress_index":3,"reason":"blob_crc_mismatch","sequence_id":41,"domain_id":7}
```

## 7. Restore and sidecars

The adapter writes up to three sidecars beside its record stream: `slab.bin`, `interner.bin` and `rejects.jsonl`. The savepoint header carries one cursor for them, `slab_write_offset` (state LLD §4). The others need none, because the content and length of every sidecar at position `k` (records `0..k−1` returned) is a function of the source and the configuration, which the adapter can recompute:

- `S_k`: the slab length, the sum of the blob lengths of the data records among records `0..k−1`;
- `I_k`: the interner length, the bytes of the entries whose `first_seen < k`;
- `J_k`: the rejects length, the bytes of the reject lines for the source units whose source index is below the source index of the last data record among records `0..k−1` (`0` when there is none). Rejects the adapter wrote for units read ahead of that record are not counted: replay rewrites them.

**Position.** `seek(k)` re-derives the stream from the start of the source in memory: it reads and maps every unit up to record `k`, rebuilding the interner table, the `sequence: auto` counter, the barrier counters and epochs, and the sidecar lengths `S_k`, `I_k` and `J_k`, and writes no file. A seek to a position at or after the current one may continue from the current position; the result is the same. A seek past the source's last record fails with `NC-E-INPUT-MISMATCH` (65). The adapter's **position** is the record index the next pull returns: `0` at open, `k` after `seek(k)`, advanced by every pull. Pulls before `restore_sidecar` also write no file, so the runtime's re-read of the barrier at `ingress_record_offset − 1` (state LLD §6 step 8) leaves every sidecar as it was.

**`restore_sidecar(c)`**, called once by restore after the egress and DLQ sinks are truncated and before the first record is processed (runtime LLD §5), with the selected image's `slab_write_offset` or `0` on a fresh start, at the adapter's position `k`:

1. fails with `NC-E-INPUT-MISMATCH` if `c ≠ S_k` (the source or mapping differs from the one that produced the savepoint);
2. fails with `NC-E-INPUT-MISMATCH` if a sidecar file is shorter than its derived length (`S_k`, `I_k`, `J_k`; a missing file has length 0). For the slab this is a length check only: blob content is verified when a ticket is claimed (§6, `NC-INGRESS-EGRESS-002`);
3. fails with `NC-E-INPUT-MISMATCH` if the first `I_k` bytes of `interner.bin` differ from the bytes the replay derives; bytes past `I_k` are not read;
4. truncates `slab.bin` to `S_k`, `interner.bin` to `I_k` and `rejects.jsonl` to `J_k`, creating any that is missing.

From then on every pull appends to the sidecars. A `seek` after `restore_sidecar`, or a second `restore_sidecar`, fails with `NC-E-INVARIANT` (70), since the sidecars would then disagree with the position.

**Standard input** cannot be re-read: a `JsonlSource` over standard input accepts `seek(0)` only and fails any other seek with `NC-E-INPUT-MISMATCH`, before and after `restore_sidecar` alike; that rule takes precedence over the `NC-E-INVARIANT` rule above.

A restored run therefore yields, from record `k` on, the same records and appends the same sidecar bytes as an uninterrupted run from the start, and the files after the restored run equal those of the uninterrupted one.

## 8. CLI (`nc-ingest`)

```
nc-ingest transcode --mapping M --in F|- --format jsonl|parquet --out ingress.bin
                    [--slab slab.bin] [--interner interner.bin] [--rejects rejects.jsonl]
                    [--barrier-every N] [--barrier-bytes B]
nc-ingest emit      --egress egress.bin --slab slab.bin --out alerts.jsonl
                    [--unclaimed unclaimed.jsonl] [--savepoint BASE]
```

**`transcode`** drives the adapter exactly as `Pipeline::run` does on a fresh start (`seek(0)`, `restore_sidecar(0)`, then `pull` until it returns `0`) and writes every record it yields to `--out`, so `ingress.bin` is the adapter's record stream byte for byte, END_OF_STREAM last; `nc-rust run --in ingress.bin --layout L --slots N` runs it. `--in -` reads standard input. Flag rules are usage errors (exit 64) in two groups. Checked before the mapping is read (precedence step 1): an unknown flag, a missing required flag, a flag given twice, `--in -` without `--format jsonl`, and a `--barrier-every` or `--barrier-bytes` value that is not an integer `≥ 1`. Checked after the mapping is loaded (step 4): `--slab` is required when the mapping coat-checks and refused otherwise, and `--interner` likewise for `intern`.

**`emit`** runs the claim-ticket egress of §6. Without `--unclaimed`, unclaimed records are counted only.

**Outputs.** Each command writes every output file `F` as `F.tmp`, `fdatasync`s it and renames it to `F` only when the command succeeds; a failing command removes its `.tmp` files and leaves any existing `F` unchanged.

**Stop line.** On every exit, one compact JSON line on stderr, keys in this order. `code` is a string (`"NC-OK"` or the error code); every other value is a decimal integer.

- `transcode`: `{"code","units_in","records_out","rejects","records_control","slab_bytes","interned","elapsed_ns"}`, where `units_in` counts the non-blank source units read, `records_out` the data records written, `rejects` the rejected units (the reject lines, written when `--rejects` is given), `records_control` the CHECKPOINT and END_OF_STREAM records written, `slab_bytes` the slab's final length and `interned` the interner ids assigned.
- `emit`: `{"code","records_in","alerts_out","unclaimed","elapsed_ns"}`, where `records_in` counts the egress records read, `alerts_out` the alert lines and `unclaimed` the unclaimed records (written when `--unclaimed` is given).

`elapsed_ns` appears only there, never in a file. Rejected and unclaimed records are outcomes, not errors: a run that rejects every unit exits 0.

**Exit codes** follow the runtime convention (runtime LLD §7); the first failing check in this order decides:

| Order | Check | Exit | Code |
|---|---|---|---|
| 1 | Argument parse and the mapping-independent flag rules | 64 | `NC-E-USAGE` |
| 2 | `--mapping` file missing | 66 | `NC-E-INPUT-MISSING` |
| 3 | Mapping invalid (§2.5) | 64 | `NC-E-MAPPING` |
| 4 | Flag rules that depend on the mapping | 64 | `NC-E-USAGE` |
| 5 | `--in`, `--egress` or `--slab` (emit) missing; `--savepoint` with neither `B.a` nor `B.b` | 66 | `NC-E-INPUT-MISSING` |
| 6 | An output's parent directory missing | 74 | `NC-E-IO` |
| 7 | Parquet schema or codec unsupported (§3.3) | 65 | `NC-E-INGEST-SCHEMA` |
| 8 | `--savepoint`: no valid image / profile not 1 or 3 | 65 / 78 | `NC-E-SAVEPOINT-INVALID` / `NC-E-SAVEPOINT-CONFIG` |
| 9 | `emit`: egress length not a multiple of 128 | 65 | `NC-E-INPUT-TRUNCATED` |
| 10 | Any read or write failure | 74 | `NC-E-IO` |

## 9. Bring your own struct

A program that builds records in Rust needs no mapping: it defines a 64-byte `#[repr(C)]` `Pod` struct for its application layout's payload and uses the `Pod` views that `nc-abi` and `nc-core` provide (`WireRecord::payload_view::<T>()`, `WireRecord::set_payload_view(&T)`, the `payload_u64`-style accessors, and `SlotRef::load::<T>`, `store`, `update::<T, _>` for slots, ABI LLD §10 and runtime LLD §6.1), then implements `Source` itself. A coat-checking program writes tickets with `CoatTicket::write` and appends blobs to its own slab. A `#[derive(WireFormat)]` macro generating such structs from annotations is deferred `[D]` (`NC-INGRESS-BYOS-001`).

## 10. Determinism and allocation

- Every byte of `ingress.bin`, `slab.bin`, `interner.bin`, `rejects.jsonl`, `alerts.jsonl` and `unclaimed.jsonl` is a function of the input bytes, the mapping and the command-line options. No clock, environment variable, host name, process id, thread schedule or hash-table iteration order reaches a file.
- The adapter allocates freely: it is the boundary. The engine's zero-allocation hot path (HLD Goals) starts at `Source::pull`'s buffer, which the engine owns.
- The ingress crate does not change any core record, slot or savepoint byte layout; its only header field, `slab_write_offset`, is the state LLD's.

## 11. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| String into `domain_id` | Dense interner, first-seen order, capacity `slot_count` | xxHash64 reduced to 32 bits or modulo `slot_count` | `domain_id` indexes the state array: a hash collision merges two entities' state silently, and a hash spreads ids over the whole range instead of `0..n`. The interner is collision-free and dense, and a full interner is a visible reject. |
| Integer classification | On the raw JSON number text | Through `serde_json`'s default `f64` fallback for large or fractional numbers | The fallback turns `18446744073709551616` into a float and cannot tell `1.0` from `1`; the raw text gives every literal exactly one reason. |
| Hash function | xxHash64, seed 0 | SHA-256 truncated; SipHash with a random key; FNV-1a | Fast at the boundary, a fixed published algorithm with known answers, and keyless, so every run and every reader computes the same value. A random key would break determinism; SHA-256 costs more for no needed property. |
| Sidecar cursors in the savepoint | One: `slab_write_offset` | One header field per sidecar; a cursor file of its own | The header has 12 reserved bytes left (state LLD §4); the interner and rejects lengths at a record index are re-derivable from the source, so storing them adds no information. A cursor file would be a second commit point outside the header-last A/B protocol. |
| Interner restore | Entries carry `first_seen`; restore cuts the file to the entries with `first_seen < ingress_record_offset`, checked against the re-derived table | A plain list of length-prefixed strings in id order, rebuilt from scratch by re-reading the source | `first_seen` lets any reader cut the interner to a committed position without the source, which a non-replayable source (Kafka, standard input) needs; the per-entry CRC makes a corrupted entry detectable instead of a silently wrong id-to-string map. |
| Restore positioning | Re-derive the stream from the source start in memory (`seek`) and cut the sidecars to the derived lengths (`restore_sidecar`) | A position-index sidecar mapping record index to source byte offset | No extra committed file and no second cursor; the cost is one read of the source prefix per restore, paid only at restore. |
| Where the sidecars are synced | In `pull`, before a CHECKPOINT leaves the adapter | Inside `sidecar_offset` at the barrier | `sidecar_offset(&self) -> u64` cannot return an I/O error; `pull` returns `Result`, so a failed sync stops the run before the barrier is committed. Either way the slab is durable before the header names it. |
| Blob bytes | JSONL: the raw line without its terminator; Parquet: canonical JSON of the row | Re-serialized JSON for JSONL too; the parsed value in a binary encoding | The raw line lets the alert reproduce the producer's bytes exactly (key order, number spelling, escapes). Parquet has no text form, so it gets one fixed serialization. |
| CRC in the ticket | `slab_crc32` of the blob | No check; a hash of the blob in the payload instead of a CRC | A ticket into a wrong, truncated or bit-flipped slab must not emit someone else's bytes; CRC-32/ISO-HDLC is the project's checksum, already SIMD-fast, and 4 bytes fit beside the 12-byte locator in 16. |
| Parquet canonical JSON | Compact `serde_json`, keys in schema order, logical annotation over physical type, the type tables of §3.3, the whole row converted for every mapping | The `parquet` crate's own row-to-JSON conversion; sorted keys | The type table fixes every value's spelling (timestamps as integers, decimals as exact strings, floats as below); schema order is the order the file states. |
| Float spelling in canonical JSON | Fewest round-trip digits, spelled as `serde_json` 1.0.154 writes them (`0.1`, `1.0`, `-0.0`, `1e+21`) | Integer-only canonical JSON (floats as their IEEE bits); full 17-digit precision; an exponent without the `+` sign (`1e21`) | Shortest digits keep the blob readable and equal to what a JSON producer would have written; the spelling is pinned to one formatter version because the slab bytes, their CRCs and the byte budget depend on it. A change of `serde_json`'s float formatter is therefore a slab-format change: it requires a mapping-version bump, never a silent dependency upgrade. |
| Alert line | The original object with a `"nanocrick"` member spliced before its closing brace | A wrapper `{"original": …, "nanocrick": …}`; the original line unchanged with a separate enrichment file | Consumers read one object per alert in the shape they already parse, and the original bytes survive as the line's prefix. |
| Original object with a top-level `nanocrick` key | Unclaimed with reason `reserved_key` | A second `nanocrick` member in the alert line; renaming the enrichment member per record | A duplicate key leaves consumers to pick an occurrence by parser behavior; a per-record name defeats a fixed consumer schema. |
| Risk flags on alerts | Envelope fields always; per-rule flags only from a committed savepoint image (`--savepoint`) | Carrying flags in `op_scratch` to egress | The egress form zeroes `op_scratch` and operators write no other record byte (ABI LLD §6); the flags are slot state, so reading them from a committed image is the only source that needs no ABI change. |
| Barrier due rule | Record count and source-byte budget | The clock-and-write-budget rule of `NC-CORE-STATE-052` | The adapter reads no clock, so its barrier positions, and with them every committed epoch, are functions of the input and replay identically. |
| Rejected units | Written to `rejects.jsonl`, never a `WireRecord` | A DLQ record with an ingress reason code | A unit that failed mapping has no valid envelope to dead-letter, and a new DLQ reason would widen the ABI's code space for a boundary concern. |
| Derive macro | `[D]`; `Pod` views cover native consumers | `#[derive(WireFormat)]` now | The views already give typed, zero-copy access; a proc-macro crate adds a build dependency to every consumer for a convenience. |
| Kafka adapter | `[D]` | Implement over `librdkafka` now | It needs a C library at build time and a barrier journal the single sidecar cursor cannot replace (§3.4). |

## 12. Open questions

1. **Paths for awkward keys.** A key containing `.` and an array element cannot be addressed. A quoted-segment and index syntax (`a."b.c"[0]`) would cover them.
2. **Defaults for missing fields.** A missing field always rejects the unit; a per-expression `default:` would let sparse sources through.
3. **Scaled decimals.** A `DECIMAL(p, s)` column or a `"12.34"` string cannot become `amount_cents` without a `scale:` transform that shifts the decimal point exactly.
4. **A live alerts sink.** `ClaimTicketEgress` reads a finished egress file; a `Sink` that writes alerts as the run produces them would need line-count truncation at restore.
5. **Mapping identity across a restore.** A changed mapping is detected only when it changes `S_k`, an interner entry or a barrier position; a mapping digest in a sidecar would detect every change.

## 13. References

- `docs/high-level-design.md` §3 and Success Metrics (zero-ETL round trip)
- `docs/intent/core/abi/abi-design.md` §3 (WireRecord), §4 (status codes), §5 (validation), §6 (DLQ and egress forms), §7.1 (application layouts), §8 (ACCOUNT risk flags)
- `docs/intent/core/state/state-design.md` §4 (`slab_write_offset`), §6 (restore), §8 (barrier injector), §9 (`Storage`)
- `docs/intent/core/runtime/runtime-design.md` §4 (barriers), §5 (sources and the sidecar cursor), §7 (CLI exit codes)
- `crates/nanocrick-abi/copybooks/NCWIRE.cpy`
- xxHash specification: XXH64 (`xxhash-rust` crate, `xxh64` feature)

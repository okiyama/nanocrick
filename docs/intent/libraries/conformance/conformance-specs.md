# Conformance — EARS Specs (`NC-LIB-CONF`)

Design: `conformance-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Five-Way Layout Cross-Check

- [ ] **NC-LIB-CONF-001** — The layout conformance harness (`libraries/conformance/layout/`) shall dump `<record> <field> <offset> <size>` for every entry in `fields.txt` from C11, GnuCOBOL (`-fixed` and `-free`), Rust, Go, and Elixir, and fail if any pair of listings differs.

## Reference Fraud Operator Chain (`fraud.spend`, `fraud.velocity`, `fraud.geo`)

- [ ] **NC-LIB-CONF-002** — The reference fraud operator chain (`libraries/conformance/operators/` and runtime registrations) shall configure `fraud.spend`, `fraud.velocity`, and `fraud.geo` for `NC_LAYOUT_FRAUD_AUTH` (`1`) and `NC_PROFILE_ACCOUNT` (`1`) with pairwise-disjoint `owned_slot_bytes` masks (`0x0000_0001_0000_00FF`, `0x0000_0002_0000_FF00`, `0x0000_0004_FFFF_0000`), `owned_scratch_bytes` masks (`0x0000_0001`, `0x0000_0002`, `0x0000_0000`), and `algebra_flags` (`0x07`, `0x07`, `0x04`).
- [ ] **NC-LIB-CONF-003** — When `fraud.spend` (operator 0) receives a record with `timestamp_ns == 0`, it shall return `NC_VERDICT_REJECT` (`3`) so the host restores the slot and routes the record to the DLQ with `dlq_stage = 0` and reason `NC_DLQ_OPERATOR_REJECT` (`11`).
- [ ] **NC-LIB-CONF-004** — When `fraud.spend` (operator 0) receives a record with `timestamp_ns != 0`, it shall update `total_spend_cents = wrapping_add_i64(total_spend_cents, primary_value)`, set `risk_flags[0] = 1` if `primary_value > 500_000`, copy `risk_flags[0]` into `op_scratch[0]`, and return `NC_VERDICT_PASS` (`0`).
- [ ] **NC-LIB-CONF-005** — When `fraud.velocity` (operator 1) receives a record under `NC_PROFILE_ACCOUNT` (`1`), it shall update `tx_count = wrapping_add_u64(tx_count, 1)`, set `risk_flags[1] = 1` if `tx_count > 25`, copy `risk_flags[1]` into `op_scratch[1]`, and return `NC_VERDICT_PASS` (`0`).
- [ ] **NC-LIB-CONF-006** — When `fraud.geo` (operator 2) receives a non-late record (`last_timestamp_ns == 0` or `timestamp_ns >= last_timestamp_ns`), it shall set `risk_flags[2] = 1` if `last_timestamp_ns != 0` and `secondary_value != last_geo_hash` and `(timestamp_ns - last_timestamp_ns) < 60_000_000_000`, and shall then set `last_timestamp_ns = timestamp_ns` and `last_geo_hash = secondary_value`.
- [ ] **NC-LIB-CONF-007** — When `fraud.geo` (operator 2) receives a late record (`last_timestamp_ns != 0` and `timestamp_ns < last_timestamp_ns`), it shall skip the geo-jump rule and leave both `last_timestamp_ns` and `last_geo_hash` unchanged.
- [ ] **NC-LIB-CONF-008** — After updating state on a record, `fraud.geo` (operator 2) shall return `NC_VERDICT_EMIT` (`1`) if `(op_scratch[0] | op_scratch[1] | risk_flags[2]) != 0`, and `NC_VERDICT_PASS` (`0`) otherwise.

## Deterministic SplitMix64 Datagen

- [ ] **NC-LIB-CONF-010** — The fixture generator (`libraries/conformance/datagen/`) shall generate record streams using the exact 64-bit wrapping SplitMix64 algorithm and 4-word draw order (`w0, w1, w2, w3`) defined in `conformance-design.md` §4.
- [ ] **NC-LIB-CONF-011** — In `--dist uniform` mode, the fixture generator shall assign `domain_id = (w1 % slot_count)` for every generated data record.
- [ ] **NC-LIB-CONF-012** — In `--dist zipf` mode, the fixture generator shall select `rank` as the smallest `k` where `C[k] > (w1 % C[slot_count - 1])` with `C[k] = sum_{j=0..=k} floor(2^40 / (j + 1))`, and map `domain_id = perm[rank]` where `perm` is a Fisher–Yates shuffle of `0..slot_count` (`k` from `slot_count - 1` down to `1`) seeded with `seed ^ 0x5A5A_5A5A_5A5A_5A5A` (or `perm[rank] = rank` when `--zipf-layout contiguous` is set).
- [ ] **NC-LIB-CONF-013** — At record index `i` where `i % 997 == 996`, the fixture generator shall subtract `120_000_000_000` from the computed `timestamp_ns` to emit a deterministic late record.
- [ ] **NC-LIB-CONF-014** — At record index `i` where `(i + 1) % barrier_every == 0`, the fixture generator shall emit a valid `CHECKPOINT` (`0xFF`) control record with `sequence_id = epoch` without advancing the SplitMix64 PRNG, and shall terminate every generated stream with a final `CHECKPOINT` followed by an `END_OF_STREAM` (`0xFE`) record.

## Golden Fixtures, Matrix Runner & Crash Recovery

- [ ] **NC-LIB-CONF-020** — The conformance suite shall generate and verify golden fixtures `G1` (uniform), `G2` (Zipf), and `G3` (placing at least one bad record in every epoch and covering DLQ reasons `1..11` plus multi-fault validation precedence records per `conformance-design.md` §5), each consisting of `10,000` positions + `END_OF_STREAM` = `10,001` records, against committed SHA-256 digests of `egress.bin`, `dlq.bin`, and `savepoint export`.
- [ ] **NC-LIB-CONF-021** — The conformance matrix runner shall execute `G1`, `G2`, and `G3` across `runtime {nc-rust --operator-impl native, nc-rust --operator-impl c-ffi, nc-go, nc-elixir} × partition {3, "2,1", "1,1,1"} × batch_size {1, 7, 4096} × ring_capacity {2, 1024}` with `--verify-ownership` enabled and fail if any run's `egress.bin`, `dlq.bin`, or `savepoint export` SHA-256 digest differs from the golden digest (`Characteristic C1`).
- [ ] **NC-LIB-CONF-022** — The conformance suite shall verify `Characteristics C4, C5, C7, C8` (`runtime-design.md` §8): restore reads only the verified barrier before `ingress_record_offset`, commit writes the exact byte count formula in `state-design.md` §8, dead-lettered records never mutate state, and `records_in == records_out + records_dlq + dropped + control`.
- [ ] **NC-LIB-CONF-023** — The `kill -9` (`SIGKILL`) crash harness (`Characteristic C6`) shall terminate each runtime (`nc-rust`, `nc-go`, `nc-elixir`) mid-epoch and mid-commit with `SIGKILL`, append simulated post-cursor trailing bytes to `egress.bin` and `dlq.bin`, resume from the savepoint base path, and verify that the completed `egress.bin`, `dlq.bin`, and `savepoint export` match the uninterrupted golden digests byte-for-byte.
- [D] **NC-LIB-CONF-030** — Where GPU associative operators are enabled (M6), the conformance suite shall verify byte-identical `StateSlot` outputs between RTX 3080 WGSL compute execution and CPU execution on `G1` and `G2`.

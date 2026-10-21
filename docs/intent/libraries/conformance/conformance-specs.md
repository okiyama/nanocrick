# Conformance — EARS Specs (`NC-LIB-CONF`)

Design: `conformance-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

## Five-Way Layout Cross-Check

- [ ] **NC-LIB-CONF-001** — The layout conformance harness (`libraries/conformance/layout/`) shall dump `<record> <field> <offset> <size>` for every entry in `fields.txt` from C11, GnuCOBOL (`-fixed` and `-free`), Rust, Go, and Elixir, and fail if any pair of listings differs.

## Deterministic SplitMix64 Datagen

- [ ] **NC-LIB-CONF-010** — The fixture generator (`libraries/conformance/datagen/`) shall generate record streams using the exact 64-bit wrapping SplitMix64 algorithm and 4-word draw order (`w0, w1, w2, w3`) defined in `conformance-design.md` §3.
- [ ] **NC-LIB-CONF-011** — In `--dist uniform` mode, the fixture generator shall assign `domain_id = (w1 % slot_count)` for every generated data record.
- [ ] **NC-LIB-CONF-012** — In `--dist zipf` mode, the fixture generator shall select `rank` as the smallest `k` where `C[k] > (w1 % C[slot_count - 1])` with `C[k] = sum_{j=0..=k} floor(2^40 / (j + 1))`, and map `domain_id = perm[rank]` where `perm` is a Fisher–Yates shuffle of `0..slot_count` seeded with `seed ^ 0x5A5A_5A5A_5A5A_5A5A` (or `perm[rank] = rank` when `--zipf-layout contiguous` is set).
- [ ] **NC-LIB-CONF-013** — At record index `i` where `i % 997 == 996`, the fixture generator shall subtract `120_000_000_000` from the computed `timestamp_ns` to emit a deterministic late record.
- [ ] **NC-LIB-CONF-014** — At record index `i` where `(i + 1) % barrier_every == 0`, the fixture generator shall emit a valid `CHECKPOINT` (`0xFF`) control record with `sequence_id = epoch` without advancing the SplitMix64 PRNG, and shall terminate every generated stream with a final `CHECKPOINT` followed by an `END_OF_STREAM` (`0xFE`) record.

## Golden Fixtures, Matrix Runner & Crash Recovery

- [ ] **NC-LIB-CONF-020** — The conformance suite shall generate and verify golden fixtures `G1` (uniform), `G2` (Zipf), and `G3` (covering DLQ reasons `1..11` including multi-fault validation precedence records) against committed SHA-256 digests of `egress.bin`, `dlq.bin`, and `savepoint export`.
- [ ] **NC-LIB-CONF-021** — The conformance matrix runner shall execute `G1`, `G2`, and `G3` across `runtime {nc-rust, nc-go, nc-elixir} × partition {3, "2,1", "1,1,1"} × batch_size {1, 7, 4096} × ring_capacity {2, 1024}` with `--verify-ownership` enabled and fail if any run's `egress.bin`, `dlq.bin`, or `savepoint export` SHA-256 digest differs from the golden digest (`Characteristic C1`).
- [ ] **NC-LIB-CONF-022** — The conformance suite shall verify `Characteristics C4, C5, C7, C8` (`runtime-design.md` §8): restore reads only the verified barrier before `ingress_record_offset`, commit writes the exact byte count formula in `state-design.md` §8, dead-lettered records never mutate state, and `records_in == records_out + records_dlq + dropped + control`.
- [ ] **NC-LIB-CONF-023** — The `kill -9` (`SIGKILL`) crash harness (`Characteristic C6`) shall terminate each runtime (`nc-rust`, `nc-go`, `nc-elixir`) mid-epoch and mid-commit with `SIGKILL`, append simulated post-cursor trailing bytes to `egress.bin` and `dlq.bin`, resume from the savepoint base path, and verify that the completed `egress.bin`, `dlq.bin`, and `savepoint export` match the uninterrupted golden digests byte-for-byte.
- [D] **NC-LIB-CONF-030** — Where GPU associative operators are enabled (M6), the conformance suite shall verify byte-identical `StateSlot` outputs between RTX 3080 WGSL compute execution and CPU execution on `G1` and `G2`.

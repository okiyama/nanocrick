# nanocrick-ingress

Zero-ETL ingress for [nanocrick](https://github.com/okiyama/nanocrick): a declarative
`mapping.yaml` turns JSON Lines and Parquet into nanocrick's 128-byte `WireRecord`s.

- **Mapping.** Each envelope field and payload entry takes a dot path of the source object with
  integer coercion on the raw number text, RFC 3339 or epoch timestamps, `hash: xxh64`, or a dense
  `intern` table for `domain_id`.
- **Coat check.** With `coat_check: true` every accepted line or row is appended to `slab.bin`, and
  the record carries a 16-byte `CoatTicket` (`slab_offset`, `slab_len`, `slab_crc32`).
- **Adapters.** `JsonlSource` and `ParquetSource` implement `nc_core::pipeline::Source`, including
  the sidecar cursor, so a pipeline restored from a savepoint cuts the slab, interner and rejects
  files back to the committed position.
- **Claim tickets.** `ClaimTicketEgress` turns egress records back into the original objects with a
  `"nanocrick"` member spliced before the final brace.

```
nc-ingest transcode --mapping mapping.yaml --in events.jsonl --format jsonl --out ingress.bin \
                    --slab slab.bin --interner interner.bin --rejects rejects.jsonl
nc-rust run --in ingress.bin ...
nc-ingest emit --egress egress.bin --slab slab.bin --out alerts.jsonl
```

The design is `docs/intent/ingress/ingress-design.md` in the repository.

Licensed under either of MIT or Apache-2.0 at your option.

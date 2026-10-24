---
parent: gym
prefix: NC-GYM-JOIN
---

# dual-stream-join — Dual-Stream Sequence-Window Join (`NC-GYM-JOIN`)

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`
Specs: `dual-stream-join-specs.md`
Targets: `gym/dual-stream-join/`

Operates on `NC_LAYOUT_CLEARING_AUTH` (`layout_id = 4`) and `NC_LAYOUT_CLEARING_SETTLE` (`layout_id = 5`, `nc_clearing_payload_t` in `nanocrick_abi.h`):
- `domain_id` = merchant index, `primary_value` = `amount_cents` (`i64`), `secondary_value` = `match_key` (`u64`), payload carries `auth_sequence_id`, `window_id`, and `currency_numeric`.
- Reconciles `AUTH` and `SETTLE` records within a deterministic sequence window and emits unmatched break alerts on window expiry.

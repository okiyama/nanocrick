---
parent: gym
prefix: NC-GYM-LOB
---

# lob-matcher — Limit Order Book Matcher (`NC-GYM-LOB`) [Design-Only `[D]`]

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-CORE-ABI`, `NC-CORE-STATE`, `NC-CORE-RT`, `NC-DST-CONF`
Specs: `lob-matcher-specs.md`
Targets: `gym/lob-matcher/` (not yet created)

The matcher uses catalogue layout 2 `LOB_ORDER` for its records and an order-slab state profile that this LLD will define before the leaf becomes active.

Operates on `NC_LAYOUT_LOB_ORDER` (`layout_id = 2`, `nc_lob_order_payload_t` in `crates/nanocrick-abi/include/nanocrick_abi.h`, `LobOrderPayload` in `nc_abi`):
- `domain_id` = symbol index, `category_code` = message type (`1 NEW`, `2 CANCEL`, `3 MODIFY`, `4 EXEC_REPORT`), `primary_value` = signed `price_ticks` (`i64`), `secondary_value` = `quantity` (`u64`), payload carries `order_id`, `orig_order_id`, `trader_id`, `side` (`1 BUY`, `2 SELL`), `time_in_force` (`1 DAY`, `2 IOC`, `3 FOK`), and `order_type` (`1 LIMIT`, `2 MARKET`).
- Matches orders in deterministic price-time (FIFO) priority within pre-allocated fixed-capacity order slabs using the deferred Operator ABI v2 record emission (`NC-CORE-ABI-057`), benchmarked under both uniform and `Zipf(s=1)` symbol distributions.

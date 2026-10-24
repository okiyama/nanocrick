---
parent: gym
prefix: NC-GYM-CHAOS
---

# chaos-backpressure — Chaos Backpressure (`NC-GYM-CHAOS`)

Parent: `docs/intent/gym/hld-gym.md`
Depends on: `NC-LIB-ABI`, `NC-LIB-STATE`, `NC-LIB-RT`, `NC-LIB-CONF`
Specs: `chaos-backpressure-specs.md`
Targets: `gym/chaos-backpressure/`

Exercises the `NC-LIB-CONF` 3-operator fraud chain (`1,1,1` partition) under simultaneous:
- High-rate poison-pill and validation-fault floods (`dlq_reason` codes `1..11`);
- Periodic slow-sink stalls on the terminal stage's egress and DLQ sinks, filling bounded SPSC rings to `ring_capacity`.
- Verifies that peak RSS stays within Characteristic `C3` (`runtime-design.md` §8) and that final `egress`, `dlq`, and `savepoint export` digests match an unstalled run byte-for-byte.

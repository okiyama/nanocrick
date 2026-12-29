INSPECTION IN PROGRESS (no verdict yet)

Object: `cc/v4-world` `4f817f79..d6bbc4a0`. Inspector's clone: /tmp/claude-1000/s/932045526554/scratchpad/inspect-v4w.YFtI8o (wt = head, wt2 = plants, wt3 = trial merge with cc/v4-pipe).

Interim, by reading:
- Scope clean: outside src/world, tests/world-*, docs world only README and tests/proof-core/support.rs (one literal). No fixture, no older pin in the diff.
- 36 markers changed, 369..404, text unchanged. No other marker.
- WORLD-244 and WORLD-304 are [x] and false at version 4 as written (code follows design section 11).
- Merge with cc/v4-pipe: README conflict; world callers get `hold_days: 0` there while wire_version() becomes 4 (to be confirmed by a run).
- Whole leg at d6bbc4a0 in my clone, 15:12:15 to 15:27:53 on Dec 29, under the lock: exit 0, 2831 passed, 0 failed, 17 ignored; suspend count of the kernel log 10 before and after.
- Debug and release builds give the same hashes for expiry, hostile-expiry, fees and four more sets.

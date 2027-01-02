# O6: the oracle of rules version 6 — state

Worktree `~/projects/nanocrick-v6-oracle`, branch `cc/v6-oracle`, from `cc/v6` `2af7f04b`. Head: see the end of this page.

## Signatures (fixed; for the world lane G6 and the comparison lane X6)

```rust
pub struct Params {
    pub accounts: u32, pub start_day: u32, pub days: u32, pub approvals: u32, pub issuers: u32,
    pub rules_version: u32, pub run_tag: u64,
    pub late_fee_first: u32, pub late_fee_repeat: u32, pub hold_days: u32,
    pub standin_timer_ms: u32,   // STANDIN_TIMER_MS;   not read at R <= 5
    pub standin_max_amount: u32, // STANDIN_MAX_AMOUNT; not read at R <= 5
    pub standin_day_sum: u32,    // STANDIN_DAY_SUM;    not read at R <= 5
    pub standin_day_count: u32,  // STANDIN_DAY_COUNT;  not read at R <= 5
}
impl Model {
    /// For tests alone (proof-design §9.1): goes on from the bytes `slots()` gave after the accepted
    /// CHECKPOINT whose `sequence_id` is `epoch`. Err: parameters `new` refuses; a length other than slot_count × 64.
    pub fn from_table(params: &Params, slots: &[u8], epoch: u64) -> Result<Model, String>;
}
```

`Params` has no `Default`; every literal needs the four fields. **`nc-gym-card` (`gym/card-year/src`, not mine, not opened) does not compile against this oracle until its `Params` literals get them.** `Model::new` accepts `rules_version` 1 to 6; it judges the four after `HOLD_DAYS`, in the order above, and the number of slots last.

(rest of this page follows as the work goes on)

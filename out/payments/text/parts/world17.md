## 17. The Version with a Place for Each Payment

A world of `PV` is a version 8 world in which some payments come back (`../rules/payments-design.md`, whose §1 has the number `PV`). Everything above holds for it as it does for version 8, with what this section adds.

### 17.1 Parameters

Parameters of `PV` have these settings beside those of §2.4 to §2.7, §15.1 and §16.1, and no other parameters have one ({only}). The first is the run parameter `PLACES`; the rules read all else from the records alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `payment_places` | `2 × statements_per_account + 51` | that to 65,535 | The rules leaf's `PLACES` |
| `payment_return_permille` | 10 | `0 … 1000` | Payments per 1,000 that come back |
| `payment_return_days_max` | 5 | `1 … 90` | Most days from a payment to its return |
| `payment_again_permille` | 500 | `0 … 1000` | Payments that came back, per 1,000, whose amount is paid again |
| `payment_again_days_max` | 3 | `1 … 31` | Most days from the return to the new payment |

An account pays at most eight returned amounts again. That is a constant, because the least value of `payment_places` counts on it.

The numbers are the card year's own invention and describe no bank. `set_rules_version` adds the defaults when it makes `PV` of parameters without them ({adds}), changes nothing at `PV` ({keeps}) and removes them when it makes a lower version ({removes}). When `payment_places` is not given, it follows the range of dates ({follows}). Values outside the table are refused ({outside}), and those on its bounds are not ({onbounds}). Parameters whose `slot_count` does not fit are refused ({toomany}).

**The set `returns`** is `interest` (§16.1) at this version, with `payment_return_permille = 400`, `payment_return_days_max = 62`, `payment_again_permille = 700` and `payment_again_days_max = 5`, `limit_bands` (1, 100,000, 300,000), `payment_over_max = 400,000`, and `payment_places` at its default, 79 ({set}).

- **Fourteen months**, because what a return costs shows on the statements after it, and a return can belong to the calendar year after its payment.
- **Up to 62 days** from a payment to its return, so that some come after two closes and some too late.
- **Limits below what some accounts pay too much**, so that held money is missing where a purchase would need it.
- **Every payment behaviour.** A payment of the whole balance that comes back takes the period free of interest with it; one of the minimum brings a late fee.

What the oracle shows for this stream is the *return floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Back by the due day ({f1}) | a payment that came back in its cycle before the test was made |
| A minimum found missed ({f2}) | `MINIMUM_MISSED` on a payment |
| A late fee through a return ({f3}) | a `fee_charged` |
| Interest added after one close ({f4}) | an `interest_added` above 0 on a payment that came back in the cycle after its credit |
| Interest added after two closes ({f5}) | the same, one cycle later |
| Paid again, and back again ({f6}) | a payment that repeats a returned one and comes back itself |
| Held money that goes ({f7}) | a payment with `held` above 0 that came back |
| Too late ({f8}) | a payment marked `TOO_LATE` |
| Held money that opens no room ({f9}) | a request that is declined, and that the credit limit less the balance and the holds would have allowed |
| Across the turn of the year ({f10}) | a payment credited in 2028 that came back in 2029 |

### 17.2 Returns

| Concern | No. | Key | Draws |
|---|---|---|---|
| `RETURN` | 19 | account, payment number | `chance(payment_return_permille)`, `1 + below(payment_return_days_max)`, `below(86,400,000)`, `chance(payment_again_permille)`, `1 + below(payment_again_days_max)`, `below(86,400,000)`, always all six |

A payment that is written comes back when the first draw is a hit: by one `PAYMENT_RETURN`, stamped the drawn number of days after the payment's UTC day, at the drawn millisecond ({make}). If the fourth draw is a hit too and the account has paid fewer than eight amounts again, a payment of the same amount follows, stamped the drawn number of days after the day of the return ({again}). It is a payment like any other: it takes the account's next number, and can come back. What would be stamped after the range is not written; a return is then counted in `returns_beyond_range`, a payment in `payments_beyond_range`. At one time a return stands behind a payment, a limit and a reversal.

Payments are addressed to their places ({address}). No purchase attempt, limit, rate or payment behaviour changes with these settings ({stays}); what an account pays can, since it follows the statement. With `payment_return_permille = 0` the ingress differs from that of the version 8 world in the `domain_id`s of the payments alone, up to the first request that held money declines ({as8}).

The oracle needs `payment_places` and no other setting of this section ({oracle}). The digests of the set `returns`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; {digest}).

### 17.3 Manifest

A manifest of `PV` has that number as its `rules_version`, the lines of version 8, and one parameter line for each name of §17.1, in the order of that table, directly after `full_cent_permille` ({lines}). For the set `returns` they are:

```
payment_places = 79
payment_return_permille = 400
payment_return_days_max = 62
payment_again_permille = 700
payment_again_days_max = 5
```

It has two further counts: `records_payment_return` after `records_reversal`, and `returns_beyond_range` after `payments_beyond_range` ({counts}). `payments` counts the payments that repeat another one too. `slot_count` is that of `../rules/payments-design.md` §4.2 ({slots}). `to_bytes` writes these lines at `PV` alone ({tobytes}), and `WorldParams::lines` gives those of the parameters ({plines}). The reader refuses the lines at another version ({readother}), and at this one their absence and values outside §17.1 ({readbad}).

### 17.4 Well-formed streams

The properties of a version 8 stream hold for one of this version. A return is a message of one leg ({w3}, {w9}), which stands behind the reversals of its instant, by slot id ({w15}), and is counted like the others ({w1}). W11 asks that a payment and a return are addressed to the place of their number ({w11}). Records of no known kind are passed over as at version 8 ({passes}). There is one property more, which no other stream is judged by ({notw24}):

| # | Property |
|---|---|
| W24 | Every `PAYMENT_RETURN` names an earlier `PAYMENT` of its account by number, amount and time, and no other return names it ({w24}) |

### 17.5 Mutation kinds

`PV` has the 72 kinds of version 8 and ten more ({kinds}), which have no target in a stream of a lower version ({kindslow}). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 73 | `return_other_amount` | returns | the return | One cent more, or one less at `MAX_AMOUNT` | none | W24 |
| 74 | `return_other_time` | returns | the return | `paid_ns` one nanosecond later | none | W24 |
| 75 | `return_repeated` | returns | the return | A copy is inserted directly after the next TICK | none | W4, W10, W24 |
| 76 | `return_after_60_days` | returns for which that TICK stands in the stream and is not its last | the return | It moves to directly after the first TICK that is stamped 62 days or more after the payment's UTC day | none | W4, W5, W6 |
| 77 | `return_before_payment` | returns | the return and its payment | It moves to directly before the payment | none | W4, W5, W24 |
| 78 | `return_of_no_payment` | returns | the return | `payment_number` becomes `payment_places − 1`, and `domain_id` its place | none | W24 |
| 79 | `return_misaddressed` | returns | the return | `domain_id` becomes the same number's place of the next account, or the LEDGER slot of its own | `below(2)` | W11 |
| 80 | `return_byte_nonzero` | returns | the return | One payload byte of 6, 7 and 16 to 63 becomes 1 | `v = below(50)`; byte `6 + v` for `v < 2`, else `14 + v` | W3 |
| 81 | `return_out_of_range` | returns | the return | `primary_value` becomes the drawn value | `below(3)`; offers 0, −1, 100,000,000 | W12, W24 |
| 82 | `payment_number_reused` | payments with a number above 0 | the payment | It gets the number before its own, and that number's place | none | W17, and W24 where it comes back |

Their edits are {e73} to {e82}, and what they break is {breaks}. A return is one more message and its leg one more data record for the kinds 1 to 72 ({targets}). Of these, the kinds that write a payment number write the `domain_id` of its place with it ({follow}), `payment_wrong_account` aims at the same number's place of the other account, and `wrong_slot_kind` takes the PAYMENT slots as the right kind of a payment and a return ({kindright}). A kind that gives a payment another number, amount or time breaks W24 as well where that payment comes back. The settings stay as they are ({carry}), and the choice `file` of §8.4 counts returns as a kind ({filecount}).

- **Rejected returns (79 to 81).** Each is dead-lettered with reason 11, and the payment stays credited ({o_dead}).
- **Returns that fit nothing (73 to 75).** Each is counted at its place. In 73 and 74 the payment stays credited; in 75 no other byte of the last table changes ({o_refused}).
- **Too late (76).** The payment stays credited, with the mark `TOO_LATE` ({o_late}).
- **Too early (77).** It waits, and the payment is credited and taken back by one step ({o_early}).
- **A return of no payment (78).** It waits for good ({o_wait}).
- **A number used twice (82).** The second payment is counted as refused, with its amount ({o_reused}). So is every payment with the number 65,535, whose kind (`payment_number_unusable`) brought a dead letter up to the version before ({o_unusable}).

No kind makes a payment vanish: for each, the payments that the edited stream holds are the credited ones, the refused ones, the exact copies and the dead letters ({o_none}).

### 17.6 Interface

```rust
pub enum Rules { /* those of version 8 */ Places(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams, ReturnParams) }
/// The settings of §17.1, in the order of their lines. `payment_places` is `None` for the default of the range.
pub struct ReturnParams { pub payment_places: Option<u32>, pub payment_return_permille: u32, pub payment_return_days_max: u32,
                          pub payment_again_permille: u32, pub payment_again_days_max: u32 }
impl Rules { /// The settings of §17.1, at the version that has them.
    pub fn returns(&self) -> Option<&ReturnParams>; }
impl WorldParams { pub fn returns() -> Self; }
pub const PAID_AGAIN_MAX: u32 = 8;
pub const MUTATION_KINDS: [&str; 82];
```

`Rules::of(PV)` has the default settings of every section from §2.4 to §2.7, of §15.1, §16.1 and §17.1 ({rulesof}).

### 17.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What comes back** | Any payment, by one share | More often those of the behaviours `stop` and `short` | The behaviours of the versions before and their draws stay as they are. |
| **The key of the draws** | Account and payment number | Account and closing day | A statement can bring two payments, and a payment made again belongs to none. |
| **The amount paid again** | The same | The amount with the interest that the return brings | An account does not know it before the next statement. |
| **Aimed days** | None; the set spreads its returns over 62 days | Shares for the due day, a close and the 60th day | The worked examples and the models' streams aim. A generator with those days built in would show what it was told to show. |
| **Returns by default** | One payment in a hundred | None | A year in which no payment comes back tests nothing of this version. |

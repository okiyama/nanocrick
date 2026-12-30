## 17. The Version with a Second Rate

A world of `RV` is a version 8 world in which some accounts get an offer (`../rules/second-rate-design.md`, whose §1 has the number `RV`). Everything above holds for it as it does for version 8, with what this section adds.

### 17.1 Parameters

Parameters of `RV` have these settings beside those of §2.4 to §2.7, §15.1 and §16.1, and no other parameters have one (`NC-GYM-CARD-WORLD-607`). The first is the run parameter `OFFERS`; the rules read all others from the records alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `offers_per_account` | 1 | 0, 1 | The rules leaf's `OFFERS`. With 0 the world has no offer, whatever the other settings are |
| `offer_permille` | 250 | `0 … 1000` | Accounts per 1,000 with a rate above 0 that get an offer |
| `offer_deferred_permille` | 333 | `0 … 1000` | Offers per 1,000 with deferred interest |
| `offer_zero_permille` | 500 | `0 … 1000` | Promotional offers per 1,000 at a rate of 0 |
| `offer_rate_max` | 1,000 | `0 … 10,000` | Greatest rate of a promotional offer, in hundredths of a percent; the rate is below the account's in any case |
| `offer_spread_days` | 60 | `1 … 366` | Days from the start of the range in which offers arrive |
| `offer_window_min`, `offer_window_max` | 1, 3 | `1 … 12`, the first at most the second | Cycles of the window |
| `offer_further_min`, `offer_further_max` | 6, 8 | `6 … 36`, the first at most the second | Cycles from the window to the last day |
| `offer_least` | (weight, amount): (1, 1), (1, 10,000) | 1 to 16 rows, weight at least 1, amount `1 … 99,999,999` | Least amount of a purchase that belongs to the offer |
| `offer_payers` | (`own`, 4), (`free`, 2), (`free_cent`, 1), (`clear`, 2), (`clear_cent`, 1) | 1 to 5 rows, each name once, weight at least 1 | How an account pays while its offer runs (§17.2) |

The numbers are the card year's own invention and describe no market. `set_rules_version` adds the defaults when it makes `RV` of parameters without them (`NC-GYM-CARD-WORLD-605`), changes nothing at `RV` (`NC-GYM-CARD-WORLD-658`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-606`). Values outside the table are refused (`NC-GYM-CARD-WORLD-608`, `NC-GYM-CARD-WORLD-659`), and those on its bounds are not (`NC-GYM-CARD-WORLD-609`).

**The set `offers`** is `interest` (§16.1) at this version, with `accounts = 32`, `end_date = 2028-10-31`, `offer_permille = 750`, `offer_deferred_permille = 500`, `offer_spread_days = 20`, `offer_window_max = 2`, `offer_further_max = 7`, `offer_payers` (`own`, 2), (`free`, 2), (`free_cent`, 1), (`clear`, 2), (`clear_cent`, 2), and the other settings above at their defaults (`NC-GYM-CARD-WORLD-604`).

- **Ten months.** An offer runs at least seven cycles after the one in which it arrives. In a shorter range none would end, and the end is where a wrong division becomes dear.
- **One settlement step a day**, so the stream can be compared at every barrier.
- **Payers that follow the statement.** An account that pays the minimum, or everything, gets nearly the same division from any rule. The four other ways of paying put the payment on the amounts at which one cent decides.

What the oracle shows for this stream is the *offer floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Two balances, more than the minimum (`NC-GYM-CARD-WORLD-617`) | a payment above the minimum and below the statement, with both parts above 0: what 1026.53 orders |
| The same in the last two cycles (`NC-GYM-CARD-WORLD-618`) | such a payment while the order is turned |
| Grace kept beside an open offer (`NC-GYM-CARD-WORLD-619`) | a standard part covered, a statement not |
| Grace lost by one cent (`NC-GYM-CARD-WORLD-620`) | one cent less than the interest-free amount |
| Interest at the offer's rate (`NC-GYM-CARD-WORLD-621`) | at least a cent of it on a statement |
| Deferred interest waived (`NC-GYM-CARD-WORLD-622`) | an offer that ends with nothing left and an accrued sum above 0 |
| One cent left (`NC-GYM-CARD-WORLD-623`) | an offer that ends with one cent, and the accrued interest charged |
| A late fee with two balances (`NC-GYM-CARD-WORLD-624`) | on a statement that follows one with both parts |
| Posted after the window (`NC-GYM-CARD-WORLD-625`) | an amount posted to the offer after its `last_day` |
| Too small for the offer (`NC-GYM-CARD-WORLD-626`) | a purchase in the window below the least amount |
| A reversal in part (`NC-GYM-CARD-WORLD-627`) | of a purchase that belongs to the offer |
| A promotional offer that ends (`NC-GYM-CARD-WORLD-628`) | with something left |
| Accrued interest in a minimum (`NC-GYM-CARD-WORLD-629`) | a minimum above 2,500 and below the balance on the statement that charges it |

### 17.2 Offers and payments

| Concern | No. | Key | Draws |
|---|---|---|---|
| `OFFER` | 19 | account | `chance(offer_permille)`, `chance(offer_deferred_permille)`, `chance(offer_zero_permille)`, `next()`, `below(offer_spread_days)`, `below(86,400,000)`, one `below` each for the window and the further cycles, `weighted(offer_least)`, always all of them |
| `OFFER_PAY` | 20 | account | `weighted(offer_payers)` |

An account with an offer gets one `RATE_OFFER`, stamped that day and millisecond after the start of the range (`NC-GYM-CARD-WORLD-610`). One that would be stamped after the range is not written, and no line of the manifest counts it. An account with a rate of 0 gets none, because no rate is lower. The rate of a promotional offer is 0, or `next() mod min(rate of the account, offer_rate_max + 1)` (`NC-GYM-CARD-WORLD-611`). At one time an offer stands after a payment, a limit and a reversal.

While its offer runs, an account pays for a statement by its way of `OFFER_PAY`. `S`, `O` and the minimum are those of the statement, asked of the oracle (`NC-GYM-CARD-WORLD-612`):

| Way | Amount |
|---|---|
| `own` | what its payment behaviour gives without an offer |
| `free` | the amount that keeps purchases free of interest (`../rules/second-rate-design.md` §7); the minimum when `S` is 0 |
| `free_cent` | one cent less; the minimum when `S` is 0 |
| `clear` | the minimum, and for the last statement before the offer ends the offer part, if that is more |
| `clear_cent` | the same with one cent less than the offer part |

Day, edge and split follow from the `PAYMENT` stream as for every payment. No purchase attempt, limit, rate or payment behaviour changes with these settings (`NC-GYM-CARD-WORLD-614`). With `offers_per_account = 0` the ingress has the bytes of the version 8 world (`NC-GYM-CARD-WORLD-613`).

The oracle needs `offers_per_account` and no other setting of this section (`NC-GYM-CARD-WORLD-615`). The digests of the set `offers`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-616`).

### 17.3 Manifest

A manifest of `RV` has that number as its `rules_version`, the lines of version 8, and one parameter line for each name of §17.1, in the order of that table, directly after `full_cent_permille` (`NC-GYM-CARD-WORLD-630`). With the defaults they are:

```
offers_per_account = 1
offer_permille = 250
offer_deferred_permille = 333
offer_zero_permille = 500
offer_rate_max = 1000
offer_spread_days = 60
offer_window_min = 1
offer_window_max = 3
offer_further_min = 6
offer_further_max = 8
offer_least = 1:1,1:10000
offer_payers = own:4,free:2,free_cent:1,clear:2,clear_cent:1
```

It has one further count, `records_rate_offer`, after `records_reversal` (`NC-GYM-CARD-WORLD-631`). `slot_count` is that of `../rules/second-rate-design.md` §4.2 (`NC-GYM-CARD-WORLD-634`), and its limit is judged with it (`NC-GYM-CARD-WORLD-656`). `to_bytes` writes these lines at `RV` alone (`NC-GYM-CARD-WORLD-657`), and `WorldParams::lines` gives those of the parameters (`NC-GYM-CARD-WORLD-661`). The reader refuses the lines at another version (`NC-GYM-CARD-WORLD-632`), and at this one their absence and values outside §17.1 (`NC-GYM-CARD-WORLD-633`).

### 17.4 Well-formed streams

The properties of a version 8 stream hold for one of this version. An offer is a message of one leg (`NC-GYM-CARD-WORLD-635`, `NC-GYM-CARD-WORLD-650`), which stands behind the reversals of its instant, in account order (`NC-GYM-CARD-WORLD-651`), and is counted like the others (`NC-GYM-CARD-WORLD-652`, `NC-GYM-CARD-WORLD-653`). W11 asks that it is addressed to the OFFER slot of the account whose AUTH slot it names (`NC-GYM-CARD-WORLD-654`). There is one property more, which no other stream is judged by (`NC-GYM-CARD-WORLD-637`):

| # | Property |
|---|---|
| W24 | Every `RATE_OFFER` stands after the opening of the account that its `account_slot` names and is that account's only one. Its terms lie in the ranges of the manifest's settings, and its rate is below that of the opening (`NC-GYM-CARD-WORLD-636`) |

### 17.5 Mutation kinds

`RV` has the 72 kinds of version 8 and five more (`NC-GYM-CARD-WORLD-638`), which have no target in a stream of a lower version or one without offers (`NC-GYM-CARD-WORLD-639`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 73 | `offer_out_of_range` | offers | the offer | One field gets a value out of range | `below(8)`: `offer_kind` 0, 3; `window_cycles` 0, 13; `further_cycles` 5, 37; `rate` 10,001; least amount 0 | W24, and W12 for the last |
| 74 | `offer_byte_nonzero` | offers | the offer | One payload byte from 9 to 63 becomes 1 | `9 + below(55)` | W3 |
| 75 | `offer_repeated_other_terms` | offers | the offer | A copy of the other kind, at rate 0 and with 6 further cycles, or 7 where the offer has 6, is inserted directly after the next TICK | none | W4, W10, W24 |
| 76 | `offer_rate_not_lower` | offers | the offer | It becomes promotional at the rate of its account | none | W24 |
| 77 | `offer_misaddressed` | offers | the offer | `domain_id` becomes the OFFER slot of the next account, or an OFFER_STATEMENT slot | `below(2)`; for the second `below(accounts × statements_per_account)` | W11 |

Their edits are `NC-GYM-CARD-WORLD-640` to `NC-GYM-CARD-WORLD-644`, and what they break is `NC-GYM-CARD-WORLD-645`. The settings stay as they are (`NC-GYM-CARD-WORLD-646`), and the choice `file` of §8.4 counts offers as a kind (`NC-GYM-CARD-WORLD-660`). For the kinds 1 to 72 an offer is one more message and its leg one more data record (`NC-GYM-CARD-WORLD-662`).

- **Rejected offers (73, 74, 77).** The offer is dead-lettered with reason 11, and the account has one balance for the whole stream (`NC-GYM-CARD-WORLD-647`).
- **A second offer (75).** The first one stays. No table changes (`NC-GYM-CARD-WORLD-648`).
- **An offer that is refused (76).** The record is valid and is written to its slot; settlement gives it state 4 (`NC-GYM-CARD-WORLD-649`).

### 17.6 Interface

```rust
pub enum Rules { /* those of version 8 */ Offers(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams, OfferParams) }
/// The settings of §17.1, in the order of their lines. `default` gives the defaults.
pub struct OfferParams { pub offers_per_account: u32, pub offer_permille: u32, pub offer_deferred_permille: u32, pub offer_zero_permille: u32,
                         pub offer_rate_max: u16, pub offer_spread_days: u32, pub offer_window: (u8, u8), pub offer_further: (u8, u8),
                         pub offer_least: Vec<(u32, u32)>, pub offer_payers: Vec<(OfferPayer, u32)> }
pub enum OfferPayer { Own, Free, FreeCent, Clear, ClearCent }
impl Rules { /// The settings of §17.1, at the version that has them.
    pub fn offers(&self) -> Option<&OfferParams>; }
impl WorldParams { pub fn offers() -> Self; }
pub const MUTATION_KINDS: [&str; 77];
```

`Rules::of(RV)` has the default settings of every section from §2.4 to §2.7, of §15.1, §16.1 and §17.1 (`NC-GYM-CARD-WORLD-655`).

### 17.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Ways of paying** | Five of their own, drawn beside the behaviours | More rows in `payer_classes` | The behaviours of the versions before and their draws stay as they are. |
| **Asked of the oracle** | Both parts of a statement and its minimum | Computed by the generator | A third program for the division would have to be checked as well. |
| **An account at a rate of 0** | Gets no offer | Gets one that is refused | A stream described as well formed holds no refused offer. The mutation kind 76 makes one. |
| **One set** | `offers`, with both kinds of offer | A set for each kind | Both share every rule but the end. |
| **Length of the set** | Ten months | The calendar year | Every offer that arrives early ends in it, and the models stay fast enough for every barrier. |

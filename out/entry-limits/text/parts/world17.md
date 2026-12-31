## 17. Rules Version 20

A version 20 world is a version 12 world in which some cards' numbers are stolen and used, and the run has limits for it (`../rules/entry-limits-design.md`). Everything above that this document says of version 12 holds for it, with what this section adds or changes.

### 17.1 Parameters

Version 20 parameters have five run parameters more, and five settings, the *theft settings*. No other parameters have one of the ten (`NC-GYM-CARD-WORLD-648`).

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `entry_max_swiped` | 50,000 | `0 … 99,999,999` | Run parameter `ENTRY_MAX_SWIPED` |
| `entry_max_keyed` | 20,000 | the same | `ENTRY_MAX_KEYED` |
| `entry_max_on_file` | 100,000 | the same | `ENTRY_MAX_ON_FILE` |
| `entry_max_online` | 50,000 | the same | `ENTRY_MAX_ONLINE` |
| `entry_points` | 100 | `0 … 255` | `ENTRY_POINTS` |
| `stolen_permille` | 5 | `0 … 1000` | Accounts per 1,000 whose number a thief uses once |
| `stolen_large_permille` | 300 | `0 … 1000` | Thieves per 1,000 who ask for large amounts; the others ask for small ones |
| `stolen_requests_max` | 40 | `1 … 200` | Greatest number of requests of one thief |
| `stolen_gap_max_s` | 300 | `1 … 86,400` | Greatest number of seconds between two of them |
| `reusable_limit_factor` | 10 | `1 … 10` | Limit of a reusable virtual card, as a multiple of a single-use one's |

All values are the card year's own. No published figure stands behind one, and least of all behind the number of thefts. `set_rules_version` adds the defaults when it makes version 20 (`NC-GYM-CARD-WORLD-645`), changes nothing at version 20 (`NC-GYM-CARD-WORLD-646`) and removes the ten when it makes a lower version (`NC-GYM-CARD-WORLD-647`). Values outside the table are refused (`NC-GYM-CARD-WORLD-649`).

The factor is a constant 10 below version 20. It is a setting here because a reusable card of up to 3,000 dollars is seldom used up in a month, and then nobody sees whether anything came back.

### 17.2 The set `limited`

It is `credentialed` (§16.2) with `rules_version = 20` and these values (`NC-GYM-CARD-WORLD-651`):

- run parameters: `hold_days = 5`, `entry_max_swiped = 8000`, `entry_max_keyed = 4000`, `entry_max_on_file = 7000`, `entry_max_online = 9000`, `entry_points = 9`;
- settings: `stolen_permille = 500`, `stolen_large_permille = 500`, `stolen_requests_max = 40`, `stolen_gap_max_s = 300`, `reusable_limit_factor = 1`, `uncleared_permille = 300`, `number_misuse_permille = 100`, `credential_ended_permille = 100`, `number_use_permille = 900`.

No issuer has limits that low, and no year has a thief on every second account. The set is there so that each limit refuses requests that every other test would let through, and so that a virtual card is used again after something came back. It has 4,127 records with 1,682 requests, 198 of them by thieves; 191 requests get code 11.

What the oracle shows for this stream is the *entry floor*. It stays when the values of the set change:

| Situation | What there is |
|---|---|
| A ceiling alone refuses (`NC-GYM-CARD-WORLD-662`) | for each of the entry modes 3, 4, 5 and 6 a request with response 11 that is above its ceiling and that the points, the request limit, the controls and the credit would have let through |
| The points alone refuse (`NC-GYM-CARD-WORLD-663`) | the same of a request of a thief and of one of a cardholder, not above a ceiling and with a number that was not passed |
| The cycle gives them back (`NC-GYM-CARD-WORLD-664`) | an approved claimed request on an account whose points had refused one in an earlier cycle |
| Proof is not limited (`NC-GYM-CARD-WORLD-665`) | a proven request that is approved above every ceiling, and one that is approved in a cycle in which the points refused another of its account |
| The network lends all the same (`NC-GYM-CARD-WORLD-666`) | late claimed requests with response 6 above the ceiling, and with the points used up |
| Used for nothing (`NC-GYM-CARD-WORLD-667`) | requests that used points and got response 2, 5, 9 and 10 |
| It comes back (`NC-GYM-CARD-WORLD-668`) | a request by a virtual card that is approved and is above the limit of the card less all that was approved before |
| Both ends (`NC-GYM-CARD-WORLD-669`) | a marked approval that ends `CLEARED`, and one that ends `EXPIRED` |

### 17.3 Thieves

| Concern | No. | Key | Draws |
|---|---|---|---|
| `THEFT` | 22 | account | `chance(stolen_permille)`; `below(DAYS × 86,400,000)`; `chance(stolen_large_permille)`; `below(stolen_requests_max)` |
| `TRIES` | 23 | account, `i` | `below(merchants)`; `below(stolen_gap_max_s)` |

They are drawn from in version 20 worlds only, and all draws of a row are made whatever the first one says.

**Who and when** (`NC-GYM-CARD-WORLD-652`). When the first draw of `THEFT` hits, a thief uses the account's number `1 + v` times, with `v` the fourth draw. These are the account's *stolen attempts* `i = 0, 1, …`. The first is at the start of day 0 plus the second draw, in milliseconds. Each later one follows the one before by `1 + w` seconds, with `w` the second draw of its `TRIES`. One behind the last day is left out.

**What each asks for** (`NC-GYM-CARD-WORLD-653`). The merchant is the first draw of `TRIES`. The amount is the greatest of the merchant's category when the third draw of `THEFT` hits, and the least otherwise. It is a forged request of §15.3 that only claims: a checkout without authentication at a merchant that sells online, a swipe elsewhere. It carries no number of §16.3 (`NC-GYM-CARD-WORLD-654`).

**Its place among the others** (`NC-GYM-CARD-WORLD-655`). It has the UTC day of its time as key day and `1,000 + i` as candidate, above every candidate of §4. With these it draws its answer time and its clearing like any purchase, and takes its place in the order of §5.1. The manifest counts it in `requests_forged` and `requests_forged_claimed` too.

**What stays put** (`NC-GYM-CARD-WORLD-656`). The theft settings move no purchase attempt of the cardholder: account, time, merchant, amount, presentation and answer time are the same with and without a thief. Request numbers move, and so do the answers. With `stolen_permille`, `virtual_card_permille`, `number_misuse_permille` and the five run parameters at 0 the ingress is that of the version 12 world, byte for byte (`NC-GYM-CARD-WORLD-657`).

The digests of `limited`, and of `limited` mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-659`). `mutate` carries the ten lines and the count of its base unchanged (`NC-GYM-CARD-WORLD-658`).

### 17.4 Manifest

A version 20 manifest has `rules_version = 20`, the lines of version 12, and eleven more. The five run parameters stand directly after `standin_day_count`, the five settings directly after `number_misuse_permille`, both in the order of §17.1 (`NC-GYM-CARD-WORLD-660`). `requests_stolen`, the number of requests by thieves, stands directly after `requests_numbered` (`NC-GYM-CARD-WORLD-661`). The reader refuses the eleven at another version, their absence at version 20, and values outside §17.1 (`NC-GYM-CARD-WORLD-670`), and `to_bytes` writes them at version 20 alone (`NC-GYM-CARD-WORLD-671`).

### 17.5 Well-formed streams

W1 to W23 hold for a version 20 stream as for one of version 12, and none is added. A request that gets code 11 has no clearing, like every other that is declined.

**What `check` does not see.** `requests_stolen` is compared with nothing. A thief's request looks like the cardholder's, which is the point of it.

**What a well-formed stream does not reach.** A clearing has the amount of its request (W14) and stands before the end of the term (W19). So a virtual card gets something back only when a hold ends, and is never charged more than the approval took. The numbers of an account follow each other (W10), so no request is out of reach. All of this comes from mutation: lower charges from kind 89, higher ones from kind 32, charges after the end of a hold from kind 46 (`NC-GYM-CARD-WORLD-678`), and numbers far ahead from kind 18 (`NC-GYM-CARD-WORLD-679`).

### 17.6 Mutation kinds

Version 20 has the 84 kinds of version 12 and six more (`NC-GYM-CARD-WORLD-673`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-674`). The columns are those of §8.3. "The ceiling" is that of the request's entry mode, and a request is a target only when that is not 0. An edit is made on both legs alike, but for kind 90. Where a leg had the correct evidence value before, it has the correct one after (`NC-GYM-CARD-WORLD-675`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 85 | `claimed_at_ceiling` | claimed requests in time | the request and its clearing | The amount of both becomes the ceiling | none | none |
| 86 | `claimed_above_ceiling` | the same, with a ceiling below `MAX_AMOUNT` | the same | The amount of both becomes the ceiling and one cent | none | none |
| 87 | `claimed_flood` | the same, with a request number `n + 16 < N`, whatever the ceiling | the request | 16 copies of both legs are inserted directly after it, each with the amount 1, `secondary_value` 0 and the request numbers `n + 1` to `n + 16` in ascending order | none | W9, W16 |
| 88 | `request_numbers_exchanged` | claimed requests in time after which another request of their account stands, whatever the ceiling | the request and the account's next request | The two exchange their request numbers, so the higher one arrives first; clearings stay | none | W10 |
| 89 | `clearing_below_approval` | clearings above one cent | the clearing | The amount becomes `1 + v` | `v = below(amount − 1)` | W14 |
| 90 | `record_leg_by_virtual_card` | requests without a number | the request | `secondary_value` of the `AUTH_RECORD` leg alone becomes the account's number of class 3 | none | W9 |

What each breaks is `NC-GYM-CARD-WORLD-676`. None makes a dead letter, and each changes the table (`NC-GYM-CARD-WORLD-677`):

- **At and above the ceiling (85, 86).** The same request on two sides of one cent.
- **The flood (87).** Sixteen requests of one cent use sixteen points in one window, as many as the log holds.
- **Exchanged (88).** The second to arrive was overtaken. It gets 11 when it is claimed, in time and points are limited.
- **Charged for less (89).** The one way in which a generated stream gives a virtual card a part back.
- **Marked without a decision (90).** The case of legs that contradict each other (`../rules/entry-limits-design.md` §5.4). On an account without a virtual card the mark is all that differs.

**Two older kinds that the set needs.** Kind 46 `clearing_after_expiry` moves a charge behind the end of its hold. Of its 318 targets in `limited`, 20 are clearings of marked approvals. Applied 150 times it is all but sure to meet one (`NC-GYM-CARD-WORLD-678`), and each brings the flag `AFTER_END` and a step that lowers a `card_left`. Kind 18 `request_number_beyond_log` gives a request a number that is 16 to 31 above its own. Of its 1,682 targets 1,037 have no proof, and are out of reach then (`NC-GYM-CARD-WORLD-679`).

### 17.7 Interface

```rust
pub enum Rules { /* V1 to V6, V10, V12, Unknown */
    V20(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams, CredentialParams, EntryParams) }
/// The run parameters and settings of §17.1, in the order of their lines. `default` gives the defaults.
pub struct EntryParams {
    pub entry_max_swiped: u32, pub entry_max_keyed: u32, pub entry_max_on_file: u32, pub entry_max_online: u32, pub entry_points: u32,
    pub stolen_permille: u32, pub stolen_large_permille: u32, pub stolen_requests_max: u32, pub stolen_gap_max_s: u32, pub reusable_limit_factor: u32,
}
impl Rules { /// The settings of §17.1, at version 20.
    pub fn entry(&self) -> Option<&EntryParams>; }
impl WorldParams { pub fn limited() -> Self; }
// the count of a manifest, beside `requests_numbered`
//     pub requests_stolen: u64
```

`Rules::of(20)` has the default settings of every section (`NC-GYM-CARD-WORLD-650`), and `WorldParams::lines` has the ten at their two places (`NC-GYM-CARD-WORLD-672`). `requests_stolen` is 0 below version 20.

### 17.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Thefts** | Attempts of their own, by a thief for each account that is hit | Turn some of the cardholder's purchases into stolen ones | A thief's pattern is many requests in a short time. Purchases that stay put keep every earlier comparison of worlds |
| **Amounts of a thief** | The least or the greatest of the category | Drawn amounts | The small ones lock the account out, the large ones meet the ceilings. Drawn ones do either by chance |
| **A thief and the merchant's numbers** | He carries none of §16.3 | A token stolen from a merchant's file | A stolen token is claimed like the card and adds no case; `number_misuse_permille` has numbers in wrong places |
| **The limits of `limited`** | Far below the defaults | The defaults | With 100 points a small world never uses them up |
| **A property for the limits** | None | Count requests above a ceiling | It would be a statement about the answers, which only the oracle can make |

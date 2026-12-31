## 16. Rules Version 12

A version 12 world is a version 10 world in which most accounts have tokens or a virtual card, and requests carry their numbers (`../rules/tokens-design.md`). Everything above that this document says of version 10 holds for it, with what this section adds or changes.

### 16.1 Parameters

Version 12 parameters have these seven *credential settings* beside those of §15.1, and no other parameters have one (`NC-GYM-CARD-WORLD-605`). None is a run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `wallet_permille` | 600 | `0 … 1000` | Accounts per 1,000 with a first token, in a device wallet |
| `second_token_permille` | 400 | `0 … 1000` | The same, with a second token, in a merchant's file or for online checkouts |
| `virtual_card_permille` | 200 | `0 … 1000` | The same, with a virtual card |
| `credential_spread_days` | 28 | `1 … 366` | Days from the start of the run over which the issues are spread |
| `credential_ended_permille` | 50 | `0 … 1000` | Numbers per 1,000 that are ended by a record |
| `number_use_permille` | 700 | `0 … 1000` | Requests per 1,000 that carry a number where one fits |
| `number_misuse_permille` | 10 | `0 … 1000` | Requests per 1,000 that carry a number whether or not it fits |

All values are the card year's own; no published figure stands behind one. `set_rules_version` adds the defaults when it makes version 12 (`NC-GYM-CARD-WORLD-602`), changes nothing at version 12 (`NC-GYM-CARD-WORLD-603`) and removes the settings when it makes a lower version (`NC-GYM-CARD-WORLD-604`). Values outside the table are refused (`NC-GYM-CARD-WORLD-606`), and so are accounts that need a ninth digit, under the name that the run parameter `I` has in a manifest (`NC-GYM-CARD-WORLD-607`).

### 16.2 The set `credentialed`

It is `presented` (§15.2) with `rules_version = 12`, `merchants = 8`, `on_file_permille = 400`, `forged_permille = 100` and these settings (`NC-GYM-CARD-WORLD-609`): `wallet_permille = 900`, `second_token_permille = 900`, `virtual_card_permille = 900`, `credential_spread_days = 20`, `credential_ended_permille = 300`, `number_use_permille = 800` and `number_misuse_permille = 200`.

No real year is like that. The set is there so that each control meets each situation of stand-in, limits and forgeries. With few merchants an account comes back to the one that its token or its virtual card is locked to. It has 3,882 records with 1,484 requests, 1,004 of them with a number; 47 numbers are issued and 14 ended by a record.

What the oracle shows for this stream is the *credential floor*. It stays when the values of the set change:

| Situation | What there is |
|---|---|
| Refused although the credit was there (`NC-GYM-CARD-WORLD-624`) | requests in time with response 9 that are within the credit and the request limit, by a token and by a virtual card, and one with response 10 that is within the credit |
| Refused although the network could have lent (`NC-GYM-CARD-WORLD-625`) | a late request with response 9 that is within all three limits of the network, and a late one by a virtual card with response 7 that is |
| Every reason for 9 (`NC-GYM-CARD-WORLD-626`) | requests by a token that was never issued, has ended, came in another entry mode, or, for a stored one, at another merchant; and by a virtual card that was never issued, has ended, or came at a terminal |
| Both reasons for 10 (`NC-GYM-CARD-WORLD-627`) | a request at another merchant than the card's, and one above what is left on it |
| Every kind is used (`NC-GYM-CARD-WORLD-628`) | an approved request under each of the seven kinds, and a late one with response 6 by a token |
| The money stays gone (`NC-GYM-CARD-WORLD-629`) | an approval by a virtual card that ends `CLEARED`, and one that ends `EXPIRED` |
| What uses nothing (`NC-GYM-CARD-WORLD-630`) | a request by a virtual card with response 2, and a refused request, two dead letters, whose number is good |
| The month is over (`NC-GYM-CARD-WORLD-631`) | a token and a virtual card that a settlement step ends |

### 16.3 Numbers in the stream

| Concern | No. | Key | Draws |
|---|---|---|---|
| `HOLDS` | 20 | account, class | `chance(share)`; `below(credential_spread_days × 86,400,000)`; `below(4)`; `below(M + 1)`; `below(300)`; `chance(credential_ended_permille)`; `below(DAYS × 86,400,000)` |
| `SHOWS` | 21 | account, key day, candidate | `chance(number_use_permille)`; `chance(number_misuse_permille)`; `below(3)` |

They are drawn from in version 12 worlds only, and all draws of a row are made whatever the first one says. `share` is the setting of the class: `wallet_permille` for 1, `second_token_permille` for 2, `virtual_card_permille` for 3. `M` is the number of calendar months that the days of the run touch.

**What an account holds** (`NC-GYM-CARD-WORLD-610`). When the first draw of `HOLDS` hits, the number is issued at the start of day 0 plus the second draw, in milliseconds. With `w` the third draw, the kind is 1 for class 1, `2 + (w mod 2)` for class 2 and `4 + w` for class 3. The fourth draw is the last good month; the greatest one is the month after the run. The limit of a virtual card is `100 × (1 + v)` with `v` the fifth draw, and ten times that for the reusable kinds 4 and 6.

**A kind with a merchant** takes the merchant of the account's first attempt that could use it: a card on file for kind 2, and typed, a card on file or a checkout for 6 and 7. An account without such an attempt gets the kind without a merchant in its place: 3 for 2, 4 for 6 and 5 for 7 (`NC-GYM-CARD-WORLD-611`). An attempt is meant here as §4 draws it, before anybody has answered.

**An end** follows when the sixth draw hits and the seventh, in milliseconds from the start of day 0, is greater than the second (`NC-GYM-CARD-WORLD-612`). A single-use card that is used and a month that is over need no record.

**Where the records stand** (`NC-GYM-CARD-WORLD-613`). A `CREDENTIAL` stands before the first record of the version 10 stream that has a later timestamp, and after those with the same one. Among themselves they are ordered by time, account, class, and the issue before the end. Each has a message number of its own, and the later messages move up. One that falls behind the last day is left out.

**What a request carries** (`NC-GYM-CARD-WORLD-614`). An attempt keeps its account, time, merchant, amount and entry mode, whoever makes it:

- When the second draw of `SHOWS` hits, it carries the number of class `1 + w`, with `w` the third, whether or not the account holds it. That is where the numbers come from that are not good.
- Otherwise, when the first draw hits, it carries one of the numbers that the account holds, now or at another time, and whose kind fits the entry mode, and for kind 2 the merchant: the one at place `w mod n` among the `n` that do, in the order of their classes. When none does, it carries none.
- Otherwise it carries none.

Whether a number has been issued yet, has ended or has money left is not looked at. Cardholders do not look either, and the answers are the matter of the test.

The evidence value is made for the leg as it is, the number included, and each forgery of §15.3 is wrong for the leg as it is (`NC-GYM-CARD-WORLD-615`). Clearings and advices carry no number.

**What stays put.** With the three shares and `number_misuse_permille` at 0 the ingress is that of the version 10 world, byte for byte (`NC-GYM-CARD-WORLD-616`). With numbers this ends at the first refusal for one.

The generator makes numbers with module `wire`, the function that `card.edge` compares with. The oracle has its own. When it dead-letters a record other than a leg that is meant to be refused, `generate_with` fails (`NC-GYM-CARD-WORLD-053`).

The digests of `credentialed`, and of `credentialed` mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-618`). `mutate` carries the settings and the three counts of its base unchanged (`NC-GYM-CARD-WORLD-617`).

### 16.4 Manifest

A version 12 manifest has `rules_version = 12`, the lines of version 10, and eleven more. The seven settings stand directly after `forged_claim_permille`, in the order of §16.1 (`NC-GYM-CARD-WORLD-619`). `records_credential`, the number of `CREDENTIAL` records, stands directly after `records_advice`. Three counts stand directly after `requests_forged_claimed` (`NC-GYM-CARD-WORLD-620`): `credentials_issued` and `credentials_ended`, the `CREDENTIAL` records with action 1 and 2, and `requests_numbered`, the requests that carry a number. The reader refuses the eleven at another version, their absence at version 12, and values outside §16.1 (`NC-GYM-CARD-WORLD-621`), and `to_bytes` writes them at version 12 alone (`NC-GYM-CARD-WORLD-641`).

No limit, lock or month is in the manifest. The records say them.

### 16.5 Well-formed streams

W1 to W22 hold for a version 12 stream, with these readings:

- W1 counts category 12 as `records_credential` (`NC-GYM-CARD-WORLD-638`).
- W3 allows category 12, and a `secondary_value` on a `CREDENTIAL` and on an authorization leg (`NC-GYM-CARD-WORLD-622`).
- W9 knows a message of one `CREDENTIAL`, and the two legs of a request agree in `secondary_value` as well (`NC-GYM-CARD-WORLD-639`).
- W11 holds for the `domain_id` of a `CREDENTIAL`, which is an AUTH slot; W13, W14, W20 and W21 pass over the record (`NC-GYM-CARD-WORLD-645`). Whose number it carries is a matter of W23.
- W15 has one rank more, the eighth, for a `CREDENTIAL`, ordered by account, class and action (`NC-GYM-CARD-WORLD-640`).

One property is added, and no other stream is judged by it (`NC-GYM-CARD-WORLD-623`):

| # | Property |
|---|---|
| W23 | Every `CREDENTIAL` has the form of `../rules/tokens-design.md` §3.2, and every `secondary_value` on an authorization leg is 0 or a number of class 1 to 3 of its account. For each account and class there is at most one issue, and at most one end, which stands after it. `credentials_issued`, `credentials_ended` and `requests_numbered` are what the records say |

**What `check` does not see.** It does not see that a request carries a number that is not good, or that one was left out where it fits. Both are part of a year, and only the manifest's settings say how often.

### 16.6 Mutation kinds

Version 12 has the 75 kinds of version 10 and nine more (`NC-GYM-CARD-WORLD-632`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-633`). The columns are those of §8.3. An edit of a request is made on both legs alike, but for kind 80. Where a leg had the correct evidence value before, it has the correct one for its new number after, but for kind 79 (`NC-GYM-CARD-WORLD-634`). What each breaks is `NC-GYM-CARD-WORLD-644`, and kinds that choose any message or a data record choose among the `CREDENTIAL` records too (`NC-GYM-CARD-WORLD-643`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 76 | `number_digit_changed` | requests with a number | the request | The check digit rises by one, from 9 to 0 | none | W23 |
| 77 | `number_of_the_card` | requests with a number | the request | `secondary_value` becomes the number of class 0 of the account | none | W23 |
| 78 | `number_left_out` | requests with a number | the request | `secondary_value` becomes 0 | none | W23 |
| 79 | `number_exchanged` | requests with a number | the request | `secondary_value` becomes the account's number of the next class, 1 after 3; `evidence_value` stays | none | W22 where the evidence was correct |
| 80 | `number_legs_differ` | requests with a number | the request | `secondary_value` becomes 0 on the `AUTH_RECORD` leg alone | none | W9 |
| 81 | `credential_left_out` | issues | the record | The record is taken out | none | W10, W23 |
| 82 | `credential_repeated` | issues | the record | A copy stands directly behind it | none | W9, W23 |
| 83 | `credential_ended_first` | issues | the record | An end of the same number, with the same timestamp and message number, stands directly before it | none | W9, W23 |
| 84 | `credential_malformed` | issues | the record | One field gets a value that it may not have there | `below(8)`; offers payload byte 0 with 0 and 3, byte 1 with 0, byte 2 with 128, the bytes 3, 7 and 8 with 1, and the AUTH slot of the next account, the first after the last | W3 for bytes 3 and 8, W23 |

What each does to the answers (`NC-GYM-CARD-WORLD-635`, `NC-GYM-CARD-WORLD-636`, `NC-GYM-CARD-WORLD-637`):

- **Rejected (76, 77, 84).** Both legs of the request, or the one record, are dead letters with reason 11. For 84 the number was then never issued.
- **By the card itself (78).** The request is judged without a control. It is approved where the credit allows it.
- **Refused (79).** The value was made for another number, and both legs are dead letters (`NC-GYM-CARD-WORLD-646`). A request that claims is judged by the other number.
- **Unseen (80).** The table is the base's, byte for byte: the answer comes from the decision leg.
- **Never issued (81), ended for good (83).** Each later request by that number gets 9.
- **Repeated (82).** The table is the base's, byte for byte.

### 16.7 Interface

```rust
pub enum Rules { /* V1 to V6, V10, Unknown */ V12(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams, CredentialParams) }
/// The settings of §16.1, in the order of their lines. `default` gives the defaults.
pub struct CredentialParams {
    pub wallet_permille: u32, pub second_token_permille: u32, pub virtual_card_permille: u32, pub credential_spread_days: u32,
    pub credential_ended_permille: u32, pub number_use_permille: u32, pub number_misuse_permille: u32,
}
impl Rules { /// The settings of §16.1, at version 12.
    pub fn credentials(&self) -> Option<&CredentialParams>; }
impl WorldParams { pub fn credentialed() -> Self; }
// the counts of a manifest, beside `requests_forged_claimed`
//     pub credentials_issued: u64, pub credentials_ended: u64, pub requests_numbered: u64
```

`Rules::of(12)` has the default settings of every section (`NC-GYM-CARD-WORLD-608`), and `WorldParams::lines` has the seven after those of version 10 (`NC-GYM-CARD-WORLD-642`). The three counts are 0 below version 12.

### 16.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Numbers that are not good** | A share of requests that carry any class, fitting or not | A kind of misuse drawn for each; only the hostile streams | One draw gives all reasons for 9, since time, place and state differ on their own. A well-formed stream without a refusal would leave the code untested |
| **A request before its issue** | Written, and answered 9 | The number is used only while it is good | The generator would need the state of every number, and the year would hold no 9 but by misuse |
| **The merchant of a lock** | The one of the account's first fitting attempt | A drawn merchant | With a drawn one of many merchants almost every request would be refused |
| **One issue for each number in a year** | Yes | Issue again after an end | A number is issued once (`../rules/tokens-design.md` §4.2); a second issue is a matter for the hostile streams |
| **Issues after the start of day 0** | Yes | Before the first TICK, beside the `ACCOUNT_OPEN` records | An issue between two requests is what the order of the stream decides about |

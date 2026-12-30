## 17. Rules Version 21

A version 21 world is a version 12 world in which every number has drawn digits and no request names its account (`../rules/card-numbers-design.md`). Everything above that this document says of version 12 holds for it, with what this section adds or changes.

### 17.1 Parameters

Version 21 parameters have one setting beside those of §16.1, and no other parameters have it (`NC-GYM-CARD-WORLD-648`). It is no run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `early_number_permille` | 50 | `0 … 1000` | Issues per 1,000 directly before which the number is tried already |

The value is the card year's own; no published figure stands behind it. One above 1,000 is refused (`NC-GYM-CARD-WORLD-649`). `set_rules_version` adds the default when it makes version 21 (`NC-GYM-CARD-WORLD-645`), changes nothing at version 21 (`NC-GYM-CARD-WORLD-646`) and removes the setting when it makes a lower version (`NC-GYM-CARD-WORLD-647`).

More than 50,000,000 accounts at one issuer are refused under the name of `issuers` (`NC-GYM-CARD-WORLD-650`). Up to there at least every second draw of §17.3 finds a free number.

There is no setting for a request with a number that nobody has. The draws of version 12 make them: `number_misuse_permille` lets a request carry the number of any class, held by its account or not, and `number_use_permille` one that is issued later.

### 17.2 The set `resolved`

It is `credentialed` (§16.2) with `rules_version = 21` and `early_number_permille = 300` (`NC-GYM-CARD-WORLD-652`). It has 3,919 records with 1,504 requests. Of these 149 find no account, 20 of them drawn by the new setting. The file has 63 entries at the end, 47 of them behind the first CHECKPOINT.

What the oracle shows for this stream is the *resolved floor*. It stays when the values of the set change:

| Situation | What there is |
|---|---|
| A number is tried before it exists, both behind the last commit (`NC-GYM-CARD-WORLD-653`) | five numbers or more, of tokens and virtual cards, with a request before the creation and no CHECKPOINT between the two |
| Only the list says whose the request is (`NC-GYM-CARD-WORLD-654`) | approved requests without an evidence value, by the card's own number, by a token and by a virtual card, whose number stands in an entry that an earlier barrier committed |
| A new number is used soon (`NC-GYM-CARD-WORLD-655`) | requests that find their account in the interval of the creation or in the one after it |
| Ended is not unknown (`NC-GYM-CARD-WORLD-656`) | a request answered with 9 because its number has ended, and one with the number of a class that its account never held, which is a dead letter |

### 17.3 Numbers in the stream

| Concern | No. | Key | Draws |
|---|---|---|---|
| `DIGITS` | 22 | account, class, attempt | `below(100,000,000)` |
| `EARLY` | 23 | account, class | `chance(early_number_permille)` |

They are drawn from in version 21 worlds only.

**Digits** (`NC-GYM-CARD-WORLD-657`). Every account gets a number of each class 0 to 3, whether it holds it or not. The generator goes through the accounts in ascending order and through the classes in ascending order within an account, and draws with attempt 0, 1, 2 and so on until the number is none that it has given out already. Two numbers can only meet within one class and one issuer. So no number is given out twice, and which one an account gets depends on the accounts before it alone. The number of a class that an account does not hold is one that nobody has.

**What a record carries** (`NC-GYM-CARD-WORLD-658`). An `ACCOUNT_OPEN` carries the number of class 0, a `CREDENTIAL` that of its class. A request carries the number of the class that the draws of `SHOWS` (§16.3) give, and that of class 0 where they give none. `domain_id` and `account_slot` are 0 on both legs, and `approval_slot` is the request number. The evidence value is made for the leg as it is behind the resolver, by the rules of §15.3 and §16.3.

**A request before its number** (`NC-GYM-CARD-WORLD-659`). When `EARLY` hits, a request of 100 cents stands directly before the issue: a message of its own, with the timestamp, the account's issuer and the merchant of the issue, category 5411, entry mode 5 without a value, and the request number `N − 1`. Such a request is called *early*. It finds no account, so the number `N − 1` is not spent.

**A request that finds no account** (`NC-GYM-CARD-WORLD-660`). The generator asks the oracle as for every request. Nobody answers, so no advice and no clearing follows, and the purchase is not tried again. The account's next request has the next number all the same, and the slot of this one stays empty.

**What stays put.** With `early_number_permille`, `number_use_permille` and `number_misuse_permille` at 0 the stream has the records of the version 12 world with the same settings, in the same order; only numbers, evidence values, CRCs and the fields that name an account differ (`NC-GYM-CARD-WORLD-661`). With numbers in use this ends at the first request that finds no account.

The generator makes numbers with module `wire`, and the oracle has its own function. When the oracle dead-letters a leg whose number it knows, or any other record, `generate_with` fails (`NC-GYM-CARD-WORLD-662`).

The digests of `resolved`, and of `resolved` mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-664`).

### 17.4 Manifest

A version 21 manifest has `rules_version = 21`, the lines of version 12, and two more (`NC-GYM-CARD-WORLD-665`): `early_number_permille` directly after `number_misuse_permille`, and `requests_unresolved`, the requests that find no account, directly after `requests_numbered`. The reader refuses the two at another version, their absence at 21, and a value outside §17.1 (`NC-GYM-CARD-WORLD-666`).

`mutate` and an edit carry both lines over from their base (`NC-GYM-CARD-WORLD-663`).

Four counts of the versions before have to say what they mean here (`NC-GYM-CARD-WORLD-667`):

| Line | At version 21 |
|---|---|
| `requests` | every request, early ones too |
| `requests_expected_declined` | the requests that are answered and not approved, so that this, the approved and the unresolved make up `requests` |
| `requests_numbered` | the requests by a number of class 1 to 3 |
| `requests_forged`, `requests_forged_claimed` | those among the requests that find their account. Nobody can judge the value of another |

The manifest does not hold the numbers, and not the digest of the list. The records say them.

### 17.5 Well-formed streams

W1 to W23 hold for a version 21 stream, with these readings (`NC-GYM-CARD-WORLD-668`). `check` builds the list from the stream by the rules, as the resolver does, and reads each leg behind it:

- W3 wants a number on an `ACCOUNT_OPEN` and on every leg, and allows none on the other kinds that carry none at version 12.
- W9 wants the two legs to agree in `domain_id` too.
- W10 leaves early requests out, and does not ask whose a request is that finds no account. A gap in an account's request numbers has to be one that such a request fills.
- W11, W14, W15, W19, W21 and W22 read a leg behind the resolver, and pass over a request that finds no account. Clearings and advices name their account as before.
- W23 takes for the number of an account's class the one that its creation brought, and lets a leg carry that of class 0 as well.

One property is added (`NC-GYM-CARD-WORLD-669`):

| # | Property |
|---|---|
| W24 | Every opening carries a number of class 0 and every `CREDENTIAL` one of class 1 to 3, with the issuer of the account and a right check digit. No number is created twice, and none for a place that has one. An end carries the number that its place has. On every leg `domain_id` and `account_slot` are 0, the request number is below `N`, and the number has its form for some issuer. `requests_unresolved` is what the records say |

**What `check` does not see.** That a request carries a number which nobody has is part of a year. The manifest says how many there are, and not which.

### 17.6 Mutation kinds

Version 21 has the 84 kinds of version 12 and nine more (`NC-GYM-CARD-WORLD-670`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-671`). The columns are those of §8.3. "Requests" are here those that find their account in the base. An edit of a request is made on both legs alike, and the evidence value stays as it is, since it was made for an account that the record does not name (`NC-GYM-CARD-WORLD-672`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 85 | `request_number_unknown` | requests | the request | The eight digits rise by one, and again until the number is nobody's | none | W24 |
| 86 | `request_digit_changed` | requests | the request | The check digit rises by one, from 9 to 0 | none | W24 |
| 87 | `request_names_account` | requests | the request | `account_slot` becomes the account's, and `domain_id` that of the account on the `AUTH_DECIDE` leg | none | W24 |
| 88 | `request_beyond_n` | requests | the request | The request number becomes `N` | none | W10, W24 |
| 89 | `request_before_creation` | the first request by each number | the request | It is moved directly before the creation of its number and takes its timestamp | none | W24 |
| 90 | `opening_without_number` | openings | the record | `secondary_value` becomes 0 | none | W24 |
| 91 | `number_given_twice` | issues | the record | An issue of the same number for another account stands directly before it: the next one of the issuer, the first after the last, whose place of that class nothing before has settled. An issue without such an account is no target | none | W24 |
| 92 | `place_given_twice` | issues | the record | An issue for the same place, with a number that is nobody's, stands directly behind it | none | W24 |
| 93 | `end_of_another_number` | ends | the record | The number becomes one that is nobody's | none | W24 |

What each does (`NC-GYM-CARD-WORLD-673`, `NC-GYM-CARD-WORLD-674`):

- **A dead letter without an account (85 to 89).** Both legs, with reason 11 and `domain_id` 0.
- **An account that never opens (90).** The opening is dead-lettered, and every request by the card's own number is one that finds no account.
- **Another account pays (91).** The second creation settles its place without a number. Requests by the number find the account that got it first. That account's own number of the class, issued later, finds its place settled, so requests by that one find no account.
- **Nothing changes (92, 93).** The table is the base's, byte for byte, and so are the numbers in the file. For 93 the word ends as in the base.

**The kinds 76 to 84 at this version** (`NC-GYM-CARD-WORLD-675`). "Requests with a number" are those by a number of class 1 to 3 that find their account, and a leg that had the right evidence value has the one for the account that it was meant for, with its new number. What they do is not always what §16.6 says:

| No. | What becomes of the request | Breaks |
|---|---|---|
| 76, 78 | It finds no account | W24 |
| 77 | It is by the card itself, and is judged as such | W23 |
| 79 | It is judged by the other number where the account holds that, and finds no account where it does not | W22 where the value was right and the number is held, W24 where it is not |
| 80 | The record leg finds no account and is a dead letter | W9, W24 |
| 81, 84 | Every later one by the number finds no account | as in §16.6, and W24 |
| 82 | As in §16.6 | as in §16.6, and W24 |
| 83 | The end settles the place, so the issue brings no number. Every later one by it finds no account | as in §16.6, and W24 |

A mutation that only this version can show needs no kind of its own: a file that was cut short, exchanged or changed is no matter of the stream (`../proof/proof-design.md` §19.5).

### 17.7 Interface

```rust
pub enum Rules { /* V1 to V6, V10, V12, Unknown */ V21(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams, CredentialParams, ResolvedParams) }
/// The setting of §17.1. `default` gives the default.
pub struct ResolvedParams { pub early_number_permille: u32 }
impl Rules { /// The setting of §17.1, at version 21.
    pub fn resolved(&self) -> Option<&ResolvedParams>; }
impl WorldParams { pub fn resolved() -> Self; }
// the count of a manifest, beside `requests_numbered`
//     pub requests_unresolved: u64
```

`Rules::of(21)` has the default settings of every section (`NC-GYM-CARD-WORLD-651`), and `WorldParams::lines` has the new one after those of version 12. The count is 0 below version 21.

### 17.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Drawn again until free** | Yes, by an attempt in the key | A permutation of the eight digits, computed from the account | A permutation is a rule by which the account could be computed again. Draws have none |
| **Numbers for classes that an account does not hold** | Drawn as well | Drawn only for what is issued | A request by a class that is not held needs a number that nobody has. The numbers of an account do not move when a setting changes |
| **Requests before their number** | One more setting | The draws of version 12 alone | They give 21 numbers that are tried before they exist, and only two with no commit in between. That interval is where a file that was not cut shows |
| **The request number of a purchase that finds no account** | Passes | The next purchase takes it | The generator then draws nothing otherwise, and a gap in the numbers is a case for the decision log |
| **The early request's number** | `N − 1` | The account's next | The numbers of all later requests would move with the setting |

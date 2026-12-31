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

**A request before its number** (`NC-GYM-CARD-WORLD-659`). When `EARLY` hits, a request of 100 cents stands directly before the issue: a message of its own, with the timestamp, the account's issuer and the merchant of the issue and that merchant's category, entry mode 5 without a value, and the request number `N − 1`. Such a request is called *early*. It finds no account, so the number `N − 1` is not spent.

**A request that finds no account** (`NC-GYM-CARD-WORLD-660`). The generator asks the oracle as for every request. Nobody answers, so no advice and no clearing follows, and the purchase is not tried again. The account's next request has the next number all the same, and the slot of this one stays empty.

**What stays put.** With `early_number_permille`, `number_use_permille` and `number_misuse_permille` at 0 the stream has the records of the version 12 world with the same settings, in the same order; only numbers, evidence values, CRCs and the fields that name an account differ (`NC-GYM-CARD-WORLD-661`). With numbers in use this ends at the first request that finds no account.

The generator makes numbers with module `wire`, and the oracle has its own function. The oracle may dead-letter two sorts of legs: those that find no account, and those that a forger made to be refused (§15.3). When it dead-letters any other record, `generate_with` fails (`NC-GYM-CARD-WORLD-662`).

The digests of `resolved`, and of `resolved` mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-664`).

### 17.4 Manifest

A version 21 manifest has `rules_version = 21`, the lines of version 12, and two more (`NC-GYM-CARD-WORLD-665`): `early_number_permille` directly after `number_misuse_permille`, and `requests_unresolved`, the requests that find no account, directly after `requests_numbered`. The reader refuses the two at another version, their absence at 21, and a value outside §17.1 (`NC-GYM-CARD-WORLD-666`).

`mutate` and an edit carry both lines over from their base (`NC-GYM-CARD-WORLD-663`).

A directory that has lost its manifest does not say of which version it was. So `numbers.bin` tells `generate` and `mutate` of a lost stream at every version, as a sink does (`NC-GYM-CARD-WORLD-678`).

Four counts of the versions before have to say what they mean here (`NC-GYM-CARD-WORLD-667`):

| Line | At version 21 |
|---|---|
| `requests` | every request, early ones too |
| `requests_expected_declined` | the requests that find their account and are not approved, refused ones among them, so that this, the approved and the unresolved make up `requests` |
| `requests_numbered` | the requests by a number of class 1 to 3 |
| `requests_forged`, `requests_forged_claimed` | those among the requests that find their account. Nobody can judge the value of another |

The manifest does not hold the numbers, and not the digest of the list. The records say them.

### 17.5 Well-formed streams

W1 to W23 hold for a version 21 stream, with these readings (`NC-GYM-CARD-WORLD-668`). `check` builds the list from the stream by the rules, as the resolver does, and reads each leg behind it:

- W3 wants a number on an `ACCOUNT_OPEN` and on every leg, and allows none on the other kinds that carry none at version 12.
- W9 wants the two legs to agree in `domain_id` too.
- W10 wants the request numbers of an account, over the requests that find it, to rise from 0 and stay below `N`. Where one is left out, a request that finds no account has to carry it, with a number of the account's issuer, between the two requests of the account that stand around the gap. That is all that can be asked of a request whose account nobody knows, beside a request number below `N`.
- W11, W14, W15, W19, W21 and W22 read a leg behind the resolver, and pass over a request that finds no account. Clearings and advices name their account as before. W11 wants an AUTH slot on a `CREDENTIAL` too.
- W13 and W16 count a request that finds no account like any other: it has a merchant, that merchant's category, and a place in `requests`.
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

**The kinds 1 to 75 at this version** (`NC-GYM-CARD-WORLD-676`). An edit is made on the records as they come. Where §8.3 or §15.6 speaks of the account or the approval of a request, it is the one that the request gets behind the resolver, and a request that finds no account has neither. Every one of the 75 kinds can be applied, and most hold as they are written:

| Reading | Kinds |
|---|---|
| As written. A request that finds no account is a target like any other | 1 to 4, 6 to 13, 22 to 30, 33 to 45, 47 to 52, 54 to 56, 58 to 60, 62 to 64 |
| As written. The request that a clearing or an advice names is the one that got the approval | 21, 32, 46, 57 |
| Targets, edit or "Breaks" differ, as the next table says | 5, 14 to 20, 31, 53, 61, 65 to 75 |
| Cannot be applied | none |

| No. | Targets | Edit | Breaks |
|---|---|---|---|
| 5 | requests that find their account, and clearings, with §8.3's condition on the account's next one | as written | W4 |
| 14 | any message | The right slot of a leg of a request is 0 alone, so `f = 0` and `z = 1` there; else as written | W9 and W24 on a leg of a request, W11 on any other |
| 15 | any message | as written | as 14 |
| 16 | requests that find their account, when `A >= 2` | as written: `domain_id` of the `AUTH_DECIDE` leg becomes `auth(a')` | W9, W24 |
| 17 | requests before which another request of their account stands | Both legs take the request number of the last one before it | W10 |
| 18 | requests with `n + 31 < N` whose account has a next request with a number below `n + 16` | Both legs take the request number `n + 16 + v` | W10 |
| 19 | requests that a clearing names, when `A >= 2` | Both legs take the number of class 0 of the account `a'`. The request number and the evidence value stay | W14, and W22 where the request was proven |
| 20 | requests that find their account and that no clearing names, except those of the last window | as written. The `CLEARING` is addressed to the approval slot that the request gets, and has the payload of the resolved leg | W10 |
| 31 | requests that find their account | as written | W11 |
| 53 | limits before which a request stands that finds their account | as written, with the last such request | W4, W10 |
| 61 | advices whose account has a request in time | as written. The copy names the approval slot that this request gets | W4, W16, W21 |
| 65 to 75 | those of §15.6 among the requests that find their account. Proven, claimed and refused are said of the resolved leg | The edit of §15.6 is made on the resolved leg, with the evidence value that is correct there. Then the fields that name the account become 0 and the request number again | as in §15.6 |

What some of them do now:

- **No account (14 to 16).** The leg names a slot, so the resolver takes it away and the leg is a dead letter with reason 11. Where only the `AUTH_DECIDE` leg is hit nobody answers; where only the `AUTH_RECORD` leg is, an approval has no record of its request.
- **Another account (19).** At version 12 this request named a foreign approval and was rejected. Now it leads to the other account. A proven one is refused there, since its value was made for another account, and is a dead letter. A claimed one is judged and charged there under its request number. The clearing names an approval that nobody asked for.
- **A later request (18).** The condition on the next request makes sure that the numbers of the account go down once, whatever requests without an account stand nearby.

`hostile-resolved` asks for each of the 93 kinds once, and finds a target for each (`NC-GYM-CARD-WORLD-677`).

**The kinds 76 to 84 at this version** (`NC-GYM-CARD-WORLD-675`). "Requests with a number" are those by a number of class 1 to 3 that find their account, and a leg that had the right evidence value has the one for the account that it was meant for, with its new number. What they do is not always what §16.6 says:

| No. | What becomes of the request | Breaks |
|---|---|---|
| 76, 78 | It finds no account | W24 |
| 77 | It is by the card itself, and is judged as such | W23 |
| 79 | Where the account does not hold the other number, it finds no account. Where it does, a request with an evidence value is a dead letter, since the value was made for the first number, and one without is judged by the other number | W22 where the value was right and the number is held, W24 where it is not |
| 80 | The record leg finds no account and is a dead letter | W9, W24 |
| 81, 84 | Every later one by the number finds no account | as in §16.6, and W24 where a leg or an end with the number stands behind it |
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

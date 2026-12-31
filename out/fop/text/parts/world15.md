## 15. Rules Version 10

A version 10 world is a version 6 world in which every request says how the card was presented and a few requests are forged (`../rules/front-of-path-design.md`). Everything above that this document says of version 6 holds for it, with what this section adds or changes. The generator knows the key: it plays the card, the shopper's bank and the forger alike.

### 15.1 Parameters

Version 10 parameters have these ten settings beside those of §2.4 to §2.8, and no other parameters have one (`NC-GYM-CARD-WORLD-539`). None is a run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `online_permille` | 400 | `0 … 1000` | Merchants per 1,000 that sell online |
| `contactless_permille` | 600 | `0 … 1000` | Requests per 1,000 at the other merchants that are contactless |
| `swipe_permille` | 60 | `0 … 1000` | The same, swiped |
| `keyed_permille` | 10 | `0 … 1000` | The same, typed; what the three leave is read from the chip |
| `on_file_permille` | 400 | `0 … 1000` | Requests per 1,000 at online merchants that use a card on file; the others are checkouts |
| `authentication_permille` | 500 | `0 … 1000` | Checkouts per 1,000 in which an online authentication is tried |
| `authentication_no_result_permille` | 100 | `0 … 1000` | Tries per 1,000 that end without a result |
| `authentication_failed_permille` | 50 | `0 … 1000` | Tries per 1,000 that fail |
| `forged_permille` | 5 | `0 … 1000` | Requests per 1,000 that someone without the key makes |
| `forged_claim_permille` | 300 | `0 … 1000` | Forged requests per 1,000 that say "swipe", or "checkout" online, and carry no value |

Two rules join them: `swipe_permille + keyed_permille + contactless_permille <= 1000`, and `authentication_no_result_permille + authentication_failed_permille <= 1000`. A refusal of either names the first of its settings in the order of the table (`NC-GYM-CARD-WORLD-541`). All values are the card year's own. No published figure stands behind one of them, and nothing the pipeline does with such a stream says how often a card is swiped or forged.

`set_rules_version` adds the defaults when it makes version 10 of parameters without the settings (`NC-GYM-CARD-WORLD-536`), changes nothing at version 10 (`NC-GYM-CARD-WORLD-537`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-538`). Values outside the table are refused (`NC-GYM-CARD-WORLD-540`), and those on its bounds are not (`NC-GYM-CARD-WORLD-542`).

### 15.2 The set `presented`

It is `standin` (§2.8) with `rules_version = 10` and these settings (`NC-GYM-CARD-WORLD-544`): `online_permille = 500`, `contactless_permille = 350`, `swipe_permille = 200`, `keyed_permille = 100`, `on_file_permille = 250`, `authentication_permille = 700`, `authentication_no_result_permille = 150`, `authentication_failed_permille = 100`, `forged_permille = 150` and `forged_claim_permille = 250`.

One request in seven is forged, which no real year has. The set is there so that each way to forge meets each situation of stand-in, limits and late fees. It has 4,236 records with 1,497 requests, 225 of them forged and 168 of these refused, so 336 dead letters.

What the oracle shows for this stream is the *presentation floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Refused although the credit was there (`NC-GYM-CARD-WORLD-560`) | a refused request in time that is within its account's request limit and not above what is left |
| Refused although the network could have lent (`NC-GYM-CARD-WORLD-561`) | a refused late request that is within all three limits of the network |
| Refused whatever else is wrong (`NC-GYM-CARD-WORLD-562`) | a refused late request above a limit of the network, and a refused one in time at a request limit that is used up |
| A forger is believed (`NC-GYM-CARD-WORLD-563`) | a forged request that is approved by the issuer, and one that is approved by the network |
| Proven and claimed side by side (`NC-GYM-CARD-WORLD-564`) | for each of the two, requests with response 1, with response 6, and approvals that end `CLEARED` and `EXPIRED` |
| Every presentation (`NC-GYM-CARD-WORLD-565`) | an approved request of each of the eight kinds that no rule refuses |
| The cardholder keeps the limit (`NC-GYM-CARD-WORLD-566`) | an approved request in time that would be above its account's request limit if the refused requests since the last cycle close had been counted |
| On the bill (`NC-GYM-CARD-WORLD-567`) | an account with a late fee and a refused request |
| Purchases that never were (`NC-GYM-CARD-WORLD-568`) | an `authentications_failed` above 0 |

The first two lines are the reason for the set. Without them a program that never compares a value passes everything that is run over the stream (`../rules/front-of-path-design.md` §8).

### 15.3 Presentations, failures and forgeries

| Concern | No. | Key | Draws |
|---|---|---|---|
| `SELLS_ONLINE` | 17 | merchant | `chance(online_permille)` |
| `PRESENTATION` | 18 | account, key day, candidate | `below(1000)`; `chance(authentication_permille)`; `below(1000)` |
| `FORGERY` | 19 | account, key day, candidate | `chance(forged_permille)`; `chance(forged_claim_permille)`; `below(4)`; `next()` |

They are drawn from in version 10 worlds only, and all draws of a row are made whatever the first one says.

**A genuine request** (`NC-GYM-CARD-WORLD-545`, `NC-GYM-CARD-WORLD-546`). With `w` the first draw of `PRESENTATION`:

- At a merchant that does not sell online it is a swipe when `w` is below `swipe_permille`, typed when it is below the sum of that and `keyed_permille`, contactless when it is below the sum of the three, and otherwise a chip.
- At one that does, it is a card on file when `w` is below `on_file_permille`, and otherwise a checkout. When the second draw misses, no authentication is tried. When it hits, the third draw `r` says what came of it: failed when `r` is below `authentication_failed_permille`, no result when it is below the sum of that and `authentication_no_result_permille`, and otherwise success.

It carries the evidence that `../rules/front-of-path-design.md` §3 asks of its kind, with the value of §4 there, on both legs (`NC-GYM-CARD-WORLD-547`).

**An authentication that failed ends the checkout.** Nobody pays, so the attempt becomes no request. It writes no record and uses no request number, and the account's next request has the number that this one would have had (`NC-GYM-CARD-WORLD-548`). The manifest counts these attempts in `authentications_failed` (`NC-GYM-CARD-WORLD-549`). Nothing else shows them. An attempt is judged so only when it is not forged.

**A forged request** (`NC-GYM-CARD-WORLD-550`) is an attempt for which the first draw of `FORGERY` hits. It keeps its account, time, merchant and amount. A forger poses as the best that the merchant takes: a checkout that was confirmed at a merchant that sells online, a chip elsewhere. When the second draw hits, the request steps down and only claims (`NC-GYM-CARD-WORLD-551`). Otherwise the third draw says what is wrong with it, with `r` the fourth draw (`NC-GYM-CARD-WORLD-552`):

| Third draw | What the request carries |
|---|---|
| 0 | the value of a genuine request that differs from this one in the amount alone, which is `1 + (r mod 100)` cents higher there |
| 1 | the invented value `r`, least significant byte first |
| 2 | no value |
| 3 | a contradiction: a card on file at a merchant that sells online, a swipe elsewhere, each with the invented value `r` |

An invented value could be right by accident, once in 2^64 requests. The generator compares the two and then takes `r + 1` instead (`NC-GYM-CARD-WORLD-553`).

**A clearing or an advice** has the request's first 16 payload bytes and zeros from there on (`NC-GYM-CARD-WORLD-554`).

**What stays put.** No setting changes an attempt. With `forged_permille` and `authentication_failed_permille` at 0 the ingress is that of the version 6 world but for payload bytes `20..32` and the CRC of the authorization legs (`NC-GYM-CARD-WORLD-555`). With a forgery or a failure this ends at the first one: a refused request leaves credit for the next, and a failure moves the request numbers. A refused request keeps the number it was written with, so the account's accepted requests have a gap there.

The digests of `presented`, and of `presented` mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-558`, `NC-GYM-CARD-WORLD-559`).

### 15.4 Manifest

A version 10 manifest has `rules_version = 10`, the lines of versions 2 to 6, and thirteen more. The ten settings stand directly after `advice_delay_max_s`, in the order of §15.1 (`NC-GYM-CARD-WORLD-569`). With the defaults they are:

```
online_permille = 400
contactless_permille = 600
swipe_permille = 60
keyed_permille = 10
on_file_permille = 400
authentication_permille = 500
authentication_no_result_permille = 100
authentication_failed_permille = 50
forged_permille = 5
forged_claim_permille = 300
```

Three counts stand directly after `advices_beyond_range` (`NC-GYM-CARD-WORLD-570`): `authentications_failed`, `requests_forged`, the forged requests that were written, and `requests_forged_claimed`, those among them that only claim. No record says that a request was forged. For a claim this number is the only trace, and `requests_forged − requests_forged_claimed` is what `check` compares with the stream (W22).

The key is not in the manifest. It is a constant of the rules, and a manifest that named another could not be obeyed.

The reader refuses the thirteen at another version (`NC-GYM-CARD-WORLD-571`), their absence at version 10 (`NC-GYM-CARD-WORLD-572`), values outside §15.1 and a `requests_forged_claimed` above `requests_forged` (`NC-GYM-CARD-WORLD-573`). `to_bytes` writes them at version 10 alone (`NC-GYM-CARD-WORLD-575`).

### 15.5 Well-formed streams

W1 to W21 hold for a version 10 stream with two readings. The payload bytes that W3 wants to be zero on an authorization leg are 22, 23 and 32 to 63 (`NC-GYM-CARD-WORLD-576`). W14 compares a clearing with payload bytes 0 to 15 of its request and not with the presentation (`NC-GYM-CARD-WORLD-577`). W9 compares the whole payload of the two legs, the presentation included. One property is added, and no other stream is judged by it (`NC-GYM-CARD-WORLD-580`):

| # | Property |
|---|---|
| W22 | Every authorization leg has an entry mode from 1 to 6, `evidence` of at most 5, and no value where `evidence` says there is none. The number of requests whose `AUTH_DECIDE` leg is refused is `requests_forged − requests_forged_claimed`. No clearing and no advice stands after such a leg with its `approval_slot` (`NC-GYM-CARD-WORLD-578`, `NC-GYM-CARD-WORLD-579`) |

W22 is the one property for which `check` needs the key. It is a statement about each record and not about the rules of an account, so `check` still needs no oracle.

**What `check` does not see.** It does not see that a claim was forged, that a genuine request was stepped down to a claim (kind 68), or that `authentications_failed` is wrong. No record says any of the three.

### 15.6 Mutation kinds

Version 10 has the 64 kinds of version 6 and eleven more (`NC-GYM-CARD-WORLD-581`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-582`). The columns are those of §8.3. An edit of a request is made on both legs alike, but for kind 74. "Proven", "claimed" and "refused" are said of the `AUTH_DECIDE` leg:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 65 | `evidence_bit_changed` | proven requests | the request | One bit of `evidence_value` is inverted: bit `v mod 8` of its byte `v / 8` | `v = below(64)` | W22 |
| 66 | `evidence_borrowed` | proven requests before which another proven request of their account stands | the request | `evidence_value` becomes that of the nearest such request | none | W22 |
| 67 | `evidence_removed` | proven requests | the request | Bit 0 of `evidence` and `evidence_value` become zero | none | W22 |
| 68 | `evidence_stepped_down` | proven requests | the request | A checkout stays one, without authentication, and any other becomes a swipe; `evidence` and `evidence_value` become zero | none | none |
| 69 | `amount_above_evidence` | proven requests below `MAX_AMOUNT` | the request | The amount rises by one cent | none | W14 where it is cleared, W21 where it is advised, W22 |
| 70 | `merchant_beside_evidence` | proven requests | the request | `merchant` becomes the next number, or 0 after the last | none | W13 where that merchant has another category, W14 where it is cleared, W22 |
| 71 | `category_beside_evidence` | proven requests | the request | `mcc` becomes 5411, or 5812 when it is 5411 | none | W13 where another leg names the merchant, W14 where it is cleared |
| 72 | `presentation_contradicts` | requests that are not refused | the request | `entry_mode` and `evidence` become the drawn pair, and `evidence_value` the correct one for it when bit 0 is set, else zero | `below(25)`; offers the 25 contradictions of `../rules/front-of-path-design.md` §3, by mode and then by `evidence` | W22 |
| 73 | `presentation_malformed` | requests | the request | One payload byte gets a value that no leg may have | `below(9)`; offers byte 20 with 0, 7, 255; byte 21 with 6, 8, 128; byte 22, 23 and 32 with 1 | W22 for the first six, W3 for the last three; W22 for these too where the request is a refused one |
| 74 | `presentation_legs_differ` | proven requests | the request | Bit 0 of the first byte of `evidence_value` is inverted on the `AUTH_RECORD` leg alone | none | W9 |
| 75 | `refused_request_corrected` | refused requests | the request | A copy of both legs with the correct evidence of a confirmed checkout, for the modes 5 and 6, or of a chip is inserted directly after the request | none | W9 |

The edits are, in the order of the table, `NC-GYM-CARD-WORLD-585`, `NC-GYM-CARD-WORLD-586`, `NC-GYM-CARD-WORLD-587`, `NC-GYM-CARD-WORLD-588`, `NC-GYM-CARD-WORLD-589`, `NC-GYM-CARD-WORLD-590`, `NC-GYM-CARD-WORLD-591`, `NC-GYM-CARD-WORLD-592`, `NC-GYM-CARD-WORLD-593`, `NC-GYM-CARD-WORLD-594`, `NC-GYM-CARD-WORLD-595`, the targets `NC-GYM-CARD-WORLD-584`, and what they break is `NC-GYM-CARD-WORLD-596`. The settings and the three counts stay as they are (`NC-GYM-CARD-WORLD-583`), and `orphan_clearing` gives its clearing the first 16 payload bytes of the request (`NC-GYM-CARD-WORLD-554`).

- **Refused (65, 66, 67, 69, 70, 72).** The base answers the request. In this stream both of its legs are dead letters and nothing of it reaches the account (`NC-GYM-CARD-WORLD-597`). Kind 65 has 64 applications that differ, one for each bit.
- **Believed (68, 71).** No program can notice these. The base and this stream differ in `presentation` alone for kind 68, and in the category that the approval keeps for kind 71 (`NC-GYM-CARD-WORLD-598`).
- **Rejected (73).** Both legs are dead letters, as malformed ones. Where the request was refused already, they are so in the base as well (`NC-GYM-CARD-WORLD-599`).
- **Two legs, two stories (74).** The request is answered as in the base, and its record leg is a dead letter. The approval has no record leg (`NC-GYM-CARD-WORLD-600`).
- **Corrected (75).** The genuine message finds its number free and is answered like any other (`NC-GYM-CARD-WORLD-601`).

For kind 72 the correct value matters: a program that compares the value and does not look at the pair passes a stream in which contradictions carry wrong values.

### 15.7 Scale and interface

The number of records does not change with the settings but for the requests that a failure leaves out, and for the clearings and advices that a refused request does not get.

```rust
pub enum Rules { /* V1 to V6, Unknown */ V10(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams) }
/// The settings of §15.1, in the order of their lines. `default` gives the defaults.
pub struct FrontParams {
    pub online_permille: u32, pub contactless_permille: u32, pub swipe_permille: u32, pub keyed_permille: u32, pub on_file_permille: u32,
    pub authentication_permille: u32, pub authentication_no_result_permille: u32, pub authentication_failed_permille: u32,
    pub forged_permille: u32, pub forged_claim_permille: u32,
}
impl Rules { /// The settings of §15.1, at version 10.
    pub fn front(&self) -> Option<&FrontParams>; }
impl WorldParams { pub fn presented() -> Self; }
// the counts of a manifest, beside `advices_beyond_range`
//     pub authentications_failed: u64, pub requests_forged: u64, pub requests_forged_claimed: u64
```

`Rules::of(10)` has the default settings of every section from §2.4 to §2.8 and of §15.1 (`NC-GYM-CARD-WORLD-543`). `WorldParams::lines` has the ten settings after those of version 6 (`NC-GYM-CARD-WORLD-574`). The three counts are 0 below version 10.

The generator asks module `wire` for the evidence value (`../engine/engine-design.md` §11.4), the function that `card.edge` compares with. A mistake there would be made on both sides and stay unseen. The oracle has a hash of its own, and it finds such a mistake in two ways. It is the model in the loop (§4.5), whose dead letters have to be the legs that the generator has made to be refused, and no others. When it takes such a leg, `generate_with` fails with exit 70 (`NC-GYM-CARD-WORLD-556`), and when it dead-letters a genuine one, likewise (`NC-GYM-CARD-WORLD-053`). A test compares the number of dead letters with the manifest as well (`NC-GYM-CARD-WORLD-557`).

### 15.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **A failed authentication** | No request, and a count in the manifest | A request that says "failed"; a record of its own | The shop does not ask for the money of a purchase it did not make. A record would be one that no operator acts on |
| **Who sells online** | A property of the merchant | A draw for each request | A shop has a terminal or a page. Both at one merchant would add nothing that a rule reads |
| **Forged requests in the default** | Five in a thousand | None | A default without one would leave the check untested in every stream made without thinking of it |
| **Where the forger's amounts come from** | The attempts of the cardholder | Purchases of the forger's own, beside them | The attempts stay the same as at the other versions. Given up: a forgery takes the place of a purchase of the cardholder, who then has one fewer |
| **Checking W22 with the key** | `check` computes values | `check` compares counts from the manifest alone | The count of refused requests is the one promise of a generated stream that this version adds, and a file that breaks it should not pass |
| **A downgrade in the mutations** | Kind 68, which breaks no property | Left out | What no one can notice should be shown, not only said |

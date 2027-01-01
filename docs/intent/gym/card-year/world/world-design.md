---
parent: card-year
prefix: NC-GYM-CARD-WORLD
---

# world — The Seeded Card World (`NC-GYM-CARD-WORLD`)

Parent: `docs/intent/gym/card-year/card-year-design.md`
Depends on: `NC-GYM-CARD-RULES` (record kinds, fields, id plan, bounds), `NC-CORE-ABI` (envelope, control records, CRC), `NC-DST-CONF` (SplitMix64)
Specs: `world-specs.md`
Targets: `gym/card-year/src/world/` (module `world` of package `nc-gym-card`)

## 1. Context and Design Philosophy

The card year runs over one ingress file. This leaf is the program that writes that file and the manifest that identifies it: who the accounts are, what they buy, when merchants clear, what cardholders pay, and where the TICK and CHECKPOINT records fall. It has four functions:

| Function | Input | Output |
|---|---|---|
| `generate` | parameters (§2) | a well-formed stream and its manifest |
| `check` | a stream and its manifest | the list of well-formed properties (§7) the stream breaks, empty for a well-formed one |
| `mutate` | a well-formed stream, its manifest, a list of mutations and a mutation seed (§8) | an adversarial stream and its manifest |
| `manifest_for_edited` | a base stream's manifest, a stream a caller derived from the base, a label, a choice of counts (§8.4) | the derived stream's manifest |

Their signatures and types are in §11. Four principles shape them:

- **The stream is a pure function of the parameters.** The same parameters give the same bytes on every machine, so a seed is a complete bug report.
- **Any stream is a valid input to the path.** The rules leaf (`../rules/rules-design.md`) defines the outcome of every stream, well formed or not. Section 7 lists what this generator guarantees, so that a harness knows what a clean stream exercises; no rule leans on it.
- **The generator's expectation shapes realism only.** To decide whether a merchant clears a purchase, the generator asks a reference model whether the purchase was approved. To decide what a cardholder pays, it asks the model what the last statement says. The answers decide which records exist and what a payment amounts to. One number of it leaves this leaf: the count of expected approvals in a well-formed manifest, with the one use §6.3 allows.
- **This leaf owns no byte.** Record kinds, leg fields, slot kinds, the id plan and the amount bound belong to the rules leaf. This document names them and defines none.

All data is synthetic. Every number in the parameter tables is the card year's own configuration value, not a statistic about real cardholders, and no real bank, network, merchant or brand appears. The stream carries no card number: an account is its index. Where a later area adds card numbers, they begin with 9.

**Twenty rules versions.** The rules leaf defines version 1, with authorizations, one full clearing per approval and statements, version 2, which adds cardholder payments, version 3, which adds the late fee and credits an overtaken payment whose number is at most five below the highest, version 4, in which a hold expires when its term has run out, version 5, in which a record can limit the number of requests of an account in a cycle, version 6, in which the network answers a request whose issuer is late and tells it afterwards by an advice, version 7, in which a purchase can be cleared in parts and taken back, version 8, in which a balance that is not paid in full bears interest, version 9, in which a merchant can send money back, version 10, in which a request says how the card was presented and can be forged, version 11, in which a cardholder can say that a charge is wrong, version 12, in which it can carry a token or a virtual card number, version 13, in which a request can be an estimate and a later one extend it, version 14, in which a credit balance is paid out and a merchant can take a refund back, version 15, in which each payment has a slot and can come back, version 16, in which an account can have an offer with a balance and a rate of its own, version 17, in which an issuer's answer that comes late is a record, version 18, in which an account can open on any day of the year, version 20, in which a request without proof meets limits of its entry method, and version 21, in which a request names a number and no account (`rules-design.md` §1). No version has the number 19. A stream is made for one of them, and its manifest names it in the line `rules_version`. The set `slice`, January 2028, is a version 1 world, the set `year` a version 2 world, the set `fees` a version 3 world, the set `expiry` a version 4 world, the set `limits` a version 5 world, the set `standin` a version 6 world, the set `parts` a version 7 world, the set `interest` a version 8 world, the set `refunds` a version 9 world, the set `presented` a version 10 world, the set `credentialed` a version 12 world, the set `stays` a version 13 world, the set `offers` a version 16 world, the set `standin-days` a version 17 world, the set `openings` a version 18 world, the set `limited` a version 20 world and the set `resolved` a version 21 world (§29.2). Everything here holds for all unless it names a version. Each version contains the ones before it: "version 2" as a mark means `rules_version` 2 or a higher one that this program knows, and "version 3" to "version 21" likewise; where one version alone is meant the text writes `rules_version = 2`.

**Version 3 adds parameters and no events.** Its streams have the record kinds of version 2. What the generator adds is two lines in the manifest, the amounts of the fee (§2.5). The fee reaches the stream through the reference model in two ways: through the statements that cardholders pay from (§4.6), and through the open-to-buy, which it lowers, so that a purchase can be declined and then has no clearing (§4.4). No payment that the generator writes is overtaken (§4.6), so the second addition of version 3 shows in mutated and hand-made streams alone (§8.3). Section 10 lists what later areas add.

**Version 4 adds a term and purchases that nobody submits.** Its record kinds are those of version 2 as well. In a world of a lower version every approved purchase is cleared in time or after the end of the range, so no hold would ever reach the end of a term. A version 4 world has two settings more (§2.6): the term of a hold, which is the rules leaf's run parameter, and the share of approved purchases that are never cleared (§4.4). Every clearing it writes still comes in time. Late ones are made by a mutation (§8.3).

**Version 5 adds one kind of record.** A `LIMIT_SET` sets the request limit of an account. The rules need no run parameter for it, so what the generator adds are settings of its own (§2.7): how many accounts get a limit, how high it is, and from which day on. It writes at most one for each account (§4.7), somewhere in a day of the range and so in the middle of a cycle. Up to the first of them the stream is that of version 4, byte for byte. That is what a year needs in which a program of version 4 processes the first part and one of version 5 the rest (`../rules/mid-year-rule-design.md` §10).

**Version 6 adds a time to every request and one kind of record.** Each request says how long its issuer takes to answer it (§4.8). Most answers are quick, some are slow, and on some days an issuer is silent for a stretch. The generator says how long and never that it was too late: whether an answer is late follows from the timer, which is a run parameter. Each approval by the network is followed by an `ADVICE`, some time after the issuer can be reached again. Nothing is lost, repeated or out of order in a stream of `generate`; those are edits, and `mutate` makes them (§8.3).

**Version 7 adds one kind of record and a number on a clearing.** Everything of version 6 stands beside them. What this leaf adds for them is in §15.

**Version 8 adds a rate to every opening.** Its record kinds are those of version 7. What this leaf adds for it is in §16.

**Version 9 adds one kind of record,** the refund, and a slot for each. What this leaf adds for it is in §17.

**Version 11 adds claims and verdicts.** All that this leaf has of them is in §19.

**Version 13 adds two run parameters and a mark on a request.** All that this leaf has of it is in §21.

**Version 14 adds two kinds of record,** the request for a payout and the take-back of a refund, and the slots of payouts. All that this leaf has of them is in §22.

**A version 1 stream is the same whether or not the program also knows a later one.** Its manifest matters as much as its records, because the run's tag is taken from the stream identity, a hash of the manifest's lines (§6.3). These points hold it:

- its manifest has no line that belongs to payments, neither a parameter nor a count (§6.1);
- no draw is made for a payment, and the payment draws of a version 2 world have concerns of their own (§3.1), so they shift no other draw;
- the reference model is asked for no statement (§4.5);
- the mutation kinds of version 1 keep their numbers, targets and draws, and those of version 2 come after them (§8.3); version 3 has the kinds of version 2 and no other, version 4 one more, after them, version 5 seven more, after that, version 6 eleven more, after those, version 7 fifteen more, after those (§15.5), version 8 four more, after those (§16.5), version 9 eleven more, after those (§17.5), version 10 eleven more, after those (§18.6), version 11 ten more, after those (§19.5), version 13 eleven more (§21.5), version 14 thirteen more (§22.5), version 15 ten more (§23.5), and version 16 five more (§24.5);
- the manifest of the default world (§6.1) and two digests of version 1 streams (§3.4) are pinned.

The same holds for a stream with `rules_version = 2` beside version 3: its manifest has no line of a fee, no draw is added or moved, and two of its digests are pinned. And it holds for one with `rules_version = 3` beside version 4: its manifest has no line of a term or of purchases never cleared, the draw for them has a concern of its own and is not made, and the digest of `fees` is pinned. It holds in the same way for one with `rules_version = 4` beside version 5: its manifest has no line of a limit, the draws for limits have a concern of their own and are not made, and the digests of `expiry` are pinned. And for one with `rules_version = 5` beside version 6: its manifest has no line of stand-in, its requests carry no answer time, the three concerns of §4.8 are not drawn from, and the digests of `limits` are pinned. For one with `rules_version = 6` beside version 7 the same is true of the lines and draws of §15 and of the digests of `standin`, and for one with `rules_version = 7` beside version 8 of the lines and draws of §16 and of the digests of `parts`, and for one with `rules_version = 8` beside version 9 of the lines and draws of §17 and of the digests of `interest`, and for one with `rules_version = 9` beside version 10 of the lines and draws of §18 and of the digests of `refunds`, and for one with `rules_version = 12` beside version 13 of those of §21 and of the digests of `credentialed`.

**Exit codes.** Every function fails with an exit code and a message: 64 for a request that is wrong in itself or cannot be met, 65 for a stream or manifest that is not what it must be, 66 for an input that does not exist, 70 for a disagreement inside the program, 74 for a file operation that failed. A refusal by the manifest reader also carries the code name `CARD-E-MANIFEST`, the engine leaf's name for it (`../engine/engine-design.md` §5.6), so every command that meets a damaged manifest names it alike.

### 1.1 Terms

Message, leg and window are used as in `rules-design.md` §1.1, and the record kinds `ACCOUNT_OPEN`, `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING` and `PAYMENT` and their fields as in §3 there.

| Term | Meaning |
|---|---|
| Request | An authorization request: one `AUTH_DECIDE` leg and one `AUTH_RECORD` leg |
| Version 1 stream, version 2 stream, version 3 stream, version 4 stream, version 5 stream, version 6 stream, version 7 stream, version 8 stream, version 9 stream, version 10 stream, version 11 stream, version 12 stream, version 16 stream, version 17 stream, version 20 stream, version 21 stream | A stream whose manifest has `rules_version` 1; 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21; 12, 13, 14, 15, 16, 17, 18, 20 or 21; 16, 17, 18, 20 or 21; 17, 18, 20 or 21; 20 or 21; 21. *Version 1 parameters* to *version 21 parameters* are those of such a stream |
| Payment | A message of one `PAYMENT` leg. Only a version 2 stream has payments |
| Payment number | The number of a payment among its account's payments of the whole run: 0, 1, 2, … in stream order |
| Limit | Short for a request limit, or for a message of one `LIMIT_SET` leg, which sets one. The *credit limit* is always called so. Only a version 5 stream has limits |
| Advice | A message of one `ADVICE` leg, which tells the issuer of an approval by the network. Only a version 6 stream has advices |
| Late, in time | Of a request: its `answer_ms` is above `standin_timer_ms`, or is not |
| Silence | A stretch of time in which an issuer answers no request |
| Range | The `D` days from `start_date` to `end_date`. `start` is 00:00 UTC of the first day (the rules' `START_NS`), `end` 00:00 UTC of the day after the last (`END_NS`) |
| Settlement period `P` | The spacing of TICK records, in seconds |
| Control record | A record whose `status_flag` is `0xFC` (TICK), `0xFF` (CHECKPOINT) or `0xFE` (END_OF_STREAM) |
| Data record | Every other record, whatever its `status_flag` |
| Position | The index of a record in its file, counted from 0 |
| Boundary | An instant `start + k·P` for `k = 0 … D·86400/P`. In a well-formed stream the window between two consecutive boundaries `B` and `B + P` holds the messages stamped in `[B, B + P)` |
| Opening window | The records before the first TICK |
| Attempt | A purchase the world makes, before it is numbered. Every attempt inside the range becomes a request |
| Request number `n` | The number of a request among its account's requests of the whole run: 0, 1, 2, … in stream order |
| Key day | The UTC day an attempt is generated for. For a burst it is the day the burst starts, for all its requests |
| Closing day | The UTC day an account's cycle ends with: a day whose day of the month is the account's cycle day |
| Timestamp day | The UTC day that contains a request's own timestamp. It differs from the key day only for burst requests that run past midnight |

## 2. Parameters

`WorldParams` holds everything the stream depends on. There is no other input: no environment variable, clock, host name, locale or thread count reaches the stream. One of the things it holds is the rules version, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21: the rules leaf's run parameter `R` and the manifest's line `rules_version`. It is set explicitly and follows from no other setting. Each named set below has its own, version 2 needs the payment settings of §2.4, which version 1 refuses, version 3 also the fee amounts of §2.5, which versions 1 and 2 refuse, version 4 also the settings of §2.6, which every lower version refuses, version 5 also those of §2.7, which every lower version refuses, version 6 also those of §2.8, which every lower version refuses, version 7 also those of §15.1, which every lower version refuses, version 8 also those of §16.1, which every lower version refuses, version 9 also those of §17.1, which every lower version refuses, and version 10 also those of §18.1, which every other version refuses. A stream's bytes also depend on the program, for which the generator's version stands (§3.4).

### 2.1 Scope and scale

| Name | Default (slice) | Accepted values | Meaning |
|---|---|---|---|
| `seed` | `0x4341524459454152` (ASCII `CARDYEAR`) | any `u64` | Root of every draw |
| `accounts` (`A`) | 1000 | `1 …`, bounded by the id plan (§5.2) | Number of accounts |
| `start_date` | `2028-01-01` | `2000-01-01 … 2099-12-31` | First UTC day |
| `end_date` | `2028-01-31` | `start_date … 2099-12-31`, giving at most 3,660 days | Last UTC day, inclusive |
| `settlement_period_s` (`P`) | 3600 | `60 … 86400`, dividing 86400 | Spacing of TICKs |
| `approvals_per_account` (`N`) | 256 | `1 … 65,535`, and at least the largest number of requests of any account (§4.4) | Approval slots per account |
| `issuers` (`I`) | 4 | `1 … 65,535` | Number of issuers; account `a` belongs to issuer `1 + (a mod I)` |
| `merchants` (`M`) | 500 | `1 … 1,048,576` | Number of merchants |

`accounts`, the dates, `approvals_per_account` and `issuers` are the rules leaf's run parameters `A`, `START_DAY`, `DAYS`, `N` and `I`.

Twenty named parameter sets exist:

- `slice`: the defaults of this section and §2.2, version 1.
- `year`: `rules_version = 2`, 366 days, 29 February among them. It is `slice` with `end_date = 2028-12-31`, `approvals_per_account = 2048`, the payment settings of §2.4 at their defaults but for `payer_classes`, and a population whose limits fit what it spends, so that most purchases are approved and some are still declined for funds in every month:
  - `limit_bands` (20, 300,000, 800,000), (40, 810,000, 2,000,000), (40, 2,010,000, 4,000,000);
  - `activity_classes` (60, 300), (30, 900), (10, 2,000);
  - `payer_classes` (`full`, 65), (`minimum`, 6), (`part`, 10), (`short`, 2), (`late`, 10), (`stop`, 3), (`over`, 4).
- `payments`: a small world with `rules_version = 2` for tests that run a stream many times (§2.4).
- `fees`: a small world with `rules_version = 3` of twelve cycles, with late fees of every kind (§2.5).
- `expiry`: a small version 4 world of ten weeks, with holds that expire (§2.6).
- `limits`: a small version 5 world of a whole year, with request limits from August on (§2.7).
- `standin`: a small version 6 world of eleven weeks, with silent issuers and advices (§2.8).
- `parts`: `expiry` as a version 7 world, with purchases cleared in parts and taken back (§15.1).
- `standin-parts`: `standin` as a version 7 world, with parts and reversals of purchases that the network approved (§15.1).
- `interest`: a small version 8 world of fourteen months, with a rate for each account (§16.1).
- `refunds`: a small version 9 world whose merchants send money back (§17.1).
- `presented`: `standin` as a version 10 world, with a presentation on every request and forged ones among them (§18.2).
- `disputes`: `interest` as a version 11 world, with claims, verdicts and payments that nobody credited (§19.1).
- `credentialed`: `presented` as a version 12 world, with tokens and virtual cards (§20.2).
- `stays`: `parts` as a version 13 world, with estimates that are extended, raised, and end (§21.1).
- `standin-days`: a small version 17 world of four months, with silences of up to five days and late answers (§25.1).
- `limited`: `credentialed` as a version 20 world, with thieves and with limits by entry method (§28.2).
- `resolved`: `credentialed` as a version 21 world, with its requests found by the card's number (§29.2).

A year that changes its version has no set of its own. It is one of these sets with an epoch beside it (§4.10).

- `credits`: a small version 14 world in which credit balances are paid out and refunds are taken back (§22.1).
- `returns`: a small world of version 15 of fourteen months, in which two payments of five come back (§23.1).
- `offers`: a small world of version 16 of ten months, in which most accounts have an offer (§24.1).

The values of `N` are the card year's own, chosen to hold the busiest account of each set.

A date is proleptic Gregorian and converts to days since 1970-01-01 by integer arithmetic. A day has 86,400 seconds; there are no time zones and no leap seconds.

### 2.2 Behaviour

A *weight table* has rows with a positive weight; `weighted` (§3.1) chooses a row in proportion to it. Every weight lies in `1 … 1,000,000`. Money is in cents.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `limit_bands` | (weight, low, high): (40, 50,000, 150,000), (40, 160,000, 800,000), (20, 810,000, 2,500,000) | 1 to 16 rows, `1 <= low <= high <= MAX_AMOUNT` | Credit limit bands |
| `limit_step` | 10,000 | `1 … MAX_AMOUNT` | Limits are the band's low end plus a multiple of this |
| `cycle_day_min`, `cycle_day_max` | 1, 28 | `1 <= min <= max <= 28` | Range of the cycle day |
| `activity_classes` | (weight, rate): (60, 300), (30, 1,200), (10, 4,000) | 1 to 16 rows, rate `0 … 1000·Q` | Ordinary purchases per 1,000 account-days |
| `candidates_per_day` (`Q`) | 24 | `1 … 1,440` | Purchase candidates per account and day |
| `hour_weights` | 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3 | exactly 24 weights | Weight of each UTC hour, 0 to 23 |
| `burst_permille` | 5 | `0 … 1000` | Account-days per 1,000 on which a burst starts |
| `burst_size_min`, `burst_size_max` | 2, 20 | `1 <= min <= max <= 1000` | Requests in a burst |
| `burst_gap_max_s` | 90 | `1 … 86400`, with `(burst_size_max − 1) · burst_gap_max_s <= 86400` | Largest spacing in a burst. The second bound keeps a burst within its key day and the next |
| `categories` | §4.2, (code, weight, low, high) | 1 to 64 rows, distinct codes in `1 … 9999`, `1 <= low <= high <= MAX_AMOUNT` | Merchant category table |
| `submission_step_s` | 900 | `1 … 86400`, dividing 86400 | Merchants submit clearing on a multiple of this second of the day |
| `clearing_lag_weights` | 55, 30, 10, 3, 2 | 1 to 31 weights | Entry `i`, from 1, is the weight of clearing `i` days after the purchase |
| `prompt_permille` | 20 | `0 … 1000` | Purchases per 1,000 cleared within minutes instead |
| `prompt_max_s` | 600 | `1 … 86400` | Longest prompt delay |

`MAX_AMOUNT` is the rules leaf's amount bound (`rules-design.md` §2.3). Credit limit and activity class are drawn independently, so some low-limit accounts spend fast and are declined for insufficient credit.

### 2.3 Refused parameters

A value outside the accepted ones is a usage error (exit 64) that names the parameter in whose row of §2.1, §2.2, §2.4, §2.5, §2.6, §2.7, §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §24.1, §25.1, §28.1 or §29.1 the broken bound stands. So is a `slot_count` above the rules leaf's limit (§5.2), whose message names `slot_count`, `accounts` and `approvals_per_account`. So is a rules version other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, whose message names `rules_version`. All are found from the parameters alone, before anything is read from disk. The rules version is checked first. Every parameter's own range follows, in the order of the parameter lines (§6.1). The rules that join two parameters come next, in the order of the rows that state them, and the limit on `slot_count` comes last. The first broken rule decides the refusal. An `approvals_per_account` that is too small for the busiest account is refused after the pre-pass (§4.4). Parameters are never adjusted silently, and §5.4 gives the order in which refusals are decided.

### 2.4 Cardholder payments

Version 2 parameters have all seven of these settings, version 1 parameters none. The settings never choose the version. `set_rules_version` (§11) does: for version 2 or higher it adds the defaults where the settings are missing, and for version 1 it removes the settings; the command line reaches it with `--rules-version`. No rule joins two of the settings. The defaults are the card year's own.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `payer_classes` | (behaviour, weight): (`full`, 35), (`minimum`, 20), (`part`, 15), (`short`, 5), (`late`, 12), (`stop`, 8), (`over`, 5) | 1 to 7 rows, distinct behaviours from the table below | How the accounts pay |
| `payment_lead_weights` | 30, 15, 10, 8, 6, 5, 4, 4, 3, 3, 2, 2, 2, then nine times 1 | 1 to 22 weights | Entry `i`, from 0, is the weight of paying `i` days before the due day |
| `payment_late_max_days` | 10 | `1 … 31` | Most days after the due day on which a late payer pays |
| `payment_stop_max` | 6 | `0 … 120` | Most statements an account pays before it stops |
| `payment_over_max` | 20,000 | `1 … MAX_AMOUNT` | Most cents an `over` payer pays beyond the balance |
| `payment_split_permille` | 100 | `0 … 1000` | Payments per 1,000 made as two at one instant |
| `payment_edge_permille` | 100 | `0 … 1000` | Payments per 1,000 moved to the last millisecond before a cut-off or the first one after it |

The bound of 22 weights keeps every payment behind its statement: the rules set the due day at least 21 days after the day of the cut.

An account keeps one behaviour for the whole range. Each statement with a balance above 0 is answered as follows, and a statement without one by no payment:

| Behaviour | Pays | On |
|---|---|---|
| `full` | the balance; in a version 8 world sometimes less (§16.2) | a day up to the due day |
| `minimum` | the minimum payment | a day up to the due day |
| `part` | 1 cent up to the balance, any amount equally likely | a day up to the due day |
| `short` | one cent less than the minimum payment; nothing when that is 0 | a day up to the due day |
| `late` | the balance | 1 to `payment_late_max_days` days after the due day |
| `stop` | the balance, for the account's first 0 to `payment_stop_max` statements; then nothing | a day up to the due day |
| `over` | the balance and 1 to `payment_over_max` cents more | a day up to the due day |

**The set `payments`** is `slice` with `rules_version = 2`, the settings of this section at their defaults, and these changes: `accounts = 32`, `end_date = 2028-03-06`, `settlement_period_s = 14400`, `approvals_per_account = 192`, `cycle_day_min = 5`, `cycle_day_max = 8`, `activity_classes` (1, 300), (1, 600), (1, 1,200), `burst_permille = 10`, all seven behaviours in the order above with weight 1, `payment_stop_max = 2`, `payment_over_max = 50000`, `payment_split_permille = 300` and `payment_edge_permille = 400`. Its 66 days contain 29 February. Every account closes two cycles or three, and the cycle days 5 to 8 take both branches of the rules' due-day formula. Its statements ask for a minimum of more than 2,500 cents, for balances above 250,000, and also for a whole balance below 2,500. What a run of it must reach besides is the coverage floor of `../proof/proof-design.md` §3; when the set misses it, its values change.

No named set holds a payment that is overtaken by the payment for a later statement: that takes a `payment_late_max_days` close to a month. A variant of `payments` with 128 accounts, late payers only and the bound 31 holds some, and a test numbers its payments (§4.6).

### 2.5 Late fee amounts

Version 3 parameters have both of these settings beside those of §2.4, and no other parameters have one. They are the rules leaf's run parameters `LATE_FEE_FIRST` and `LATE_FEE_REPEAT`.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `late_fee_first` | 3,000 | `0 … 65,535` | Late fee in cents when the account was charged none in the six cycles before |
| `late_fee_repeat` | 4,100 | `0 … 65,535` | Late fee in cents when it was |

The defaults are those of the rules leaf (`rules-design.md` §2.1). No rule joins the two: the repeat amount may be the smaller, and 0 is accepted. `set_rules_version` adds the defaults when it makes version 3 of parameters without the amounts, so a request for version 3 that starts from a set of version 1 or 2 and names no amount runs with the defaults. The set `fees` keeps its own. It removes the amounts when it makes version 1 or 2, and keeps them when it makes version 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21. The manifest always states both (§6.1); a text of version 3 that lacks one is refused and not completed.

**The set `fees`** is `slice` with `rules_version = 3`, the settings of §2.4 at their defaults, and these changes: `accounts = 48`, `start_date = 2028-06-01`, `end_date = 2029-05-31`, `settlement_period_s = 86400`, `approvals_per_account = 128`, `limit_bands` (1, 2,000,000, 4,000,000), `activity_classes` (1, 50), (1, 200), `burst_permille = 0`, `payer_classes` (`full`, 4), (`minimum`, 4), (`part`, 1), (`short`, 1), (`late`, 1), (`stop`, 2), (`over`, 1), `payment_stop_max = 2`, `payment_edge_permille = 250`, `late_fee_first = 2000` and `late_fee_repeat = 2900`.

- **Twelve cycles.** A fee and the first fee that no longer counts it lie seven cycles apart, and both have to stand on a statement. The range crosses a turn of the year, so accounts have fees in two calendar years.
- **Few records.** The purchases are sparse, there is one settlement step a day and there are no bursts, so the stream stays small although the range is long.
- **Amounts on both sides of 2,500.** The smallest usual minimum payment is 2,500 cents. With both amounts above it, as the defaults are, a fee over such a minimum is 2,500 whether it is a first or a repeat one, and a wrong choice between the two could not be seen. Here a first fee is charged in full over that minimum and a repeat fee is capped by it, so the two differ. A repeat fee is charged in full where the minimum is larger, and a first fee is capped where the whole balance is below 2,000.
- **Who is late, and when.** Accounts that pay short, late or not at all bring fees month after month. The gaps of six and seven cycles come from accounts that pay in time and miss the due day once in a while by the edge draw (§4.6).
- **No account overpays.** With the default seed no account draws `over`. The sets `payments` and `year` have such accounts.
- **No declines for funds.** The limits lie far above what the accounts spend. Declines are the business of the other sets.

What a table made from this stream must hold, by the rules of version 3, is the *fee floor*. The first column names a statement `c` of an account, and a fee of a statement is its `late_fee`. "The six before" are the statements before `c`, at most six and fewer when fewer exist, the first statements of an account included:

| Situation | What a statement `c` shows |
|---|---|
| First fee in full | a fee of 2,000, no fee on the six before, and a minimum above 2,000 on statement `c − 1` |
| First fee capped | a fee below 2,000 that equals the minimum of statement `c − 1`, and no fee on the six before |
| Repeat fee in full | a fee of 2,900, a fee on one of the six before, and a minimum above 2,900 on statement `c − 1` |
| Repeat fee capped | a fee from 2,001 to 2,899 that equals the minimum of statement `c − 1`, and a fee on one of the six before |
| Six cycles apart | a fee above 2,000, a fee on statement `c − 6`, and none on the five between |
| Seven cycles apart | a fee of 2,000, a fee on statement `c − 7`, none on the six between, and a minimum above 2,000 on statement `c − 1` |
| One cent short | a fee, and `payments` one cent below the minimum of statement `c − 1` |
| Minimum met exactly | no fee, and `payments` equal to the minimum, above 0, of statement `c − 1` |
| Paid too late | a fee, and `payments` of at least the minimum of statement `c − 1` |
| In two years | a fee on a statement that closes in 2028 and one on a statement of the same account that closes in 2029 |

When a change of the generator makes the set miss the floor, its values change, never the floor.

### 2.6 The term of a hold, and purchases never cleared

Version 4 parameters have both of these settings beside those of §2.4 and §2.5, and no other parameters have one (`NC-GYM-CARD-WORLD-374`). The first is the rules leaf's run parameter `HOLD_DAYS`; the second is the generator's own and no rule reads it.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `hold_days` | 7 | `1 … 3,660`, and at least the number of `clearing_lag_weights` | Days after which a hold without a clearing expires |
| `uncleared_permille` | 10 | `0 … 1000` | Approved purchases per 1,000 for which no clearing is ever submitted |

The default of `hold_days` is that of the rules leaf (`../rules/approval-life-design.md` §3). `set_rules_version` adds both defaults when it makes version 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 of parameters without the settings (`NC-GYM-CARD-WORLD-370`), changes nothing at version 4 (`NC-GYM-CARD-WORLD-371`), and removes the settings when it makes a lower version (`NC-GYM-CARD-WORLD-372`, `NC-GYM-CARD-WORLD-373`). Values outside the table are refused (`NC-GYM-CARD-WORLD-375`, `NC-GYM-CARD-WORLD-376`), and those on its bounds are not (`NC-GYM-CARD-WORLD-377`). The manifest always states both (§6.1); a text of version 4 that lacks one is refused and not completed.

**Why the lag may not exceed the term.** A clearing with a lag of `L` days is stamped on the `L`-th day after its request and is posted at the latest by the step at the end of that day. A hold is confirmed after the midnight that begins the request's day, so with a term of `H` days it expires at the earliest at the end of the `H`-th day after it. With `L <= H` the clearing is posted no later than by that same step, which posts before it expires (`../rules/approval-life-design.md` §5). A prompt clearing comes within 86,400 seconds, hence at the latest on the day after the request, and is in time for every term. So in a well-formed stream every clearing of an approval by the issuer finds its hold, and a stream from `generate` has no approval with a flag at versions 1 to 5 (`NC-GYM-CARD-WORLD-403`). In a version 6 stream the clearing of an approval by the network can come before the advice. It finds no hold then, and the approval is flagged `NO_APPROVAL` (§4.8). From version 7 on a part of it can as well (§15.2).

**The set `expiry`** is `slice` with `rules_version = 4`, the settings of §2.4 and §2.5 at their defaults, and these changes (`NC-GYM-CARD-WORLD-369`): `accounts = 24`, `end_date = 2028-03-10`, `settlement_period_s = 14400`, `approvals_per_account = 256`, `limit_bands` (1, 50,000, 150,000), `cycle_day_min = 5`, `cycle_day_max = 8`, `activity_classes` (1, 1,200), (1, 2,000), `clearing_lag_weights` 40, 30, 30, `payer_classes` (`full`, 2), (`minimum`, 1), (`short`, 1), (`late`, 1), (`stop`, 1), `payment_stop_max = 2`, `hold_days = 3` and `uncleared_permille = 200`.

- **A term that is not the default.** A program that ignores the parameter and uses 7 gives another table.
- **A lag as long as the term.** Three days of lag and a term of three days bring clearings into the last window before the expiry, and some of them are posted by the step that would have ended the hold.
- **Six steps a day.** Most holds are confirmed at a step that ends no day. Their term is then over hours before they expire, and a program that looks at every step is found out.
- **Low limits.** What an expiry releases decides whether later purchases are approved.
- **Three cycles.** Every account closes three, so a late fee and an expiry fall into one cycle.

What the oracle shows for this stream is the *expiry floor* (one line for each row of the table). "In time" is said of the step at which the hold would have expired:

| Situation | What there is |
|---|---|
| Term over within a day (`NC-GYM-CARD-WORLD-397`) | an approval that is `EXPIRED`, whose request was confirmed by a step that does not end a day |
| Term over exactly at a step (`NC-GYM-CARD-WORLD-398`) | an approval that is `EXPIRED`, with a `settled_s` exactly `3 × 86,400` above that of the step that confirmed it |
| Cleared at the last step in time (`NC-GYM-CARD-WORLD-399`) | an approval that is `CLEARED`, whose `settled_s` is the second of the step at which it would have expired |
| Credit released and used (`NC-GYM-CARD-WORLD-400`) | a request that is approved, and that the oracle declines for insufficient credit when it takes the same records with `R = 3` |
| Expiry at a close (`NC-GYM-CARD-WORLD-401`) | an approval that is `EXPIRED` with the `settled_s` of a step that closes a cycle of its account |
| Expiry beside a fee (`NC-GYM-CARD-WORLD-402`) | a statement with a `late_fee` other than 0 of an account that has an approval which expired after the close before it and not after its own |

As for `fees`, a change that makes the set miss the floor changes the set's values and never the floor.

### 2.7 Request limits

Version 5 parameters, those of versions 6 to 18, 20 and 21 among them, have these five settings beside those of §2.4 to §2.6, and no other parameters have one (`NC-GYM-CARD-WORLD-409`). None is a run parameter: the rules read a limit from its record alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `request_limit_permille` | 500 | `0 … 1000` | Accounts per 1,000 that are given a request limit |
| `request_limit_min`, `request_limit_max` | 10, 40 | `1 <= min <= max <= 65,535` | Range of the limit, in requests per cycle |
| `request_limit_first_day` | 14 | `0 … 3,660` | Days from `start_date` to the first day on which a limit can be set |
| `request_limit_spread_days` | 14 | `1 … 366` | Number of days, from that one on, over which the limits are spread |

`set_rules_version` adds the defaults when it makes version 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 of parameters without the settings (`NC-GYM-CARD-WORLD-406`), changes nothing at version 5 (`NC-GYM-CARD-WORLD-407`) and removes the settings when it makes a lower version (`NC-GYM-CARD-WORLD-408`). Values outside the table are refused (`NC-GYM-CARD-WORLD-410`, `NC-GYM-CARD-WORLD-411`), and those on its bounds are not (`NC-GYM-CARD-WORLD-412`). A first day beyond the range is accepted: no limit is then written. The manifest always states all five (§6.1); a text of version 5 that lacks one is refused and not completed.

**The set `limits`** is `slice` with `rules_version = 5`, the settings of §2.4 to §2.6 at their defaults, and these changes (`NC-GYM-CARD-WORLD-405`): `accounts = 24`, `end_date = 2028-12-31`, `settlement_period_s = 86400`, `limit_bands` (1, 300,000, 900,000), `activity_classes` (1, 200), (1, 600), `burst_size_max = 8`, `payer_classes` (`full`, 4), (`minimum`, 3), (`part`, 1), (`short`, 1), (`late`, 2), (`stop`, 1), `payment_stop_max = 4`, `payment_edge_permille = 250`, `uncleared_permille = 50`, `request_limit_permille = 700`, `request_limit_min = 4`, `request_limit_max = 12`, `request_limit_first_day = 213` and `request_limit_spread_days = 28`.

- **A year with its limits from 1 August on.** Day 213 after 1 January 2028 is 1 August. Every barrier of July then stands before the first limit, with half a year of holds, payments and late fees behind it, and four closes or more follow the last limit.
- **Few records.** There is one settlement step a day and the purchases are sparse, so the whole year has about 11,000 records and can be compared at every barrier.
- **Limits in the middle of a cycle.** The limits are spread over 28 days and the cycle days over the whole month, so most limited accounts have already made requests in the cycle in which the limit comes.
- **Limits that some months reach and others do not.** An account makes about 6 or 18 purchases a month, and its limit is 4 to 12.
- **Credit limits that are reached as well.** Both refusals occur in one cycle of one account.

What the oracle shows for this stream is the *limit floor*:

| Situation | What there is |
|---|---|
| History at a change in July (`NC-GYM-CARD-WORLD-456`) | a barrier in July 2028 before the first `LIMIT_SET`, with an approval that is `OPEN` and ends `CLEARED`, one that is `OPEN` and ends `EXPIRED`, and an account with `past_due` 1 and a late fee on its ledger whose cycle closes later |
| Refused for the limit alone (`NC-GYM-CARD-WORLD-457`) | a request with response 5 that the oracle approves when it takes the same records with `R = 4` |
| Free again after the close (`NC-GYM-CARD-WORLD-458`) | an account with a request that has response 5 and, after a later close of its cycle, one that has response 1 |
| The last one within the limit (`NC-GYM-CARD-WORLD-459`) | a request with response 1 that brings the count to the limit, and in the same cycle a later one with response 5 |
| Requests before the limit do not count (`NC-GYM-CARD-WORLD-460`) | in the cycle in which the limit is set, a request after it with response 1, although the account's requests of the cycle before it are at least as many as the limit |
| No limit for the others (`NC-GYM-CARD-WORLD-461`) | an account without a limit that has more requests with response 1 in one cycle than the smallest limit of another account |
| A request refused for funds counts (`NC-GYM-CARD-WORLD-462`) | in one cycle of a limited account, a request with response 2 and one with response 5 |

As for the other sets, a change that makes the set miss the floor changes the set's values and never the floor.

### 2.8 Stand-in

Version 6 parameters, those of versions 7 to 18, 20 and 21 among them, have these ten settings beside those of §2.4 to §2.7, and no other parameters have one (`NC-GYM-CARD-WORLD-469`). The first four are run parameters of the rules (`../rules/stand-in-design.md` §2). The other six say how issuers behave, and the rules know nothing of them.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `standin_timer_ms` | 2,000 | `0 … 4,294,967,294` | The rules' `STANDIN_TIMER_MS` |
| `standin_max_amount` | 20,000 | `0 … 99,999,999` | The rules' `STANDIN_MAX_AMOUNT`, in cents |
| `standin_day_sum` | 50,000 | `0 … 99,999,999` | The rules' `STANDIN_DAY_SUM`, in cents |
| `standin_day_count` | 5 | `0 … 255` | The rules' `STANDIN_DAY_COUNT` |
| `answer_usual_max_ms` | 1,000 | `1 … 4,294,967,294` | Greatest answer time of an ordinary request |
| `answer_slow_permille` | 10 | `0 … 1000` | Requests per 1,000 that are slow |
| `answer_slow_max_ms` | 10,000 | `1 … 4,294,967,294` | Greatest answer time of a slow request |
| `outage_permille` | 100 | `0 … 1000` | Days per 1,000 on which a silence of an issuer begins |
| `outage_max_s` | 14,400 | `1 … 86,400` | Greatest length of a silence, in seconds |
| `advice_delay_max_s` | 3,600 | `1 … 2,592,000` | Greatest time from the moment the issuer can be told to the advice, in seconds |

`set_rules_version` adds the defaults when it makes version 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 of parameters without the settings (`NC-GYM-CARD-WORLD-466`), changes nothing at version 6 (`NC-GYM-CARD-WORLD-467`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-468`). Values outside the table are refused (`NC-GYM-CARD-WORLD-470`), and those on its bounds are not (`NC-GYM-CARD-WORLD-471`). No rule joins two of the settings: with a slow answer shorter than the timer and no silence nothing is late, and that is accepted. The manifest always states all ten (§6.1).

**The set `standin`** is `limits` with `rules_version = 6`, the settings above at their defaults, and these changes (`NC-GYM-CARD-WORLD-465`): `accounts = 16`, `end_date = 2028-03-15`, `settlement_period_s = 43200`, `limit_bands` (1, 100,000, 300,000), `cycle_day_min = 5`, `cycle_day_max = 8`, `activity_classes` (1, 700), (1, 1,500), `burst_permille = 30`, `burst_size_min = 2`, `burst_size_max = 8`, `uncleared_permille = 150`, `request_limit_permille = 500`, `request_limit_min = 12`, `request_limit_max = 40`, `request_limit_first_day = 14`, `request_limit_spread_days = 28`, `standin_max_amount = 15000`, `standin_day_sum = 20000`, `standin_day_count = 2`, `answer_slow_permille = 30`, `outage_permille = 400`, `outage_max_s = 86400` and `advice_delay_max_s = 259200`.

- **Silences long enough to fill the limits.** An issuer is silent for up to a day, on two days of five, and an account may have two approvals a day by the network. So the limits refuse as well, each of them alone at least once.
- **Advices that come late.** An advice may take three days after the silence. Many clearings are there first.
- **Everything of versions 3 to 5 beside it.** Two or three cycles with payments and late fees, holds that expire, and request limits in half of the accounts.
- **Few records.** There are 4,349 records, and two settlement steps a day.

What the oracle shows for this stream is the *stand-in floor*:

| Situation | What there is |
|---|---|
| The network lends what is not there (`NC-GYM-CARD-WORLD-489`) | a request with response 6 for more than its account had left |
| The network does not know the limit (`NC-GYM-CARD-WORLD-490`) | a request with response 6 on an account whose request limit was used up |
| Each limit refuses alone (`NC-GYM-CARD-WORLD-491`) | for the amount, the sum and the number, a request with response 7 that only that limit refuses |
| The gap at a barrier (`NC-GYM-CARD-WORLD-492`) | a CHECKPOINT with an approval of the network that waits for its advice, and one whose hold stands |
| All ends (`NC-GYM-CARD-WORLD-493`) | approvals of the network that end waiting, cleared, cleared without an advice in time, and expired |
| An advice behind its clearing (`NC-GYM-CARD-WORLD-494`) | in a later window |
| The issuer is back on the same day (`NC-GYM-CARD-WORLD-495`) | a request with response 1 on an account whose counters are above 0 |
| On the bill (`NC-GYM-CARD-WORLD-496`) | an account with a late fee and a posted approval of the network |

The floor has no line on the counters at a barrier, because they are 0 at every one (`../rules/stand-in-design.md` §10). That is what the streams of the proof leaf with CHECKPOINTs inside a day are for.

As for the other sets, a change that makes the set miss the floor changes the set's values and never the floor.

## 3. Determinism

### 3.1 Keyed random streams

The generator is SplitMix64 as `nanocrick-datagen` implements it (`nc_datagen::SplitMix64`, `nc_datagen::splitmix64_once`; `conformance-design.md` §4.1). `splitmix64_once(x)` is the first `next()` of `SplitMix64::new(x)`; `splitmix64_once(0)` is `0xE220A8397B1DCDAF`. There is no single sequence of draws. Every decision has its own short stream, keyed by what is being decided:

```
key(concern, x1, …, xn):
    k = splitmix64_once(seed)
    for v in [concern, x1, …, xn]:  k = splitmix64_once(k XOR v)
    return SplitMix64::new(k)
```

Every key component is an unsigned integer extended to `u64`. Each step is a bijection of `k XOR v`, so within one concern two keys that differ in one component start from different states. Collisions between concerns are possible and harmless.

| Concern | Number | Key | Draws, in order |
|---|---|---|---|
| `LIMIT` | 1 | account | `weighted(limit_bands)`; `below((high − low) / limit_step + 1)` |
| `CYCLE` | 2 | account | `below(cycle_day_max − cycle_day_min + 1)` |
| `CLASS` | 3 | account | `weighted(activity_classes)` |
| `MERCHANT` | 4 | merchant | `weighted(categories)`; `below(86400 / submission_step_s)` |
| `PURCHASE` | 5 | account, key day, candidate | `below(1000·Q)`, compared with the class rate; `weighted(hour_weights)`; `below(3,600,000)` |
| `BASKET` | 6 | account, key day, candidate | `below(M)`; `below(w)`; `below(w)`, with `w` the width of the category's amount range (§4.3). A burst request makes the first draw too and discards it |
| `BURST` | 7 | account, key day | `chance(burst_permille)`; `below(burst_size_max − burst_size_min + 1)`; `weighted(hour_weights)`; `below(3,600,000)`; `below(M)`; then `below(burst_gap_max_s)` for each request after the first |
| `CLEARING` | 8 | account, key day, candidate | `chance(prompt_permille)`; then `below(prompt_max_s)` when prompt, else `weighted(clearing_lag_weights)` |
| `MUTATION` | 9 | mutation kind number, application number | §8.2; the root is `mutation_seed` in place of `seed` |
| `PAYER` | 10 | account | `weighted(payer_classes)`; `below(payment_stop_max + 1)`, made for every behaviour |
| `PAYMENT` | 11 | account, closing day | §4.6 |
| `UNCLEARED` | 12 | account, key day, candidate | `chance(uncleared_permille)` |
| `REQUEST_LIMIT` | 13 | account | `chance(request_limit_permille)`; `below(request_limit_max − request_limit_min + 1)`; `below(request_limit_spread_days)`; `below(86,400,000)` |
| `OUTAGE` | 14 | issuer, day | `chance(outage_permille)`; `below(86,400,000)`; `below(outage_max_s)` |
| `ANSWER` | 15 | account, key day, candidate | `chance(answer_slow_permille)`; `below(answer_slow_max_ms)` when slow, else `below(answer_usual_max_ms)` |
| `ADVICE_DELAY` | 16 | account, key day, candidate | `below(advice_delay_max_s)` |

The concerns 10 and 11 are drawn from in version 2 worlds only, 12 in version 4 worlds only (`NC-GYM-CARD-WORLD-378`), 13 in version 5 worlds only (`NC-GYM-CARD-WORLD-414`) and 14 to 16 in version 6 worlds only. The concerns 17 and 18, of version 7 worlds only, are in §15.2, 19 and 20, of version 8 worlds only, in §16.2, 21, of version 9 worlds only, in §17.2, and 22 to 24, of version 10 worlds only, in §18.3, 28 and 29, of version 12 worlds only, in §20.3, 30 to 32, of version 13 worlds and higher, in §21.2, 38, of version 17 worlds and higher, in §25.2, 40 and 41, of version 20 worlds and higher, in §28.3, and 42 and 43, of version 21 worlds only, in §29.3; their tables continue this one. A key day or closing day is a UTC day number since 1970-01-01, not an offset from `start_date`. A concern number is never reused. A feature that needs a new decision takes a new concern. A feature that needs one more draw for an existing decision appends it to that decision's list, except in `BURST`, whose list ends in a variable number of gaps: a new burst decision takes a new concern.

Three sampling rules cover every draw, and each consumes exactly one `next()`:

- `below(n) = next() mod n`; `below(1)` is 0 and still consumes a draw.
- `weighted(table)` is the smallest row index whose cumulative weight exceeds `below(sum of weights)`.
- `chance(p)`, an event of permille `p`, happens when `below(1000) < p`.

The modulo bias is irrelevant to a stream whose distributions are configuration values.

### 3.2 What stays put when something changes

Keyed streams give relations a harness can test. They are stated for attempts: an attempt's account, time, merchant and amount.

- **More accounts.** Raising `accounts` leaves every attempt of the existing accounts unchanged.
- **Longer range.** Moving `end_date` later leaves every attempt before the old end unchanged.
- **One account at a time.** An account's attempts depend on `seed`, its own index, the dates, `merchants` and the behaviour parameters, never on another account.
- **Settlement period, `N` and `I`.** Changing one of them changes no attempt.
- **Rules version, payments, fees, terms, limits, stand-in, parts, interest and refunds.** Changing the rules version, a payment setting, a fee amount or a setting of §2.6, §2.7, §2.8, §15.1, §16.1 or §17.1 changes no attempt. So worlds of different versions with the same other parameters see the same purchases, and only the approvals differ. Between `rules_version` 2 and 3, and between two pairs of fee amounts, an account also keeps its payment behaviour, and the payment for a statement keeps its time where both worlds make one, because the draws are the same; its amount follows the statement and so the fees on it. A version 4 world with `uncleared_permille = 0` has the ingress bytes of the world with `rules_version = 3` and the same other parameters: every hold is cleared in time, or its clearing and its expiry both lie beyond the range, so nothing expires (`NC-GYM-CARD-WORLD-380`). A world with `rules_version = 5` has the attempts of the world with `rules_version = 4` and the same other parameters (`NC-GYM-CARD-WORLD-419`), and its ingress has the same bytes up to the first `LIMIT_SET` (`NC-GYM-CARD-WORLD-420`), or to the end when no account is given a limit (`NC-GYM-CARD-WORLD-421`). A world with `rules_version = 6` has the attempts of the world with `rules_version = 5` and the same other parameters (`NC-GYM-CARD-WORLD-475`). Without a silence and with every answer in time, its ingress is that of version 5 but for the answer times and the CRC of the legs that carry them (`NC-GYM-CARD-WORLD-476`). How a world with `rules_version = 7` differs from that with `rules_version = 6` is in §15.2, one with 8 from that with 7 in §16.2, and one with 9 from that with 8 in §17.2.

An account's request numbers depend on that account alone, so they share these relations. Message numbers and slot ids do not: they change with the number of messages and with the id plan. Which attempts are approved, and so which are cleared, can change with `P`, because the rules bound the decisions per window and apply effects at settlement steps. Payments free credit, so they change it too.

An account's payments depend on its own attempts, approvals and statements and on nothing of another account. Raising `accounts` therefore leaves the payments of the existing accounts unchanged: their times, amounts and numbers.

### 3.3 Forbidden inputs

The `world` module reads no wall clock, uses no floating-point type, uses no hash map or hash set, and starts no thread. Events wait in a binary heap ordered by the total key of §5.1, whose keys are unique, so insertion order cannot show. Integers are written little-endian through the rules leaf's codecs.

### 3.4 Generator version

`GENERATOR_VERSION` is an integer in the source, raised whenever the same parameters produce another stream or other lines of the manifest before its last one. The last line, `identity`, follows from the others (§6.1) and does not count. It is 1. The approvals and statements of the reference model decide which clearings and payments exist (§4.5), so a change to either raises it as well, and so does a change to the bytes `mutate` makes of the same base and request.

Twenty streams are pinned by values committed with the version they belong to. A test makes each stream again, so a change of bytes without a change of version fails:

- the default world, whose whole manifest is in §6.1;
- the *reference stream*: the default world with `accounts = 24`, `end_date = 2028-01-08`, `settlement_period_s = 14400`, `approvals_per_account = 64`, `burst_permille = 100`, `cycle_day_min = 5` and `cycle_day_max = 7`. It has 1,358 records and the `ingress_sha256` `261be2910735187a25c606f6fa6af9a86f285d1e1de82ffbf363475b746cc147`;
- the reference stream with every mutation kind of rules version 1 applied once under mutation seed 1;
- the set `payments` (§2.4), by its `ingress_sha256` and its stream identity (§6.3), which also holds the text of a manifest with `rules_version = 2`;
- the set `payments` with every mutation kind of rules version 2 applied once under mutation seed 1;
- the set `fees` (§2.5), by its `ingress_sha256` and its stream identity, which also holds the text of a manifest with `rules_version = 3`;
- the set `expiry` (§2.6), by its `ingress_sha256` and its stream identity, which also holds the text of a version 4 manifest (`NC-GYM-CARD-WORLD-395`);
- the set `expiry` with every mutation kind of rules version 4 applied once under mutation seed 1 (`NC-GYM-CARD-WORLD-396`);
- the set `limits` (§2.7), by its `ingress_sha256` and its stream identity, which also holds the text of a version 5 manifest (`NC-GYM-CARD-WORLD-441`);
- the set `limits` with every mutation kind of rules version 5 applied once under mutation seed 1 (`NC-GYM-CARD-WORLD-442`);
- the set `standin` (§2.8), by its `ingress_sha256` and its stream identity, which also holds the text of a version 6 manifest (`NC-GYM-CARD-WORLD-473`);
- the set `standin` with every mutation kind of rules version 6 applied once under mutation seed 1 (`NC-GYM-CARD-WORLD-474`);
- the set `parts` (§15.1), by its `ingress_sha256` and its stream identity, which also holds the text of a version 7 manifest (`NC-GYM-CARD-WORLD-615`);
- the set `standin-parts` (§15.1), by its `ingress_sha256` and its stream identity (`NC-GYM-CARD-WORLD-682`);
- the set `parts` with every mutation kind of rules version 7 that has a target in it applied once under mutation seed 1 (§15.5, `NC-GYM-CARD-WORLD-616`);
- the set `interest` (§16.1), by its `ingress_sha256` and its stream identity, which also holds the text of a version 8 manifest (`NC-GYM-CARD-WORLD-707`);
- the set `interest` with every mutation kind of rules version 8 that has a target in it applied once under mutation seed 1 (§16.5, `NC-GYM-CARD-WORLD-708`);
- the set `refunds` (§17.1), by its `ingress_sha256` and its stream identity, which also holds the text of a version 9 manifest (`NC-GYM-CARD-WORLD-780`);
- the set `refunds` with every mutation kind of rules version 9 that has a target in it applied once under mutation seed 1 (§17.5, `NC-GYM-CARD-WORLD-781`);
- the set `presented` (§18.2), by its `ingress_sha256` and its stream identity, which also holds the text of a version 10 manifest (`NC-GYM-CARD-WORLD-873`);
- the set `presented` with each of the kinds 1 to 64 and 95 to 105 applied once under mutation seed 1 (§18.6, `NC-GYM-CARD-WORLD-874`).
- the set `stays` (§21.1), and the set with every mutation kind of rules version 13 that has a target in it applied once (§21.2, `NC-GYM-CARD-WORLD-1063`).
- the set `credits`, and the set with every mutation kind of rules version 14 applied once (§22.2).

The first three are version 1 streams. A program that changes one of them has changed version 1.

## 4. The World

### 4.1 Accounts

Account `a` (`0 … A−1`) has a credit limit, a cycle day and an activity class. All accounts are open before the range starts and stay open; in a world of version 18 or higher some can open during the range (§26.2).

- `limit = low + limit_step · below((high − low) / limit_step + 1)` for the drawn band.
- `cycle_day = cycle_day_min + below(cycle_day_max − cycle_day_min + 1)`.

State starts as zeroed slots, so the stream itself carries the accounts in: one opening message per account, with the credit limit and the cycle day, and in a version 8 world the rate (§16.2). An opening is one `ACCOUNT_OPEN` leg addressed to the account's AUTH slot. All openings are stamped `start − P`, which the rules accept because `P` is at most a day, and stand in account order before the first TICK. The TICK at `start` closes the opening window, so every account is open before the first purchase.

### 4.2 Merchants

Merchant `m` (`0 … M−1`) has a category and a clearing submission time, `submission_step_s · below(86400 / submission_step_s)` seconds after midnight UTC. Category codes are four-digit merchant category numbers; the table is the card year's own.

| Code | Kind of merchant | Weight | Low (cents) | High (cents) |
|---|---|---|---|---|
| 5411 | grocery | 30 | 500 | 20,000 |
| 5812 | restaurant | 22 | 800 | 12,000 |
| 5541 | service station | 12 | 1,500 | 9,000 |
| 5999 | other retail | 12 | 500 | 25,000 |
| 4111 | local transport | 10 | 200 | 1,000 |
| 4899 | subscription | 8 | 500 | 6,000 |
| 5732 | electronics | 4 | 2,000 | 150,000 |
| 4511 | air travel | 2 | 8,000 | 120,000 |

### 4.3 Purchases

For each account and key day there are two sources of attempts:

1. **Ordinary purchases.** Candidate `j` in `0 … Q−1` happens when its first `PURCHASE` draw is less than the class rate. Its time is 00:00 UTC of the key day, plus the drawn hour, plus the drawn milliseconds within it. Its merchant is the first `BASKET` draw.
2. **A burst.** When the first `BURST` draw says so, the account also makes `burst_size_min + below(…)` purchases in quick succession at the one merchant drawn there. The first is at the drawn hour and millisecond of the key day, each later one `1 + below(burst_gap_max_s)` seconds after the one before. They are candidates `Q, Q+1, …` of the key day. They take their amounts from their own `BASKET` streams, whose merchant draw is made and ignored, and may run past midnight.

The amount is `low + min(below(w), below(w))`, with `w = high − low + 1` for the merchant's category: two draws, the smaller kept, so small purchases are commoner than large ones.

Times have millisecond resolution; a record's `timestamp_ns` is the time in milliseconds times 1,000,000. An attempt at or after `end` does not exist.

Bursts are there to fill an account's decision log. Their default maximum is above the rules leaf's 16 decisions per account and window, so full and overflowing logs both occur in ordinary streams.

### 4.4 From attempt to legs

**The pre-pass.** The attempts are a function of the parameters alone, so `generate` first counts each account's attempts inside the range, before it creates or changes any file. When an account has more than `approvals_per_account`, the parameters are refused (exit 64), and the message names the largest count, which is the smallest value that suffices for all accounts. When that value is above 65,535, or would raise `slot_count` above its limit, the message says that no accepted value suffices.

Attempts are then taken in stream order (§5.1). For each one:

1. **Request.** The attempt becomes a request with the account's next request number `n` and the next message number. Its legs are `AUTH_DECIDE`, addressed to `auth(a)`, then `AUTH_RECORD`, addressed to `approval(a, n)`. They stand next to each other with one timestamp, one amount and one payload: `account_slot = auth(a)`, `approval_slot = approval(a, n)`, `merchant`, `mcc` = the merchant's category code, `issuer = 1 + (a mod I)`. No request is held back: the seventeenth request of an account in one window is written like any other, and the rules answer it `UNLOGGED`.
2. **Expectation.** The request is *expected approved* when the reference model (§4.5) puts its `AUTH_DECIDE` leg in egress.
3. **Clearing.** In a version 4 world the draw of `UNCLEARED` comes first. When it hits, no merchant ever submits the purchase: nothing is written, and the manifest's `approvals_never_cleared` rises by one, wherever in the range the request stands (`NC-GYM-CARD-WORLD-379`). From version 7 on §15.2 says what every other expected approval gets. At a lower version it gets one clearing: a `CLEARING` leg addressed to `approval(a, n)`, with the request's amount and its payload bytes `0..16`: the slots, the merchant, the category and the issuer. Zero follows them. In a version 6 world the request has its answer time in the next bytes, which a clearing may not carry (`NC-GYM-CARD-WORLD-536`); in every lower one the request is zero there as well (`NC-GYM-CARD-WORLD-059`). The clearing's time is
   - for a prompt clearing, the request's time plus `1 + below(prompt_max_s)` seconds;
   - otherwise 00:00 UTC of the request's timestamp day, plus the drawn lag in days, plus the merchant's submission time.

   A clearing that would fall at or after `end` is not written, and the manifest's `clearings_beyond_range` rises by one. Those approvals end the stream open. A purchase that is never submitted keeps its hold until the hold expires, or to the end of the stream when that comes first.

A request that is not expected approved gets no clearing.

Prompt clearings often arrive in the same window as their request, before settlement has confirmed the approval. Submission times fall on quarter hours, so many clearings are stamped exactly on a boundary, and clearings of one merchant and day share one timestamp. All three are deliberate.

### 4.5 The reference model in the loop

The generator asks a *reference model* two questions. For every record: does it go to egress, and is it dead-lettered? And in a version 2 world, for an account whose cycle has just closed: what does its last statement say? The model is a trait of this module with one method for each (§11). The first takes the 128 bytes of a record. The second takes an account, changes nothing in the model, and gives the closing day, the due day, the new balance and the minimum payment of the statement the account cut last, as of the last record pushed. It is asked once per account and cycle, so its cost should not grow with the number of slots. In a version 1 world it is never asked. The work is done by `generate_with`, which is given a model as a trait object. `generate` is a thin call of it with the independent oracle, package `nc-gym-card-oracle`, behind a small adapter.

The seam lets a test hand in a model that dead-letters a record of its own choice, which no correct pair of generator and oracle ever does. It also lets the generator be built and tested without the oracle.

The oracle implements the rules leaf and depends on no nanocrick crate; its interface belongs to the proof leaf (`../proof/proof-design.md` §9.1). The adapter hands the oracle the rules version and, with the other parameters, at version 3 the two fee amounts and at version 4 the term of a hold (`NC-GYM-CARD-WORLD-387`). Version 5 has no parameter more to hand over; from version 6 on the timer and the three limits of the network go with them (`NC-GYM-CARD-WORLD-477`), versions 7 and 8 add none, and version 9 the places for the refunds of an account (`NC-GYM-CARD-WORLD-837`). `RUN_TAG` is derived from the finished manifest and influences no outcome (`rules-design.md` §2.1), so `generate` builds the oracle with tag 1. An oracle that refuses parameters this leaf accepts is a disagreement inside the program (exit 70), found before the target directory is judged.

The generator pushes every record it writes, control records included, in stream order and as final bytes, and reads nothing from the model but the two answers.

- If the model dead-letters any record of a well-formed stream but a leg that the generator has made to be refused (§18.7), `generate_with`, and `generate` with it, fails with exit 70, names the record's position, removes its temporary file and every directory the call itself created, and leaves no manifest. An `ingress.bin` that stood there without a manifest stays as it was. The generator encodes with the engine side's codecs and the model decodes with its own, so this also catches a disagreement about the layout.
- The generator knows from the calendar which statements exist. When the model has no statement for an account whose cycle day has just closed, gives one with another closing day, gives a due day less than 22 or more than 31 days after the closing day, or asks for a minimum of 0 on a balance above 0, the two disagree about the rules, and the call fails with exit 70 in the same way.
- An error in the model can make the world less realistic. It cannot hide an engine error, because the comparison of engine and oracle runs over the finished file and takes nothing from the generator's model.
- The generator's cost includes the model's settlement step at every TICK.

### 4.6 Payments

A cardholder answers a statement when it is cut. After the generator has pushed the TICK at 00:00 UTC that ends a day, and before it pushes another record, it takes the accounts whose cycle day that day is, in account order, and asks the model for the statement of each. This includes the TICK at `end`.

The behaviour of the account (§2.4) and the statement decide whether there is a payment. When there is one, the draws of `PAYMENT`, keyed by the account and the closing day, are, in this order:

1. **Amount.** `part`: `1 + below(balance)`. `over`: the balance `+ 1 + below(payment_over_max)`. The others draw nothing here. Whatever the behaviour, an amount above `MAX_AMOUNT`, the largest a `PAYMENT` record may carry, becomes `MAX_AMOUNT`; a minimum or a balance above it is paid as that amount. The sum for `over` is formed in a width that holds it for every `i64` balance.
2. **Day.** `late`: the due day `+ 1 + below(payment_late_max_days)`. The others: the due day `− weighted(payment_lead_weights)`.
3. **Edge or hour.** `chance(payment_edge_permille)`. If so, `below(4)` replaces the day drawn before by one of four instants: 0, the last millisecond of the due day; 1, the first millisecond of the day after it; 2, the last millisecond of the account's next closing day; 3, the first millisecond of the day after that one. If not, `weighted(hour_weights)` and `below(3,600,000)` give the hour and the milliseconds within it.
4. **Split.** `chance(payment_split_permille)`. If so, and the amount `x` is at least 2, there are two payments at this instant, of `x / 2` cents and of the rest.

The instants 0 and 1 stand on the two sides of the due day's cut-off, 2 and 3 on the two sides of the next statement's. The first millisecond of a day is the timestamp of a TICK, and a payment stamped there follows that TICK and its CHECKPOINT (§5.1). The rules take the day of receipt from the window a payment stands in, and in a well-formed stream the timestamp names the same day.

Each payment is one `PAYMENT` leg addressed to `ledger(a)`, at version 15 to the place of its number (§23.2), with `account_slot = auth(a)` and the account's next payment number. Numbers are given in stream order, not in the order in which payments are decided, so a late payment that is overtaken by the next statement's payment has the higher number. A range of 3,660 days holds at most 121 closing days of one account and a statement brings at most two payments, so an account has at most 242 and the numbers stay far below the rules' bound of 65,534: `generate` never makes a payment that the rules reject for its number. A payment at or after `end` is not written, and the manifest's `payments_beyond_range` rises by one for each.

What the cardholder decides rests on the statement alone. No behaviour looks at a late fee, at the fee amounts or at the mark of a missed payment. A fee changes what is paid only because the balance and the minimum payment of the next statement contain it. Purchases and payments after the closing day change nothing about it, so an account that pays late can pay a balance twice over and end in credit.

### 4.7 Request limits

In a version 5 world the generator decides for each account, before the first record, whether it is given a limit, how high it is and when it comes. The draws are those of `REQUEST_LIMIT`, keyed by the account, and all four are made for every account (`NC-GYM-CARD-WORLD-414`):

1. whether the account is given a limit;
2. the limit, `request_limit_min +` the second draw;
3. the day, `start_date + request_limit_first_day +` the third draw;
4. the milliseconds since 00:00 UTC of that day. No hour weights apply: the issuer sets a limit at any hour.

A limit is one `LIMIT_SET` leg addressed to `auth(a)`, with the limit as its amount, `secondary_value` 0 and a payload of zeros (`NC-GYM-CARD-WORLD-415`, `NC-GYM-CARD-WORLD-416`). One at or after `end` is not written, and the manifest's `limits_beyond_range` rises by one (`NC-GYM-CARD-WORLD-417`). Nobody in the world reacts to a limit: the attempts of §4.3 are made all the same, and those beyond the limit are declined and then have no clearing.

### 4.8 Answers and advices

In a version 6 world every request says how long its issuer takes.

1. **Silences.** For each issuer and each day the generator draws whether a silence begins on that day, at which millisecond, and for how many whole seconds, `1 +` the draw (`NC-GYM-CARD-WORLD-478`). A silence can reach into the next day, and one that began on the day before the range counts too.
2. **A silent issuer.** A request that falls into a silence of its issuer has the answer time 4,294,967,295, which means never (`NC-GYM-CARD-WORLD-480`).
3. **An answering issuer.** Any other request has `1 +` a draw below `answer_usual_max_ms`, or below `answer_slow_max_ms` when it is one of the slow ones (`NC-GYM-CARD-WORLD-479`).

Both legs of the request carry the time (`NC-GYM-CARD-WORLD-481`). The draws are made after the request's time and amount and shift none of them.

**The advice.** The reference model answers the request by the timer and the limits, as it answers any. When it approves a late request, that was the network, and one advice is planned (`NC-GYM-CARD-WORLD-482`). It comes `1 + below(advice_delay_max_s)` seconds after the issuer can be told (`NC-GYM-CARD-WORLD-483`): that is the end of the silence, the later end where two silences cover the request (`NC-GYM-CARD-WORLD-484`), and the moment of the request where the issuer was merely slow. The advice repeats the fields of the request (`NC-GYM-CARD-WORLD-485`). One at or after `end` is not written, and the manifest's `advices_beyond_range` rises by one (`NC-GYM-CARD-WORLD-486`). An advice at the millisecond of another message stands after it (`NC-GYM-CARD-WORLD-487`), but before a reversal (§5.1).

**The clearing** of an approval by the network is drawn like any other (`NC-GYM-CARD-WORLD-488`): the merchant has an answer and does not know who gave it. So a clearing can come before the advice, and from version 7 on a part or a reversal can (§15.2).

Each issuer is silent for all of its accounts at once, as a system that is down would be. The number of issuers is `issuers`, 4 by default, and account `a` has issuer `1 + (a mod issuers)`.

### 4.10 A year that changes its version

`../rules/year-change-design.md` defines a year whose first part is applied with one rules version and whose second part with the next. The changes are those from 4 to 5 and from 5 to 6, and none leads to or from version 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21. The stream of its second run is generated from the parameters of the newer version and an epoch `E` (`NC-GYM-CARD-WORLD-559`). It begins, byte for byte, with the stream that the same parameters give at the older version, up to and including CHECKPOINT `E`, and goes on as the newer version draws it (`NC-GYM-CARD-WORLD-560`).

**No draw moves.** Every draw is made, and has the value, that it has without a change. What only the newer version knows is left out of the first part:

| Change | In the first part | Refused |
|---|---|---|
| from 4 to 5 | nothing is left out: the stream is that of version 5 | an `E` after which a limit could already have been set: `request_limit_first_day` below `E − 1` (`NC-GYM-CARD-WORLD-562`) |
| from 5 to 6 | every answer time is 0, silences or not, so no request is late and none has an advice (`NC-GYM-CARD-WORLD-561`) | — |

From the CHECKPOINT on, a silence that began before it counts, as one that began before the range does. The reference model knows both versions and `E`. So the approvals, and what follows from them, are those of the changed year, and the counts of the manifest are too (`NC-GYM-CARD-WORLD-563`). The stream keeps every property that `check` judges (`NC-GYM-CARD-WORLD-570`).

`E` counts midnights, since a well-formed stream has no other CHECKPOINT: CHECKPOINT `E` ends the day `E − 1` of the range, and `E` lies in `1 ..= D`. The last one of the file is no change, because nothing follows it, and parameters of another version than 5 and 6 are refused as well (`NC-GYM-CARD-WORLD-564`). `E` counts from 1 and the days of a parameter such as `request_limit_first_day` from 0, so the first day of the second part has the number `E − 1`: a first limit on that day is accepted and one a day earlier refused.

The settings of the generator may differ between the two parts of a year. Then the streams differ before `E`, and whoever makes the second directory finds it (`../engine/engine-design.md` §5.8). `card-year succeed` takes over every setting of the first manifest and lets only those of the newer version be given (`../proof/proof-design.md` §2.4).

**The three changed years of the suites**, whose floors are in `../proof/proof-design.md` §3:

| Year | From | `E` | Records up to `E` |
|---|---|---|---|
| `changed-limits` | `limits` at version 4 | 197, 15 July | 5,959 of 11,034 |
| `changed-standin` | `standin` at version 5 | 29, 29 January | 1,652 of 4,244 |
| `changed-noon` | the same, with a CHECKPOINT after each TICK in both parts | 62, 31 January at noon | 1,853 of 4,313 |

The first two are pinned by the `ingress_sha256` and the identity of both manifests (`NC-GYM-CARD-WORLD-569`). They are the values that the generator and the manifest writer of `gym/card-year/third-model/year-change/change_world.py` give. For `limits` as an ordinary year the same writer gives the text that the program writes. The stream of the second part of `changed-limits` is the stream of `limits` itself, since a change from 4 to 5 leaves nothing out:

| Year | Manifest | `ingress_sha256` | Identity |
|---|---|---|---|
| `changed-limits` | first | `2b98b46b1f0e5bf915db73a0624ed5fe589f3f2852c415f371620f865eedfecf` | `fdde427c484a6cc2b96e784b276b34fc945fe1bf72caa669c0336f34ac0b8b7d` |
| `changed-limits` | successor | `09e71b758550ade4e348a5b7874e45c25383f33392806e00420f5efea64d1556` | `e76f78da8e6ca112452330c7e35e28b645240991afb66d5e41dbe02350c3309f` |
| `changed-standin` | first | `8a0ab6f0008a3dccf19999459714db14c74e4a0b9aa07bf020b953fe16e18d0e` | `06cd47d164eb7d07d7c8fe614d0982f04ac9305a05ca975e9bd05a9d9247fc90` |
| `changed-standin` | successor | `3b84c27b67000be7a672f77a13a707b3669dc2041b080a200f3c43ade4ab3de1` | `4404e1a5c5da2964b7592d7207f662170f92a1da2c42576ff39df2a8434d0b82` |

## 5. The Stream

### 5.1 Total order

Records are ordered by virtual time. At equal times the order is fixed by rank, then by the numbers shown:

| Rank | Record | Order within the rank |
|---|---|---|
| 0 | TICK | one per boundary |
| 1 | CHECKPOINT | at most one per boundary |
| 2 | Account opening | account |
| 3 | Request | account, key day, candidate, from version 13 on then the place among the extending requests (§21.2) |
| 4 | Clearing | approval slot id, from version 7 on then part number (§15.2) |
| 5 | Payment | account, closing day, first or second of a split |
| 6 | Limit | account |
| 7 | Advice | approval slot id |
| 8 | Reversal (§15.2) | approval slot id |
| 9 | Refund (§17.2) | REFUND slot id |
| 10 | Issue or end of a number (§20.3) | account, class, the issue first |
| 13 | Late answer (§25.3) | approval slot id |
| 16 | Claim (§19.2) | DISPUTE slot id |
| 17 | Verdict (§19.2) | DISPUTE slot id |
| 11 | Request for a payout (§22.2) | PAYOUT slot id |
| 12 | Take-back of a refund (§22.2) | REFUND slot id |
| last | END_OF_STREAM | one |

The key of rank 3 uses the key day, so it is unique: two bursts of one account that overlap across midnight have different key days. In the key of rank 5 the closing day decides only when payments for two statements of one account meet in one millisecond. No choice of parameters brings that about at will, so a test compares the keys themselves. A message stamped exactly on a boundary follows that boundary's TICK and belongs to the window the boundary opens. A limit at the millisecond of a request stands after it (`NC-GYM-CARD-WORLD-418`), so it does not judge it. No record has one of the ranks 11, 12, 14 and 15. A later record kind takes a new rank before END_OF_STREAM.

Every message has a *message number*, `1, 2, 3, …` in stream order, carried in `sequence_id` by all its legs.

### 5.2 Slot plan

The rules leaf owns the id plan (`rules-design.md` §2.4), and the parameters alone determine it:

```
slot_count = 1 + A · (2 + C + N)
```

`C`, the statement slots per account, is the number of calendar months the range touches: 1 for the slice, 12 for the year. A cycle closes at the end of its cycle day, at the TICK of the following 00:00 UTC, so an account closes at most one cycle per calendar month and the last TICK, at `end`, closes the last day of the range. A version 9 world has `F` slots more for each account, one for each of its `refunds_per_account` places, behind the approvals: `slot_count = 1 + A · (2 + C + N + F)` (`NC-GYM-CARD-WORLD-798`), and a version 15 world `A · (payment_places + 25)` slots more behind all others (§23.3), and with `offers_per_account = 1` `A · (1 + C)` slots more behind these (§24.3). Parameters whose `slot_count` exceeds `2^32 − 1` are refused (§2.3).

### 5.3 Control records

Let `K = 86400 / P`, the TICKs per day.

- **TICK.** One at every boundary, stamped with it: `D·K + 1` in all. The TICK at `start + k·P` has `sequence_id = k + 1`. The first closes the opening window; the last, at `end`, closes the last window.
- **CHECKPOINT.** One directly after the TICK of every boundary at 00:00 UTC, with the same timestamp and `sequence_id` `1, 2, …, D + 1`. Epoch 1 commits the opened accounts, and epoch `d + 1` the state at the end of day `d`.
- **END_OF_STREAM.** The last record, stamped `end`, with `sequence_id` zero. The stream ends TICK, CHECKPOINT, END_OF_STREAM, so nothing follows the final savepoint.

Control records obey the ABI's zero rule (`abi-design.md` §4). Every record, control records included, has `CRC_PRESENT` set and a valid `record_crc32`, computed last.

### 5.4 Files and durability

A stream is two files in a run directory (`../engine/engine-design.md` §5.3): `ingress.bin`, the records with no header or trailer, and `ingress.manifest`. `generate` and `mutate` make them in the same way:

1. Create the directory if it is missing.
2. Write the records to `ingress.bin.tmp`, sync it, rename it to `ingress.bin`, sync the directory.
3. Write the manifest to `ingress.manifest.tmp`, sync it, rename it to `ingress.manifest`, sync the directory.

So a manifest on disk means its stream is complete and durable. The syncs cover the run directory and what it holds, not the entry of the run directory in its parent, nor any parent that step 1 creates. After a power loss a new run directory can therefore be absent although the call succeeded. The temporary names are fixed, and a leftover from a killed process is overwritten. When a step fails, the function removes the temporary file it was writing, and the manifest if that already has its name, and fails with exit 74. The directory then holds no manifest, and an `ingress.bin` in it belongs to nothing.

The module makes every file operation of these steps through one internal seam, so a test can record their order and let any one of them fail.

**Existing content.** Neither function overwrites a finished stream. What they do depends on what the target directory holds:

| `ingress.manifest` in the directory | `generate` and `mutate` |
|---|---|
| none, or no directory | write both files, replacing whatever a failed or killed call left |
| refused by the reader (§6.1) | refuse, exit 65 |
| not the requested one | refuse, exit 64, and name the directory by its path exactly as passed in |
| the requested one, but `ingress.bin` is missing or differs from it in length or SHA-256 | refuse, exit 65 |
| the requested one, and `ingress.bin` matches it | do nothing and succeed |

The *requested* manifest is, for `generate`, one of kind `well-formed` with the requested parameters, their rules version, which is 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (§2), and this program's generator version. For `mutate` it is one of kind `mutated` with the base's parameters, versions and `ingress_sha256`, and the requested mutation seed, kinds and counts. A successor manifest (§6.4) is never the requested one. The other lines are not compared: they follow from these. §7.2 says which of them `check` verifies.

**A directory that holds a run.** The commands `card-year generate` and `card-year mutate` do not write a stream beside the results of a run. When the directory given by `--dir` has no `ingress.manifest` that leads to a file, and holds an entry with one of the names that `card-year run --fresh` removes (`../proof/proof-design.md` §2.3), they refuse with exit 65 and the code name `CARD-E-STREAM-LOST`, and name the entry. The manifest of that run is gone, and with a second stream its savepoints and outputs would belong to nothing. The check belongs to step 3 of the order below and stands before the table above: `mutate` judges its base first, by step 2 of §8.1. A refusal changes no file but a lock file. An `ingress.manifest` leads to a file when it is a regular file or a link to one. A directory, and a link that dangles, loops, runs through a file or leads to a directory, count as no manifest. A result counts whatever the entry is, a dangling link included. `lock`, `command.lock`, `base/` and `kill-…/` do not count: a refused or unfinished command leaves the first three without a run, and a kill run holds a stream of its own. With a manifest in the directory the table decides alone: it never replaces a stream, and a repeated `generate` over a finished run succeeds and changes nothing. What `card-year run` does in a directory with results and no manifest is a rule of its own (`../proof/proof-design.md` §2.2).

**The target of a mutated fixture.** `card-year generate --fixture` of a mutated fixture makes the base in `base/` and then calls `mutate`. It judges the target directory before it writes `base/` or anything else: by the check for results, and by the table, where the requested manifest is one of kind `mutated` with the fixture's parameters, versions, mutation request and the `ingress_sha256` of the fixture's base. That hash comes from the stream in `base/`, itself judged by the table. When `base/` holds none, the base is generated once without being written, for its hash alone, and only after the lines that need no base have been found to agree. A directory without a manifest needs no such pass.

**Order of refusals.** The first check that fails decides exit code and message:

1. The request itself, from its values alone and with nothing read from disk: parameters, kinds, counts, label (64).
2. For `generate`, the oracle's acceptance of the parameters (70, §4.5). For `mutate` and `manifest_for_edited`, the base (§8.1, §8.4).
3. The target directory, by the table above.
4. What needs the whole world or the whole base: the pre-pass (§4.4) (64), or the structure of the base (65) and then the choice of targets (64) (§8.1, §8.2).

Neither function creates, changes or removes a file or a directory before every check has passed. A command that calls one may have made the directory and its lock file before; which refusals come before that is in `../proof/proof-design.md` §2.

**Inputs.** A base or input file that a function must read and that does not exist is exit 66; one that exists and cannot be read is 74. A manifest that stands in the target directory without its `ingress.bin` is not a missing input but a damaged stream, hence the 65 in the table.

`mutate` reads the base stream, and `manifest_for_edited` the edited one, once and whole into memory. The length and hash they compare or write, the records they edit and the records they count are all of those bytes, so a file replaced during the call cannot give a manifest that describes one stream and records that come from another.

Generated streams are never committed to the repository.

## 6. The Manifest

The manifest is ASCII text, one `name = value` per line. It holds no time of creation, path or host, so equal parameters give byte-identical manifests. Its last line is a checksum of all the others.

### 6.1 Grammar

The stream identity is a hash of the lines before the last one, so the text has one form only:

- Every line is the name, one space, `=`, one space, the value, and one LF. The last line ends in LF too. There are no blank lines, comments, tabs or trailing spaces.
- The lines of a version 1 manifest are exactly those of the example, in that order. A version 2 manifest has the further lines shown after it, a version 3 manifest two more, a version 4 manifest three more, a version 5 manifest seven more, a version 6 manifest thirteen more, a version 7 manifest eight more (§15.3), a version 8 manifest three more (§16.3), a version 9 manifest eleven more (§17.3), a version 10 manifest thirteen more (§18.4), a version 12 manifest eleven more (§20.4), a version 13 manifest eleven more (§21.3), a version 14 manifest eleven more (§22.3), a version 15 manifest seven more (§23.3), a version 16 manifest thirteen more (§24.3), a version 17 manifest thirteen more (§25.4), a version 20 manifest eleven more (§28.4), and a version 21 manifest two more (§29.4). A mutated or edited manifest has the lines of §6.2 between `ingress_sha256` and `identity`.
- A successor manifest has the ten lines of §6.4 directly before `identity`, behind those of its kind.
- The last line of every manifest, whatever its kind and rules version, is `identity`: the SHA-256 of all bytes before that line, the LF of the line before it included. It is the stream identity (§6.3).
- An integer is decimal, without sign, leading zeros or separators.
- `seed` and `mutation_seed` are exactly 16 lowercase hexadecimal digits without a prefix; a SHA-256 is exactly 64.
- A date is `YYYY-MM-DD`.
- A table is its rows joined by `,`, and a row its columns joined by `:`, without spaces. The columns are, in order: weight, low, high for `limit_bands` and `rate_bands`; weight, rate for `activity_classes`; code, weight, low, high for `categories`; behaviour, weight for `payer_classes`. `payment_lead_weights` is a list like `hour_weights`.

`format` is 1, and 2 in a successor manifest (§6.4). It changes when a text of a rules version that the program knows would have to be read differently. A reader first compares the line `identity` with the bytes before it, and refuses with exit 65 a text whose last line is not such a line or states another hash. No other line is looked at before that, so a manifest that was changed after it was written is refused as damaged, whatever the change. The message says to generate the stream again into another directory, because nothing can tell which byte is wrong and `generate` does not replace a manifest it cannot read.

The hash guards against accident, not against forgery: whoever changes a line and recomputes the last one has written another manifest. The reader therefore judges such a text as well, and refuses with exit 65:

- a text that does not come out byte for byte when the values parsed from it are written again;
- any `format` but 1 and 2, any of the ten lines of §6.4 under `format = 1`, the lack of one under `format = 2`, and any `kind` or `base_kind` that §6.2 does not name;
- a parameter of §2.1, §2.2, §2.4, §2.5, §2.6, §2.7, §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §25.1, §28.1 or §29.1 outside its accepted values, or a `slot_count` limit exceeded by the parameters (§2.3);
- a line of the version 2 additions when `rules_version` is none of 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is;
- a line of the version 3 additions when `rules_version` is none of 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is;
- a line of the version 4 additions when `rules_version` is none of 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is;
- a line of the version 5 additions when `rules_version` is none of 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is;
- a line of the version 6 additions when `rules_version` is none of 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is;
- a line of the version 7 additions (§15.3) when `rules_version` is none of 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is;
- a line of the version 8 additions (§16.3) when `rules_version` is none of 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is one of them;
- a line of the version 9 additions (§17.3) when `rules_version` is none of 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is one of them, and a `refunds_most_per_account` above `refunds_per_account`;
- a line of the version 10 additions (§18.4) when `rules_version` is none of 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is one of them, and a `requests_forged_claimed` above `requests_forged`;
- a line of the version 12 additions (§20.4) when `rules_version` is none of 12, 13, 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is one of them;
- a line of the version 14 additions (§22.3) when `rules_version` is none of 14, 15, 16, 17, 18, 20 and 21, and the lack of one when it is one of them;
- a line of the version 16 additions (§24.3) when `rules_version` is none of 16, 17, 18, 20 and 21, and the lack of one when it is one of them;
- a line of the version 17 additions (§25.4) when `rules_version` is neither 17, 18, 20 nor 21, and the lack of one when it is one of them;
- a line of the version 20 additions (§28.4) when `rules_version` is neither 20 nor 21, and the lack of one when it is one of them;
- a line of the version 21 additions (§29.4) when `rules_version` is not 21, and the lack of one when it is;
- `mutation` and `applied` lines that no request could have produced: an unknown kind, a kind that the manifest's rules version does not have (§8.3), a count of 0, kinds out of table order or repeated, or applications that do not match the counts; and an `edit` label outside the grammar of §8.4.

The text is canonical for the values that come from `parse`, `read`, `generate`, `mutate` and `manifest_for_edited`. The fields of a `Manifest` are public, so a value can also be built by hand, and a line break in its name of a mutation kind or in its label gives a text that a reader can take for another manifest. No command builds such a value.

No function that takes a parsed manifest ever meets a settlement period of zero. The reader does not judge versions, counts or the stream: a manifest with `rules_version = 5` and the lines of version 1 parses, whoever needs a version it can follow compares it, and `check` looks at the rest.

The lines from `seed` to `prompt_max_s`, at `rules_version = 2` on to `payment_edge_permille`, at 3 on to `late_fee_repeat`, at 4 on to `uncleared_permille`, at 5 on to `request_limit_spread_days` (`NC-GYM-CARD-WORLD-428`), at 6 on to `advice_delay_max_s` (`NC-GYM-CARD-WORLD-502`), at 7 on to `reversal_permille` (`NC-GYM-CARD-WORLD-635`), at 8 on to `full_cent_permille` (`NC-GYM-CARD-WORLD-725`), at 9 on to `refund_days_max` (`NC-GYM-CARD-WORLD-796`) and from 10 on to the last setting of the version, as its section says, are the *parameter lines*. The proof leaf hashes them to name a directory before its stream exists.

The manifest of the default world, for generator version 1 and rules version 1. `generate` reproduces it byte for byte:

```
format = 1
kind = well-formed
generator_version = 1
rules_version = 1
seed = 4341524459454152
accounts = 1000
start_date = 2028-01-01
end_date = 2028-01-31
settlement_period_s = 3600
approvals_per_account = 256
issuers = 4
merchants = 500
limit_bands = 40:50000:150000,40:160000:800000,20:810000:2500000
limit_step = 10000
cycle_day_min = 1
cycle_day_max = 28
activity_classes = 60:300,30:1200,10:4000
candidates_per_day = 24
hour_weights = 1,1,1,1,1,2,4,8,10,10,10,12,16,14,10,10,12,16,18,16,12,8,5,3
burst_permille = 5
burst_size_min = 2
burst_size_max = 20
burst_gap_max_s = 90
categories = 5411:30:500:20000,5812:22:800:12000,5541:12:1500:9000,5999:12:500:25000,4111:10:200:1000,4899:8:500:6000,5732:4:2000:150000,4511:2:8000:120000
submission_step_s = 900
clearing_lag_weights = 55,30,10,3,2
prompt_permille = 20
prompt_max_s = 600
statements_per_account = 1
slot_count = 259001
records_total = 81955
records_account_open = 1000
records_auth_decide = 30131
records_auth_record = 30131
records_clearing = 19915
records_tick = 745
records_checkpoint = 32
records_end_of_stream = 1
records_other = 0
requests = 30131
requests_expected_approved = 20734
requests_expected_declined = 9397
clearings = 19915
clearings_beyond_range = 819
ingress_bytes = 10490240
ingress_sha256 = d55d63687c64e00bbf8bf71dc135bbacb0e59ee2b9c81198e206e9844a4597b2
identity = a2da5c64d2e904dbdb296c92de9fc20db6baf87cac294cb31644be7e5d8a37fb
```

`statements_per_account` is `C`. The `records_…` lines count records, by kind; `records_other` is 0 except in edited streams (§8.4). `requests` and `clearings` count messages. A request is expected approved or expected declined, never both.

**Version 2 additions.** A version 2 manifest has `rules_version` 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 and ten further lines at three places. With the default settings of §2.4 the first seven, directly after `prompt_max_s`, are:

```
payer_classes = full:35,minimum:20,part:15,short:5,late:12,stop:8,over:5
payment_lead_weights = 30,15,10,8,6,5,4,4,3,3,2,2,2,1,1,1,1,1,1,1,1,1
payment_late_max_days = 10
payment_stop_max = 6
payment_over_max = 20000
payment_split_permille = 100
payment_edge_permille = 100
```

`records_payment`, the number of `PAYMENT` records, stands directly after `records_clearing`. `payments`, the number of payments written, and `payments_beyond_range` stand directly after `clearings_beyond_range`, in this order.

**Version 3 additions.** A version 3 manifest has `rules_version` 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the ten lines of version 2, and two more directly after `payment_edge_permille`. With the default amounts they are:

```
late_fee_first = 3000
late_fee_repeat = 4100
```

They are parameter lines like those before them, so they stand among the refusals of §2.3 in this order, and two streams that differ in an amount alone have different manifests, identities and run tags. There is no count of fees: the generator does not know them, and no line promises how many a run will charge.

**Version 4 additions.** A version 4 manifest has `rules_version` 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the twelve lines of versions 2 and 3, and three more. Two are parameter lines, directly after `late_fee_repeat` (`NC-GYM-CARD-WORLD-381`). The reader refuses all three at another version (`NC-GYM-CARD-WORLD-383`), and at version 4 their absence (`NC-GYM-CARD-WORLD-384`) and values that §2.6 does not accept (`NC-GYM-CARD-WORLD-385`). With the defaults the two are:

```
hold_days = 7
uncleared_permille = 10
```

The third, `approvals_never_cleared`, stands directly after `payments_beyond_range` (`NC-GYM-CARD-WORLD-382`). It counts the expected approvals for which the draw of §4.4 gave no clearing. No line counts expiries: they are an outcome of the rules.

**Version 5 additions.** A version 5 manifest has `rules_version` 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the fifteen lines of versions 2 to 4, and seven more. Five are parameter lines, directly after `uncleared_permille` (`NC-GYM-CARD-WORLD-423`). With the defaults they are:

```
request_limit_permille = 500
request_limit_min = 10
request_limit_max = 40
request_limit_first_day = 14
request_limit_spread_days = 14
```

`records_limit_set`, the number of `LIMIT_SET` records, stands directly after `records_payment`, and `limits_beyond_range` directly after `approvals_never_cleared` (`NC-GYM-CARD-WORLD-424`). The reader refuses all seven at another version (`NC-GYM-CARD-WORLD-425`), and at version 5 their absence (`NC-GYM-CARD-WORLD-426`) and values that §2.7 does not accept (`NC-GYM-CARD-WORLD-427`), each with a message of its own and not with that for a damaged text (`NC-GYM-CARD-WORLD-431`). So a manifest that names version 5 and has the lines of a lower one only is refused by every command that reads it (`NC-GYM-CARD-WORLD-430`). A limit is one record, so its record count is the count of limits as well. No line counts the requests declined for a limit: `requests_expected_declined` holds them together with the others.

**Version 6 additions.** A version 6 manifest has `rules_version` 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the twenty-two lines of versions 2 to 5, and thirteen more. Ten are parameter lines, directly after `request_limit_spread_days` (`NC-GYM-CARD-WORLD-497`). With the defaults they are:

```
standin_timer_ms = 2000
standin_max_amount = 20000
standin_day_sum = 50000
standin_day_count = 5
answer_usual_max_ms = 1000
answer_slow_permille = 10
answer_slow_max_ms = 10000
outage_permille = 100
outage_max_s = 14400
advice_delay_max_s = 3600
```

`records_advice`, the number of `ADVICE` records, stands directly after `records_limit_set`; `advices` and `advices_beyond_range` stand directly after `limits_beyond_range` (`NC-GYM-CARD-WORLD-498`). The reader refuses all thirteen at another version (`NC-GYM-CARD-WORLD-499`), and at version 6 their absence (`NC-GYM-CARD-WORLD-500`) and values that §2.8 does not accept (`NC-GYM-CARD-WORLD-501`), each with a message of its own (`NC-GYM-CARD-WORLD-504`). A manifest that names version 6 and has the lines of a lower one only is refused by every command that reads it (`NC-GYM-CARD-WORLD-506`). `advices` counts messages, as `clearings` does, and equals `records_advice` in every manifest of `generate`: the first keeps the base's value in a mutated stream and the second follows the edits. `advices + advices_beyond_range` is the number of approvals by the network (`NC-GYM-CARD-WORLD-505`). No line says how many requests were late.

**Version 10 additions.** Thirteen lines more, in §18.4.

**Version 12 additions.** Eleven lines more, in §20.4.

**Version 13 additions.** Eleven lines more, in §21.3.

**Version 17 additions.** Thirteen lines more, in §25.4.

**Version 20 additions.** Eleven lines more, in §28.4.

**Version 21 additions.** Two lines more, in §29.4.

**Version 21 additions.** Two lines more, in §29.4.

### 6.2 Derived streams

`kind` is `well-formed`, `mutated` or `edited`. The parameters, versions and slot plan of a derived stream are those of its base. Its further lines, between `ingress_sha256` and `identity`, are:

| Kind | Lines, in order |
|---|---|
| `mutated` | `base_ingress_sha256`; `mutation_seed`; one `mutation = KIND:COUNT` per requested kind, in the order of the table in §8.3; one `applied = KIND:I:POSITION` per application, in the same order and then by application number `I` |
| `edited` | `base_ingress_sha256`; `base_kind`, which is `well-formed` or `mutated`; `edit = LABEL` |

`base_ingress_sha256` is the `ingress_sha256` of the base manifest handed in. The edited manifest of a mutated base carries none of that base's own further lines.

`POSITION` is the position in the base stream of the target's first leg, or of the target itself when the kind targets a single record.

`ingress_bytes` and `ingress_sha256` always describe the derived file. The `records_…` counts of a mutated stream do too: a record is counted under the kind it had in the base, and an inserted record under the kind of the record it copies or the leg it is; damage to a record does not change its kind for this purpose. So a corrupted CHECKPOINT still counts as one. The `records_…` counts of an edited stream are chosen by the caller (§8.4). In every derived stream the counts from `requests` to the line before `ingress_bytes` stay those of the base: they describe the world, not the damage.

### 6.3 Stream identity

The **stream identity** is the SHA-256 of the manifest file without its last line, and the last line states it. Every manifest that the reader accepts therefore names its own identity, and `Manifest::identity` computes the same value. It covers the parameters and, through `ingress_sha256`, every byte of the ingress. How a run and its savepoint are bound to it is the engine leaf's (`../engine/engine-design.md` §5.2).

The counts from `requests` to the line before `ingress_bytes` describe the world as the generator expected it, and help a reader judge what a stream exercises. As the expected result of a run they have exactly one use: `card-year run` passes the `requests_expected_approved` of a `well-formed` manifest to the engine leaf's check at the end of a run (`../engine/engine-design.md` §5.5) as the expected number of egress records. The number is the reference model's prediction from the time of generation, and the stream identity binds it. For `mutated` and `edited` streams these counts promise nothing about a run.

### 6.4 The successor manifest

A year that changes its version (`../rules/year-change-design.md`) has a manifest for each part. That of the first is an ordinary one. That of the second is a *successor manifest*: the manifest of the whole stream at the newer version, in every line of §6.1 and §6.2, but for two things. Its first line is `format = 2` (`NC-GYM-CARD-WORLD-554`), and it has ten lines more, directly before `identity` (`NC-GYM-CARD-WORLD-555`). For `changed-standin` they are:

```
predecessor_rules_version = 5
predecessor_identity = 06cd47d164eb7d07d7c8fe614d0982f04ac9305a05ca975e9bd05a9d9247fc90
change_epoch = 29
change_records = 1652
change_sha256 = 492724bdc7917722b9a1ce3ca3f6e15c2a9a16e72bb67147c40b5b6da8640d6e
change_state_root = 33d1d8f680e04db7ba88ef8db451fc0af4d810719736e8b84be1e510553107ab
change_egress_records = 494
change_egress_sha256 = 05b07dabf216ea84fb896767c012782b5cde783ae4171ca1e77af08bb8022d23
change_dlq_records = 0
change_dlq_sha256 = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
```

| Line | Is |
|---|---|
| `predecessor_rules_version` | the `rules_version` of the first manifest |
| `predecessor_identity` | its stream identity |
| `change_epoch` | `E`, the `sequence_id` of the CHECKPOINT at which the first part ends |
| `change_records` | the number of records up to and including that CHECKPOINT, which is the position at which the second part begins |
| `change_sha256` | the SHA-256 of these records |
| `change_state_root` | the state root of the savepoint of `E`, as the engine's savepoint header holds it |
| `change_egress_records`, `change_egress_sha256` | how many records of egress the first part had committed at `E`, and their SHA-256 |
| `change_dlq_records`, `change_dlq_sha256` | the same of the dead letters |

The grammar is that of §6.1: the four numbers are decimal integers, `change_epoch` and `change_records` from 1, and the five hashes and the identity 64 hexadecimal digits. The hash of no bytes at all, for a year without a dead letter, is the SHA-256 of the empty text.

**What the reader judges.** The form alone: the ten lines are all there, in this order and at this place, under `format = 2`, and none is there under `format = 1`; else it refuses with exit 65 and a message of its own (`NC-GYM-CARD-WORLD-556`, `NC-GYM-CARD-WORLD-557`, `NC-GYM-CARD-WORLD-558`). Whether the two versions may follow each other, and whether the lines are true of a directory, is the engine leaf's (`../engine/engine-design.md` §5.8). The identity covers all ten, so the run tag of the second part depends on where and from what the year changed.

**An ordinary manifest does not change.** It says nothing of a predecessor or a successor, and its text, its identity and every tag and digest derived from it are what they are without this section. A program that knows only `format = 1` refuses a successor manifest at its first line.

**Kinds.** A successor manifest is `well-formed` when both streams come from the generator, and `edited` when the second is an edited stream (§8.4), as the streams of the worked examples are. `mutate` takes no stream with a successor manifest as its base (65, `NC-GYM-CARD-WORLD-568`): the edit would have to spare the first part, and the first run would have to be told. `manifest_for_edited` takes and gives ordinary manifests (65 for any other base, `NC-GYM-CARD-WORLD-565`), and `successor` puts the ten lines on any of them. As a target a directory with a successor manifest never holds the requested stream, also when every parameter agrees: `generate` and `mutate` refuse it with 64 and change nothing (`NC-GYM-CARD-WORLD-571`).

## 7. Well-Formed Streams

Every stream from `generate` has these properties. `check` verifies them from the file and the manifest alone: it calls neither the generator nor a reference model, and its source file names neither. It accepts any file and any manifest that parses, whatever its `kind`, and reports every broken property. §7.1 says how it reads a file that is not well formed.

| Id | Property |
|---|---|
| W1 | The file's length is `ingress_bytes = 128 · records_total`, its SHA-256 is `ingress_sha256`, and the number of records of each kind is the manifest's |
| W2 | Every record has `CRC_PRESENT` set and a valid CRC |
| W3 | Every data record has status `0x01`, layout `0xA0`, a record kind that the manifest's rules version defines, `secondary_value` zero, and zero in every payload byte the rules list as zero for its kind. Every control record has the zero fields of `rules-design.md` §3.1. In every record the DLQ fields, the reserved flags and the scratch bytes are zero |
| W4 | Timestamps never decrease from one record to the next |
| W5 | There is exactly one TICK per boundary, in order; the one of boundary `start + k·P` is stamped with it and has `sequence_id = k + 1`. Every data record before the TICK of boundary `B` is stamped before `B`; every one after it is stamped at or after `B` |
| W6 | Every TICK at 00:00 UTC is directly followed by a CHECKPOINT with the same timestamp. There is no other CHECKPOINT, and the `sequence_id`s of the CHECKPOINTs run `1, 2, 3, …` without a gap. Their number is not compared with the manifest's days |
| W7 | The file ends TICK, CHECKPOINT, END_OF_STREAM. The END_OF_STREAM is stamped `end`, has `sequence_id` zero, and is the only one |
| W8 | In a stream of `rules_version` 1 to 17, before the first TICK there is exactly one `ACCOUNT_OPEN` per account, in account order, stamped `start − P`, and nothing else. None follows |
| W9 | A message is a maximal run of consecutive data records with one `sequence_id`. Each message holds exactly the legs of one kind of message, each once, in the rules leaf's order. Its legs agree in timestamp, amount and payload |
| W10 | Message numbers run `1, 2, 3, …` in stream order. Each account's requests have the request numbers `0, 1, 2, …` in stream order |
| W11 | Every leg's `domain_id` is the slot `rules-design.md` §3.2 names for its kind. `account_slot` is `auth(a)` of the account `a` that `approval_slot` names, and `issuer` is that account's issuer. For a `PAYMENT`, `account_slot` is `auth(a)` of the account `a` whose LEDGER slot is `domain_id`. A `LIMIT_SET` names its account by `domain_id` alone, which is an AUTH slot. An `ADVICE` is addressed and judged as a `CLEARING` is |
| W12 | The `primary_value` of every data record lies in `1 … MAX_AMOUNT` |
| W13 | Every opening's credit limit is one the `limit_bands` and `limit_step` can give, and its cycle day lies in the parameters' range. Every `merchant` is below `merchants`, and its `mcc` is in the category table and the same throughout the file |
| W14 | In a stream of any `rules_version` but 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 every clearing names a request that stands earlier, with a smaller timestamp and with the clearing's amount and payload, at version 6 payload bytes `0..16`, and is the only clearing of that request. At versions 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 W23 (§15.4) stands in its place |
| W15 | Records at equal timestamps follow the ranks of §5.1. Within a rank, openings follow account order, requests account and then request number, clearings approval slot id, payments account and then payment number, limits account, advices approval slot id |
| W16 | `statements_per_account` and `slot_count` are those the parameters give, `requests` is the number of `AUTH_DECIDE` legs in the file and the sum of the two expectations, and `clearings` is the number of `CLEARING` legs in the file. In a version 2 stream `payments` is the number of `PAYMENT` legs in the file, and in a version 6 stream `advices` that of the `ADVICE` legs |
| W17 | Each account's `PAYMENT` legs have the payment numbers `0, 1, 2, …` in stream order |
| W18 | Each `PAYMENT` leg stands after its account's opening and after the TICK that ends the account's first closing day in the range. An account without such a day has no payments |
| W19 | In a version 4 stream each clearing stands before the TICK that ends the term of the request it names: the TICK of the first boundary at 00:00 UTC that lies at least `hold_days` days after the boundary that ends the request's window |
| W20 | In a version 5 stream each account has at most one `LIMIT_SET`. It stands after the account's opening, and its amount lies in `request_limit_min … request_limit_max` |
| W21 | In a version 6 stream each `ADVICE` names a late request that stands before it, with that request's amount, and is the only one for it |
| W22 | Under a successor manifest record `change_records` is the CHECKPOINT with the `sequence_id` `change_epoch`, the records up to it have the SHA-256 `change_sha256`, another CHECKPOINT follows, and none of them is one that only the newer version knows: no `LIMIT_SET` where the year changes from version 4 to 5, and where it changes from 5 to 6 no `ADVICE` and no answer time other than 0 |
| W28 | In a version 10 stream the presentations are those of §18.5 |
| W31 | In a version 12 stream the numbers are those of §20.5 |
| W32 | In a stream of version 13 or higher the extending requests are those of §21.4 |
| W37 | In a stream of version 17 or higher the late answers are those of §25.5 |
| W40 | In a version 21 stream each number is given to one account, and no request names one (§29.5) |

The properties W23 and W24, of streams of version 7 and higher only, are in §15.4, W25, of streams of version 8 and higher only, in §16.4, W26 and W27, of streams of version 9 and higher only, in §17.4, W28, of streams of version 10 and higher only, in §18.5, W29 and W30, of streams of version 11 and higher only, in §19.4, W31, of streams of version 12 and higher only, in §20.5, W32, of streams of version 13 and higher only, in §21.4, W33 and W34, of streams of version 14 and higher only, in §22.4, W35, of streams of version 15 and higher only, in §23.4, W36, of streams of version 16 and higher only, in §24.4, W37, of streams of version 17 and higher only, in §25.5, and W40, of version 21 streams only, in §29.5. W14 compares the whole payload up to version 5 (`NC-GYM-CARD-WORLD-127`), where both legs are zero after the issuer. At version 6 it compares the part that a clearing repeats (`NC-GYM-CARD-WORLD-537`), because the answer time of the request follows it. W14 does not say that the cleared request was approved, and no property says that a payment fits its statement. These are statements about the rules, which only the oracle can check. W18 needs no more than the calendar, and neither does W19: it looks at the term of the request's hold as if the request had been approved (`NC-GYM-CARD-WORLD-388`). A version 1 stream has no payments, so W17 and W18 hold for it, and a record with `category_code` 5 in it is one of no known kind. W19 holds for every stream of a lower version than 4.

### 7.1 Reading a broken stream

`check` gives a stream one reading, however damaged it is. It judges complete records only; the bytes of an incomplete last record are W1's business.

- **W22.** "Up to it" means by position: the first `change_records` records of the file, whatever they hold. When the file has fewer, W22 is broken and nothing more is judged for it (`NC-GYM-CARD-WORLD-566`). Under an ordinary manifest it is not judged (`NC-GYM-CARD-WORLD-567`). `check` does not see the first run, so it says nothing about the other seven lines.
- **Kinds.** A record is counted as a TICK, CHECKPOINT or END_OF_STREAM by its `status_flag`, otherwise as one of the data kinds by its `category_code`, otherwise as `records_other`. The data kinds are 1 to 4, and in a stream whose manifest has `rules_version` 2, 3 or 4 also 5, with `rules_version` 5 also 5 and 6, with `rules_version` 6 also 5, 6 and 7, with `rules_version` 7 or 8 also 5 to 8, with `rules_version` 9 or 10 also 5 to 8 and 11, with `rules_version` 11 also 5 to 11, with `rules_version` 12 or 13 also 5 to 12, with `rules_version` 14 also 5 to 12, 14 and 15, with `rules_version` 15 also 5 to 12, 14, 15 and 20, with `rules_version` 16 also 5 to 12, 14, 15, 16 and 20, with `rules_version` 17, 18, 20 or 21 also 5 to 12, 14 to 18 and 20 (`NC-GYM-CARD-WORLD-507`, `NC-GYM-CARD-WORLD-508`, `NC-GYM-CARD-WORLD-509`, `NC-GYM-CARD-WORLD-510`, `NC-GYM-CARD-WORLD-511`; for versions 7 and 8 §15.4, for versions 9 and 10 §17.4 and §18.5, for version 11 §19.4, for versions 12 and 13 §20.5 and §21.4, for version 14 §22.4, for version 15 §23.4, for version 16 §24.4, for version 17 §25.5; for version 5 `NC-GYM-CARD-WORLD-432`, `NC-GYM-CARD-WORLD-433`, `NC-GYM-CARD-WORLD-434`, `NC-GYM-CARD-WORLD-435`, `NC-GYM-CARD-WORLD-436`). A stream of a rules version other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 is judged by the kinds and the slot plan of version 1. No CRC is consulted. A data record of no known kind breaks W3 and W9; W11, W13 to W15, W17 to W21, W23 to W32 and W37 pass over it.
- **W1 on a mutated stream.** The manifest counts a damaged record under the kind it had in the base (§6.2), `check` by what it looks like now. A mutation that changes a kind therefore breaks W1 as well.
- **W5.** The TICK of boundary `start + k·P` is the `k`-th TICK of the file, whatever its timestamp says.
- **W8, W38.** In a file without a TICK, all records are the records before the first TICK.
- **W10.** A request is a message, in the sense of W9, whose first leg is an `AUTH_DECIDE` or `AUTH_RECORD`. Its account is the one its first leg's `account_slot` names, and its `approval_slot` must be `approval(a, m)`, with `m` the number of that account's requests before it. An `m` at or beyond `N` has no approval slot and breaks W10, whatever `approval_slot` holds. A request whose `account_slot` is no AUTH slot is left to W11.
- **W14.** The request a clearing names is the nearest earlier request, in the sense of W10, whose first leg has the clearing's `approval_slot`. A request whose own message holds the `CLEARING` leg counts as earlier; that message breaks W9 in any case.
- **W15.** Each record is compared with the one directly before it when their timestamps are equal. A data record of no known kind is passed over as if it were absent, so its neighbours are compared with each other. Records with equal keys are in order. The two legs of a request therefore share a place; which comes first is W9's business. An `ACCOUNT_OPEN` is ordered by its `domain_id` as a number, whatever slot that names. A payment is ordered by its `account_slot` and then its `payment_number`, both as numbers, a limit by its `domain_id` as a number, and an advice by its `approval_slot`. From version 7 on a clearing is ordered by its `approval_slot` and then its `part`, and a reversal by its `approval_slot` (§15.4). A refund is ordered by its `domain_id` as a number (§17.4).
- **W17 and W18.** The account of a `PAYMENT` leg is the one its `account_slot` names; a leg whose `account_slot` is no AUTH slot is left to W11. For W17 every such leg counts, whatever message it stands in. W17 judges the order alone and not the rules' bound on the number: the 65,536th payment of an account carries 65,535 and keeps W17, and the rules dead-letter it. No stream of `generate` comes near it (§4.6). For W18 the opening is the account's first `ACCOUNT_OPEN` by `domain_id`, and the cycle day is the one it carries. The TICK that ends the closing day is found by its number, as for W5. A cycle day outside 1 to 28 is left to W13: no closing day follows from it, so W18 is not reported for a payment that stands after the opening.
- **W19.** The request a clearing names is that of W14; a clearing that names none is left to W14. The request's window ends with the first TICK after its first leg. That TICK and the one that ends the term are found by their numbers, as for W5. When the file has no TICK after the request, or the term ends beyond the range, the clearing keeps W19 (`NC-GYM-CARD-WORLD-389`).
- **W20.** The account of a `LIMIT_SET` is the one whose AUTH slot its `domain_id` names; a `LIMIT_SET` with another `domain_id` is left to W11 (`NC-GYM-CARD-WORLD-437`). The opening is the account's first `ACCOUNT_OPEN` by `domain_id`. A `LIMIT_SET` breaks W20 when an earlier one of its account stands in the stream, whatever its amount, when the opening does not stand before it, or when its amount lies outside the range (`NC-GYM-CARD-WORLD-438`). At a lower version there is no W20 (`NC-GYM-CARD-WORLD-439`).
- **W21.** The request an `ADVICE` names is the first one in the file whose `AUTH_DECIDE` leg has its `approval_slot`; it is late when that leg's `answer_ms` is above the manifest's `standin_timer_ms` (`NC-GYM-CARD-WORLD-514`). Whether the network approved it is a statement about the rules, as for W14: an advice for a late request that was declined keeps W21. An `ADVICE` whose slots do not agree with each other or with its account breaks W11 (`NC-GYM-CARD-WORLD-512`). W16 compares `advices` with the file (`NC-GYM-CARD-WORLD-513`). At a lower version there is no W21 (`NC-GYM-CARD-WORLD-515`).

**Positions.** The position reported with a property is the smallest `i` for which the records `0 … i` cannot be the beginning of any file that has this property. A record that breaks the property by itself is reported at its own position. A missing record is reported at the index at which it was expected, and that is the number of complete records when the file ends too early. W1 and W16 are statements about the whole and have no position.

### 7.2 What `check` does not see

`check` finds a stream that breaks a property. It does not find every stream that `generate` would not write.

The manifest it is given has passed the reader, so no line of it was damaged after it was written (§6.1). What follows is about a manifest that was written with a wrong value.

**Manifest lines.** `check` verifies `ingress_bytes`, `ingress_sha256`, every `records_…` line (W1), `statements_per_account`, `slot_count`, `requests`, `clearings`, the sum of `requests_expected_approved` and `requests_expected_declined` and, in a version 2 manifest, `payments` (W16). It does not verify:

- **How that sum is split.** Which requests are approved is a statement about the rules. For a `well-formed` manifest, `card-year run` compares `requests_expected_approved` with the number of egress records (the end check `EgressRecords`, `../engine/engine-design.md` §5.5), which finds a wrong split with the right sum.
- **`clearings_beyond_range`.** No command compares it with anything. In every manifest that `generate` writes up to version 6, `requests_expected_approved = clearings + clearings_beyond_range`, and in versions 4 to 6 `+ approvals_never_cleared`, because each approved request is either cleared inside the range or counted in one of the other two (`NC-GYM-CARD-WORLD-386`). W16 does not include this relation. From version 7 on an approval can have several clearings or none, and it does not hold (§15.3).
- **`payments_beyond_range`**, a line of version 2. No command compares it with anything, and no other line of the manifest gives it: a payment that is not written leaves no trace in the stream.
- **`approvals_never_cleared`**, a line of version 4. An approval without a clearing looks the same in the stream whether its clearing lies beyond the range or never comes.
- **`limits_beyond_range`**, a line of version 5. A limit that is not written leaves no trace in the stream.
- **`advices_beyond_range`**, a line of version 6. A late request without an advice may have been declined, so the stream does not show it.
- **`seed`, `generator_version`, `rules_version`, `late_fee_first`, `late_fee_repeat` and `uncleared_permille`.** A manifest that names another seed, generator version or fee amount than the one that made the stream is well formed, and so is one with `rules_version` 3 for 2, or 2 for 3, and the lines of that version. Under `rules_version` 1 a payment is a record of no known kind and breaks W3 and W9. A version 3 stream is judged by the properties of version 2: no record tells a fee, and that a payment fits the fee on its statement is a statement about the rules, as for W14. A version 4 stream has W19 beside them. `hold_days` is read for W19 alone, so a manifest that names a longer term than the one the stream was made with is well formed, and one that names a shorter term is as long as no clearing comes after it. Under `rules_version` 4 a limit is a record of no known kind and breaks W3 and W9. `request_limit_min` and `request_limit_max` are read for W20 alone, and the other three settings of §2.7 for nothing: how many accounts have a limit, and since when, follows from draws that `check` does not make. `standin_timer_ms` is read for W21 alone. A manifest that names other limits of the network is well formed, and so is one with other settings of silences, answers and delays. Under `rules_version` 5 an advice is a record of no known kind, and an answer time a payload byte that must be zero.
- **Every parameter that no property names**, the payment settings among them.

**Streams.** With a manifest that has the length, hash and counts of the changed file, these changes break no property:

- a clearing stamped at another time that leaves the order of the records, its window and its place after its request as they were;
- a clearing left out, with the later messages renumbered;
- another amount within `1 … MAX_AMOUNT` in all legs of one purchase, its clearing included.

Against such a change stands `ingress_sha256`: under the original manifest the changed file breaks W1. `generate` does not run `check` on what it writes. That its bytes are the right ones is held by the digests of §3.4.

## 8. Adversarial Streams

`mutate` takes a well-formed stream and breaks it in named ways. The result is a new file with its own manifest and its own identity; the base is untouched. The parameters and the slot plan stay those of the base, and no record is renumbered beyond what a mutation says.

### 8.1 Request and refusals

The request is a list of kinds, each with a count of at least 1, and a mutation seed. The order of the list does not matter. `mutate` refuses, in this order:

1. with exit 64, a request with an unknown kind, a count of 0, a kind listed twice, or no kind at all;
2. a base whose manifest does not exist (66), cannot be read (74), is refused by the reader (§6.1), is not `well-formed`, has another generator version than this program, or has a rules version other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (65); then a base whose `ingress.bin` does not exist (66), cannot be read (74), or does not match the manifest in length and SHA-256 (65);
3. a target directory, by the table of §5.4. The base's own directory is one that holds another manifest;
4. with exit 65, a base whose records lack the structure that the targets and places rely on, although length and SHA-256 match: its manifest vouches for its bytes, not for their meaning. In a version 2 base this includes a `PAYMENT` whose `account_slot` names no account, or an account that no `ACCOUNT_OPEN` before it has opened. When the target directory gives cause for a refusal as well, it decides, since step 3 comes first;
5. with exit 64, a request with more applications than there are eligible targets (§8.2). An attack that did not happen must not look like one that passed.

A target directory that already holds the requested mutated stream is left alone, and the call succeeds. Files are written as §5.4 says.

### 8.2 Choosing targets and applying edits

Kinds are taken in table order, whatever the order of the request, and the applications of a kind are numbered from 0. All targets are chosen on the base stream before anything is changed.

- **Touched.** The column "Touches" of the table in §8.3 names the messages and control records an application touches, and nothing else is touched. A message is touched as a whole. The entry never depends on the kind's own draws: where a drawn value points at the slot of another account or another request, only the target counts, and what happens to the owner of that slot is the attack. A TICK or CHECKPOINT that marks the place of an insertion is not touched, and neither is a request whose clearing is copied or changed.
- **Eligible.** A target is one the column "Targets" describes. It is eligible only while nothing its application would touch has been touched by an earlier application, of any kind. No two applications therefore touch the same message or control record.
- **Draws.** Application `i` of kind `k` uses the stream `key(MUTATION, k, i)` over `mutation_seed`. Its first draw, `below(E)`, picks from the `E` targets eligible at that moment, in stream order. The kind's own draws follow, in the order the table gives.
- **Places.** "The next TICK" is the first TICK after the target in the base; there always is one. A *place* is the gap between two adjacent records of the base, however an edit describes it: "directly after the TICK" and "directly before the request" can be one place. A moved record leaves its position and counts as inserted at its new place. Records that land in one place stand in table order of their kinds, then by application number; those of one application keep their order.
- **Exchanges (4, 5).** Legs or messages that change places take over each other's positions in the base; the legs of a message stay together. Nothing is inserted into a gap.
- **CRC.** Every changed or inserted record gets a valid CRC again, except in kinds 8 to 11, so that the damage reaches the check it is aimed at.

### 8.3 Mutation kinds

Kinds 1 to 33 are those of rules version 1. A stream with `rules_version = 2` has the first 45, and version 3 adds none: a late fee is attacked through the payments that decide it, and the kinds for payments do that already (41 can move a payment behind the TICK that ends its due day; 37 and 38 make one count for nothing; 35 and 36 make a payment overtaken, which version 3 judges otherwise than version 2). Fee amounts are parameters and not records, so `mutate` leaves them as they are. Version 4 adds kind 46 (`NC-GYM-CARD-WORLD-390`, `NC-GYM-CARD-WORLD-391`), which brings a clearing after its hold has expired and leaves the bytes that a request for the other kinds makes (`NC-GYM-CARD-WORLD-393`); the term itself is a parameter and stays as it is (`NC-GYM-CARD-WORLD-394`). Kinds 34 to 45 have no target in a version 1 stream and kind 46 none in a stream of a lower version than 4 (`NC-GYM-CARD-WORLD-392`), so a request for one there is refused with exit 64 by step 5 of §8.1.

Version 5 adds the kinds 47 to 53 (`NC-GYM-CARD-WORLD-443`), all aimed at limits: the edits are those of the table (`NC-GYM-CARD-WORLD-448`, `NC-GYM-CARD-WORLD-449`, `NC-GYM-CARD-WORLD-450`, `NC-GYM-CARD-WORLD-451`, `NC-GYM-CARD-WORLD-452`, `NC-GYM-CARD-WORLD-453`, `NC-GYM-CARD-WORLD-454`) and the targets those of its third column (`NC-GYM-CARD-WORLD-455`). They have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-444`), and one request for the others, `unknown_kind` excepted, makes the same bytes at versions 4 and 5 where the bases have the same bytes (`NC-GYM-CARD-WORLD-446`). The settings of §2.7 stay as they are (`NC-GYM-CARD-WORLD-447`).

Version 6 adds the kinds 54 to 64 (`NC-GYM-CARD-WORLD-516`). Eight are the failures of an advice (`NC-GYM-CARD-WORLD-520`, `NC-GYM-CARD-WORLD-521`, `NC-GYM-CARD-WORLD-522`, `NC-GYM-CARD-WORLD-523`, `NC-GYM-CARD-WORLD-524`, `NC-GYM-CARD-WORLD-525`, `NC-GYM-CARD-WORLD-526`, `NC-GYM-CARD-WORLD-527`) and three aim at the answer time (`NC-GYM-CARD-WORLD-528`, `NC-GYM-CARD-WORLD-529`, `NC-GYM-CARD-WORLD-530`); the targets are those of the third column (`NC-GYM-CARD-WORLD-531`). They have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-517`). The settings of §2.8 and the two counts of advices stay as they are (`NC-GYM-CARD-WORLD-519`).

Version 7 adds the kinds 65 to 79. Their table is in §15.5, which also says what changes for the kinds before them. Version 8 adds the kinds 80 to 83, in §16.5, version 9 the kinds 84 to 94, in §17.5, version 10 the kinds 95 to 105, in §18.6, version 11 the kinds 106 to 115, in §19.5, version 12 the kinds 116 to 124, in §20.6, version 13 the kinds 125 to 135, in §21.5, version 17 the kinds 164 to 173, in §25.6, version 18 the kinds 174 to 177, in §26.5, version 20 the kinds 188 to 193, in §28.6, and version 21 the kinds 194 to 202, in §29.6.

"Any message" includes openings, payments, limits, advices and reversals, and "each data record" their records (`NC-GYM-CARD-WORLD-445`, `NC-GYM-CARD-WORLD-518`, `NC-GYM-CARD-WORLD-650`). A *leg draw* is `below(number of legs of the message)`, made also for a message of one leg. "Offers" lists values; the draw is an index into the list, from 0.

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 1 | `duplicate_leg` | any message | the message | The drawn leg is written a second time directly after itself | leg | W9 |
| 2 | `duplicate_message` | requests, clearings | the message | A copy of all legs is inserted directly after the next TICK | none | W4, W10 |
| 3 | `drop_leg` | requests | the request | The drawn leg is removed | leg | W9 |
| 4 | `swap_legs` | requests | the request | The two legs change places | none | W9 |
| 5 | `swap_messages` | requests and clearings whose account's next request or clearing in the base has a later timestamp | both messages | The two messages change places in the file, contents unchanged | none | W4 |
| 6 | `split_by_tick` | for each window that has a request, its last request, whatever clearings follow it | the request | The `AUTH_RECORD` leg moves to directly after the next TICK, before any CHECKPOINT there | none | W9 |
| 7 | `split_by_checkpoint` | as 6, for windows that end at 00:00 UTC, except the last window of the range | the request | The `AUTH_RECORD` leg moves to directly after the CHECKPOINT that follows the next TICK, so a savepoint is committed between the legs | none | W9 |
| 8 | `corrupt_record` | each data record | the record's message | One bit flips and the CRC stays | bit | W2 |
| 9 | `corrupt_tick` | each TICK but the first | the TICK | as 8 | bit | W2 |
| 10 | `corrupt_checkpoint` | each CHECKPOINT but the last | the CHECKPOINT | as 8 | bit | W2 |
| 11 | `clear_crc_flag` | each data record | the record's message | `record_flags` and `record_crc32` become zero | none | W2 |
| 12 | `amount_out_of_range` | requests, clearings | the message | `primary_value` of every leg becomes the drawn value | `below(5)`; offers 0, −1, `MAX_AMOUNT + 1`, the largest `i64`, the smallest `i64` | W12 |
| 13 | `unknown_kind` | any message | the message | `category_code` of the drawn leg becomes the drawn value | leg; `below(3)`; offers 0, one above the highest kind the stream's rules version defines (5 at version 1, 6 at versions 2 to 4, 7 at version 5, 8 at version 6, 9 at versions 7 and 8, 12 at versions 9 to 11, 13 at versions 12 and 13, 16 at version 14, 21 at versions 15, 16, 17, 18, 20 and 21), 65,535 | W3 |
| 14 | `wrong_slot_kind` | any message | the message | `domain_id` of the drawn leg becomes a slot of another kind | leg; `v = below(slot_count − z)`, with `z` the number of slots of the leg's right kind and `f` the first of them; the new id is `v` when `v < f`, else `v + z` | W11 |
| 15 | `slot_out_of_plan` | any message | the message | `domain_id` of the drawn leg becomes the drawn value | leg; `below(2)`; offers `slot_count`, the largest `u32` | W11 |
| 16 | `wrong_account` | requests, when `A >= 2` | the request | `domain_id` of the `AUTH_DECIDE` leg becomes `auth(a')`; the payload stays | *other account* (below) | W11 |
| 17 | `request_number_repeated` | requests with `n >= 1` | the request and the account's previous request | The request takes the number `n − 1` of the account's previous request | none | W10 |
| 18 | `request_number_beyond_log` | requests with `n + 31 < N` | the request | The request takes the number `n + 16 + v` | `v = below(16)` | W10 |
| 19 | `request_number_foreign` | requests, when `A >= 2` | the request | The request takes the slot `approval(a', n)` of another account, while `account_slot` stays | *other account* | W11 |
| 20 | `orphan_clearing` | requests that no clearing in the base names, except those of the last window | the request | A `CLEARING` leg is inserted directly after the next TICK, stamped with the timestamp that TICK has in the base, with the request's `sequence_id`, amount and payload bytes `0..16` and zero after them, addressed to its `approval_slot` | none | W10 |
| 21 | `early_clearing` | clearings | the clearing and the request it names | The clearing moves to directly before the request it names | none | W4 |
| 22 | `bad_timestamp` | requests, clearings | the message | `timestamp_ns` of every leg becomes the drawn value | `below(4)`; offers 0, `OPEN_NS − 1`, `END_NS`, the largest `u64` | W5 |
| 23 | `status_alert` | each data record | the record's message | `status_flag` becomes `0x02` | none | W3 |
| 24 | `status_poison` | as 23 | the record's message | `status_flag` becomes `0xEE` | none | W3 |
| 25 | `status_unknown` | as 23 | the record's message | `status_flag` becomes the drawn value | `below(3)`; offers `0x00`, `0x7F`, `0xFD` | W3 |
| 26 | `reserved_nonzero` | as 23 | the record's message | One reserved field becomes non-zero | `below(4)`; offers `record_flags = 0x03`, `dlq_op_index = 1`, `dlq_reason = 1`, scratch byte `below(16)` `= 1` (a second draw, made only for this offer) | W3 |
| 27 | `layout_unknown` | as 23 | the record's message | `layout_id` becomes the drawn value | `below(4)`; offers `0x00`, `0x06`, `0x7F`, `0xA1` | W3 |
| 28 | `layout_catalogue` | as 23 | the record's message | `layout_id` becomes `1 + v`, a layout of the engine's catalogue | `v = below(5)` | W3 |
| 29 | `checkpoint_repeated` | each CHECKPOINT but the last | the CHECKPOINT | A copy of it is inserted directly after the next TICK | none | W4, W6 |
| 30 | `control_nonzero` | each TICK but the first and each CHECKPOINT but the last | the control record | One data field becomes non-zero | `below(6)`; offers `domain_id = 1`, `category_code = 1`, `primary_value = 1`, `secondary_value = 1`, `layout_id = 0xA0`, payload byte 0 `= 1` | W3 |
| 31 | `wrong_issuer` | requests | the request | `issuer` of both legs becomes the drawn value | `below(2)`; offers 0, `(issuer mod 65,535) + 1` | W11 |
| 32 | `clearing_above_approval` | clearings with `amount + 100 <= MAX_AMOUNT` | the clearing | The clearing's amount rises by `1 + v` | `v = below(100)` | W14, from version 7 on W23 |
| 33 | `drop_opening` | openings | the opening | The leg is removed | none | W8 |
| 34 | `payment_repeated` | payments | the payment | A copy is inserted directly after the next TICK | none | W4, W10, W17 |
| 35 | `payment_numbers_exchanged` | payments after which another payment of their account stands in the stream, whatever the timestamps | the payment and the account's next payment in stream order | The two exchange their payment numbers, so the higher one arrives first | none | W17 |
| 36 | `payment_number_ahead` | payments with `m + 16 <= 65,534` | the payment | The payment takes the number `m + 1 + v` | `v = below(16)` | W17 |
| 37 | `payment_number_unusable` | payments | the payment | The payment takes the number 65,535 | none | W17 |
| 38 | `payment_amount_out_of_range` | payments | the payment | `primary_value` becomes the drawn value | `below(5)`; offers as 12 | W12 |
| 39 | `payment_wrong_account` | payments, when `A >= 2` | the payment | `domain_id` becomes `ledger(a')`; the payload stays | *other account* | W11 |
| 40 | `payment_bad_timestamp` | payments | the payment | `timestamp_ns` becomes the drawn value | `below(4)`; offers as 22 | W5 |
| 41 | `payment_after_tick` | payments | the payment | The payment moves to directly after the next TICK, before any CHECKPOINT there, contents unchanged | none | W4, W5 |
| 42 | `payment_before_opening` | each account's first payment | the payment and the account's opening | The payment moves to directly before the opening, contents unchanged | none | W4, W5, W8, W18 |
| 43 | `payment_without_opening` | payments | the payment and the account's opening | The opening is removed; the payment stays as it is | none | W8, W18 |
| 44 | `payment_before_statement` | each account's first payment | the payment | The payment moves to directly after the first CHECKPOINT, contents unchanged | none | W4, W5, W18 |
| 45 | `payment_flood` | payments with `m + 43 <= 65,534` | the payment | 43 copies are inserted directly after the payment, each with the amount `MAX_AMOUNT`, with the payment numbers `m + 1` to `m + 43` in ascending order | none | W9 |
| 46 | `clearing_after_expiry` | clearings for which the TICK of W19 stands in the stream and is not its last TICK | the clearing | The clearing moves to directly after that TICK, before the CHECKPOINT there, contents unchanged | none | W4, W5, W6, W19 |
| 47 | `limit_repeated` | limits | the limit | A copy is inserted directly after the next TICK | none | W4, W10, W20 |
| 48 | `limit_changed` | limits | the limit | A copy with another amount, the drawn value, is inserted directly after the next TICK | `v = below(65,534)`; `v + 1` when that is below the amount, else `v + 2` | W4, W10, W20 |
| 49 | `limit_out_of_range` | limits | the limit | `primary_value` becomes the drawn value | `below(5)`; offers 0, −1, 65,536, the largest `i64`, the smallest `i64` | W20 |
| 50 | `limit_bad_timestamp` | limits | the limit | `timestamp_ns` becomes the drawn value | `below(4)`; offers as 22 | W5 |
| 51 | `limit_payload_nonzero` | limits | the limit | One payload byte becomes 1 | `below(64)`, the byte | W3 |
| 52 | `limit_before_opening` | limits | the limit and the account's opening | The limit moves to directly before the opening, contents unchanged | none | W4, W5, W8, W20 |
| 53 | `request_repeated_after_limit` | limits before which a request of their account stands | the limit and the account's last request before it | A copy of both legs of that request is inserted directly after the next TICK after the limit | none | W4, W10 |
| 54 | `advice_lost` | advices | the advice | The leg is removed | none | W16 |
| 55 | `advice_repeated` | advices | the advice | A copy is inserted directly after the next TICK | none | W4, W16, W21 |
| 56 | `advice_late` | advices after which a clearing of their approval stands | the advice and the first such clearing | The advice moves to directly after the first TICK after that clearing, contents unchanged | none | W4, W5 |
| 57 | `advice_before_request` | advices | the advice and the request it names | The advice moves to directly before the request, contents unchanged | none | W4, W21 |
| 58 | `advice_changed` | advices | the advice | `primary_value` becomes 1, or 2 when it is 1 | none | W21 |
| 59 | `advice_payload_nonzero` | advices | the advice | One payload byte from 16 on becomes 1 | `below(48)`, the byte less 16 | W3 |
| 60 | `advice_bad_timestamp` | advices | the advice | `timestamp_ns` becomes the drawn value | `below(4)`; offers as 22 | W5 |
| 61 | `advice_stray` | advices whose account has a request in time | the advice and the account's first request in time | A copy of the advice that names that request, in `domain_id` and `approval_slot`, is inserted directly after the first TICK that follows both | none | W4, W16, W21 |
| 62 | `answer_legs_differ` | requests | the request | `answer_ms` of the `AUTH_RECORD` leg becomes 0, or 4,294,967,295 when that of the `AUTH_DECIDE` leg is 0 | none | W9 |
| 63 | `late_request_answered` | late requests | the request | A copy of both legs with `answer_ms` 0 is inserted directly after the request | none | W9 |
| 64 | `answered_request_late` | requests in time | the request | A copy of both legs with `answer_ms` 4,294,967,295 is inserted directly after the request | none | W9 |

- **Bits (8 to 10).** Bit `m` of a record is bit `m mod 8`, from the least significant, of byte `m / 8`. The draw is `v = below(1023)`, and the bit is `v` when `v < 352`, else `v + 1`. Bit 352 is `CRC_PRESENT`; flipping it would switch off the check that kinds 8 to 10 aim at, and kind 11 covers it.
- **The payload of an orphan (20).** Below version 6 the bytes after the first sixteen are zero in the request too (`NC-GYM-CARD-WORLD-171`). From version 6 on a copy of them would carry the answer time, and the clearing would be a dead letter and show nothing about an approval that is cleared late (`NC-GYM-CARD-WORLD-538`).
- **Other account (16, 19, 39).** `v = below(A − 1)`; `a' = v` when `v < a`, else `v + 1`.
- **New request number (17 to 19).** `approval_slot` changes in both legs, and `domain_id` of the `AUTH_RECORD` leg with it. A clearing that names the original request is left as it is.
- **Beyond the log (18).** In the base an account's `window_base` never exceeds `n`, so the new number lies at least 16 entries beyond it. The bound of 31 keeps the damage to the account's later requests local.
- **The first TICK (9, 30).** No kind damages, moves or removes the first TICK, and none puts a CHECKPOINT before it. The run's tag enters the state at the first accepted TICK, so an image committed earlier carries none, and the engine leaf refuses to resume from it. Every stream of `mutate` can therefore be killed and resumed at any point.
- **The last CHECKPOINT (10, 29, 30).** It stays intact, so the final state of every mutated stream is committed.
- **Dead-letter reasons.** Reason 11 of `rules-design.md` §3.4 is reached by many kinds. Each reason of §3.3 there has a kind that reaches it whatever the draws: 23 to 25 at the status, 26 at the reserved fields, 27 and 28 at the layout, 29 at the epoch order, 30 at the control fields, 8 to 10 at the CRC and 15 at the slot range. A stream with every kind of its rules version applied therefore holds a dead letter of each reason from 1 to 11.
- **Orphans (20).** The last window is excluded because its TICK is stamped `END_NS`, which the rules reject on a data record.
- **Payment numbers (34 to 37, 45).** `m` is the payment's number in the base. With `rules_version = 2` the rules take a payment only when its number is at or above the account's `payment_next`, which is one more than the last number taken. So the copy of 34 has no effect; of the exchanged pair in 35 only the first to arrive is taken; the jump of 36 silences the account's next payments, up to 16 of them, and that of 45 up to 43; and 37 is rejected.

  Version 3 also takes a payment whose number is at most five below the highest and has not come yet (`rules-design.md` §5.6). When no other mutation touches the account, 34, 37 and 45 have the effect that they have at version 2: the numbers of the copies of 45 have been used when the account's next payments bring them again. The number that 37 takes away is owed until it is out of reach, and never comes. Of the exchanged pair in 35 both are taken, the second out of turn. After the jump of 36 to `m + 1 + v` the numbers `m + 1` to `m + v` still come. Those up to `m + v − 5` are lost as they come in, those from `m + v − 4` on are taken out of turn, and `m + 1 + v` itself is a repeat. So a jump with `v >= 6` in front of enough payments of the account gives payments of both sorts, and one with `v = 0` gives neither.
- **Day of receipt (41).** The rules go by the window a payment stands in, not by its timestamp. When the next TICK is the one that ends a due day or a closing day, the payment misses it.
- **The flood (45).** The copies stand in the payment's window and all are taken, so the window's payments sum to more than 43 × 99,999,999 = 4,299,999,957 cents, which does not fit in 32 bits. They keep the payment's `sequence_id`, and the message then has 44 legs.
- **Accepted and rejected payments (39, 42 to 44).** Address and account disagree in 39, so it is rejected, with reason 11. In 42 to 44 the payment is credited all the same: before the account opens, without an account ever opening, and before any statement.
- **A payment to a slot that is no LEDGER slot.** Kinds 14 and 15 aim at any message, and in a small stream they rarely hit a payment, so no kind promises this. The rejected payment cases of `../proof/proof-design.md` §9.3 cover it, with a STATEMENT slot and an AUTH slot as the address. Case P11 there covers overtaken numbers within one window.
- **Late clearings (46).** The moved clearing is posted by the step after the one that expired its approval, provided the approval was confirmed at its own step and no other mutation touched the request (`NC-GYM-CARD-WORLD-404`). The last TICK is excluded because nothing after it is settled. The clearing passes every check at intake: its timestamp lies in the range, and the rules go by its place.
- **Second limits (47, 48).** The rules take the first limit of an account and no other. Both copies are accepted, and neither changes a slot (`NC-GYM-CARD-WORLD-463`).
- **Rejected limits (49 to 51).** The record is dead-lettered with reason 11, and the account stays without a limit when no other record gives it one (`NC-GYM-CARD-WORLD-464`).
- **A limit before the opening (52).** It is set all the same, and from the account's first request on every one counts.
- **A request from before the limit (53).** The copy is decided already and gets no second answer. It is counted when no request of the account stands between the limit and the copy, because the limit starts without a memory of what came before it (`../rules/mid-year-rule-design.md` §4).
- **A lost advice (54).** The approval never gets a hold. It ends `PENDING`, or `CLEARED` with `NO_APPROVAL` when a clearing comes (`NC-GYM-CARD-WORLD-534`).
- **Edits without an effect (55, 58, 62 to 64).** A second advice, another amount on an advice and another answer time on the record leg change nothing, and neither does a second copy of a request with another answer time, whoever answered the first (`NC-GYM-CARD-WORLD-532`). The copies of 63 and 64 are repeats of a request. They are no second answer: a request has one answer time, and that two parties answer one request is excluded (`../rules/stand-in-design.md` §10).
- **An advice behind the clearing (56).** The advice stands behind the first TICK after the clearing. The step of that TICK posts the clearing for an approval the issuer does not know of, and flags it.
- **An advice before its request (57).** It is taken, and the approval is confirmed as soon as its request has been recorded.
- **Rejected advices (59, 60).** The record is dead-lettered with reason 11 (`NC-GYM-CARD-WORLD-533`), and the approval is left as by 54.
- **An advice for a request the issuer answered (61).** Its bit is set on an approval that does not need it.

The "Breaks" column names properties that a stream mutated with this kind alone always breaks, whatever the count and the draws; `check` must report them, which proves the mutation took effect. It may report others. With several kinds in one stream, one edit could by chance hide what another broke, so nothing is promised there. The table does not say what the path does with such a stream. The rules leaf decides that, and the oracle predicts it.

**Wrong stream on resume.** A mutated stream is also the attack on manifest binding. A stream from another seed over the same `A`, dates, `P`, `N` and `I` has the same `slot_count`. Its first CHECKPOINT stands at the same position too, after the openings and one TICK, but the later ones nearly always stand elsewhere, and restore then refuses the stream by itself. A mutation that neither adds, removes nor moves a record, such as `amount_out_of_range` applied before the committed CHECKPOINT, keeps `slot_count` and every CHECKPOINT position and epoch. Only the run's tag (§6.3) then tells the two streams apart.

### 8.4 Edited streams

A harness sometimes needs a stream that no mutation kind produces, for example one cut after a CHECKPOINT or one with a raised epoch number. It writes that stream itself and calls `manifest_for_edited` with the base's manifest, the finished file, a label of 1 to 64 characters from `a … z`, `0 … 9` and `-`, and a choice of counts.

- A label outside the grammar is refused with exit 64. After that, a base of kind `edited` is refused with 65, a missing `ingress.bin` with 66 and an unreadable one with 74.
- The function writes `ingress.manifest` beside the file through `ingress.manifest.tmp`, as step 3 of §5.4 does, with `kind = edited` (§6.2). It replaces a manifest that is already there and does not change the stream. When it fails before the rename, that manifest stays. When the directory sync after the rename fails, the function removes the manifest it wrote and fails with exit 74, as in §5.4.
- `ingress_bytes` and `ingress_sha256` are the file's.
- With the choice `base`, every `records_…` line keeps the base's value. The manifest then still promises what the base held, and a harness can see that the edit took something away.
- With the choice `file`, the `records_…` lines count the file as it stands, by the kinds of §7.1, a `LIMIT_SET` of a version 5 base (`NC-GYM-CARD-WORLD-440`), an `ADVICE` of a version 6 base (`NC-GYM-CARD-WORLD-535`), a `REVERSAL` of a version 7 base (`NC-GYM-CARD-WORLD-674`) and a `REFUND` of a version 9 base (`NC-GYM-CARD-WORLD-835`) among them. `records_total` counts complete records; the bytes of an incomplete last record count in `ingress_bytes` only.

The function promises nothing about the stream beyond these lines, and `check` reports what it breaks.

## 9. Scale

Symbols: `A` accounts, `N` approvals per account, `D` days, `K = 86400 / P`, `C` months touched, `H` requests, `X` clearings, `Y` payments (0 in a version 1 stream), `V` limits (0 below version 5, at most `A`), `Z` advices (0 below version 6, at most the number of late requests). Version 7 adds the reversals (§15.6), version 9 the refunds and their slots (§17.6), version 14 the requests, the take-backs and the PAYOUT slots (§22.6), version 15 the returns and `A · (payment_places + 25)` slots (§23), and version 16 with offers one record for each and `A · (1 + C)` slots (§24).

```
records     = A + 2·H + X + Y + V + Z + (D·K + 1) + (D + 1) + 1
file bytes  = 128 · records
slot_count  = 1 + A · (2 + C + N)
state bytes = 64 · slot_count
```

Before the cut at the end of the range, the expected number of requests is

```
E[H] ≈ A · D · (r / 1000 + b / 1000 · s)
```

with `r` the weighted mean class rate, `b` = `burst_permille` and `s` the mean burst size. `X <= H` up to version 6, and `Y <= 2 · A · C`.

| Knob | Records and file | Slots and state | Settlement steps |
|---|---|---|---|
| `accounts` | linear | linear | none |
| Days in the range | linear | `A` slots per month touched, and the larger `N` that more requests per account need | linear |
| Class rates, bursts | linear in requests | none, as long as `N` suffices | none |
| `approvals_per_account` | none | `A` slots for each | none |
| `settlement_period_s` halved | adds `D·K` TICKs, `K` the old value, apart from the effect on approvals (§3.2) | none | doubles |
| `merchants` | no direct effect; it changes which purchases are made | none | none |

One value of `N` serves every account, so the busiest account sets the size of the table.

The generator holds the accounts, the merchants, one key day of attempts, the burst requests that run past it, the clearings and payments still to come and the reference model. It streams records to disk and never holds the whole stream. That is a statement about cost; no requirement carries it.

## 10. Later Areas

Each area adds its events under new concern numbers and ranks, its parameters, its well-formed properties and its mutation kinds, together. New mutation kinds take the numbers after the last one. An area whose parameters switch it off leaves the draws of every other area unchanged.

| Area | The world adds | Mutation kinds to add |
|---|---|---|
| Full year | Seasonal and day-of-week weights | None |
| The other side of a dispute | What the issuer asks of the merchant's bank | An answer before the question; two answers |
| Clearing positions | Acquirers, with each merchant bound to one | A merchant presented by another acquirer |
| Tokens and virtual card numbers | Card numbers beginning with 9 with a mod-10 check digit, tokens, virtual numbers with controls | Bad check digit, unknown range, token outside its domain, expired token |

## 11. Interface

What the other leaves and the tests call, in module `world` of package `nc-gym-card`. Everything else in the module is its own affair. Every type is `Clone`, `Debug` and `PartialEq`.

```rust
pub const GENERATOR_VERSION: u32 = 1;

/// Exit code (§1) and message of a refusal or failure.
/// `code` is `CARD-E-MANIFEST` when the manifest reader refused, else `None`.
pub struct WorldError { pub exit: i32, pub code: Option<&'static str>, pub message: String }

pub struct LimitBand     { pub weight: u32, pub low: i64, pub high: i64 }
pub struct ActivityClass { pub weight: u32, pub rate: u32 }
pub struct Category      { pub code: u16, pub weight: u32, pub low: i64, pub high: i64 }

/// The rules version with what belongs to it, and the parameters of §2 in the order of the parameter lines.
pub struct WorldParams {
    pub rules: Rules,                   // R
    pub seed: u64,
    pub accounts: u32,                  // A
    pub start_date: u32,                // UTC day number since 1970-01-01; START_DAY
    pub end_date: u32,                  // likewise, inclusive
    pub settlement_period_s: u32,       // P
    pub approvals_per_account: u32,     // N
    pub issuers: u32,                   // I
    pub merchants: u32,                 // M
    pub limit_bands: Vec<LimitBand>,
    pub limit_step: i64,
    pub cycle_day_min: u8,
    pub cycle_day_max: u8,
    pub activity_classes: Vec<ActivityClass>,
    pub candidates_per_day: u32,        // Q
    pub hour_weights: Vec<u32>,
    pub burst_permille: u32,
    pub burst_size_min: u32,
    pub burst_size_max: u32,
    pub burst_gap_max_s: u32,
    pub categories: Vec<Category>,
    pub submission_step_s: u32,
    pub clearing_lag_weights: Vec<u32>,
    pub prompt_permille: u32,
    pub prompt_max_s: u32,
}

/// The rules version. From version 2 on it carries the payment settings, from 3 on the fee amounts, from 4 on the settings of a hold's life, from 5 on those of the limits, from 6 on those of stand-in, from 7 on those of parts and reversals (§15.6), from 8 on those of interest (§16.6), from 9 on those of refunds (§17.6), from 10 on those of the presentation (§18.7), from 11 on those of the disputes (§19.6), from 12 on those of the credentials (§20.7), from 13 on those of estimates (§21.6), from 14 on those of payouts (§22.6), from 15 on those of returns (§23.6), from 17 on those of the days of stand-in (§25.6), from 20 on those of the entry limits (§28.7) and at 21 the one of §29.7, and no other version can.
pub enum Rules {
    V1,
    V2(PaymentParams),
    V3(PaymentParams, LateFeeParams),
    V4(PaymentParams, LateFeeParams, HoldParams),
    V5(PaymentParams, LateFeeParams, HoldParams, LimitParams),
    V6(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams),
    V7(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams),
    V8(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams),
    V9(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams),
    V10(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams),
    V11(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams),
    V12(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams),
    V13(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams),
    V14(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams),
    V15(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams, ReturnParams),
    V16(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams, ReturnParams, OfferParams),
    V17(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams, ReturnParams, OfferParams, DayParams),
    V20(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams, ReturnParams, OfferParams, DayParams, EntryParams),
    Unknown(UnknownRules),
}
/// A version that is none of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, as a manifest can name it. Its number is private.
pub struct UnknownRules(u32);

impl Rules {
    /// `V1` for 1, `V2` to `V17`, `V20` and `V21` with the default settings for 2 to 18, 20 and 21 (for 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 see §17.6, §18.7, §19.6, §20.7, §21.6, §25.1, §28.7 and §29.7), `Unknown` for any other number.
    pub fn of(version: u32) -> Rules;
    pub fn version(&self) -> u32;
    /// The payment settings, at versions 2 to 18, 20 and 21.
    pub fn payments(&self) -> Option<&PaymentParams>;
    /// The fee amounts, at versions 3 to 18, 20 and 21.
    pub fn late_fees(&self) -> Option<&LateFeeParams>;
    /// The settings of §2.6, at versions 4 to 18, 20 and 21.
    pub fn holds(&self) -> Option<&HoldParams>;
    /// The settings of §2.7, at versions 5 to 18, 20 and 21.
    pub fn limits(&self) -> Option<&LimitParams>;
    /// The settings of §2.8, at versions 6 to 18, 20 and 21.
    pub fn standin(&self) -> Option<&StandinParams>;
}

/// The settings of §2.4, in the order of their lines. `default` gives the defaults.
pub struct PaymentParams {
    pub payer_classes: Vec<PayerClass>,
    pub payment_lead_weights: Vec<u32>,
    pub payment_late_max_days: u32,
    pub payment_stop_max: u32,
    pub payment_over_max: i64,
    pub payment_split_permille: u32,
    pub payment_edge_permille: u32,
}
/// The settings of §2.5, in the order of their lines. `default` gives the defaults.
pub struct LateFeeParams { pub late_fee_first: u32, pub late_fee_repeat: u32 }
/// The settings of §2.6, in the order of their lines. `default` gives the defaults.
pub struct HoldParams { pub hold_days: u32, pub uncleared_permille: u32 }
/// The settings of §2.7, in the order of their lines. `default` gives the defaults.
pub struct LimitParams {
    pub request_limit_permille: u32,
    pub request_limit_min: u32,
    pub request_limit_max: u32,
    pub request_limit_first_day: u32,
    pub request_limit_spread_days: u32,
}
/// The settings of §2.8, in the order of their lines. `default` gives the defaults.
pub struct StandinParams {
    pub standin_timer_ms: u32,
    pub standin_max_amount: u32,
    pub standin_day_sum: u32,
    pub standin_day_count: u32,
    pub answer_usual_max_ms: u32,
    pub answer_slow_permille: u32,
    pub answer_slow_max_ms: u32,
    pub outage_permille: u32,
    pub outage_max_s: u32,
    pub advice_delay_max_s: u32,
}
pub struct PayerClass { pub behaviour: Behaviour, pub weight: u32 }
pub enum Behaviour { Full, Minimum, Part, Short, Late, Stop, Over } // Copy

impl WorldParams {
    pub fn slice() -> Self;
    pub fn year() -> Self;
    pub fn payments() -> Self;
    pub fn fees() -> Self;
    pub fn expiry() -> Self;
    pub fn limits() -> Self;
    pub fn standin() -> Self;
    /// Gives the parameters the settings of this version: missing ones at their defaults, present ones kept,
    /// those of a higher version removed. 64 for a value other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn set_rules_version(&mut self, version: u32) -> Result<(), WorldError>;
    /// Sets one parameter from its manifest name and text form. 64 for an unknown name, a malformed
    /// value, or a setting of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §24.1, §25.1, §28.1 or §29.1 that the rules version does not have.
    pub fn set(&mut self, name: &str, value: &str) -> Result<(), WorldError>;
    /// The refusals of §2.3 that need no draw. 64.
    pub fn validate(&self) -> Result<(), WorldError>;
    /// The parameter lines of §6.1, each with its LF.
    pub fn lines(&self) -> String;
    pub fn days(&self) -> u32;                   // D; DAYS
    pub fn statements_per_account(&self) -> u32; // C
    pub fn slot_count(&self) -> u64;
}

pub enum Kind { WellFormed, Mutated, Edited } // Copy

/// The `records_…` lines, and the lines from `requests` to the one before `ingress_bytes`.
/// The payment counts have a line at rules versions 2 to 18, 20 and 21 only and are 0 at version 1.
/// `approvals_never_cleared` has one at versions 4 to 18, 20 and 21 only and is 0 below them.
/// `limit_set` and `limits_beyond_range` have one at versions 5 to 18, 20 and 21 only and are 0 below them.
/// `advice`, `advices` and `advices_beyond_range` have one at versions 6 to 18, 20 and 21 only and are 0 below them.
pub struct RecordCounts {
    pub total: u64, pub account_open: u64, pub auth_decide: u64, pub auth_record: u64, pub clearing: u64,
    pub payment: u64, pub limit_set: u64, pub advice: u64,
    pub tick: u64, pub checkpoint: u64, pub end_of_stream: u64, pub other: u64,
}
pub struct WorldCounts {
    pub requests: u64, pub requests_expected_approved: u64, pub requests_expected_declined: u64,
    pub clearings: u64, pub clearings_beyond_range: u64,
    pub payments: u64, pub payments_beyond_range: u64,
    pub approvals_never_cleared: u64, pub limits_beyond_range: u64,
    pub advices: u64, pub advices_beyond_range: u64,
}

pub struct Applied { pub kind: String, pub application: u32, pub position: u64 }

/// The further lines of §6.2.
pub enum Derivation {
    None,
    Mutated { base_ingress_sha256: [u8; 32], request: MutationRequest, applied: Vec<Applied> },
    Edited  { base_ingress_sha256: [u8; 32], base_kind: Kind, label: String },
}

pub struct Manifest {
    pub generator_version: u32,
    pub params: WorldParams,
    pub statements_per_account: u32,
    pub slot_count: u64,
    pub records: RecordCounts,
    pub world: WorldCounts,
    pub ingress_bytes: u64,
    pub ingress_sha256: [u8; 32],
    pub derivation: Derivation,
}

impl Manifest {
    pub fn parse(bytes: &[u8]) -> Result<Manifest, WorldError>; // 65
    pub fn read(path: &Path) -> Result<Manifest, WorldError>;   // 66, 74, 65
    pub fn to_bytes(&self) -> Vec<u8>;                          // the canonical text
    pub fn identity(&self) -> [u8; 32];                         // SHA-256 of to_bytes() without its last line
    pub fn rules_version(&self) -> u32;                         // that of params.rules
    pub fn predecessor(&self) -> Option<&Predecessor>;          // the ten lines of a successor manifest (§6.4)
    pub fn kind(&self) -> Kind;
    pub fn base_kind(&self) -> Option<Kind>;                    // of an edited stream
}

/// The kinds of §8.3 by name, in table order. The first 33 are those of rules version 1, the first 45 those of 2 and 3, the first 46 those of 4, the first 53 those of 5, the first 64 those of 6, the first 79 those of 7, the first 83 those of 8, the first 94 those of 9, the first 105 those of 10, the first 115 those of 11, the first 124 those of 12, the first 135 those of 13, the first 148 those of 14, the first 158 those of 15, the first 163 those of 16, the first 173 those of 17, the first 177 those of 18, the first 183 those of 20. Those of §15.5, §16.5, §17.5, §18.6, §19.5, §20.6, §21.5, §22.5, §23.5, §24.5, §25.6, §26.5, §28.6 and §29.6 are among them. The numbers 178 to 187 name no kind.
pub const MUTATION_KINDS: [&str; 192];
/// The kinds a stream of this rules version has: the first 33 for 1, the first 45 for 2 and 3, the first 46 for 4, the first 53 for 5, the first 64 for 6, the first 79 for 7, the first 83 for 8, the first 94 for 9, the first 105 for 10, the first 115 for 11, the first 124 for 12, the first 135 for 13, the first 148 for 14, the first 158 for 15, the first 163 for 16, the first 173 for 17, the first 177 for 18, the first 183 for 20, all for 21, none for another value.
pub fn mutation_kinds(rules_version: u32) -> &'static [&'static str];

pub struct MutationRequest { pub seed: u64, pub kinds: Vec<(String, u32)> }

impl MutationRequest {
    /// The lines `mutation_seed` and `mutation`, in table order, each with its LF. 64 as in §8.1, step 1.
    pub fn lines(&self) -> Result<String, WorldError>;
}

/// What the generator asks of a model (§4.5). It is handed in fresh, before the first record.
pub trait ReferenceModel {
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer;
    /// The statement the account cut last, as of the last push. Asked at rules versions 2 to 18, 20 and 21 only.
    fn last_statement(&self, account: u32) -> Option<StatementAsked>;
}
pub struct StatementAsked { pub closing_day: u32, pub due_day: u32, pub new_balance: i64, pub minimum_due: u32 }
pub struct ModelAnswer { pub egress: bool, pub dead_lettered: bool }

/// A well-formed property by its number in §7, §15.4, §16.4 or §17.4, 1 to 27, and the position of §7.1.
pub struct Broken { pub property: u8, pub position: Option<u64> }

pub enum RecordCountChoice { Base, File }

/// `dir` is the directory that receives, or already holds, both files.
pub fn generate(params: &WorldParams, dir: &Path) -> Result<Manifest, WorldError>;
pub fn generate_with(params: &WorldParams, dir: &Path, model: &mut dyn ReferenceModel) -> Result<Manifest, WorldError>;
/// The stream of a year that changes to `params.rules` at the midnight CHECKPOINT `epoch` (§4.10). Writes `ingress.bin` and no manifest;
/// the value returned is the ordinary manifest of the file, to be given to `successor`.
pub fn generate_changed(params: &WorldParams, epoch: u64, dir: &Path) -> Result<Manifest, WorldError>;
/// The successor manifest over the stream of `own` (§6.4).
pub fn successor(own: &Manifest, predecessor: &Predecessor) -> Manifest;
pub fn mutate(base_dir: &Path, dir: &Path, request: &MutationRequest) -> Result<Manifest, WorldError>;

/// `ingress` is the stream file. An empty list means well formed; properties come in ascending order.
pub fn check(ingress: &Path, manifest: &Manifest) -> Result<Vec<Broken>, WorldError>; // 66, 74

/// `dir` holds the edited `ingress.bin` and receives its manifest.
pub fn manifest_for_edited(base: &Manifest, dir: &Path, label: &str, counts: RecordCountChoice)
    -> Result<Manifest, WorldError>;
```

- `generate` and `mutate` return the manifest in the directory, whether they wrote it or found it.
- `to_bytes` of a parsed manifest is the text it was parsed from, so `identity` is the stream identity, and the engine leaf derives `RUN_TAG` and its run constants from a `Manifest` without the file.
- `Manifest` holds a `MutationRequest` in table order, whatever order the caller used.
- `set` checks the form of a value, `validate` its range. `generate` validates by itself, so a caller need not.
- `rules_version` is not a parameter line, so `set` does not know it. A caller that takes settings by name calls `set_rules_version` before it sets a payment setting, a fee amount or a setting of §2.6, §2.7, §2.8, §15.1, §16.1 or §17.1.
- The rules version of a manifest is that of `params.rules` and is held nowhere else. A `Manifest` of version 2 to 18, 20 or 21 without payment settings, one of version 3 to 18, 20 or 21 without fee amounts, one of version 4 to 18, 20 or 21 without the settings of §2.6, one of version 5 to 18, 20 or 21 without those of §2.7, one of version 6 to 18, 20 or 21 without those of §2.8, one of version 7 to 18, 20 or 21 without those of §15.1, one of version 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 without those of §16.1, one of version 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 without those of §17.1, one of version 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 without those of §18.1, one of version 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 without those of §19.1, one of version 12, 13, 14, 15, 16, 17, 18, 20 or 21 without those of §20.1, one of version 13, 14, 15, 16, 17, 18, 20 or 21 without those of §21.1, one of version 14, 15, 16, 17, 18, 20 or 21 without those of §22.1, one of version 15, 16, 17, 18, 20 or 21 without those of §23.1, one of version 16, 17, 18, 20 or 21 without those of §24.1, one of version 17, 18, 20 or 21 without those of §25.1, one of version 20 or 21 without those of §28.1, one of version 21 without that of §29.1, or one of another version with any of them, cannot be built. A caller who asks for one meets a refusal earlier: `set` with 64 for a setting that the version does not have, and the reader with 65 for such a text.
- `Rules::of(5)` has the default settings of every section from §2.4 to §2.7 (`NC-GYM-CARD-WORLD-413`), and `Rules::of(6)` those of §2.8 as well (`NC-GYM-CARD-WORLD-472`). For `Rules::of(7)` see §15.6, for `Rules::of(8)` §16.6, for `Rules::of(9)` §17.6.
- `Rules::Unknown` is what the reader gives for a version it does not know. The reader applies the refusals of §2.3 without the first, that of the rules version. `validate` refuses such a version, and so does whoever runs such a manifest.
- `to_bytes` has a text for every `Manifest` value and never panics; §6.1 says for which values the text is canonical. It writes the version 2 additions of §6.1 exactly when the rules version is 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the version 3 additions exactly when it is 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the version 4 additions exactly when it is 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the version 5 additions exactly when it is 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the version 6 additions exactly when it is 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`NC-GYM-CARD-WORLD-503`), the version 7 additions exactly when it is 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`NC-GYM-CARD-WORLD-636`), the version 8 additions exactly when it is 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`NC-GYM-CARD-WORLD-726`), the version 9 additions exactly when it is 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`NC-GYM-CARD-WORLD-803`), the version 10 additions exactly when it is 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`NC-GYM-CARD-WORLD-890`), the version 11 additions exactly when it is 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the version 12 additions exactly when it is 12, 13, 14, 15, 16, 17, 18, 20 or 21 (`NC-GYM-CARD-WORLD-1020`), the version 13 additions exactly when it is 13, 14, 15, 16, 17, 18, 20 or 21, the version 14 additions exactly when it is 14, 15, 16, 17, 18, 20 or 21, the version 15 additions exactly when it is 15, 16, 17, 18, 20 or 21, the version 16 additions exactly when it is 16, 17, 18, 20 or 21, the version 17 additions exactly when it is 17, 18, 20 or 21, the version 20 additions exactly when it is 20 or 21, and the version 21 additions exactly when it is 21 (`NC-GYM-CARD-WORLD-1791`). At any other version it leaves out the payment counts, `approvals_never_cleared` and the two counts of limits, whatever they hold, at 2 and 3 the last three, and at 4 the last two (`NC-GYM-CARD-WORLD-429`).

## 12. Decisions & Alternatives

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **When the stream is made** | The whole file before the run, with a model in the generator's loop | A live source that reacts to the engine's state | The run is then a pure function of one file that can be hashed, kept and replayed. A live source would add a second exactly-once surface outside the engine. |
| **How the model is reached** | A trait of this module, handed in as an object; `generate` passes the oracle | The oracle's type inside the generator; a function parameter for the whole decision | No correct oracle dead-letters a generated record, so the failure path could not be tested. Record bytes in and two flags out keep the model's independence. |
| **Use of the expectation counts** | One: the number of egress records of a well-formed run | None; the oracle asked again on every run | The number is the oracle's own, bound by the manifest's hash. A plain run then checks its egress without a second model. |
| **Model in the loop** | The independent oracle, through record bytes | A second small model inside the generator; clearing a random share of requests | A second model is a third reading of the rules to maintain. A random share would clear declined purchases in every stream, which belongs in a named mutation. |
| **Splitting the PRNG** | One stream per decision, keyed by concern and entity | One sequence for the whole run; one sequence per account | With one sequence, any added draw reshuffles everything after it, and a failing seed stops reproducing its failure when the generator grows. Per-account sequences still shift within the account. |
| **PRNG source** | `nc_datagen::SplitMix64` | A new implementation; the `rand` crate | The repository specifies and tests it. The `zoo/` copies use a different multiplier. |
| **Day key** | Absolute UTC day number | Offset from `start_date` | Two streams that differ only in their dates then share the attempts of the days they share. |
| **How accounts enter** | Opening messages in a window before `start`, closed by a TICK and a CHECKPOINT | Openings stamped `start` inside the first window; a preloaded savepoint | Accounts are settled as open before the first purchase, whether the rules apply an opening at intake or at settlement. A preloaded savepoint would be state the stream does not explain. |
| **Day of a burst request** | Two terms: the key day for draws and order, the timestamp day for the clearing time | The key day for both; the timestamp day for both | With the key day, a request after midnight with a lag of one day could be cleared before it was made. With the timestamp day, two overlapping bursts of one account could give two requests one order key. |
| **Requests beyond the decision log** | Written like any other | Suppressed and counted; moved to the next window | The rules give them an answer, `UNLOGGED`, and a clean stream should reach it. Moving them could cascade through several windows. |
| **`N` too small for an account** | A pre-pass counts, and the parameters are refused with the value that suffices | Dropping the surplus; choosing `N` automatically | Dropping would change the world silently. An automatic `N` would make `slot_count` depend on the seed, so two seeds of one world would differ in shape. |
| **Default `N`** | 256 for the slice, 2,048 for the year, 192 for `payments`, 128 for `fees` | The exact maximum of the default seed | Room for other seeds of the same scale. The cost is unused slots. |
| **Bursts** | A separate source of up to 20 rapid requests | Relying on the class rates; a maximum of 16 | At the class rates the decision log would never fill. A maximum of 16 would fill it and hardly ever overflow it. |
| **Messages on a boundary** | After the boundary's TICK, in the window it opens | Before the TICK, in the window it closes | The windows of a well-formed stream are then half-open in time, and a harness can tell a message's window from its timestamp. |
| **Clearing amount in the slice** | The approved amount | Random differences | Differences need rules for partial and excess clearing, which arrive with their own attack. |
| **Clearings after the end** | Not written, counted; the approvals stay open | Extending the range until all have cleared | The range stays exactly the days asked for, and open approvals at the end of a stream are a case worth having. |
| **Prompt and same-instant clearings** | Generated on purpose | A minimum delay of one settlement period | Clearing before confirmation, and timestamps on a boundary, are where ordering mistakes show. |
| **END_OF_STREAM timestamp** | The end of the range | Zero, as in the golden fixtures | The ABI leaves the field free, and timestamps then never decrease anywhere in the file. |
| **CRC** | On every record, control records included | Data records only | Without a CRC, a damaged CHECKPOINT can commit a wrong epoch, after which later CHECKPOINTs are dead-lettered. |
| **Manifest format** | Ordered `name = value` text | JSON; a binary header in the ingress | Readable, canonical under a short grammar, and parsed without a dependency. The ingress stays a plain array of records. |
| **What the reader refuses** | Values outside their accepted range as well as text that does not round-trip | The round trip alone | Every function that takes a manifest would have to guard against a period of zero. |
| **Position of a broken property** | The end of the shortest beginning that no file with the property has | The record that lacks its partner; no position for an absence | One sentence covers damaged, surplus and missing records, and points at where the missing one should be. |
| **Requests on a broken stream** | W10 and W14 go by the first leg of a message and the slots in its payload; W16 counts legs | Counting only intact requests; taking the account from `domain_id` | The payload is what the request says of itself; W11 compares it with the address. Counting legs needs no notion of a request. |
| **TICK of a boundary on a broken stream** | The `k`-th TICK of the file | The TICK stamped with the boundary | One damaged timestamp is then one broken TICK, not a broken window around it. |
| **A record of unknown kind in the order of W15** | Passed over as if absent; its neighbours are compared with each other | Judging neither pair that the record is part of | One unknown record would then hide a disorder around it. |
| **Stream identity** | SHA-256 of the manifest's lines but the last | SHA-256 of the ingress alone; SHA-256 of the whole file | The first also binds parameters the bytes do not reveal, such as `N` and `I`. A hash that covered the checksum would add nothing, and the run tag and the digest of every stream would depend on whether its manifest carries one. |
| **Damage to a manifest** | A last line with the hash of the rest, checked before anything else | Comparing each line with the stream; a checksum in a file of its own; `CARD-E-MANIFEST` only for lines that contradict each other | Some lines leave no trace in the stream, `clearings_beyond_range` among them, and a changed digit there would give the run another tag and digest without a word. A second file can be lost or paired with the wrong manifest. |
| **`format`** | 1 | 2 | The line `format` is hashed, so another number would change every identity, and the refusal of a text without the last line needs none. |
| **A text without the checksum** | Refused | Accepted with a warning | A manifest cut short by one line would then pass, and so would one whose last line was damaged beyond recognition. |
| **`generate` and `mutate` beside the results of a run** | Refused by the commands, by the list of names `--fresh` removes | The refusal inside the functions of this module; only for savepoint images and `epoch` lines, as `run` does | The list belongs to the proof leaf, and the base of a mutated fixture would be written before the function saw the directory. Sinks and exports alone are results too, and a new stream beside them would make them look like its own. |
| **Mutations** | Applied to a finished well-formed file, recorded one by one | A generator mode that misbehaves at random | The base run and the attacked run differ by known edits, so a failure points at one of them. |
| **What makes a target eligible** | Nothing its application would touch has been touched, partners and control records included; the draw is over the targets eligible at that moment | Testing the target alone; drawing over all targets and stepping to the next free one | Testing the target alone lets two edits meet in one message, or two equal bit flips undo each other. Stepping favours the targets after used ones and needs a wrap-around rule. |
| **What an application touches** | One table entry per kind, which never depends on the kind's own draws | Every message whose slot the edit writes or refers to | Kinds 16, 18 and 19 draw that slot after the target, so eligibility would depend on a later draw. Damage to the slot's owner is what they are for. |
| **Several records at one place** | A place is a gap between base records; table order, then application number | Order by the record each edit is described from | Two descriptions of one gap would leave the order open. |
| **Target of `split_by_tick`** | The window's last request, whatever clearings follow it | The window's last message, only when it is a request | Every window with a request offers a target, also when clearings end it. |
| **Counts of a mutated stream** | Record counts describe the new file, by the kind each record had in the base; world counts stay the base's | All counts of the base; counts by what each record now looks like | The first would contradict the file's length. The second would make a count depend on which bit was flipped, and the number of CHECKPOINTs that should commit could not be read from the manifest. |
| **Streams edited by a harness** | A third manifest kind, written by this leaf | Manifests written by the harness; a mutation kind for each edit | One writer keeps the grammar in one place. The label records what was done, and `kind` keeps such a stream from passing as well formed. |
| **Record counts of an edited stream** | The caller chooses: the base's, or those of the file | One rule for all edits | A cut stream must describe itself. A stream with a forged or missing CHECKPOINT must keep the base's promise, or its loss could not be seen in the manifest. |
| **Records of no known kind in an edited stream** | Their own count, `records_other` | Refusing the file | A stream cut from a mutated one holds such records. |
| **An existing stream in the directory** | Kept when it is the requested one, otherwise refused; the same for `generate` and `mutate` | Generating it again; refusing in `mutate` always | The directory may hold a run in progress. Its savepoint would lose its stream, and a damaged ingress would be replaced without a word. A repeated command should succeed whichever function makes the stream. |
| **Order of refusals** | Request, base, target directory, then what needs the whole world | Any order | Exit code and message are then a function of the inputs. The cheap checks come first, and a finished stream is found without drawing the world again. |
| **Stream missing beside its manifest** | 65 in a target directory, 66 in a base | One code for both | In a target directory the manifest says the stream was finished, so something destroyed it. A base is an input that was named and is not there. |
| **Base from another program version** | Refused by `mutate` | Copying its versions into the mutated manifest | The manifest would credit this program's edits to another version. |
| **Smallest sufficient `N` that breaks the slot limit** | The message says that no accepted value suffices | Naming the value | Following the message would lead to the next refusal. |
| **Temporary names** | Fixed | A name per process | A leftover is overwritten and needs no cleaning up. The proof leaf's `command.lock` keeps two writers apart. |
| **One kind per dead-letter reason** | Separate kinds for status, reserved fields, layout, epoch order and control fields | One kind that draws the field to damage | A small fixture with every kind applied twice must reach every reason, whatever the draws. |
| **Jump of `request_number_beyond_log`** | 16 to 31 numbers | Any number up to `N − 1` | The rules decide every number below a jump for good, so a long jump would silence the account for the rest of the stream. |
| **What "Breaks" promises** | It holds for a stream mutated with one kind | It holds in every mix of kinds | In a mix, a raised clearing could happen to match another damaged request. A promise that fails once in many seeds would make a test flaky. |
| **Mutation shortfall** | An error | Applying as many as fit | An attack that silently shrank to nothing would read as a pass. |
| **Currency and time** | One currency in integer minor units; UTC only | Several currencies; cardholder time zones | Neither changes what the path must survive, and both would widen every rule. |
| **Cycle days** | 1 to 28 | 1 to 31 with a month-end rule | Every month then has every cycle day, and the rules accept no other. |
| **Credit limits of the slice** | Three weighted bands from $500 to $25,000 | One uniform range | A uniform draw makes low limits rare, and declines for insufficient credit with them. |
| **How a stream asks for payments** | An explicit rules version; each named set has its own; payment settings at version 1 are refused | Deriving the version from the presence of payment settings; ignoring the settings at version 1 | The version decides which rules a run follows, so a single setting must not switch it unnoticed. Ignored settings would let a caller believe in payments that the stream does not have. |
| **Where the version is kept** | In one value of the parameters, together with the settings that belong to it | A number beside optional settings; a second field in the manifest | Those could contradict each other. Then every function that takes a manifest would need a refusal, `to_bytes` and `identity` among them, or the text of such a value would be undefined. |
| **Manifest text of version 2** | Further lines, present exactly when `rules_version` is 2 or a higher known version; `format` stays 1 | `format = 2`; the lines at every version, with zeros at version 1 | Two fields would have to agree. Zeros would change every version 1 manifest. |
| **Behaviour of a payer** | Fixed for each account | Drawn anew for each statement | A payer who never pays the minimum is marked month after month, and one who stops lets the balance stand. Redrawing would average both away. |
| **Overtaken payments** | Held by a variant of `payments` made for one test | `payment_late_max_days = 31` in `payments` itself | With 32 accounts none occurs at that bound either, and with 128 the stream is nearly four times as long in every suite that runs it. |
| **Next payment for `payment_numbers_exchanged`** | The next one in the stream | The next one with a later timestamp, as in kind 5 | The rules go by position, and the two halves of a split payment are a pair worth exchanging. |
| **Behaviours** | `full`, `minimum`, `part`, `late` and `stop`, and also `short` and `over` | The first five alone | None of those aims just below the minimum or pays more than its statement asks for. One cent below the minimum and a credit balance are the two edges of the payment rules. |
| **What a payment is computed from** | The model's statement, asked for when it is cut | The generator's own balance; fixed amounts | A balance of its own would be a second reading of the rules. Fixed amounts would hit the minimum or the balance only by chance. |
| **What the model gives** | One statement of one account | All slots of the table | The table is copied for each question, and a year asks 12,000 times. |
| **When a cardholder decides** | At the cut, for good | On the day of payment, from the balance of that day | A bill is paid from the statement. One question per statement also keeps the number of questions known. |
| **Payments near a cut-off** | A share is moved to one of the four milliseconds around the due day's end and the next cut | Relying on the hour weights | A payment in the first or last millisecond of a day would otherwise practically never occur. |
| **Two payments at one instant** | A share of the payments is split in halves | Payments of one account always apart | It makes two numbers arrive in one window, which the rules allow and a sum per window has to survive. |
| **Population of the year** | Its own limits, spending rates and payer mix, chosen for 90 to 97 of 100 requests approved, with declines for funds in every month. `slice` keeps its values | The rates and limits of `slice` | With those, spending outruns the limits whatever the payer mix, and 49 of 100 requests of the year are approved. The price is that the year's January is not the slice's. |
| **Payment beside a statement in `check`** | Order and place only (W17, W18) | The amount compared with the statement | `check` calls no model. The oracle comparison judges amounts. |
| **Bound on the payment number in `check`** | Not judged; W17 is about order | A property that no number exceeds 65,534 | The bound is a rule about acceptance, and the oracle shows the dead letter. `generate` cannot reach it, so the property would hold for every stream it writes. |
| **A base with a payment of no opened account** | Refused by `mutate`, exit 65 | Mutating it, with such a payment as a target or passed over | The payment kinds are defined by the account's opening and its other payments. A stream already broken would hide what the mutation broke. |
| **When the structure of a base's records is judged** | After the target directory | Judging the whole base before the target is looked at | The order matters only when both are wrong. `mutate` then refuses either way, with nothing written. |
| **Values for which `to_bytes` is canonical** | Those that come from a function of this module | Every value that can be built, by private fields or by a refusal in `to_bytes` | Tests and harnesses build values field by field, and `to_bytes` has no error to return. No command writes a value built by hand, and the reader refuses any text its own values do not give. |
| **Mutation kinds for payments** | Kinds of their own, numbered after the others | Widening the kinds that name requests and clearings | Widening keeps one kind from promising a payment, and a small stream with every kind once could then lack a damaged payment. |
| **`unknown_kind` at versions 2 to 4** | Offers 6 in place of 5 | Offering 5 at every version | 5 is a defined kind from version 2 on, so the record would be damaged in another way than the name says. |
| **How the flood is numbered** | The copies share the payment's message number | New message numbers for all later messages; a message number for each copy | The mutation renumbers nothing else, and the damage is one message that is too long. |
| **Small version 2 set** | Its own named set, `payments` | `slice` or the reference stream with payments added | The first ends before any due day. The second has 8 days and would need another range, and its values are pinned for version 1. |
| **Fee amounts in the manifest** | Two parameter lines, always stated at version 3 and refused below it | Lines only when they differ from the defaults; ignoring them at versions 1 and 2 | One text for one set of values keeps the manifest canonical, and a later change of the defaults cannot change what an old stream means. Ignored lines would let a reader believe in fees that no run charges. |
| **A cardholder's view of fees** | None: the statement decides, and the fee is in its balance and minimum | Payers who react to a fee, by paying in time afterwards for example | It would need the model to say more about a statement, and new draws. The gaps between fees that the rules ask about come from the edge draw. |
| **Small version 3 set** | Its own named set, `fees`, over twelve cycles | `payments` at version 3; `year` at version 3 | Two or three cycles cannot hold a gap of six or seven. The year holds all of it at a size that the fast tier cannot run at every barrier. |
| **Fee amounts of `fees`** | 2,000 and 2,900 | The defaults, 3,000 and 4,100 | Over a minimum of 2,500 both defaults are capped to the same fee. Where the fees seven cycles apart have such a minimum, a program that looks back seven cycles in place of six would pass. |
| **The fee floor** | Situations read from the oracle's table after the stream | Counts in the manifest; the model's answers to the generator | A fee is an outcome of the rules, and the manifest describes the world. The generator is told a balance and a minimum and needs no more. |
| **Mutation kinds for the late fee** | None of its own | A kind that moves a payment past its due day by design; one that changes the amounts in the manifest | Kind 41 moves payments behind a TICK, and the edge draw already puts a payment on either side of the due day in the base. A changed manifest is another stream, which the run's tag tells apart. |
| **Purchases without a clearing** | A setting of version 4 with a concern of its own | A draw appended to `CLEARING`; a mutation that removes clearings; the approvals whose clearing lies beyond the range | An appended draw would be made at every version or make one concern differ by version. A removed clearing would leave the reference model's answers behind, since the released credit decides later purchases. An approval cleared beyond the range is made in the last days, before its term can end. |
| **Clearings after the expiry** | A mutation; a term shorter than the longest lag is refused | Lags beyond the term in well-formed streams | A well-formed stream then has no flagged approval at versions 1 to 5, and from version 6 on none but approvals by the network that were cleared before their advice. That is a check on engine and oracle. The mutation reaches the case in every stream it is applied to. |
| **Count of purchases never cleared** | A line in the manifest | None | Without it the three counts of clearings no longer add up to the expected approvals, and a reader could not tell an error of the generator from the setting. |
| **Expiry in `check`** | An order between a clearing and a TICK (W19) | Which approvals expire | The order needs the calendar alone. What expires is an outcome of the rules. |
| **Small version 4 set** | Its own named set, `expiry` | `payments` or `fees` at version 4; `slice` at version 4 | The purchases of `fees` are few and never meet a limit, and it has one step a day. `payments` would need the settings of §2.6 changed as well, and a set has one meaning. `slice` ends before any late fee. |
| **How a stream gets limits** | Settings of version 5 with a concern of their own; one record per account | Records written by the harness beside a version 4 stream; a run parameter with a day and a limit | An inserted record renumbers the messages after it, which would make every later record differ from the stream it came from. A run parameter would be known from the first record on, so no part of the year would be free of it. |
| **When limits come** | A first day and a number of days over which they are spread | All at one instant; on each account's closing day | One instant leaves the case out in which some accounts have a limit and others wait for theirs. On a closing day no limit would meet a cycle with requests in it. |
| **The hour of a limit** | Any millisecond of the day, equally likely | `hour_weights` | Those weights describe cardholders. |
| **Cardholders and limits** | Nobody reacts | An account that is refused stops asking until the next cycle | It would need the model to say why it declined, and the refusals after the limit are what the stream is for. |
| **Count of limits** | The record count alone | A second line `limits`, as payments have one | A limit has one leg, so the two would always agree. |
| **Second limits** | Mutations; `check` reports them | Some well-formed streams have them | A well-formed stream then has a response 5 only where a limit was used up, which its reader can count. |
| **A limit for another account** | No mutation kind of its own | A kind that changes `domain_id`, as 16 and 39 do | A `LIMIT_SET` has no second field that names the account, so the result is a well-formed limit of the other account. |
| **Small version 5 set** | Its own named set, `limits`, over a whole year | `expiry` or `slice` at version 5; `year` at version 5 | The change of version is claimed for a year, and a stream of weeks has no late fee and no earlier statements where it is changed. The set `year` has 1,000 accounts and hourly steps, too many for a comparison of many runs at every barrier. |
| **How lateness enters a stream** | An answer time on each request; silences per issuer and day | A mark "late"; records that switch an issuer off and on | A mark would make the generator the judge of the timer. An issuer's state cannot be seen from the slot of an account. |
| **Silences** | At most one begins on a day, each up to a day long | A two-state chain from request to request; a list of dates as a parameter | With a chain, a change of one draw moves every later silence. A list would have to be written for each set. |
| **Advices of a well-formed stream** | One for each approval by the network, as long as the range lasts | Some lost or repeated by a permille | `check` could not tell a lost advice from a defect of the generator. As an edit of the file each failure has a name and a known target. |
| **When an advice comes** | After the end of the silence, plus a delay | After the request, plus a delay | An issuer that answers nobody takes no messages either. |
| **Order of an advice and a clearing** | Left to the draws | The advice always first | The clearing of an approval the issuer has not heard of is the case the version is about. |
| **The first part of a changed year** | Has none of what only the newer version knows | Has it, and the older version rejects it | A stream with a rejected record is not well formed, and `generate` stops at one. The price is that a generated year from 4 to 5 shows by no byte which version ran (`../rules/year-change-design.md` §8.1). Such a stream is made by hand. |
| **Answer times before the change** | Drawn and written as 0 | Not drawn | The silences and answer times after the change are then those of the set without a change, and one seed gives one course of events. |
| **Lines of the successor manifest** | Ten, behind all others | A manifest of the second part alone, with the first beside it | A start derives its constants from one text, and the text of an ordinary manifest does not move. |
| **`format`** | 2 for a successor manifest | 1, and the ten lines as optional ones | A program that knows only ordinary manifests refuses the text at its first line, and does not run the year under one version. |
| **Small version 6 set** | Its own named set, `standin`, over eleven weeks | `limits` at version 6 | With the purchases of `limits` few requests of an account fall into one silence, and the limits of the network refuse almost nothing. |

## 13. Open Questions & Future Decisions

1. **Cost of the model at scale.** The oracle is deliberately naive. If its settlement step visits every approval slot at every TICK, generating a stream costs `A · N · D · K` slot visits. Whether it keeps a list of open approvals instead is decided when the full year is built.
2. **Skewed account activity.** The three activity classes give mild skew. A steeper distribution for performance work would be a new class table or a new concern. Every account has the same `N`, so steep skew also makes the table sparse.

3. **A mutation aimed at the due day.** Kind 41 moves any payment, and only some of them stand before the TICK that ends a due day. A kind that chooses among those alone can follow if the attacks on `fees` hit too few.

## 14. References

- `../rules/rules-design.md`: §1 rules versions; §2 parameters, money and id plan; §3 records; §5 intake; §6.5 payments and the minimum payment; §6.6 the late fee; §9 the well-formed properties the rules leaf expects
- `../engine/engine-design.md` §5.2 to §5.4: run tag, run directory and resume
- `../proof/proof-design.md`: the commands that generate, attack and compare; §9 the reference model's interface
- `docs/intent/core/abi/abi-design.md` §3 to §5: envelope, control records and validation order
- `docs/intent/dst/conformance/conformance-design.md` §4.1: SplitMix64

## 15. Rules Version 7

A version 7 world is a version 6 world whose merchants can clear a purchase in parts and take back all or part of it (`../rules/approval-parts-design.md`). Everything above holds for it as it does for version 6, silences, answer times and advices included, with what this section adds.

### 15.1 Parameters

Parameters of version 7 and higher have these four settings beside those of §2.4 to §2.8, and no other parameters have one (`NC-GYM-CARD-WORLD-595`). None is a run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `split_permille` | 100 | `0 … 1000` | Approved purchases per 1,000 that are cleared in parts |
| `split_parts_max` | 4 | `2 … 32` | Most parts of one purchase |
| `split_open_permille` | 200 | `0 … 1000` | Purchases cleared in parts, per 1,000, whose merchant never closes them |
| `reversal_permille` | 20 | `0 … 1000` | Approved purchases per 1,000 of which the merchant takes back all or a part before it clears anything |

`set_rules_version` adds the defaults when it makes version 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 of parameters without them (`NC-GYM-CARD-WORLD-592`, `NC-GYM-CARD-WORLD-692`, `NC-GYM-CARD-WORLD-762`), changes nothing at version 7 (`NC-GYM-CARD-WORLD-593`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-594`). Values outside the table are refused (`NC-GYM-CARD-WORLD-596`), and those on its bounds are not (`NC-GYM-CARD-WORLD-598`).

From version 7 on `approvals_per_account` is at most 2,047, the bound of the rules (`NC-GYM-CARD-WORLD-597`). The set `year` has 2,048. Its busiest account makes 834 requests, so a version 7 stream over its parameters names 1,024, for example. `set_rules_version` does not change the value, since parameters are never adjusted silently.

**The set `parts`** is `expiry` (§2.6) with `rules_version = 7`, the settings of §2.7 and §2.8 at their defaults, and these changes (`NC-GYM-CARD-WORLD-591`): `answer_slow_permille = 0`, `outage_permille = 0`, `uncleared_permille = 100`, `request_limit_min = 20`, `request_limit_max = 50`, `split_permille = 400`, `split_parts_max = 6`, `split_open_permille = 250` and `reversal_permille = 150`.

- **Every way to end an approval.** A fourth of the split purchases stays open and expires with something posted. The others close by a final part or a reversal of the rest, in like shares.
- **A lag as long as the term, six steps a day.** Parts of one purchase fall into one step, into different steps of a day, and into the last window of the term.
- **Three cycles.** Purchases around a closing day have their parts on two statements.
- **Low limits.** Whether later purchases are approved depends on what a part or a reversal released.
- **Every answer in time.** No issuer is silent and none takes longer than 1,000 ms, against a timer of 2,000. So the network approves nothing, the stream has no advice, and no approval has a flag. What parts and reversals do to an approval that waits for its advice is in the set `standin-parts` below.

What the oracle shows for this stream is the *parts floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Two statements (`NC-GYM-CARD-WORLD-617`) | an approval whose `posted` rose in two cycles of its account that are both closed at the end |
| Two statements, one with a fee (`NC-GYM-CARD-WORLD-618`) | the same, with a `late_fee` other than 0 on one of the two statements |
| A part in the last window (`NC-GYM-CARD-WORLD-619`) | an approval that is `EXPIRED`, at the same step at which a part was posted |
| Expired after a part (`NC-GYM-CARD-WORLD-620`) | an approval that is `EXPIRED` with a `posted` other than 0 and no flag |
| Two parts in one step (`NC-GYM-CARD-WORLD-621`) | a step that posts two parts or more of one approval |
| A part with its confirmation (`NC-GYM-CARD-WORLD-622`) | an approval that one step confirms and posts a part of, and leaves open |
| A smaller purchase (`NC-GYM-CARD-WORLD-623`) | an approval that is `CLEARED` by a final part, with a `reversed_amount` other than 0 |
| Cancelled (`NC-GYM-CARD-WORLD-624`) | an approval that is `REVERSED` |
| The rest taken back (`NC-GYM-CARD-WORLD-625`) | an approval that is `CLEARED` without a final part, with two parts or more |
| Closed for less (`NC-GYM-CARD-WORLD-626`) | an approval with a final part whose `posted` and `reversed_amount` together are less than its `request_amount` |
| As many parts as the setting allows (`NC-GYM-CARD-WORLD-627`) | an approval with six parts |
| Credit that a reversal freed is used (`NC-GYM-CARD-WORLD-628`) | a request that is approved, and declined for insufficient credit when the oracle takes the same stream without its `REVERSAL` records |

**The set `standin-parts`** is `standin` (§2.8) with `rules_version = 7`, `settlement_period_s = 21600`, `split_permille = 700`, `split_open_permille = 350` and `reversal_permille = 200`, and `split_parts_max` at its default (`NC-GYM-CARD-WORLD-675`). Its issuers fall silent, so purchases that the network approved are cleared in parts and taken back, before their advice and after it. The oracle shows for it:

| Situation | What there is |
|---|---|
| Parts after the advice (`NC-GYM-CARD-WORLD-676`) | an approval with `response` 6 and `flags` 0 whose `posted` at least two steps raised |
| Advice and part in one step (`NC-GYM-CARD-WORLD-677`) | an approval by the network whose advice and first part one step takes, and which that step leaves open |
| A partial reversal before the advice (`NC-GYM-CARD-WORLD-678`) | an approval by the network that was taken back in part before its advice, and that its advice opens with a `hold` of the rest |
| Expired after a part (`NC-GYM-CARD-WORLD-679`) | an approval by the network that is `EXPIRED` with a `posted` other than 0 and no flag |
| A part before the advice frees no count (`NC-GYM-CARD-WORLD-680`) | an approval by the network whose first part is posted before its advice, and a later request of the same account and day that the network declines for its daily sum or number |
| Flags of a part before the advice (`NC-GYM-CARD-WORLD-681`) | an approval that ends with `flags` 1 and one that ends with 5 |

### 15.2 What a merchant sends

The *submission time* `T` of an approved purchase is the time at which its clearing would stand in the version 6 world (`NC-GYM-CARD-WORLD-608`), and `t` is the time of the request, both in milliseconds. `T` is above `t`. The last message of every approval stands at `T`, so by §2.6 every message is in time for its hold, and no approval by the issuer has a flag.

An approval by the network is cleared and taken back like any other (§4.8), so a part or a reversal of it can stand before its advice. The hold is not there yet. A step that posts a part before the advice has come ends the approval, `CLEARED` with the flag `NO_APPROVAL`, and a further part that a later step posts adds `AFTER_END`. A reversal waits for the advice and leaves no flag (`NC-GYM-CARD-RULES-LIFE-118`, `NC-GYM-CARD-RULES-LIFE-119`). An approval of the stream has no other flag (`NC-GYM-CARD-WORLD-612`).

For each expected approval of `x` cents the generator decides in this order:

1. **Never submitted**: the draw of `UNCLEARED` (§4.4).
2. **Taken back before it is cleared** (`NC-GYM-CARD-WORLD-600`). Either all of it, by one `REVERSAL` at `T` (`NC-GYM-CARD-WORLD-601`), or a part, by one `REVERSAL` before `T` and one final clearing of the rest at `T` (`NC-GYM-CARD-WORLD-602`).
3. **Cleared in parts** (`NC-GYM-CARD-WORLD-603`), when `x` is 33 or more, so that each of 32 parts and a rest have a cent.
4. **Cleared at once** in every other case (`NC-GYM-CARD-WORLD-604`).

A purchase in `n` parts is closed in one of four ways (`NC-GYM-CARD-WORLD-606`):

| Third draw, `split_open_permille` | Fourth draw | Last part | After it |
|---|---|---|---|
| misses | 0 | final, for all that is left | nothing |
| misses | 1 | final, for less than is left | nothing |
| misses | 2 | not final, for less than is left | a `REVERSAL` of the requested amount less all parts |
| hits | any | not final, for less than is left | nothing |

The parts before the last message lie between the request and `T` (`NC-GYM-CARD-WORLD-607`). The part numbers follow the times. Each part has at least one cent, and so has a rest (`NC-GYM-CARD-WORLD-605`). The contents of the legs are those of the request (`NC-GYM-CARD-WORLD-609`). What would fall at or after `end` is not written and counted (`NC-GYM-CARD-WORLD-610`); such an approval keeps what is left of its hold to the end of the stream or of the term.

| Concern | No. | Key | Draws |
|---|---|---|---|
| `PARTS` | 17 | account, key day, candidate | `chance(split_permille)`; `below(split_parts_max − 1)`; `chance(split_open_permille)`; `below(3)`; one for the amount of each part but a last one that claims all; one for the time of each part but one that is the last message |
| `REVERSAL` | 18 | account, key day, candidate | `chance(reversal_permille)`; `below(2)`; for a part of the amount `below(x − 1)` and `below(T − t)` |

They are drawn from in worlds of version 7 and higher only. No attempt and no limit changes with these settings (`NC-GYM-CARD-WORLD-614`), and with `split_permille` and `reversal_permille` at 0 the ingress has the bytes of the version 6 world (`NC-GYM-CARD-WORLD-613`). The digests of the set `parts`, and of the set mutated with every kind that has a target in it (§15.5), are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-615`, `NC-GYM-CARD-WORLD-616`).

In the total order (§5.1) clearings of one approval slot follow their part number, and a reversal has rank 8, after advices (`NC-GYM-CARD-WORLD-611`). A part and the reversal of the rest that meet in one millisecond therefore stand in this order, and so do an advice and a reversal of the same approval. For the approval the order of those two makes no difference: one step takes both.

### 15.3 Manifest

A version 7 manifest has `rules_version` 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the 35 lines of versions 2 to 6, and eight more, so that a well-formed one with `rules_version = 7` has 90 lines. Four are parameter lines, directly after `advice_delay_max_s` (`NC-GYM-CARD-WORLD-629`, `NC-GYM-CARD-WORLD-635`). With the defaults they are:

```
split_permille = 100
split_parts_max = 4
split_open_permille = 200
reversal_permille = 20
```

The others are counts (`NC-GYM-CARD-WORLD-630`). `records_reversal` stands directly after `records_advice`. Directly after `advices_beyond_range` stand `reversals_beyond_range`, `approvals_reversed`, the approvals of which the merchant takes back all or a part before it clears anything, and `approvals_split`, those cleared in parts (`NC-GYM-CARD-WORLD-631`). The reversal of the rest of a split purchase is a record and counts in `records_reversal`, not in `approvals_reversed`. `clearings` stays the number of `CLEARING` legs, so the relation of §7.2 between it and `requests_expected_approved` holds up to version 6 only.

The reader refuses the eight at another version (`NC-GYM-CARD-WORLD-632`), their absence at versions 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-633`), and values outside §15.1 (`NC-GYM-CARD-WORLD-634`). `to_bytes` writes them at versions 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-636`).

### 15.4 Well-formed streams

W1 to W13 and W15 to W21 hold for a version 7 stream, with a `REVERSAL` as a leg like a clearing (`NC-GYM-CARD-WORLD-637`, `NC-GYM-CARD-WORLD-638`, `NC-GYM-CARD-WORLD-639`, `NC-GYM-CARD-WORLD-640`, `NC-GYM-CARD-WORLD-641`, `NC-GYM-CARD-WORLD-642`, `NC-GYM-CARD-WORLD-644`). W22 belongs to a successor manifest, and no year changes to version 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 (§4.10). In place of W14 (`NC-GYM-CARD-WORLD-643`) stand two properties, which no other stream is judged by (`NC-GYM-CARD-WORLD-647`):

| # | Property |
|---|---|
| W23 | Every clearing names a request that stands earlier, with a smaller timestamp and with the first 16 bytes of its payload. The clearings of a request have the part numbers 0, 1, 2, … in stream order, none follows a final one, and each is for at most the request's amount less the parts and the greatest reversal before it (`NC-GYM-CARD-WORLD-645`) |
| W24 | Every reversal names a request that stands earlier, with the first 16 bytes of its payload. Its amount is above that of any earlier reversal of the request, and at most the request's amount less the parts before it (`NC-GYM-CARD-WORLD-646`) |

Like W14, they do not say that the request was approved. `check` does not compare `approvals_reversed` and `approvals_split` with the stream: a merchant that closed a purchase by a final part for less and one that will send another part after the range can leave the same records.

### 15.5 Mutation kinds

Version 7 has the 64 kinds of version 6 and fifteen more, 79 in all (`NC-GYM-CARD-WORLD-648`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-649`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 65 | `part_repeated` | clearings | the clearing | A copy is inserted directly after the next TICK | none | W4, W10, W23 |
| 66 | `part_changed` | clearings | the clearing | A copy with another amount, the drawn value, and the other `more` is inserted directly after the next TICK | `v = below(MAX_AMOUNT − 1)`; `v + 1` when that is below the amount, else `v + 2` | W4, W10, W23 |
| 67 | `part_after_final` | clearings with `more` 0 and `part` below 31 | the clearing | A copy with the next part number is inserted directly after the next TICK | none | W4, W10, W23 |
| 68 | `second_final_part` | as 67 | the clearing | A copy with the next part number is inserted directly after the clearing | none | W9, W23 |
| 69 | `parts_exchanged` | clearings after which another clearing of their approval stands | both clearings | The clearing and the approval's next clearing change places in the file, contents unchanged | none | W23 |
| 70 | `part_number_out_of_range` | clearings | the clearing | `part` becomes the drawn value | `below(3)`; offers 32, 33, 255 | W3, W23 |
| 71 | `part_mark_out_of_range` | clearings | the clearing | `more` becomes the drawn value | `below(2)`; offers 2, 255 | W3 |
| 72 | `reversal_repeated` | reversals | the reversal | A copy is inserted directly after the next TICK | none | W4, W10, W24 |
| 73 | `reversal_lowered` | reversals of 2 cents or more | the reversal | A copy with a lower amount, the drawn value, is inserted directly after the next TICK | `1 + below(amount − 1)` | W4, W10, W24 |
| 74 | `reversal_above_request` | reversals whose request has an amount of at most `MAX_AMOUNT − 100` | the reversal | `primary_value` becomes the request's amount plus `1 + v` | `v = below(100)` | W24 |
| 75 | `reversal_out_of_range` | reversals | the reversal | `primary_value` becomes the drawn value | `below(5)`; offers as 12 | W12 |
| 76 | `reversal_before_request` | reversals | the reversal and the request it names | The reversal moves to directly before the request, contents unchanged | none | W24 |
| 77 | `reversal_after_expiry` | reversals for which the TICK of W19 stands in the stream and is not its last TICK | the reversal | The reversal moves to directly after that TICK, before the CHECKPOINT there, contents unchanged | none | W4, W5, W6, W19 |
| 78 | `reversal_payload_nonzero` | reversals | the reversal | One of the payload bytes 16 to 63 becomes 1 | `16 + below(48)`, the byte | W3 |
| 79 | `reversal_bad_timestamp` | reversals | the reversal | `timestamp_ns` becomes the drawn value | `below(4)`; offers as 22 | W5 |

Their edits are `NC-GYM-CARD-WORLD-654` to `NC-GYM-CARD-WORLD-668`, and what they break is `NC-GYM-CARD-WORLD-669`.

For the kinds 1 to 64 a reversal is one more message and its leg one more data record (`NC-GYM-CARD-WORLD-650`). `unknown_kind` offers 9, one above the highest kind. `clearing_above_approval` aims from version 7 on only at clearings that claim all that is left, since a smaller part raised by a few cents can still fit (`NC-GYM-CARD-WORLD-653`); it breaks W23 there. Over bases with equal records every other kind makes the same bytes at versions 6 and 7 (`NC-GYM-CARD-WORLD-651`). The settings and the counts of approvals stay as they are (`NC-GYM-CARD-WORLD-652`), and the choice `file` of §8.4 counts reversals as a kind (`NC-GYM-CARD-WORLD-674`).

The set `parts` has no late request and no advice (§15.1). So the kinds 54 to 61 and 63 have no target in it and a request for one is refused (§8.1); the other 70 have one. In a version 7 stream with advices an approval can have several clearings, and `advice_late` (56) puts the advice behind the first of those that follow it.

- **Repeats (65, 66, 72, 73).** The number, or the greater total, is in the slot already. No approval changes (`NC-GYM-CARD-WORLD-670`).
- **A part after the final one (67).** It is posted in full and flagged (`NC-GYM-CARD-WORLD-672`).
- **Two final parts in one window (68).** Both are posted, and the mark in `legs` is the one trace of it (`NC-GYM-CARD-WORLD-671`), beside `OVER_CLEARED` where the two exceed the approval.
- **Overtaking (69).** When the two stand in different windows and the later one is final, the other one is flagged `AFTER_END`. In one window nothing can be seen of the exchange but the time of the part taken last.
- **Rejected records (70, 71, 75, 78, 79).** Each is dead-lettered with reason 11 (`NC-GYM-CARD-WORLD-673`).
- **A reversal that comes too early or too late (76, 77).** Before its request it waits in the slot. After the expiry it releases nothing. The term of an approval by the network begins with the step after its advice, so a reversal that 77 moves can still find the hold of one that was advised late.

### 15.6 Scale and interface

With `U` reversals, `records` of §9 grows by `U`. `X <= 32 · H` holds in place of `X <= H`, and `U <= H`, since the generator gives an approval at most one reversal.

`Rules::V7`, `MUTATION_KINDS` and `mutation_kinds` are in §11. Beside them version 7 adds:

```rust
/// The settings of §15.1, in the order of their lines. `default` gives the defaults.
pub struct PartParams { pub split_permille: u32, pub split_parts_max: u32, pub split_open_permille: u32, pub reversal_permille: u32 }
impl Rules { /// The settings of §15.1, at versions 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn parts(&self) -> Option<&PartParams>; }
impl WorldParams { pub fn parts() -> Self; }
// the counts of a manifest: `reversal` among the record counts, and after `advices_beyond_range`
//     pub reversals_beyond_range: u64, pub approvals_reversed: u64, pub approvals_split: u64
```

`Rules::of(7)` has the default settings of every section from §2.4 to §2.8 and of §15.1 (`NC-GYM-CARD-WORLD-599`). The four counts are 0 below version 7.

### 15.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Time of the last message** | The submission time of the version 6 clearing | A lag of its own for each part | Every message is in time by the one rule of §2.6, and the last window of the term is reached as before. |
| **Merchants that never close a purchase** | A share of the split ones | None, as a well-behaved merchant reverses the rest | A hold that outlives its last part is what the term is for. |
| **Amounts** | Drawn cent by cent of what is left | Equal parts | Equal amounts would hide a program that tells parts apart by their amount. |
| **Late, repeated and exchanged parts** | Mutations | Some in every stream | A flag on an approval by the issuer in a well-formed stream would make every reader ask whether it is a defect. |
| **Name of the set** | `parts` | `reversals`; `year` at version 7 | The set has both. `year` is too large to be compared at every barrier. |

## 16. Rules Version 8

A version 8 world is a version 7 world whose accounts have a rate (`../rules/interest-design.md`). Everything above holds for it as it does for version 7, with what this section adds.

### 16.1 Parameters

Version 8 parameters, those of version 9 among them, have these three settings beside those of §2.4 to §2.8 and §15.1, and no other parameters have one (`NC-GYM-CARD-WORLD-695`). None is a run parameter: the rules read a rate from its record alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `rate_bands` | (weight, low, high): (1, 0, 0), (4, 1,200, 1,999), (3, 2,000, 2,499), (2, 2,500, 3,000) | 1 to 16 rows, weight at least 1, `0 <= low <= high <= 10,000` | The annual rates of the accounts, in hundredths of a percent |
| `full_lapse_permille` | 100 | `0 … 1000` | Statements per 1,000 of which an account that pays in full pays the minimum only |
| `full_cent_permille` | 20 | `0 … 1000`, with the one above at most 1,000 | Statements per 1,000 of which such an account pays one cent less than the balance |

The bands are the card year's own invention, from 0% to 30%, and describe no market. `set_rules_version` adds the defaults when it makes version 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 of parameters without them (`NC-GYM-CARD-WORLD-692`, `NC-GYM-CARD-WORLD-762`), changes nothing at version 8 (`NC-GYM-CARD-WORLD-693`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-694`). Values outside the table are refused (`NC-GYM-CARD-WORLD-696`, `NC-GYM-CARD-WORLD-697`), and those on its bounds are not (`NC-GYM-CARD-WORLD-698`).

**Why accounts lapse.** An account that always pays in full never loses grace, and one that pays the minimum or part of the balance never regains it. An account that misses the full balance once and pays the next one in full does both.

**The set `interest`** is `limits` (§2.7) with `rules_version = 8`, `end_date = 2029-02-28`, `approvals_per_account = 512`, `request_limit_permille = 200`, `request_limit_min = 8`, `request_limit_max = 20`, the settings of §2.8 at their defaults but for `answer_slow_permille = 0` and `outage_permille = 0`, the settings of §15.1 at their defaults but for `split_permille = 300` and `reversal_permille = 50`, `payer_classes` (`full`, 6), (`minimum`, 2), (`part`, 2), (`short`, 1), (`late`, 2), (`stop`, 2), (`over`, 1), `rate_bands` (1, 0, 0), (2, 1,200, 1,999), (2, 2,000, 2,499), (2, 2,500, 3,000), `full_lapse_permille = 250` and `full_cent_permille = 100` (`NC-GYM-CARD-WORLD-691`).

- **Fourteen cycles.** They contain 29 February and the end of a calendar year, so a total of interest for the year to date starts again.
- **One settlement step a day.** The stream has about 15,000 records and can be compared at every barrier.
- **Every payment behaviour.** Accounts keep grace, lose it by a cent, by a part or by a late payment, regain it, and never regain it.
- **Every answer in time.** As in `parts` (§15.1), no issuer is silent and none takes longer than the timer. So the network approves nothing, the stream has no advice, and interest on a purchase that the network approved is not in this stream.

What the oracle shows for this stream is the *interest floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Free (`NC-GYM-CARD-WORLD-709`) | a cycle with purchases that is free, as the one before it |
| Grace lost after a part payment (`NC-GYM-CARD-WORLD-710`) | the unpaid part alone is charged up to the due day |
| Grace lost by one cent (`NC-GYM-CARD-WORLD-711`) | a statement whose balance was paid but for one cent |
| Grace regained (`NC-GYM-CARD-WORLD-712`) | a statement with `NO_GRACE` and two without after it |
| 29 February (`NC-GYM-CARD-WORLD-713`) | a cycle charged from its first day that contains it |
| With a late fee (`NC-GYM-CARD-WORLD-714`) | interest and a late fee on one statement |
| A further part (`NC-GYM-CARD-WORLD-715`) | a part posted in a charged cycle to an approval that has something posted |
| The minimum (`NC-GYM-CARD-WORLD-716`) | a minimum payment above 2,500 cents because of interest |
| A rate of 0 (`NC-GYM-CARD-WORLD-717`) | a sum that is charged at a rate of 0 |
| Two years (`NC-GYM-CARD-WORLD-718`) | interest on the last statement of 2028 and on the first of 2029 |
| A credit balance (`NC-GYM-CARD-WORLD-719`) | an account in credit in a charged cycle |
| Credit used up by interest (`NC-GYM-CARD-WORLD-720`) | a request that is declined for insufficient credit, and approved when every rate is 0 |

### 16.2 Rates and payments

| Concern | No. | Key | Draws |
|---|---|---|---|
| `RATE` | 19 | account | `weighted(rate_bands)`; `below(high − low + 1)` |
| `LAPSE` | 20 | account, closing day | `below(1000)`, made for the behaviour `full` only |

The rate stands in the opening (`NC-GYM-CARD-WORLD-700`, `NC-GYM-CARD-WORLD-701`). An account with the behaviour `full` pays the balance, the minimum or one cent less than the balance (`NC-GYM-CARD-WORLD-702`, `NC-GYM-CARD-WORLD-703`); day, edge and split follow from the `PAYMENT` stream as for every payment. They are drawn from in worlds of version 8 and higher only. No attempt, no limit and no behaviour changes with these settings (`NC-GYM-CARD-WORLD-705`), and with every rate and both shares at 0 the ingress has the bytes of the version 7 world (`NC-GYM-CARD-WORLD-704`).

The oracle needs no setting of this section: it takes rates from the records (`NC-GYM-CARD-WORLD-706`). The digests of the set `interest`, and of the set mutated with every kind that has a target in it (§16.5), are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-707`, `NC-GYM-CARD-WORLD-708`).

### 16.3 Manifest

A version 8 manifest has `rules_version` 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the 43 lines of versions 2 to 7, and three parameter lines more, so that a well-formed one with `rules_version = 8` has 93 lines. The three stand directly after `reversal_permille` (`NC-GYM-CARD-WORLD-721`, `NC-GYM-CARD-WORLD-725`). With the defaults they are:

```
rate_bands = 1:0:0,4:1200:1999,3:2000:2499,2:2500:3000
full_lapse_permille = 100
full_cent_permille = 20
```

It has no further count: every opening has a rate, and the openings are counted. The reader refuses the three at another version (`NC-GYM-CARD-WORLD-722`), their absence at versions 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-723`), and values outside §16.1 (`NC-GYM-CARD-WORLD-724`). `to_bytes` writes them at versions 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-726`).

### 16.4 Well-formed streams

The properties of a version 7 stream hold for one of version 8. W3 allows a rate in an opening (`NC-GYM-CARD-WORLD-727`), and there is one property more, which no other stream is judged by (`NC-GYM-CARD-WORLD-729`):

| # | Property |
|---|---|
| W25 | The `rate` of every opening lies in a row of `rate_bands` (`NC-GYM-CARD-WORLD-728`) |

`check` does not say whether a payment is a lapse: a payment of the minimum looks like one of an account that always pays it.

### 16.5 Mutation kinds

Version 8 has the 79 kinds of version 7 and four more, 83 in all (`NC-GYM-CARD-WORLD-730`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-731`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 80 | `rate_out_of_range` | openings | the opening | `rate` becomes the drawn value | `below(3)`; offers 10,001, 32,768, 65,535 | W25 |
| 81 | `opening_byte_nonzero` | openings | the opening | One payload byte becomes 1: byte 1, or one from 4 to 63 | `v = below(61)`; byte 1 when `v` is 0, else byte `3 + v` | W3 |
| 82 | `opening_repeated_other_rate` | openings | the opening | A copy with another rate, the drawn value, is inserted directly after the next TICK | `v = below(10,000)`; `v` when that is below the rate, else `v + 1` | W4, W8, W10, and W25 where the value lies in no row of `rate_bands` |
| 83 | `opening_with_rate_zero` | openings with a `rate` other than 0 | the opening | `rate` becomes 0 | none | W25, where no row of `rate_bands` contains 0 |

Their edits are `NC-GYM-CARD-WORLD-734` to `NC-GYM-CARD-WORLD-737`, and what they break is `NC-GYM-CARD-WORLD-738`. Every other kind makes the same bytes at versions 7 and 8 over bases with equal records (`NC-GYM-CARD-WORLD-732`), and the settings stay as they are (`NC-GYM-CARD-WORLD-733`).

The set `interest` has no late request and no advice (§16.1). So, as in `parts` (§15.5), the kinds 54 to 61 and 63 have no target in it and a request for one is refused (§8.1); the other 74 have one.

- **Rejected openings (80, 81).** The opening is dead-lettered with reason 11, and the account stays closed for the whole stream (`NC-GYM-CARD-WORLD-739`): its requests are declined, and what is posted to it is owed by an account that no statement is cut for.
- **A second opening (82).** The first rate stays. No table changes (`NC-GYM-CARD-WORLD-740`).
- **An account that pays no interest (83).** The records are valid, and what differs is the balance of one account and what follows from it. It shows a program that keeps no sums at a rate of 0.

### 16.6 Interface

`Rules::V8`, `MUTATION_KINDS` and `mutation_kinds` are in §11. Beside them version 8 adds:

```rust
/// The settings of §16.1, in the order of their lines. `default` gives the defaults.
pub struct InterestParams { pub rate_bands: Vec<RateBand>, pub full_lapse_permille: u32, pub full_cent_permille: u32 }
pub struct RateBand { pub weight: u32, pub low: u16, pub high: u16 }
impl Rules { /// The settings of §16.1, at versions 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn interest(&self) -> Option<&InterestParams>; }
impl WorldParams { pub fn interest() -> Self; }
```

`Rules::of(8)` has the default settings of every section from §2.4 to §2.8, of §15.1 and of §16.1 (`NC-GYM-CARD-WORLD-699`).

### 16.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Rates** | Bands drawn for each account | One rate for the run; a rate for each limit band | One rate gives one numeric case for each run. A rate bound to the credit limit would say something about a market that no source was read for. |
| **Lapses** | A share of the statements of accounts that pay in full | A payment behaviour of its own in `payer_classes` | The behaviours of versions 2 to 7 and their table stay as they are. |
| **Range of the set `interest`** | Fourteen months | The calendar year | The year to date starts again only after a year's end. |
| **Name of the set** | `interest` | `year` at version 8 | `year` is too large to be compared at every barrier. |
| **No property for a rate of 0** | W25 judges the bands alone | A warning when every rate is 0 | A stream without interest is well formed; the floor judges the set. |

## 17. Rules Version 9

A version 9 world is a version 8 world whose merchants send money back (`../rules/refunds-design.md`). Everything above holds for it as it does for version 8, silences, advices, parts, reversals and rates included, with what this section adds.

### 17.1 Parameters

Version 9 parameters, those of versions 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 among them, have these seven settings beside those of §2.4 to §2.8, §15.1 and §16.1, and no other parameters have one (`NC-GYM-CARD-WORLD-766`). `refunds_per_account` is a run parameter, the `F` of the rules; the others are not.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `refunds_per_account` | by the formula below | `0 … 65,535` | Places for the refunds of one account |
| `refund_permille` | 30 | `0 … 1000` | Cleared purchases per 1,000 that are refunded |
| `refund_halves_permille` | 100 | `0 … 1000` | Refunded purchases, per 1,000, whose money comes in two refunds |
| `refund_partial_permille` | 300 | `0 … 1000` | Refunded purchases, per 1,000, of which only a part comes back |
| `refund_unnamed_permille` | 100 | `0 … 1000` | Refunded purchases, per 1,000, whose merchant leaves out the link |
| `refund_excess_permille` | 20 | `0 … 1000` | Purchases refunded in full, per 1,000, that come back with return shipping on top |
| `refund_days_max` | 30 | `1 … 366` | Most days from the clearing to the refund |

**All seven defaults are invented.** No source was found for the share of card purchases that is refunded, for how often the link is missing, or for how long a refund takes. They are chosen so that a year has refunds of each kind and so that none of them is common.

The default of `refunds_per_account` is `2 × ceil(DAYS × (r + b × s) × q / 1,000,000) + 16`, with `r` the highest class rate in purchases per 1,000 days, `b × s` the purchases that `burst_permille` and the middle of the burst sizes give in 1,000 days, and `q` the refunds for 1,000 purchases, `refund_permille × (1,000 + refund_halves_permille) / 1,000`. It is computed in integers, the product before the division (`NC-GYM-CARD-WORLD-763`). It is 26 for `slice` and 66 for `year`.

`set_rules_version` adds the defaults when it makes version 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21 of parameters without them (`NC-GYM-CARD-WORLD-762`), changes nothing at version 9 (`NC-GYM-CARD-WORLD-764`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-765`). A later change of another setting does not move `refunds_per_account`, since parameters are never adjusted silently. Values outside the table are refused (`NC-GYM-CARD-WORLD-767`), and those on its bounds are not (`NC-GYM-CARD-WORLD-768`). The bound of 2,047 approvals holds as at versions 7 and 8.

**Too few places.** The draws of §17.2 belong to the attempts, so the pre-pass of §4.4 counts for each account the refunds there would be if every attempt were approved and cleared. When an account has more than `refunds_per_account`, `generate` refuses the parameters and names the smallest value that suffices (`NC-GYM-CARD-WORLD-769`). So no generated stream has a refund without a place.

**The named set `refunds`** is the small world of this version. It has the values of `parts` (§15.1), `answer_slow_permille = 0` and `outage_permille = 0` among them, and the settings of §16.1 at their defaults, but `accounts = 48`, `end_date = 2028-04-09`, `activity_classes` (1, 200), (1, 400), `rules_version = 9`, `split_permille = 600`, `refunds_per_account = 128`, `refund_permille = 850`, `refund_halves_permille = 300`, `refund_partial_permille = 600`, `refund_unnamed_permille = 200`, `refund_excess_permille = 150` and `refund_days_max = 20` (`NC-GYM-CARD-WORLD-761`). It keeps from `parts` a TICK every four hours, a term of three days, and purchases cleared in up to six parts.

- **Most purchases come back,** because the interesting refunds are rare: those that decide a due test. No real portfolio looks like this.
- **Few purchases an account.** One refund then takes away a good part of a statement, and what is left falls below the minimum.
- **100 days** give each account three due tests.
- **Up to 20 days** put refunds of one cycle's purchases on both sides of a cut and of a due day.
- **Payers of every kind** (§2.6) meet them. On most due tests every reading of the rules agrees.
- **Every answer in time.** As in `parts` (§15.1), no issuer is silent and none takes longer than the timer. So the network approves nothing, the stream has no advice, and a refund of a purchase that the network approved is not in this stream.

What the oracle shows for this stream is the *refund floor*. That the set reaches it was counted on a model of the rules without interest; the settings of §16.1 stand at their defaults here, and the count by the oracle, interest included, decides. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| A return of an old purchase (`NC-GYM-CARD-WORLD-782`) | a refund that names an approval, with `new_part` 0 |
| A return of a new one (`NC-GYM-CARD-WORLD-783`) | a refund that names an approval, with `new_part` equal to its amount |
| Old and new in one refund (`NC-GYM-CARD-WORLD-784`) | a refund with a `new_part` above 0 and below its amount |
| A purchase on two statements (`NC-GYM-CARD-WORLD-785`) | a refund that names an approval posted to in two cycles of its account |
| No link (`NC-GYM-CARD-WORLD-786`) | a refund that names no approval |
| Shipping (`NC-GYM-CARD-WORLD-787`) | a refund marked `OVER_REFUNDED` |
| Too late for the test (`NC-GYM-CARD-WORLD-788`) | a refund marked `AFTER_TEST` |
| In credit (`NC-GYM-CARD-WORLD-789`) | a statement with a `new_balance` below 0 |
| A smaller fee (`NC-GYM-CARD-WORLD-790`) | a late fee on a due test whose required amount is below the printed minimum |
| Refunds that count (`NC-GYM-CARD-WORLD-791`) | a due test that the account passes and would fail if no refund counted |
| A refund that does not count (`NC-GYM-CARD-WORLD-792`) | a due test whose required amount is above what it would be if every refund counted in full |
| Not what the account owes (`NC-GYM-CARD-WORLD-793`) | a due test whose required amount is below the minimum and below what the account then owes |
| A missing link that counts (`NC-GYM-CARD-WORLD-794`) | a due test whose required amount would be higher if unnamed refunds did not count |
| The oldest money first (`NC-GYM-CARD-WORLD-795`) | a due test whose required amount would be higher if a refund gave back the newest money first |

The rejected readings of these rows are those of `../decisions/refunds.md`, choice 4. A stream on which they agree with the rule would let a wrong due test pass.

### 17.2 What a merchant sends back

After the messages of a purchase are decided (§15.2), the generator decides about its refund. A purchase can be refunded when it has a `CLEARING`; let `y` be the sum of its clearings and `T` the time of the last of them, in milliseconds, whether or not they fall into the range. One taken back in full or never submitted is not refunded (`NC-GYM-CARD-WORLD-771`).

| Concern | No. | Key | Draws |
|---|---|---|---|
| `REFUND` | 21 | account, key day, candidate | `chance(refund_permille)`; when it hits, `chance(refund_halves_permille)`, `chance(refund_partial_permille)`, `chance(refund_unnamed_permille)`, `chance(refund_excess_permille)`; one for the amount in the first two rows below; one for each time |

| Case | Amount that comes back |
|---|---|
| in part, `y` at least 2 | `1 + below(y − 1)` |
| not in part, with shipping, `y` at most `MAX_AMOUNT − 2,000` | `y + 1 + below(2,000)` |
| every other | `y` |

An amount `x` in two refunds is `x / 2`, truncated, and the rest, the smaller one first; an amount of 1 cent comes in one (`NC-GYM-CARD-WORLD-772`). Each time is `T + settlement_period_s × 1,000 + below(refund_days_max × 86,400,000)` (`NC-GYM-CARD-WORLD-773`). So a TICK stands between the last clearing and the refund, and the purchase is posted when its refund comes.

A refund is one message of one leg. It is addressed to the account's next REFUND slot in stream order, names the approval unless the third draw hits, and carries the `merchant`, `mcc` and `issuer` of the request (`NC-GYM-CARD-WORLD-774`). What would fall at or after `end` is not written and counted (`NC-GYM-CARD-WORLD-775`). In the total order a refund has rank 9, after reversals (`NC-GYM-CARD-WORLD-776`).

- **No purchase and no limit changes with these settings** (`NC-GYM-CARD-WORLD-778`). With `refund_permille` at 0 the ingress has the bytes of the version 8 world, whatever `refunds_per_account` is (`NC-GYM-CARD-WORLD-777`). Otherwise payments and approvals can differ: a refund lowers a balance, from which a later statement and a credit decision follow.
- **Cardholders pay by the statement** and do not react to a refund. The balance, the minimum and the cent less of §16.2 are those of the statement as it was cut, interest and late fee included, whatever has come back since. One who pays a statement in full after a refund is in credit, which is the commonest way there.
- **Only shipping exceeds a purchase,** and no refund comes before its purchase, so no refund of a generated stream is marked `NOT_POSTED` (`NC-GYM-CARD-WORLD-779`). The misfits come from the edited streams of §17.5.

The digests of the set `refunds`, and of the set mutated with every kind that has a target in it (§17.5), are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-780`, `NC-GYM-CARD-WORLD-781`).

### 17.3 Manifest

A version 9 manifest has `rules_version` 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the 46 lines of versions 2 to 8, and eleven more, so that a well-formed one of version 9 has 104 lines. Seven are parameter lines, directly after `full_cent_permille` (`NC-GYM-CARD-WORLD-796`). With the defaults of `slice` they are:

```
refunds_per_account = 26
refund_permille = 30
refund_halves_permille = 100
refund_partial_permille = 300
refund_unnamed_permille = 100
refund_excess_permille = 20
refund_days_max = 30
```

The others are counts (`NC-GYM-CARD-WORLD-797`). `records_refund` stands directly after `records_reversal`. Directly after `approvals_split` stand `refunds_most_per_account`, the number of `REFUND` records of the account that has most of them, `refunds_unnamed`, those that name no purchase, and `refunds_beyond_range`. `slot_count` is `1 + A × (2 + C + N + F)` (`NC-GYM-CARD-WORLD-798`).

**The count that protects the money.** A reader refuses a manifest whose `refunds_most_per_account` is above its `refunds_per_account` (`NC-GYM-CARD-WORLD-799`). A stream whose maker knows that an account has more refunds than places is thus refused before a record is applied. The count is what the generator wrote. An edited stream keeps the count of its base, so a record that an edit sends beyond the last place reaches the rules, which dead-letter it.

The reader refuses the eleven at another version (`NC-GYM-CARD-WORLD-800`), their absence at versions 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-801`), and values outside §17.1 (`NC-GYM-CARD-WORLD-802`). `to_bytes` writes them at versions 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-803`).

### 17.4 Well-formed streams

W1 to W13, W15 to W21 and W23 to W25 hold for a version 9 stream, with a `REFUND` as a message of one leg (`NC-GYM-CARD-WORLD-805`, `NC-GYM-CARD-WORLD-804`, `NC-GYM-CARD-WORLD-806`, `NC-GYM-CARD-WORLD-807`, `NC-GYM-CARD-WORLD-808`). W11, W13, W20, W21 and W23 to W27 pass over records of a kind that version 9 does not know (`NC-GYM-CARD-WORLD-836`). Two properties are added, by which no other stream is judged (`NC-GYM-CARD-WORLD-811`):

| # | Property |
|---|---|
| W26 | The refunds of each account are addressed to its REFUND slots `0, 1, 2, …` in stream order (`NC-GYM-CARD-WORLD-809`) |
| W27 | Every refund that names an approval names a request of its account with the refund's `merchant`, `mcc` and `issuer`. A clearing of the request stands before a TICK that stands before the refund. The refunds of the request up to this one add up to at most those clearings and 2,000 cents (`NC-GYM-CARD-WORLD-810`) |

W27 does not say that the request was approved, as W23 does not.

### 17.5 Mutation kinds

Version 9 has the 83 kinds of version 8 and eleven more, 94 in all (`NC-GYM-CARD-WORLD-812`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-813`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 84 | `refund_repeated` | refunds | the refund | A copy is inserted directly after the next TICK | none | W4, W10, W26 |
| 85 | `refund_changed` | refunds | the refund | A copy with another amount, the drawn value, is inserted directly after the next TICK | `v = below(MAX_AMOUNT − 1)`; `v + 1` when that is below the amount, else `v + 2` | W4, W10, W26 |
| 86 | `refund_sent_twice` | refunds of an account with fewer refunds than places | the refund | A copy addressed to the account's first unused REFUND slot is inserted directly after the next TICK | none | W4, W10 |
| 87 | `refund_above_purchase` | refunds that name an approval whose clearings before the refund add up to at most `MAX_AMOUNT − 2,100` | the refund | `primary_value` becomes that sum plus `2,001 + v` | `v = below(100)` | W27 |
| 88 | `refund_amount_out_of_range` | refunds | the refund | `primary_value` becomes the drawn value | `below(5)`; offers as 12 | W12 |
| 89 | `refund_before_purchase` | refunds that name an approval | the refund and the request it names | The refund moves to directly before the request, contents unchanged | none | W4, W5, W27 |
| 90 | `refund_of_other_account` | refunds that name an approval, when `A >= 2` | the refund | `approval_slot` becomes the approval with the same number of another account | *other account* | W27 |
| 91 | `refund_beyond_last_place` | refunds | the refund | `domain_id` becomes the slot after the account's last REFUND slot | none | W11 |
| 92 | `refund_payload_nonzero` | refunds | the refund | One of the payload bytes 16 to 63 becomes 1 | `16 + below(48)`, the byte | W3 |
| 93 | `refund_bad_timestamp` | refunds | the refund | `timestamp_ns` becomes the drawn value | `below(4)`; offers as 22 | W5 |
| 94 | `refund_waits_at_barrier` | refunds after which a CHECKPOINT other than the last stands | the refund | The refund moves to directly before the next CHECKPOINT, after the TICK there, contents unchanged | none | W4, W5, W6 |

Their edits are `NC-GYM-CARD-WORLD-818` to `NC-GYM-CARD-WORLD-828`, and what they break is `NC-GYM-CARD-WORLD-829`.

For the kinds 1 to 83 a refund is one more message and its leg one more data record (`NC-GYM-CARD-WORLD-814`). `unknown_kind` offers 12, one above the highest kind (`NC-GYM-CARD-WORLD-815`). Over bases with equal records the kinds 1 to 83 make the same bytes at versions 8 and 9, except `unknown_kind`, `wrong_slot_kind` and `slot_out_of_plan`, which depend on the known kinds or on the length of the table (`NC-GYM-CARD-WORLD-816`). The settings and the counts of §17.3 other than `records_refund` stay as they are (`NC-GYM-CARD-WORLD-817`), and the choice `file` of §8.4 counts refunds as a kind (`NC-GYM-CARD-WORLD-835`).

The set `refunds` has no late request and no advice (§17.1). So, as in `parts` (§15.5), the kinds 54 to 61 and 63 have no target in it and a request for one is refused (§8.1); the other 85 have one.

- **Repeats (84, 85).** The slot has a refund already, and no slot changes (`NC-GYM-CARD-WORLD-830`).
- **Twice under two numbers (86).** Both are credited. The account has the money twice, and nothing marks it but `OVER_REFUNDED` where the purchase had come back in full (`NC-GYM-CARD-WORLD-831`).
- **Misfits (87, 89).** Credited in full and marked: `OVER_REFUNDED` for the first, `NOT_POSTED` for the second (`NC-GYM-CARD-WORLD-832`).
- **Rejected records (88, 90 to 93).** Each is dead-lettered and not credited, with reason 11, but for 91 on the last account, whose slot is outside the table: reason 8 (`NC-GYM-CARD-WORLD-833`).
- **A refund that waits (94).** The barrier's image holds it as received and not credited. No well-formed stream has such a barrier, and only one shows a program that forgets it at a restart (`NC-GYM-CARD-WORLD-834`). The refund is credited one step later than in the base.

### 17.6 Scale and interface

With `V` refunds, `records` of §9 grows by `V`, and `V <= 2 · H`, since a purchase comes back in at most two refunds.

`Rules::V9`, `MUTATION_KINDS` and `mutation_kinds` are in §11. Beside them version 9 adds:

```rust
/// The settings of §17.1, in the order of their lines. `default` gives the defaults but for `refunds_per_account`, which it sets to 0.
pub struct RefundParams { pub refunds_per_account: u32, pub refund_permille: u32, pub refund_halves_permille: u32,
    pub refund_partial_permille: u32, pub refund_unnamed_permille: u32, pub refund_excess_permille: u32, pub refund_days_max: u32 }
impl Rules { /// The settings of §17.1, at versions 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn refunds(&self) -> Option<&RefundParams>; }
impl WorldParams { pub fn refunds() -> Self; pub fn default_refunds_per_account(&self) -> u32; }
// the counts of a manifest: `refund` among the record counts, and beside `approvals_split`
//     pub refunds_most_per_account: u64, pub refunds_unnamed: u64, pub refunds_beyond_range: u64
```

`Rules::of(9)` has the default settings of every section from §2.4 to §2.8, of §15.1, of §16.1 and of §17.1, with 0 for `refunds_per_account`. `Rules::parts` and `Rules::interest` give at version 9 what they give at version 8 (`NC-GYM-CARD-WORLD-770`). The four counts are 0 below version 9.

### 17.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Earliest refund** | One settlement period after the last clearing | Any time after the clearing | A refund in the window of its clearing is legal and settles alike. A well-formed stream has the ordinary order, and the edited streams have the others. |
| **Which clearing a refund follows** | The last one | Any part | A merchant refunds a finished order. A refund between two parts is a case of the examples (RF46). |
| **What a refund is a share of** | What was cleared | What was requested | The merchant gives back what it was paid. |
| **Refunds that the pre-pass counts** | Every attempt that the first draw hits, as if approved | Those of approved purchases | Whether a purchase is approved is known only after the stream is made. The count is too high by a few and never too low. |
| **A set of its own** | `refunds` | Refunds in `parts` | `parts` is a version 7 stream with pinned bytes. |
| **Refunds without a purchase** | Edited streams | A share of the generated ones | A mark in a well-formed stream would make every reader ask whether it is a defect. |

## 18. Rules Version 10

A version 10 world is a version 9 world in which every request says how the card was presented and a few requests are forged (`../rules/front-of-path-design.md`). Everything above that this document says of version 9 holds for it, silences, parts, reversals, interest and refunds included, with what this section adds or changes. The generator knows the key: it plays the card, the shopper's bank and the forger alike.

### 18.1 Parameters

Version 10 parameters, those of versions 12, 13, 14, 15, 16, 17, 18, 20 and 21 among them, have these ten settings beside those of §2.4 to §2.8, §15.1, §16.1 and §17.1, and no other parameters have one (`NC-GYM-CARD-WORLD-854`). None is a run parameter.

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

Two rules join them: `swipe_permille + keyed_permille + contactless_permille <= 1000`, and `authentication_no_result_permille + authentication_failed_permille <= 1000`. A refusal of either names the first of its settings in the order of the table (`NC-GYM-CARD-WORLD-856`). All values are the card year's own. No published figure stands behind one of them, and nothing the pipeline does with such a stream says how often a card is swiped or forged.

`set_rules_version` adds the defaults when it makes version 10 of parameters without the settings (`NC-GYM-CARD-WORLD-851`), changes nothing at version 10 (`NC-GYM-CARD-WORLD-852`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-853`). Values outside the table are refused (`NC-GYM-CARD-WORLD-855`), and those on its bounds are not (`NC-GYM-CARD-WORLD-857`).

### 18.2 The set `presented`

It is `standin` (§2.8) with `rules_version = 10`, the settings of §15.1, §16.1 and §17.1 at their defaults but for `split_permille = 0`, `reversal_permille = 0`, `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0` and `refund_permille = 0`, and these settings (`NC-GYM-CARD-WORLD-859`): `online_permille = 500`, `contactless_permille = 350`, `swipe_permille = 200`, `keyed_permille = 100`, `on_file_permille = 250`, `authentication_permille = 700`, `authentication_no_result_permille = 150`, `authentication_failed_permille = 100`, `forged_permille = 150` and `forged_claim_permille = 250`.

One request in seven is forged, which no real year has. The set is there so that each way to forge meets each situation of stand-in, limits and late fees. It has 4,229 records with 1,500 requests, 224 of them forged and 165 of these refused, so 330 dead letters. The refusals were counted on models that have the rules of version 6 below those of version 10: the set has no part, reversal, interest or refund, and so nothing for versions 7 to 9 to change.

**What the set does not have.** No purchase in it is cleared in parts, taken back or refunded, and no account pays interest. So no named set gives a stream that has a presentation beside a part, a reversal, interest or a refund. A stream of the default settings has them.

What the oracle shows for this stream is the *presentation floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Refused although the credit was there (`NC-GYM-CARD-WORLD-875`) | a refused request in time that is within its account's request limit and not above what is left |
| Refused although the network could have lent (`NC-GYM-CARD-WORLD-876`) | a refused late request that is within all three limits of the network |
| Refused whatever else is wrong (`NC-GYM-CARD-WORLD-877`) | a refused late request above a limit of the network, and a refused one in time at a request limit that is used up |
| A forger is believed (`NC-GYM-CARD-WORLD-878`) | a forged request that is approved by the issuer, and one that is approved by the network |
| Proven and claimed side by side (`NC-GYM-CARD-WORLD-879`) | for each of the two, requests with response 1, with response 6, and approvals that end `CLEARED` and `EXPIRED` |
| Every presentation (`NC-GYM-CARD-WORLD-880`) | an approved request of each of the eight kinds that no rule refuses |
| The cardholder keeps the limit (`NC-GYM-CARD-WORLD-881`) | an approved request in time that would be above its account's request limit if the refused requests since the last cycle close had been counted |
| On the bill (`NC-GYM-CARD-WORLD-882`) | an account with a late fee and a refused request |
| Purchases that never were (`NC-GYM-CARD-WORLD-883`) | an `authentications_failed` above 0 |

The first two lines are the reason for the set. Without them a program that never compares a value passes everything that is run over the stream (`../rules/front-of-path-design.md` §8).

### 18.3 Presentations, failures and forgeries

| Concern | No. | Key | Draws |
|---|---|---|---|
| `SELLS_ONLINE` | 22 | merchant | `chance(online_permille)` |
| `PRESENTATION` | 23 | account, key day, candidate | `below(1000)`; `chance(authentication_permille)`; `below(1000)` |
| `FORGERY` | 24 | account, key day, candidate | `chance(forged_permille)`; `chance(forged_claim_permille)`; `below(4)`; `next()` |

They are drawn from in worlds of version 10 or higher only, and all draws of a row are made whatever the first one says.

**A genuine request** (`NC-GYM-CARD-WORLD-860`, `NC-GYM-CARD-WORLD-861`). With `w` the first draw of `PRESENTATION`:

- At a merchant that does not sell online it is a swipe when `w` is below `swipe_permille`, typed when it is below the sum of that and `keyed_permille`, contactless when it is below the sum of the three, and otherwise a chip.
- At one that does, it is a card on file when `w` is below `on_file_permille`, and otherwise a checkout. When the second draw misses, no authentication is tried. When it hits, the third draw `r` says what came of it: failed when `r` is below `authentication_failed_permille`, no result when it is below the sum of that and `authentication_no_result_permille`, and otherwise success.

It carries the evidence that `../rules/front-of-path-design.md` §3 asks of its kind, with the value of §4 there, on both legs (`NC-GYM-CARD-WORLD-862`).

**An authentication that failed ends the checkout.** Nobody pays, so the attempt becomes no request. It writes no record and uses no request number, and the account's next request has the number that this one would have had (`NC-GYM-CARD-WORLD-863`). The manifest counts these attempts in `authentications_failed` (`NC-GYM-CARD-WORLD-864`). Nothing else shows them. An attempt is judged so only when it is not forged.

**A forged request** (`NC-GYM-CARD-WORLD-865`) is an attempt for which the first draw of `FORGERY` hits. It keeps its account, time, merchant and amount. A forger poses as the best that the merchant takes: a checkout that was confirmed at a merchant that sells online, a chip elsewhere. When the second draw hits, the request steps down and only claims (`NC-GYM-CARD-WORLD-866`). Otherwise the third draw says what is wrong with it, with `r` the fourth draw (`NC-GYM-CARD-WORLD-867`):

| Third draw | What the request carries |
|---|---|
| 0 | the value of a genuine request that differs from this one in the amount alone, which is `1 + (r mod 100)` cents higher there |
| 1 | the invented value `r`, least significant byte first |
| 2 | no value |
| 3 | a contradiction: a card on file at a merchant that sells online, a swipe elsewhere, each with the invented value `r` |

An invented value could be right by accident, once in 2^64 requests. The generator compares the two and then takes `r + 1` instead (`NC-GYM-CARD-WORLD-868`).

**A clearing, a reversal, an advice or a refund** says nothing of the presentation: its payload is that of version 9 (`NC-GYM-CARD-WORLD-869`).

**What stays put.** No setting changes an attempt. With `forged_permille` and `authentication_failed_permille` at 0 the ingress is that of the version 9 world but for payload bytes `20..32` and the CRC of the authorization legs (`NC-GYM-CARD-WORLD-870`). With a forgery or a failure this ends at the first one: a refused request leaves credit for the next, and a failure moves the request numbers. A refused request keeps the number it was written with, so the account's accepted requests have a gap there.

The digests of `presented`, and of `presented` mutated with each of the kinds 1 to 64 and 95 to 105 once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-873`, `NC-GYM-CARD-WORLD-874`).

### 18.4 Manifest

A version 10 manifest has `rules_version` 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 or 21, the 57 lines of versions 2 to 9, and thirteen more, so that a well-formed one of version 10 has 117 lines. The ten settings stand directly after `refund_days_max`, in the order of §18.1 (`NC-GYM-CARD-WORLD-884`). With the defaults they are:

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

Three counts stand directly after `refunds_beyond_range` (`NC-GYM-CARD-WORLD-885`): `authentications_failed`, `requests_forged`, the forged requests that were written, and `requests_forged_claimed`, those among them that only claim. No record says that a request was forged. For a claim this number is the only trace, and `requests_forged − requests_forged_claimed` is what `check` compares with the stream (W28).

The key is not in the manifest. It is a constant of the rules, and a manifest that named another could not be obeyed.

The reader refuses the thirteen at another version (`NC-GYM-CARD-WORLD-886`), their absence at versions 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-887`), values outside §18.1 and a `requests_forged_claimed` above `requests_forged` (`NC-GYM-CARD-WORLD-888`). `to_bytes` writes them at versions 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-890`).

### 18.5 Well-formed streams

The properties of a version 9 stream hold for one of version 10 with two readings. The payload bytes that W3 wants to be zero on an authorization leg are 22, 23 and 32 to 63 (`NC-GYM-CARD-WORLD-891`). W21, W23 and W24 compare a leg with its request and not with the presentation there (`NC-GYM-CARD-WORLD-892`). W9 compares the whole payload of the two legs, the presentation included. One property is added, and no stream of a lower version is judged by it (`NC-GYM-CARD-WORLD-895`):

| # | Property |
|---|---|
| W28 | Every authorization leg has an entry mode from 1 to 6, `evidence` of at most 5, and no value where `evidence` says there is none. The number of requests whose `AUTH_DECIDE` leg is refused is `requests_forged − requests_forged_claimed`. No clearing, no reversal and no advice stands after such a leg with its `approval_slot` (`NC-GYM-CARD-WORLD-893`, `NC-GYM-CARD-WORLD-894`) |

A refund that names a refused request breaks W27, since no clearing of the request stands before it.

W28 is the one property for which `check` needs the key. It is a statement about each record and not about the rules of an account, so `check` still needs no oracle.

**What `check` does not see.** It does not see that a claim was forged, that a genuine request was stepped down to a claim (kind 98), or that `authentications_failed` is wrong. No record says any of the three.

### 18.6 Mutation kinds

Version 10 has the 94 kinds of version 9 and eleven more, 105 in all (`NC-GYM-CARD-WORLD-896`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-897`). The columns are those of §8.3. An edit of a request is made on both legs alike, but for kind 104. "Proven", "claimed" and "refused" are said of the `AUTH_DECIDE` leg:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 95 | `evidence_bit_changed` | proven requests | the request | One bit of `evidence_value` is inverted: bit `v mod 8` of its byte `v / 8` | `v = below(64)` | W28 |
| 96 | `evidence_borrowed` | proven requests before which another proven request of their account stands | the request | `evidence_value` becomes that of the nearest such request | none | W28 |
| 97 | `evidence_removed` | proven requests | the request | Bit 0 of `evidence` and `evidence_value` become zero | none | W28 |
| 98 | `evidence_stepped_down` | proven requests | the request | A checkout stays one, without authentication, and any other becomes a swipe; `evidence` and `evidence_value` become zero | none | none |
| 99 | `amount_above_evidence` | proven requests below `MAX_AMOUNT` | the request | The amount rises by one cent | none | W21 where it is advised, W28 |
| 100 | `merchant_beside_evidence` | proven requests | the request | `merchant` becomes the next number, or 0 after the last | none | W13 where that merchant has another category, W23 where it is cleared, W24 where a reversal names it, W27 where a refund names it, W28 |
| 101 | `category_beside_evidence` | proven requests | the request | `mcc` becomes 5411, or 5812 when it is 5411 | none | W13 where another leg names the merchant, W23 where it is cleared, W24 where a reversal names it, W27 where a refund names it |
| 102 | `presentation_contradicts` | requests that are not refused | the request | `entry_mode` and `evidence` become the drawn pair, and `evidence_value` the correct one for it when bit 0 is set, else zero | `below(25)`; offers the 25 contradictions of `../rules/front-of-path-design.md` §3, by mode and then by `evidence` | W28 |
| 103 | `presentation_malformed` | requests | the request | One payload byte gets a value that no leg may have | `below(9)`; offers byte 20 with 0, 7, 255; byte 21 with 6, 8, 128; byte 22, 23 and 32 with 1 | W28 for the first six, W3 for the last three; W28 for these too where the request is a refused one |
| 104 | `presentation_legs_differ` | proven requests | the request | Bit 0 of the first byte of `evidence_value` is inverted on the `AUTH_RECORD` leg alone | none | W9 |
| 105 | `refused_request_corrected` | refused requests | the request | A copy of both legs with the correct evidence of a confirmed checkout, for the modes 5 and 6, or of a chip is inserted directly after the request | none | W9 |

The edits are, in the order of the table, `NC-GYM-CARD-WORLD-900`, `NC-GYM-CARD-WORLD-901`, `NC-GYM-CARD-WORLD-902`, `NC-GYM-CARD-WORLD-903`, `NC-GYM-CARD-WORLD-904`, `NC-GYM-CARD-WORLD-905`, `NC-GYM-CARD-WORLD-906`, `NC-GYM-CARD-WORLD-907`, `NC-GYM-CARD-WORLD-908`, `NC-GYM-CARD-WORLD-909`, `NC-GYM-CARD-WORLD-910`, the targets `NC-GYM-CARD-WORLD-899`, and what they break is `NC-GYM-CARD-WORLD-911`. The settings and the three counts stay as they are (`NC-GYM-CARD-WORLD-898`), and `orphan_clearing` gives its clearing the first 16 payload bytes of the request, as at the versions from 6 on (`NC-GYM-CARD-WORLD-538`).

The set `presented` has no purchase cleared in parts, no reversal, no refund and no rate other than 0. So `parts_exchanged` (69) and the kinds 72 to 79 and 83 to 94 have no target in it, and a request for one is refused (§8.1); the other 84 have one. The digest of §3.4 is taken over the kinds 1 to 64 and 95 to 105.

- **Refused (95, 96, 97, 99, 100, 102).** The base answers the request. In this stream both of its legs are dead letters and nothing of it reaches the account (`NC-GYM-CARD-WORLD-912`). Kind 95 has 64 applications that differ, one for each bit.
- **Believed (98, 101).** No program can notice these. The base and this stream differ in `presentation` alone for kind 98, and in the category that the approval keeps for kind 101 (`NC-GYM-CARD-WORLD-913`).
- **Rejected (103).** Both legs are dead letters, as malformed ones. Where the request was refused already, they are so in the base as well (`NC-GYM-CARD-WORLD-914`).
- **Two legs, two stories (104).** The request is answered as in the base, and its record leg is a dead letter. The approval has no record leg (`NC-GYM-CARD-WORLD-915`).
- **Corrected (105).** The genuine message finds its number free and is answered like any other (`NC-GYM-CARD-WORLD-916`).

For kind 102 the correct value matters: a program that compares the value and does not look at the pair passes a stream in which contradictions carry wrong values.

### 18.7 Scale and interface

The number of records does not change with the settings but for the requests that a failure leaves out, and for the clearings and advices that a refused request does not get.

```rust
/// The settings of §18.1, in the order of their lines. `default` gives the defaults.
pub struct FrontParams {
    pub online_permille: u32, pub contactless_permille: u32, pub swipe_permille: u32, pub keyed_permille: u32, pub on_file_permille: u32,
    pub authentication_permille: u32, pub authentication_no_result_permille: u32, pub authentication_failed_permille: u32,
    pub forged_permille: u32, pub forged_claim_permille: u32,
}
impl Rules { /// The settings of §18.1, at versions 10, 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn front(&self) -> Option<&FrontParams>; }
impl WorldParams { pub fn presented() -> Self; }
// the counts of a manifest, beside `refunds_beyond_range`
//     pub authentications_failed: u64, pub requests_forged: u64, pub requests_forged_claimed: u64
```

`Rules::of(10)` has the settings of `Rules::of(9)` (§17.6) and the default settings of §18.1 (`NC-GYM-CARD-WORLD-858`). `WorldParams::lines` has the ten settings after those of version 9 (`NC-GYM-CARD-WORLD-889`). The three counts are 0 below version 10.

The generator asks module `wire` for the evidence value (`../engine/engine-design.md` §14.4), the function that `card.edge` compares with. A mistake there would be made on both sides and stay unseen. The oracle has a hash of its own, and it finds such a mistake in two ways. It is the model in the loop (§4.5), whose dead letters have to be the legs that the generator has made to be refused, and no others. When it takes such a leg, `generate_with` fails with exit 70 (`NC-GYM-CARD-WORLD-871`), and when it dead-letters a genuine one, likewise (`NC-GYM-CARD-WORLD-053`). A test compares the number of dead letters with the manifest as well (`NC-GYM-CARD-WORLD-872`).

### 18.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **A failed authentication** | No request, and a count in the manifest | A request that says "failed"; a record of its own | The shop does not ask for the money of a purchase it did not make. A record would be one that no operator acts on |
| **Who sells online** | A property of the merchant | A draw for each request | A shop has a terminal or a page. Both at one merchant would add nothing that a rule reads |
| **Forged requests in the default** | Five in a thousand | None | A default without one would leave the check untested in every stream made without thinking of it |
| **Where the forger's amounts come from** | The attempts of the cardholder | Purchases of the forger's own, beside them | The attempts stay the same as at the other versions. Given up: a forgery takes the place of a purchase of the cardholder, who then has one fewer |
| **Checking W28 with the key** | `check` computes values | `check` compares counts from the manifest alone | The count of refused requests is the one promise of a generated stream that this version adds, and a file that breaks it should not pass |
| **A downgrade in the mutations** | Kind 98, which breaks no property | Left out | What no one can notice should be shown, not only said |

## 19. Rules Version 11

A version 11 world is a version 10 world in which cardholders object to what they were charged (`../rules/disputes-design.md`). Everything above that this document says of version 10 holds for it, refunds and forgeries included, with what this section adds.

### 19.1 Parameters

Parameters of version 11 and higher have these four settings beside those of version 10, and no other parameters have one (`NC-GYM-CARD-WORLD-942`). `disputes_per_account` is the run parameter `D`; the rules read none of the others.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `disputes_per_account` | 8 | `0 … 65,535` | Places for claims of an account |
| `dispute_permille` | 20 | `0 … 1000` | Posted parts per 1,000 that are claimed |
| `missing_payment_permille` | 2 | `0 … 1000` | Payments per 1,000 that the cardholder sent and nobody credited, and that are claimed |
| `verdict_weights` | 4, 1, 3, 1, 1 | 5 weights from 0, not all 0 | Of 10 claims: found wrong, found wrong in part, denied, withdrawn, never answered |

The numbers are the card year's own invention and describe no issuer. `set_rules_version` adds the defaults when it makes version 11 of parameters without them, with those of §2.4 to §2.8, §15.1, §16.1, §17.1 and §18.1 that are missing, changes nothing at version 11 and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-943`, `NC-GYM-CARD-WORLD-944`). Values outside the table are refused (`NC-GYM-CARD-WORLD-945`).

**The set `disputes`** is `interest` (§16.1) with `rules_version = 11`, `disputes_per_account = 40`, `dispute_permille = 60`, `missing_payment_permille = 60` and `verdict_weights` 4, 2, 3, 1, 2, and with the settings of §17.1 and §18.1 at their defaults (`NC-GYM-CARD-WORLD-941`). It is small enough to be compared at every barrier.

What the oracle shows for this stream is the *disputes floor*. It stays when the values of the set change (`NC-GYM-CARD-WORLD-946`):

| Situation | What there is |
|---|---|
| Endings | a dispute in each of the states 1 to 6 |
| Charges | a late fee that comes back, and interest that does |
| Late | a credit two statements or more after the first that showed the amount |
| Grace | a denied dispute of an account that had grace at the notice, and a statement that kept grace although an amount was withheld |
| A payment | a payment not credited that is found so |
| Parts | a dispute of a part that is not the first, and two disputes of one purchase |
| 29 February | a dispute whose time to answer contains it |
| Both sides of the last day | a verdict on it, and one after it |
| A credit balance | an account that owes nothing after a credit |

### 19.2 Claims, payments and verdicts

| Concern | No. | Key | Draws |
|---|---|---|---|
| `DISPUTE` | 25 | account, request number, part | `below(1000)`; when the part is claimed `below(2)` for the reason 1 or 3, `below(4)`, `below(60)`, and `below(x)` when the second was 0 |
| `VERDICT` | 26 | account, number of the claim | `weighted(verdict_weights)`; `below(1000)` for the edge; `below(2)` or `below(n)` for the day; `below(x)` |
| `MISSING` | 27 | account, closing day | `below(1000)`; when the payment is missing `below(10)` |

- **A claim of a part** of `x` cents comes 1 to 60 days after the part, at the same time of the day, about all of it or, in one of four cases, about `1 + below(x)` cents (`NC-GYM-CARD-WORLD-947`), but never about more than the refunds and the claims of the purchase that were written with an earlier time leave of what is posted. Where they leave nothing, there is no claim. It names the day of the part and the statement that shows it. Claims of an account take its places in the order of their times. A part whose claim would come after the range has none.
- **A payment that nobody credited** is one that §4.5 would write. It is left out, and 1 to 10 days after its time a claim with `reason` 4 names its day, its amount and the statement after the one it was for (`NC-GYM-CARD-WORLD-948`).
- **A verdict** comes on one of the days from the claim to the last day, or with `edge_permille` in the last millisecond of the last day or in the first after it (`NC-GYM-CARD-WORLD-949`). A finding in part is `1 + below(x)` of the claimed amount. For the fifth weight there is none.
- **Who pays in full** leaves out what is in dispute: the amount of §16.2 is taken from the new balance less the disputed amounts of the open disputes that the statement shows (`NC-GYM-CARD-WORLD-950`). The other behaviours do not change.
- **Too few places** for the busiest account are found when its claims have been made, and `generate` refuses with a message that names `disputes_per_account` (`NC-GYM-CARD-WORLD-952`).

Claims stand behind all other records with their timestamp and verdicts behind the claims (§5.1, `NC-GYM-CARD-WORLD-969`). The reference model gets `disputes_per_account` (`NC-GYM-CARD-WORLD-971`).

With `dispute_permille` and `missing_payment_permille` at 0 the ingress has the bytes of the version 10 world (`NC-GYM-CARD-WORLD-953`). The digests of the set `disputes`, and of the set mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-954`).

### 19.3 Manifest

A version 11 manifest has `rules_version = 11`, the lines of version 10, and seven more, so that a well-formed one has 124 lines. Four are parameter lines, directly after `forged_claim_permille` (`NC-GYM-CARD-WORLD-955`, `NC-GYM-CARD-WORLD-974`). With the defaults they are:

```
disputes_per_account = 8
dispute_permille = 20
missing_payment_permille = 2
verdict_weights = 4,1,3,1,1
```

Its counts have three lines more: `records_dispute_claim` and `records_dispute_verdict` directly after `records_refund`, and `disputes_most_per_account`, the number of claims of the account that has most of them, directly after `requests_forged_claimed` (`NC-GYM-CARD-WORLD-956`). `to_bytes` writes the seven at versions 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-972`). `slot_count` is `1 + A × (2 + C + N + F + D)` (`NC-GYM-CARD-WORLD-951`).

The reader refuses these lines at another version, their absence at versions 11, 12, 13, 14, 15, 16, 17, 18, 20 and 21, and values outside §19.1 (`NC-GYM-CARD-WORLD-957`). It refuses a manifest whose `disputes_most_per_account` is above its `disputes_per_account` (`NC-GYM-CARD-WORLD-958`): a stream whose maker knows that an account has more claims than places does not start. The count is what the generator wrote. An edited stream keeps the count of its base, so a claim that an edit sends beyond the last place reaches the rules, which dead-letter it.

### 19.4 Well-formed streams

The properties of a version 10 stream hold for one of version 11, with these readings:

- W1 counts categories 9 and 10 as `records_dispute_claim` and `records_dispute_verdict` (`NC-GYM-CARD-WORLD-966`).
- W3 and W4 cover the records of the two kinds (`NC-GYM-CARD-WORLD-959`) and hold for every other as at version 10 (`NC-GYM-CARD-WORLD-967`).
- W9 knows a message of one claim and one of one verdict (`NC-GYM-CARD-WORLD-968`).
- W15 has the two last ranks of §5.1 for them (`NC-GYM-CARD-WORLD-969`).
- W11, W13, W20, W21 and W23 to W28 pass over them (`NC-GYM-CARD-WORLD-970`).

There are two properties more (`NC-GYM-CARD-WORLD-960`, `NC-GYM-CARD-WORLD-961`):

| # | Property |
|---|---|
| W29 | A claim with `reason` 1 or 3 names a part that stands before it, with its day, the statement that shows it and at most its amount. One with `reason` 4 names a day that is not after its own, and the statement that has the payments of that day. No claim is refused, and none is about less than it says |
| W30 | A verdict stands after its claim and is the only one for it |

### 19.5 Mutation kinds

Version 11 has the 105 kinds of version 10 and ten more, 115 in all (`NC-GYM-CARD-WORLD-962`), which have no target in a stream of a lower version. Kinds that choose any message or a data record choose among claims and verdicts too (`NC-GYM-CARD-WORLD-975`), and `mutate` carries the settings and `disputes_most_per_account` of its base unchanged (`NC-GYM-CARD-WORLD-973`). The columns are those of §8.3:

| No. | Kind | Targets | Edit | Breaks |
|---|---|---|---|---|
| 106 | `claim_repeated` | claims | A copy directly after the next TICK | W4 |
| 107 | `claim_repeated_other_amount` | claims | A copy with one cent more, 1 for 99,999,999, directly after the next TICK | W4 |
| 108 | `claim_beyond_places` | claims | `domain_id` becomes that of the same place of the next account, or `slot_count` for the last account | W3 |
| 109 | `claim_reason_unknown` | claims | `reason` becomes 2 | W3 |
| 110 | `claim_part_unknown` | claims with `reason` 1 or 3 | `part` becomes 31 | W29 |
| 111 | `claim_day_after` | claims | `posted_day` rises by 1 | W29 |
| 112 | `claim_above_posting` | claims with `reason` 1 or 3 | The amount becomes 99,999,999 | W29 |
| 113 | `verdict_repeated_other` | verdicts | A copy with the next verdict, 1 after 3, directly after the next TICK | W4 |
| 114 | `verdict_before_claim` | verdicts | The verdict is moved directly before its claim | W30 |
| 115 | `verdict_lost` | verdicts | The verdict is removed | nothing |

Each kind makes the edit of its row and no other (`NC-GYM-CARD-WORLD-963`), and breaks what the last column says (`NC-GYM-CARD-WORLD-964`). A claim whose record is dead-lettered (108, 109) leaves its verdict without a claim, which breaks W30 as well. What the kinds do to a table is in `NC-GYM-CARD-WORLD-965`: a repeated leg changes a bit of `legs` alone; a claim that names another part or posting day ends in state 8 or is taken in with the wrong day; an amount above the posting is cut down to what is left; a verdict before its claim counts; and a lost verdict makes the dispute lapse where its last day is within the range.

### 19.6 Interface

```rust
// `Rules::V11`, `MUTATION_KINDS` and `mutation_kinds` are in §11.
pub struct DisputeParams { pub disputes_per_account: u32, pub dispute_permille: u32, pub missing_payment_permille: u32, pub verdict_weights: [u32; 5] }
impl Rules { pub fn disputes(&self) -> Option<&DisputeParams>; }
impl WorldParams { pub fn disputes() -> Self; }
// the count of a manifest, beside `requests_forged_claimed`
//     pub disputes_most_per_account: u64
```

### 19.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What is claimed** | A share of the posted parts | A share of the accounts | Most accounts then have several claims, and disputes meet each other. |
| **A missing payment** | One that is left out of the stream | A claim of a payment that never was | The account then misses a statement that it meant to pay, which is what the rule is for. |
| **`disputes_most_per_account`** | A line of the manifest | A count by the program that runs the stream | A program would have to read the whole stream before its first record. |
| **The same money claimed twice** | Not generated | A second claim after a denial | The worked examples and the streams of the models have it. |

## 20. Rules Version 12

A version 12 world is a version 11 world in which most accounts have tokens or a virtual card, and requests carry their numbers (`../rules/tokens-design.md`). Everything above that this document says of version 11 holds for it, silences, parts, reversals, interest, refunds, forgeries and disputes included, with what this section adds or changes.

### 20.1 Parameters

Version 12 parameters have these seven *credential settings* beside those of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1 and §19.1, and no other parameters have one (`NC-GYM-CARD-WORLD-984`). None is a run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `wallet_permille` | 600 | `0 … 1000` | Accounts per 1,000 with a first token, in a device wallet |
| `second_token_permille` | 400 | `0 … 1000` | The same, with a second token, in a merchant's file or for online checkouts |
| `virtual_card_permille` | 200 | `0 … 1000` | The same, with a virtual card |
| `credential_spread_days` | 28 | `1 … 366` | Days from the start of the run over which the issues are spread |
| `credential_ended_permille` | 50 | `0 … 1000` | Numbers per 1,000 that are ended by a record |
| `number_use_permille` | 700 | `0 … 1000` | Requests per 1,000 that carry a number where one fits |
| `number_misuse_permille` | 10 | `0 … 1000` | Requests per 1,000 that carry a number whether or not it fits |

All values are the card year's own; no published figure stands behind one. `set_rules_version` adds the defaults when it makes version 12 (`NC-GYM-CARD-WORLD-981`), changes nothing at version 12 (`NC-GYM-CARD-WORLD-982`) and removes the settings when it makes a lower version (`NC-GYM-CARD-WORLD-983`). Values outside the table are refused (`NC-GYM-CARD-WORLD-985`), and so are accounts that need a ninth digit, under the name that the run parameter `I` has in a manifest (`NC-GYM-CARD-WORLD-986`).

### 20.2 The set `credentialed`

It is `presented` (§18.2) with `rules_version = 12`, the settings of §19.1 at their defaults but for `disputes_per_account = 0`, `dispute_permille = 0` and `missing_payment_permille = 0`, `merchants = 8`, `on_file_permille = 400`, `forged_permille = 100` and these settings (`NC-GYM-CARD-WORLD-988`): `wallet_permille = 900`, `second_token_permille = 900`, `virtual_card_permille = 900`, `credential_spread_days = 20`, `credential_ended_permille = 300`, `number_use_permille = 800` and `number_misuse_permille = 200`.

No real year is like that. The set is there so that each control meets each situation of stand-in, limits and forgeries. With few merchants an account comes back to the one that its token or its virtual card is locked to. It has 3,875 records with 1,480 requests, 993 of them with a number; 46 numbers are issued and 7 ended by a record. From `presented` it has the settings of versions 7 to 9 with which nothing is cleared in parts, taken back or refunded and no account pays interest, so that no named set has a number beside one of the four.

What the oracle shows for this stream is the *credential floor*. It stays when the values of the set change:

| Situation | What there is |
|---|---|
| Refused although the credit was there (`NC-GYM-CARD-WORLD-1003`) | requests in time with response 9 that are within the credit and the request limit, by a token and by a virtual card, and one with response 10 that is within the credit |
| Refused although the network could have lent (`NC-GYM-CARD-WORLD-1004`) | a late request with response 9 that is within all three limits of the network, and a late one by a virtual card with response 7 that is |
| Every reason for 9 (`NC-GYM-CARD-WORLD-1005`) | requests by a token that was never issued, has ended, came in another entry mode, or, for a stored one, at another merchant; and by a virtual card that was never issued, has ended, or came at a terminal |
| Both reasons for 10 (`NC-GYM-CARD-WORLD-1006`) | a request at another merchant than the card's, and one above what is left on it |
| Every kind is used (`NC-GYM-CARD-WORLD-1007`) | an approved request under each of the seven kinds, and a late one with response 6 by a token |
| The money stays gone (`NC-GYM-CARD-WORLD-1008`) | an approval by a virtual card that ends `CLEARED`, and one that ends `EXPIRED` |
| What uses nothing (`NC-GYM-CARD-WORLD-1009`) | a request by a virtual card with response 2, and a refused request, two dead letters, whose number is good |
| The month is over (`NC-GYM-CARD-WORLD-1010`) | a token and a virtual card that a settlement step ends |

### 20.3 Numbers in the stream

| Concern | No. | Key | Draws |
|---|---|---|---|
| `HOLDS` | 28 | account, class | `chance(share)`; `below(credential_spread_days × 86,400,000)`; `below(4)`; `below(M + 1)`; `below(300)`; `chance(credential_ended_permille)`; `below(DAYS × 86,400,000)` |
| `SHOWS` | 29 | account, key day, candidate | `chance(number_use_permille)`; `chance(number_misuse_permille)`; `below(3)` |

They are drawn from in worlds of version 12 or higher only, and all draws of a row are made whatever the first one says. `share` is the setting of the class: `wallet_permille` for 1, `second_token_permille` for 2, `virtual_card_permille` for 3. `M` is the number of calendar months that the days of the run touch.

**What an account holds** (`NC-GYM-CARD-WORLD-989`). When the first draw of `HOLDS` hits, the number is issued at the start of day 0 plus the second draw, in milliseconds. With `w` the third draw, the kind is 1 for class 1, `2 + (w mod 2)` for class 2 and `4 + w` for class 3. The fourth draw is the last good month; the greatest one is the month after the run. The limit of a virtual card is `100 × (1 + v)` with `v` the fifth draw, and ten times that for the reusable kinds 4 and 6; at version 20 the factor is a setting (§28.1).

**A kind with a merchant** takes the merchant of the account's first attempt that could use it: a card on file for kind 2, and typed, a card on file or a checkout for 6 and 7. An account without such an attempt gets the kind without a merchant in its place: 3 for 2, 4 for 6 and 5 for 7 (`NC-GYM-CARD-WORLD-990`). An attempt is meant here as §4 draws it, before anybody has answered.

**An end** follows when the sixth draw hits and the seventh, in milliseconds from the start of day 0, is greater than the second (`NC-GYM-CARD-WORLD-991`). A single-use card that is used and a month that is over need no record.

**Where the records stand** (`NC-GYM-CARD-WORLD-992`). A `CREDENTIAL` stands before the first record of the version 11 stream that has a later timestamp, and after those with the same one; claims and verdicts stand behind it (§5.1). Among themselves they are ordered by time, account, class, and the issue before the end. Each has a message number of its own, and the later messages move up. One that falls behind the last day is left out.

**What a request carries** (`NC-GYM-CARD-WORLD-993`). An attempt keeps its account, time, merchant, amount and entry mode, whoever makes it:

- When the second draw of `SHOWS` hits, it carries the number of class `1 + w`, with `w` the third, whether or not the account holds it. That is where the numbers come from that are not good.
- Otherwise, when the first draw hits, it carries one of the numbers that the account holds, now or at another time, and whose kind fits the entry mode, and for kind 2 the merchant: the one at place `w mod n` among the `n` that do, in the order of their classes. When none does, it carries none.
- Otherwise it carries none.

Whether a number has been issued yet, has ended or has money left is not looked at. Cardholders do not look either, and the answers are the matter of the test.

The evidence value is made for the leg as it is, the number included, and each forgery of §18.3 is wrong for the leg as it is (`NC-GYM-CARD-WORLD-994`). Clearings, reversals, advices and refunds carry no number.

**What stays put.** With the three shares and `number_misuse_permille` at 0 the ingress is that of the version 11 world, byte for byte (`NC-GYM-CARD-WORLD-995`). With numbers this ends at the first refusal for one.

The generator makes numbers with module `wire`, the function that `card.edge` compares with. The oracle has its own. When it dead-letters a record other than a leg that is meant to be refused, `generate_with` fails (`NC-GYM-CARD-WORLD-053`).

The digests of `credentialed`, and of `credentialed` mutated with each of the kinds 1 to 64, 95 to 105 and 116 to 124 once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-997`). `mutate` carries the settings and the three counts of its base unchanged (`NC-GYM-CARD-WORLD-996`).

### 20.4 Manifest

A version 12 manifest has `rules_version` 12, 13, 14, 15, 16, 17, 18, 20 or 21, the lines of version 11, and eleven more, so that a well-formed one of version 12 has 135 lines. The seven settings stand directly after `verdict_weights`, in the order of §20.1 (`NC-GYM-CARD-WORLD-998`). `records_credential`, the number of `CREDENTIAL` records, stands directly after `records_dispute_verdict`. Three counts stand directly after `disputes_most_per_account` (`NC-GYM-CARD-WORLD-999`): `credentials_issued` and `credentials_ended`, the `CREDENTIAL` records with action 1 and 2, and `requests_numbered`, the requests that carry a number. The reader refuses the eleven at another version, their absence at versions 12, 13, 14, 15, 16, 17, 18, 20 and 21, and values outside §20.1 (`NC-GYM-CARD-WORLD-1000`), and `to_bytes` writes them at versions 12, 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1020`).

No limit, lock or month is in the manifest. The records say them.

### 20.5 Well-formed streams

The properties of a version 11 stream hold for one of version 12, with these readings:

- W1 counts category 12 as `records_credential` (`NC-GYM-CARD-WORLD-1017`).
- W3 allows category 12, and a `secondary_value` on a `CREDENTIAL` and on an authorization leg (`NC-GYM-CARD-WORLD-1001`).
- W9 knows a message of one `CREDENTIAL`, and the two legs of a request agree in `secondary_value` as well (`NC-GYM-CARD-WORLD-1018`).
- W11 holds for the `domain_id` of a `CREDENTIAL`, which is an AUTH slot; W13, W20, W21 and W23 to W28 pass over the record (`NC-GYM-CARD-WORLD-1024`). Whose number it carries is a matter of W31.
- W15 has one rank more, the tenth, for a `CREDENTIAL`, ordered by account, class and action (`NC-GYM-CARD-WORLD-1019`).

One property is added, and no stream of a lower version is judged by it (`NC-GYM-CARD-WORLD-1002`):

| # | Property |
|---|---|
| W31 | Every `CREDENTIAL` has the form of `../rules/tokens-design.md` §3.2, and every `secondary_value` on an authorization leg is 0 or a number of class 1 to 3 of its account. For each account and class there is at most one issue, and at most one end, which stands after it. `credentials_issued`, `credentials_ended` and `requests_numbered` are what the records say |

**What `check` does not see.** It does not see that a request carries a number that is not good, or that one was left out where it fits. Both are part of a year, and only the manifest's settings say how often.

### 20.6 Mutation kinds

Version 12 has the 115 kinds of version 11 and nine more, 124 in all (`NC-GYM-CARD-WORLD-1011`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1012`). The columns are those of §8.3. An edit of a request is made on both legs alike, but for kind 120. Where a leg had the correct evidence value before, it has the correct one for its new number after, but for kind 119 (`NC-GYM-CARD-WORLD-1013`). What each breaks is `NC-GYM-CARD-WORLD-1023`, and kinds that choose any message or a data record choose among the `CREDENTIAL` records too (`NC-GYM-CARD-WORLD-1022`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 116 | `number_digit_changed` | requests with a number | the request | The check digit rises by one, from 9 to 0 | none | W31 |
| 117 | `number_of_the_card` | requests with a number | the request | `secondary_value` becomes the number of class 0 of the account | none | W31 |
| 118 | `number_left_out` | requests with a number | the request | `secondary_value` becomes 0 | none | W31 |
| 119 | `number_exchanged` | requests with a number | the request | `secondary_value` becomes the account's number of the next class, 1 after 3; `evidence_value` stays | none | W28 where the evidence was correct |
| 120 | `number_legs_differ` | requests with a number | the request | `secondary_value` becomes 0 on the `AUTH_RECORD` leg alone | none | W9 |
| 121 | `credential_left_out` | issues | the record | The record is taken out | none | W10, W31 |
| 122 | `credential_repeated` | issues | the record | A copy stands directly behind it | none | W9, W31 |
| 123 | `credential_ended_first` | issues | the record | An end of the same number, with the same timestamp and message number, stands directly before it | none | W9, W31 |
| 124 | `credential_malformed` | issues | the record | One field gets a value that it may not have there | `below(8)`; offers payload byte 0 with 0 and 3, byte 1 with 0, byte 2 with 128, the bytes 3, 7 and 8 with 1, and the AUTH slot of the next account, the first after the last | W3 for bytes 3 and 8, W31 |

What each does to the answers (`NC-GYM-CARD-WORLD-1014`, `NC-GYM-CARD-WORLD-1015`, `NC-GYM-CARD-WORLD-1016`):

- **Rejected (116, 117, 124).** Both legs of the request, or the one record, are dead letters with reason 11. For 124 the number was then never issued.
- **By the card itself (118).** The request is judged without a control. It is approved where the credit allows it.
- **Refused (119).** The value was made for another number, and both legs are dead letters (`NC-GYM-CARD-WORLD-1025`). A request that claims is judged by the other number.
- **Unseen (120).** The table is the base's, byte for byte: the answer comes from the decision leg.
- **Never issued (121), ended for good (123).** Each later request by that number gets 9.
- **Repeated (122).** The table is the base's, byte for byte.

### 20.7 Interface

`Rules::V12`, `MUTATION_KINDS` and `mutation_kinds` are in §11. Beside them version 12 adds:

```rust
/// The settings of §20.1, in the order of their lines. `default` gives the defaults.
pub struct CredentialParams {
    pub wallet_permille: u32, pub second_token_permille: u32, pub virtual_card_permille: u32, pub credential_spread_days: u32,
    pub credential_ended_permille: u32, pub number_use_permille: u32, pub number_misuse_permille: u32,
}
impl Rules { /// The settings of §20.1, at versions 12, 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn credentials(&self) -> Option<&CredentialParams>; }
impl WorldParams { pub fn credentialed() -> Self; }
// the counts of a manifest, beside `requests_forged_claimed`
//     pub credentials_issued: u64, pub credentials_ended: u64, pub requests_numbered: u64
```

`Rules::of(12)` has the default settings of every section (`NC-GYM-CARD-WORLD-987`), and `WorldParams::lines` has the seven after those of version 11 (`NC-GYM-CARD-WORLD-1021`). The three counts are 0 below version 12.

### 20.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Numbers that are not good** | A share of requests that carry any class, fitting or not | A kind of misuse drawn for each; only the hostile streams | One draw gives all reasons for 9, since time, place and state differ on their own. A well-formed stream without a refusal would leave the code untested |
| **A request before its issue** | Written, and answered 9 | The number is used only while it is good | The generator would need the state of every number, and the year would hold no 9 but by misuse |
| **The merchant of a lock** | The one of the account's first fitting attempt | A drawn merchant | With a drawn one of many merchants almost every request would be refused |
| **One issue for each number in a year** | Yes | Issue again after an end | A number is issued once (`../rules/tokens-design.md` §4.2); a second issue is a matter for the hostile streams |
| **Issues after the start of day 0** | Yes | Before the first TICK, beside the `ACCOUNT_OPEN` records | An issue between two requests is what the order of the stream decides about |

## 21. Rules Version 13

A version 13 world is a version 12 world in which some requests are estimates, and in which their merchants ask again when a hold is about to end or when the purchase grows (`../rules/approval-kinds-design.md`). Everything above that this document says of version 12 holds for it, silences, parts, reversals, interest, refunds, forgeries, disputes and numbers included, with what this section adds or changes.

### 21.1 Parameters

Version 13 parameters have these eight settings beside those of version 12, and only the parameters of versions 17, 18, 20 and 21 have them too (`NC-GYM-CARD-WORLD-1045`). The first two are the run parameters `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS` of the rules.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `estimate_days` | 30 | `1 … 3,660` | Term of an estimate, in days |
| `estimate_life_days` | 90 | `1 … 3,660` | Longest life of an estimate, in days |
| `estimate_permille` | 60 | `0 … 1000` | Requests per 1,000 that are estimates |
| `stay_max_days` | 45 | `1 … 3,660` | Most days from an estimate to its claim |
| `extend_permille` | 200 | `0 … 1000` | Estimates per 1,000 whose merchant asks once more before it has to |
| `extend_zero_permille` | 500 | `0 … 1000` | Extending requests per 1,000 that add nothing |
| `lapse_permille` | 100 | `0 … 1000` | Holds per 1,000 whose merchant lets them end and then asks anew for the full amount |
| `estimate_less_permille` | 700 | `0 … 1000` | Estimates per 1,000 that are claimed for less than what is left |

The last six are the card year's own numbers. No source gives a share of estimates or of extensions.

`set_rules_version` adds the defaults those of the older sections too where they lack, when it makes version 13 (`NC-GYM-CARD-WORLD-1042`), changes nothing at version 13 (`NC-GYM-CARD-WORLD-1043`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-1044`). Values outside the table are refused (`NC-GYM-CARD-WORLD-1046`), and those on its bounds are not (`NC-GYM-CARD-WORLD-1047`). The bound of version 7 on `approvals_per_account` holds. An extending request takes a request number, so the pre-pass (§4.4) counts those that the merchant plans as well, for every estimate and as if every request were approved, because it runs before the reference model does (`NC-GYM-CARD-WORLD-1048`). Over the parameters of the set `year`, with the defaults above, the busiest account makes 859 requests when each claim is taken at the end of its day, the latest it can be, so such a stream names 1,024, for example.

**The set `stays`** is `parts` (§15.1) with `rules_version = 13` and these values (`NC-GYM-CARD-WORLD-1049`), and with nothing in it that versions 8 to 12 add: `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0`, `refund_permille = 0`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `authentication_failed_permille = 0`, `forged_permille = 0`, `wallet_permille = 0`, `second_token_permille = 0`, `virtual_card_permille = 0` and `number_misuse_permille = 0`, the other settings of §17.1, §18.1 and §20.1 at their defaults. The values are: `estimate_days = 5`, `estimate_life_days = 9`, `estimate_permille = 400`, `stay_max_days = 16`, `extend_permille = 400`, `extend_zero_permille = 500`, `lapse_permille = 250` and `estimate_less_permille = 500`.

- **Short terms.** With a term of five days and a longest life of nine, ten weeks hold each way in which an estimate ends, and a stay of up to 16 days outlives the longest life.
- **Low limits,** from `parts`, so that extending requests are refused for their amount and by the request limit.
- **No late request,** from `parts`, so no extending request of the set is answered by the network.

What the oracle shows for this stream is the *stays floor*. It stays when the values of the set change (`NC-GYM-CARD-WORLD-1050`):

| Situation | What there is |
|---|---|
| Renewed | an approval that is `OPEN` before and after a step that raises its `settled_s` and leaves its `request_amount` |
| Raised | the same, with a greater `request_amount` |
| At the last moment | the same, at a step that would have ended the hold |
| Ended by the longest life | an approval that becomes `EXPIRED` at a step before the end of its term |
| Extended after a new start | an extending request that stands by itself and is extended |
| Claimed under the ended number | an approval that is `EXPIRED`, to which a step posts, and whose `request_amount` rises in that step, without a flag |
| Full amount less what was claimed | an extending request that becomes `OPEN` with a `request_amount` below the amount of its record |
| Taken back under the ended number | a `REVERSAL` for an approval that is `EXPIRED` |
| Claimed above the first amount | an estimate with a `posted` above the amount of its record, without a flag |
| Refused for its amount | an extending request with the response code 2 |
| Refused by the request limit | an extending request with the response code 5 |

### 21.2 What a merchant sends

**Which requests are estimates** is drawn for every attempt (`NC-GYM-CARD-WORLD-1051`). The merchant of a final request behaves as at version 12 and never extends it. That of an approved estimate, unless it is one that is never claimed (§4.4), behaves as follows. Times are in milliseconds, `t` is that of the request, `E` and `L` are the two run parameters.

1. **The claim.** It is planned for the merchant's submission time of day (§4.4), 1 to `stay_max_days` days after the day of the request (`NC-GYM-CARD-WORLD-1052`). Call it `T`.
2. **One request too many.** With `extend_permille` the merchant asks once more at a time drawn between `t` and the least of `T`, the end of the hold and the last day of the longest life (`NC-GYM-CARD-WORLD-1053`).
3. **While `T` is not before the end of the hold,** the merchant has to ask again. The hold ends at 00:00 UTC, `E + 1` days after the 00:00 that begins the day of the last request, or, when that is earlier, `L + 1` days after the one that begins the day in which the present hold began.
   - *In time*: at a drawn time in the last two days before the end (`NC-GYM-CARD-WORLD-1054`).
   - *After the end*: when `chance(lapse_permille)` hits or the longest life is the reason, at a drawn time in the two days from the end on, but not after `T` (`NC-GYM-CARD-WORLD-1055`). This request is for the full amount, and a longest life begins with it. `T` then moves to one settlement period after it, unless it is later, so that the hold stands at the end of a step before it is claimed.
4. **A part.** With `split_permille` of §15.1 a merchant that will not take everything back claims one part, not a final one, before the first of these requests and before the hold can end (`NC-GYM-CARD-WORLD-1056`).
5. **The end.** At `T` the merchant takes back everything, with `reversal_permille` of §15.1, and otherwise sends one final claim for all that is left or, with `estimate_less_permille`, for a drawn amount of at most that (`NC-GYM-CARD-WORLD-1057`).

An extending request in time has the amount 0 with `extend_zero_permille`, and otherwise 1 cent up to the first amount. One after the end has the whole amount approved so far and, by the same draws, 0 or more on top (`NC-GYM-CARD-WORLD-1058`). When the total would exceed `MAX_AMOUNT` nothing is added.

**When a request is refused,** the merchant sends no other one (`NC-GYM-CARD-WORLD-1059`). If the hold still stands it sends its last message one millisecond later, for what was approved before (`NC-GYM-CARD-WORLD-1101`). If the hold had ended it sends nothing (`NC-GYM-CARD-WORLD-1102`). The merchant learns of a refusal from the reference model, as for every request (§4.5), which is given both run parameters of the version (`NC-GYM-CARD-WORLD-1098`).

Every claim and every reversal names the first request (`NC-GYM-CARD-WORLD-1060`). Each is in time for a hold of the purchase and for no more than was approved, so no approval of the stream has a flag but those of a late request that §15 allows (`NC-GYM-CARD-WORLD-1061`).

An extending request is presented as the estimate was and carries its number (`NC-GYM-CARD-WORLD-1104`). It is one more request for the issuer and the network: its answer time, its advice and what is lost after it are drawn as for any other, under a key that has its place among the extending requests of the purchase behind the candidate (`NC-GYM-CARD-WORLD-1105`). A single-use virtual card is therefore refused with 9 when its estimate is extended, and the merchant claims what was approved.

| Concern | No. | Key | Draws |
|---|---|---|---|
| `KIND` | 30 | account, key day, candidate | `chance(estimate_permille)`; `below(stay_max_days)` |
| `EXTEND` | 31 | account, key day, candidate | `chance(extend_permille)` and one value for the time when it hits; then for each hold that ends before the claim `chance(lapse_permille)` and one value for the time |
| `EXTEND` | 31 | account, key day, candidate, 1 | for each extending request that is sent `chance(extend_zero_permille)` and, when it misses, `below(x)`, with `x` the first amount |
| `CLAIM` | 32 | account, key day, candidate | `chance(reversal_permille)`; `chance(split_permille)`; one value for the time and one for the amount of the part; `chance(estimate_less_permille)`; `below(left)` |

They are drawn from in worlds of version 13 or higher only. With `estimate_permille` at 0 the ingress has the bytes of the version 12 world (`NC-GYM-CARD-WORLD-1062`). Extending requests take request numbers as they come, so with estimates the numbers of later requests differ from version 12, and so does what is approved. For the same reason a world with another settlement period or other settings of §2.4 to §2.8, §15.1 or §21.1 keeps the account, time, merchant and amount of every attempt, but not its request number (`NC-GYM-CARD-WORLD-1097`). The digests of the set `stays`, and of the set mutated with every kind that has a target in it, are pinned (`NC-GYM-CARD-WORLD-1063`).

In the total order (§5.1) an extending request has the rank of a request. Among requests of one account and time it stands after the one that is an attempt, by key day, candidate and its place among the extending requests of the purchase (`NC-GYM-CARD-WORLD-1064`).

### 21.3 Manifest

A version 13 manifest has `rules_version = 13`, the lines of version 12 and eleven more, so that a well-formed one has 146 lines. Eight are parameter lines, directly after `reversal_permille` and before `rate_bands`, in the order and with the names of §21.1 (`NC-GYM-CARD-WORLD-1065`). Three are counts: directly after `approvals_split` and before `refunds_most_per_account` stand `requests_estimate` and `requests_extending`, the numbers of `AUTH_DECIDE` legs with `kind` 1 and 2, and `extensions_beyond_range`, the extending requests that fall at or after `end` and are not written (`NC-GYM-CARD-WORLD-1066`).

The reader refuses the eleven at another version (`NC-GYM-CARD-WORLD-1067`), their absence at versions 13, 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-1068`) and values outside §21.1 (`NC-GYM-CARD-WORLD-1069`). `to_bytes` writes them at versions 13, 14, 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1070`), and `lines` has the eight at their place (`NC-GYM-CARD-WORLD-1099`).

### 21.4 Well-formed streams

The properties of a version 12 stream hold for one of version 13, with these changes, and there is one property more, which only the streams of versions 17, 18, 20 and 21 are judged by too (`NC-GYM-CARD-WORLD-1071`):

| # | In version 13 |
|---|---|
| W3 | An authorization leg can have a `kind` of 0 to 2 and, with `kind` 2, a `first` below its own request number (`NC-GYM-CARD-WORLD-1072`) |
| W12 | The amount of an extending request, and of an advice on one, can be 0 (`NC-GYM-CARD-WORLD-1073`) |
| W19 | Each claim and each reversal stands before the TICK that ends the hold of its purchase. The end is counted from the last request of the purchase before the leg, with the term of the first request's kind, and is at most the end of the longest life (`NC-GYM-CARD-WORLD-1074`) |
| W23, W24 | "The request's amount" is the sum of the amounts of the requests of the purchase that stand before the leg. A leg that names an extending request breaks the property (`NC-GYM-CARD-WORLD-1075`, `NC-GYM-CARD-WORLD-1076`) |
| W32 | Every extending request names a request that is an estimate, stands earlier with a smaller timestamp, and has its account, merchant and category (`NC-GYM-CARD-WORLD-1077`) |

- **What the sum allows.** After a hold has ended the merchant asks for the full amount, and the sum of the requests is then above what is approved. `check` does not know what was approved, so a claim between the two passes it. That no approval has a flag is required of the generator's own stream (`NC-GYM-CARD-WORLD-1061`).
- **A first request that was declined** can still be named. `check` cannot see the answer.

### 21.5 Mutation kinds

Version 13 has the 124 kinds of version 12 and eleven more, 135 in all (`NC-GYM-CARD-WORLD-1078`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1079`). The columns are those of §8.3. Where a leg had the correct evidence value before an edit, it has the correct one after it (`NC-GYM-CARD-WORLD-1103`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 125 | `extension_repeated` | extending requests | the request | A copy of both legs is inserted directly after the next TICK | none | W4, W10 |
| 126 | `extension_late` | extending requests before the end of the hold that they extend, when the TICK that ends it stands in the stream and is not its last TICK | the request | Both legs move to directly after that TICK, before the CHECKPOINT there, contents unchanged | none | W4, W5, W6 |
| 127 | `extension_before_first` | extending requests | the request and the one it names | Both legs move to directly before the request they name, contents unchanged | none | W4, W10, W32 |
| 128 | `extension_of_itself` | extending requests | the request | `first` of both legs becomes the request's own number | none | W3, W32 |
| 129 | `extension_misdirected` | extending requests before which a request of their account with another merchant stands that extends nothing | the request | `first` of both legs becomes the number of the last such request | none | W32 |
| 130 | `kind_out_of_range` | requests | the request | `kind` of the drawn leg becomes the drawn value | leg; `below(3)`; offers 3, 128, 255 | W3, W9 |
| 131 | `kind_exchanged` | estimates that an extending request names | the request | `kind` of both legs becomes 0 | none | W32 |
| 132 | `first_on_first_request` | requests with a number of 1 or more that extend nothing | the request | `first` of both legs becomes the drawn value | `1 + below(n)`, with `n` the request's number | W3 |
| 133 | `amount_zero` | requests that extend nothing | the request | `primary_value` of both legs becomes 0 | none | W12 |
| 134 | `claim_under_extension` | clearings before which an extending request of their purchase stands | the clearing | `approval_slot` and `domain_id` become those of the last such request | none | W23 |
| 135 | `record_leg_late` | extending requests | the request | The `AUTH_RECORD` leg moves to directly after the next TICK, before any CHECKPOINT there | none | W9 |

Their edits are `NC-GYM-CARD-WORLD-1080` to `NC-GYM-CARD-WORLD-1090`, and what they break is `NC-GYM-CARD-WORLD-1091`.

- **A repeat (125)** changes no approval (`NC-GYM-CARD-WORLD-1092`).
- **Rejected records (128, 130, 132, 133).** Each such leg is dead-lettered with reason 11 (`NC-GYM-CARD-WORLD-1093`).
- **A late extension (126)** finds the hold ended. When a later request of the account came in an earlier window, which is the usual case in `stays`, the number was closed without an answer (`../rules/rules-design.md` §6.2), and the approval is `DECLINED`. Otherwise it stands by itself with its amount, or is marked `UNMATCHED` for 0. The purchase's later claims are posted and can carry flags.
- **Another purchase (129).** The hold of a stranger's purchase is raised and lengthened, and the own one ends early. Nothing in a slot tells it from an honest extension.
- **An unmarked estimate (131)** is raised and keeps its short term.
- **A claim under an extension's number (134)** is posted in full, and the hold of the purchase is lowered by it.
- **A late record leg (135)** joins one step later.

For every other kind an extending request is one more request, except that `amount_out_of_range` does not aim at one, because 0 is an amount it can have (`NC-GYM-CARD-WORLD-1094`). `clearing_above_approval` and `reversal_above_request` compare with the sum of W23 (`NC-GYM-CARD-WORLD-1095`). `clearing_after_expiry` and `reversal_after_expiry` take the TICK of W19 in the form of §21.4 (`NC-GYM-CARD-WORLD-1100`). `unknown_kind` offers 13, as at version 12.

### 21.6 Scale and interface

`records` of §9 grows by two legs for each extending request, and `H` counts these requests. `Z <= H` still holds.

```rust
pub enum Rules { /* V1 to V12, Unknown */
    V13(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams) }
/// The settings of §21.1, in the order of their lines. `default` gives the defaults.
pub struct KindParams {
    pub estimate_days: u32, pub estimate_life_days: u32, pub estimate_permille: u32, pub stay_max_days: u32,
    pub extend_permille: u32, pub extend_zero_permille: u32, pub lapse_permille: u32, pub estimate_less_permille: u32,
}
impl Rules { /// The settings of §21.1, at versions 13, 14, 15, 16, 17, 18, 20 and 21.
    pub fn kinds(&self) -> Option<&KindParams>; }
impl WorldParams { pub fn stays() -> Self; }
// the counts of a manifest, beside `approvals_split`:
//     pub requests_estimate: u64, pub requests_extending: u64, pub extensions_beyond_range: u64
```

`Rules::of(13)` has the default settings of version 12 and those of §21.1 (`NC-GYM-CARD-WORLD-1096`). The three counts are 0 below version 13.

### 21.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Who sends estimates** | Any merchant, by a share of the requests | Hotels and car hire alone, by a mark on the category table | The table has no such category, and a new row would change the bytes of every set. |
| **When a merchant asks again** | In the last two days before the end, or up to two days after it | At a drawn time over the whole term | The last day of a term, the last window and the first after it are where a program goes wrong. |
| **A merchant that is refused** | Claims what was approved, at once | Claims at the planned time | At the planned time the hold may have ended, and a well-formed stream has no late claim. |
| **Extensions after the longest life** | Asked anew for the full amount | None | Without them no long stay would be claimed in time, and the full amount after an end would be untested. |
| **Claims under an extension's number** | A mutation | A share of the claims | The source has the claim carry the identifiers of the first request. |
| **The bound of W23 and W24** | The sum of the requests | What the reference model approved | `check` reads the stream alone, as for every property. |
| **Name of the set** | `stays` | `kinds`; `estimates` | A long stay is what the version is for. |

## 22. Rules Version 14

A version 14 world is a version 13 world in which cardholders ask for their credit, and merchants send some refunds twice and take the second one back (`../rules/credit-balance-design.md`). Everything above that this document says of version 13 holds for it, silences, parts, reversals, interest, refunds, forgeries, disputes, numbers and estimates included, with what this section adds or changes.

### 22.1 Parameters

Version 14 parameters have these six settings beside those of version 13, and only the parameters of versions 17, 18, 20 and 21 have them too (`NC-GYM-CARD-WORLD-1146`). `payout_days` and `payout_cycles` are run parameters, `PAYOUT_DAYS` and `PAYOUT_CYCLES` of the rules; the others are not.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `payout_days` | 5 | `0 … 6` | Days from a request to its payout |
| `payout_cycles` | 6 | 0, or `2 … 255` | Statements in a row in credit that bring a payout without a request; 0: there are none |
| `payout_request_permille` | 200 | `0 … 1000` | Statements in credit, per 1,000, that a cardholder answers with a request |
| `payout_request_days_max` | 10 | `1 … 366` | Most days from the statement to the request |
| `refund_duplicate_permille` | 5 | `0 … 1000` | Refunds, per 1,000, that the merchant sends twice |
| `refund_take_back_permille` | 800 | `0 … 1000` | Second refunds, per 1,000, that the merchant takes back |

**The first two are the defaults of the rules, the last four are invented.** No source was found for how many cardholders ask for a credit, or for how often a refund is sent twice.

`set_rules_version` adds the defaults, those of the older sections too where they lack, when it makes version 14 of parameters without them (`NC-GYM-CARD-WORLD-1142`), changes nothing at version 14 (`NC-GYM-CARD-WORLD-1143`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-1144`). Values outside the table are refused (`NC-GYM-CARD-WORLD-1147`), and those on its bounds are not (`NC-GYM-CARD-WORLD-1148`). `Rules` has a further value for these parameters (`NC-GYM-CARD-WORLD-1145`, `NC-GYM-CARD-WORLD-1217`).

**Too few places.** A refund that is sent twice takes two places. The pre-pass of §17.1 knows the draw of §22.2 and counts it twice (`NC-GYM-CARD-WORLD-1149`). The default of `refunds_per_account` stays that of §17.1: its twofold reserve is far above five refunds in a thousand. PAYOUT slots need no count, since the rules never run out of them.

**The named set `credits`** is the small world of this version. It has the values of `refunds` (§17.1) but `seed = 2`, `end_date = 2028-06-09`, `payer_classes` (`full`, 5), (`minimum`, 1), (`short`, 1), (`late`, 1), (`stop`, 1), `rules_version = 14`, nothing that versions 10 to 13 add (`disputes_per_account`, `dispute_permille`, `missing_payment_permille`, `authentication_failed_permille`, `forged_permille`, `wallet_permille`, `second_token_permille`, `virtual_card_permille`, `number_misuse_permille` and `estimate_permille` are 0), `refunds_per_account = 192`, `payout_cycles = 2`, `payout_request_permille = 1000`, `payout_request_days_max = 28` and `refund_duplicate_permille = 300`, with `payout_days` and `refund_take_back_permille` at their defaults (`NC-GYM-CARD-WORLD-1141`).

- **Every statement in credit is answered,** up to four weeks after it, so some requests wait across the next cut.
- **Many refunds come twice.** That is what makes accounts be in credit here, and a take-back needs one.
- **Two statements in credit** bring a payout without a request. With six, a stream would have to cover seven months to hold one.

What the oracle shows for this stream is the *credit floor*, which stays when the values of the set change:

| Situation | What there is |
|---|---|
| Asked for and paid (`NC-GYM-CARD-WORLD-1163`) | an asked payout |
| Paid without a request (`NC-GYM-CARD-WORLD-1164`) | an aged payout |
| Asked for in vain (`NC-GYM-CARD-WORLD-1165`) | an account whose `ended` is above the number of its asked payouts |
| Used before the pay day (`NC-GYM-CARD-WORLD-1166`) | an asked payout below the credit of the day the request was received |
| Grown before the pay day (`NC-GYM-CARD-WORLD-1167`) | an asked payout above it |
| A wait over a barrier (`NC-GYM-CARD-WORLD-1168`) | an image that holds a `WAITING` request |
| Taken back at once (`NC-GYM-CARD-WORLD-1169`) | a refund taken back on the day it was credited |
| Taken back a day later (`NC-GYM-CARD-WORLD-1170`) | a refund taken back on the day after |
| Over a cut (`NC-GYM-CARD-WORLD-1171`) | a refund taken back in the cycle after the one of its credit |
| No longer to be taken back (`NC-GYM-CARD-WORLD-1172`) | a refund with `PAID_SINCE` |

A take-back that is refused and a payout that is held back are rare in any stream that nobody has edited. The worked examples hold them (CB12, CB22), and the mutation kinds of §22.5 the first.

### 22.2 What cardholders and merchants send

| Concern | No. | Key | Draws |
|---|---|---|---|
| `PAYOUT_REQUEST` | 33 | account, closing day | `chance(payout_request_permille)`; when it hits, `below(payout_request_days_max)` and `below(86,400,000)` |
| `REFUND_AGAIN` | 34 | account, key day, candidate, 0 for the earlier refund of the purchase or 1 for the later | `chance(refund_duplicate_permille)`; when it hits, `chance(refund_take_back_permille)`; when that hits, `chance(500)` and one for the time |

- **A request** answers a statement with a `new_balance` below 0 (`NC-GYM-CARD-WORLD-1150`). With `d` the closing day and `v`, `w` the two draws it is sent at `(d + 1 + v) × 86,400,000 + w` milliseconds, as a message of one leg addressed to the account's request place (`NC-GYM-CARD-WORLD-1151`).
- **A refund sent twice.** Directly after the refund stands a second record with the same time, amount and payload, a message number of its own and the account's next REFUND slot (`NC-GYM-CARD-WORLD-1152`). To the rules it is a refund like any other, and it is credited.
- **The take-back** names the second record, with its amount and the reason 2, a duplicate. When `chance(500)` hits it is sent on the next calendar day, at a time drawn over the whole day, otherwise on the day of the refund, at a time drawn from the refund's to midnight (`NC-GYM-CARD-WORLD-1153`).
- **What would fall at or after `end`** is not written and counted (`NC-GYM-CARD-WORLD-1154`).
- **Ranks.** At equal times requests for a payout have rank 11, after refunds, and take-backs rank 12 (`NC-GYM-CARD-WORLD-1155`).

With `payout_request_permille`, `refund_duplicate_permille` and `payout_cycles` 0 the ingress has the bytes of the version 13 world (`NC-GYM-CARD-WORLD-1156`). Otherwise no purchase attempt and no limit changes (`NC-GYM-CARD-WORLD-1157`), while payments and approvals can, and with the approvals the extending requests and so the request numbers. No refund is marked `OVER_REFUNDED` unless one is sent twice or with shipping on top (`NC-GYM-CARD-WORLD-1158`, `NC-GYM-CARD-WORLD-1222`).

The digests of the set `credits`, and of the set mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-1159`, `NC-GYM-CARD-WORLD-1160`). For every generated stream the oracle has no dead letter (`NC-GYM-CARD-WORLD-1161`) and refuses no take-back but for a payout before it or for want of room (`NC-GYM-CARD-WORLD-1162`).

### 22.3 Manifest

A version 14 manifest has `rules_version = 14`, the lines of version 13 and eleven more, so that a well-formed one has 157 lines. Six are parameter lines, directly after `refund_days_max` and before the ten of version 10 (`NC-GYM-CARD-WORLD-1173`, `NC-GYM-CARD-WORLD-1218`). With the defaults they are:

```
payout_days = 5
payout_cycles = 6
payout_request_permille = 200
payout_request_days_max = 10
refund_duplicate_permille = 5
refund_take_back_permille = 800
```

The others are counts (`NC-GYM-CARD-WORLD-1174`, `NC-GYM-CARD-WORLD-1219`). `records_payout_request` and `records_refund_take_back` stand directly after `records_refund`, before the two of version 11. Directly after `refunds_beyond_range`, before the three of version 10, stand `refunds_sent_twice`, the number of second records written, `payout_requests_beyond_range` and `take_backs_beyond_range`. `slot_count` is `1 + A × (2 + C + N + F + D + Y)`, with the `Y` of `../rules/credit-balance-design.md` §3 (`NC-GYM-CARD-WORLD-1175`, `NC-GYM-CARD-WORLD-1220`).

The reader refuses the eleven at another version than 14, 15, 16, 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-1176`), their absence at these (`NC-GYM-CARD-WORLD-1177`), and values outside §22.1 (`NC-GYM-CARD-WORLD-1178`). `to_bytes` writes them at these four alone (`NC-GYM-CARD-WORLD-1179`).

### 22.4 Well-formed streams

The properties of a version 13 stream hold for one of version 14, with `PAYOUT_REQUEST` and `REFUND_TAKE_BACK` as messages of one leg; W11 asks of a `PAYOUT_REQUEST` that it is addressed to a request place, and a record of no known kind is judged by none of W11, W13 and W20 to W34 (`NC-GYM-CARD-WORLD-1215`, `NC-GYM-CARD-WORLD-1216`, `NC-GYM-CARD-WORLD-1180`, `NC-GYM-CARD-WORLD-1181`, `NC-GYM-CARD-WORLD-1182`, `NC-GYM-CARD-WORLD-1183`, `NC-GYM-CARD-WORLD-1184`, `NC-GYM-CARD-WORLD-1221`). W27 leaves out a refund that was sent twice: a leg with the timestamp, the amount and the payload of an earlier `REFUND` leg is not counted in its sum (`NC-GYM-CARD-WORLD-1185`). Two properties are added, by which only streams of versions 17, 18, 20 and 21 are judged too (`NC-GYM-CARD-WORLD-1188`):

| # | Property |
|---|---|
| W33 | Every `PAYOUT_REQUEST` is addressed to a request place, names the account of that place, stands after its opening and has the amount 1 (`NC-GYM-CARD-WORLD-1186`) |
| W34 | Every `REFUND_TAKE_BACK` names a REFUND slot whose refund stands before it, has the amount of that refund and a reason of 1 to 3, and is stamped on the calendar day of the refund or the next one. No refund has two (`NC-GYM-CARD-WORLD-1187`) |

W34 compares stamps, which is what a stream has. In a well-formed stream a stamp and its window lie on one day, so the rules' last day is the same.

### 22.5 Mutation kinds

Version 14 has the 135 kinds of version 13 and thirteen more, 148 in all (`NC-GYM-CARD-WORLD-1189`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1190`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 136 | `payout_request_repeated` | requests for a payout | the request | A copy is inserted directly after the next TICK | none | W4, W10 |
| 137 | `payout_request_many` | requests for a payout | the request | Twenty copies are inserted directly after the next TICK | none | W4, W10 |
| 138 | `payout_request_late` | requests for a payout after which two TICKs stand | the request | The request moves to directly after the second TICK, contents unchanged | none | W4, W5 |
| 139 | `payout_request_malformed` | requests for a payout | the request | By the draw: payload byte 11 becomes 1; `primary_value` becomes 2; `domain_id` rises by 1 | `below(3)` | W3; W33; W11, W33 |
| 140 | `payout_request_waits_at_barrier` | requests for a payout after which a CHECKPOINT other than the last stands | the request | The request moves to directly before the next CHECKPOINT, after the TICK there, contents unchanged | none | W4, W5, W6 |
| 141 | `take_back_repeated` | take-backs | the take-back | A copy is inserted directly after the next TICK | none | W4, W10, W34 |
| 142 | `take_back_wrong_amount` | take-backs | the take-back | `primary_value` becomes one more, or one less at `MAX_AMOUNT` | none | W34 |
| 143 | `take_back_late` | take-backs after which three TICKs at 00:00 UTC stand | the take-back | The take-back moves to directly behind the CHECKPOINT of the third of them, contents unchanged | none | W4, W5 |
| 144 | `take_back_before_refund` | take-backs whose refund has a TICK before it | the take-back and its refund | The take-back moves to directly before the last TICK that stands before the refund, contents unchanged | none | W4, W5, W34 |
| 145 | `take_back_unknown_reason` | take-backs | the take-back | `reason` becomes the drawn value | `below(2)`; offers 0, 4 | W34 |
| 146 | `take_back_after_payout` | take-backs stamped on the day after their refund, when the day of the refund less `payout_days` has a CHECKPOINT at its 00:00 | the take-back | A `PAYOUT_REQUEST` of the account, stamped with that CHECKPOINT, is inserted directly after it | none | W10 |
| 147 | `take_back_malformed` | take-backs, the third draw when `A >= 2` | the take-back | By the draw: the last payload byte becomes 1; `primary_value` becomes 0; `account_slot` becomes another account's | `below(3)`; for the third *other account* | W3; W12, W34; W11 |
| 148 | `take_back_waits_at_barrier` | take-backs after which a CHECKPOINT other than the last stands | the take-back | The take-back moves to directly before the next CHECKPOINT, after the TICK there, contents unchanged | none | W4, W5, W6 |

Their edits are `NC-GYM-CARD-WORLD-1195` to `NC-GYM-CARD-WORLD-1207`, and what they break is `NC-GYM-CARD-WORLD-1208`.

For the kinds 1 to 135 a request and a take-back are each one more message with one more data record (`NC-GYM-CARD-WORLD-1191`). `unknown_kind` offers 16, one above the highest kind (`NC-GYM-CARD-WORLD-1192`). For `wrong_slot_kind` all PAYOUT slots are of the right kind for a request, since its own places are not adjacent (`NC-GYM-CARD-WORLD-1214`). Over bases with equal records every other kind makes the same bytes at versions 13 and 14 (`NC-GYM-CARD-WORLD-1193`). The settings and the counts of §22.3 other than the two of records stay as they are (`NC-GYM-CARD-WORLD-1194`), and the choice `file` of §8.4 counts both kinds (`NC-GYM-CARD-WORLD-1213`).

- **Repeats (136, 137, 141).** One request waits at a time, and an accepted take-back is the last word. A copy of a request that arrives while the first waits changes nothing, and so does a copy of a take-back that was accepted (`NC-GYM-CARD-WORLD-1209`).
- **Take-backs that are refused (142 to 145).** The money stays credited, and the slot has `TAKE_BACK_REFUSED` (`NC-GYM-CARD-WORLD-1210`).
- **Rejected records (139, 147).** Each is dead-lettered with reason 11. A `domain_id` behind the request place is a place of a payout, so it is no exception (`NC-GYM-CARD-WORLD-1211`).
- **After a payout (146).** The edit makes a payout possible between a refund and its take-back. Whether there is one depends on the account.
- **What waits (140, 148).** The barrier's image holds the record as received and not judged. No well-formed stream has such a barrier, and only one shows a program that forgets it at a restart (`NC-GYM-CARD-WORLD-1212`, `NC-GYM-CARD-WORLD-1223`).

### 22.6 Scale and interface

With `Q` requests for a payout and `V'` refunds sent twice, `records` of §9 grows by at most `Q + 2 · V'`. There is at most one request for each statement.

```rust
pub enum Rules { /* V1 to V13, Unknown */
    V14(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams) }
/// The settings of §22.1, in the order of their lines. `default` gives the defaults.
pub struct PayoutParams { pub payout_days: u32, pub payout_cycles: u32, pub payout_request_permille: u32,
    pub payout_request_days_max: u32, pub refund_duplicate_permille: u32, pub refund_take_back_permille: u32 }
impl Rules { /// The settings of §22.1, at versions 14, 15, 16, 17, 18, 20 and 21.
    pub fn payouts(&self) -> Option<&PayoutParams>; }
impl WorldParams { pub fn credits() -> Self; }
// the counts of a manifest: `payout_request` and `refund_take_back` among the record counts, and beside `refunds_beyond_range`
//     pub refunds_sent_twice: u64, pub payout_requests_beyond_range: u64, pub take_backs_beyond_range: u64
```

Every accessor of the lower versions gives at version 14 what it gives at version 13. The five counts are 0 below version 14.

### 22.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **When a cardholder asks** | After a statement that shows a credit | At any time; when the credit arises | The statement is where a cardholder learns of it. |
| **A second request for one statement** | None | A share of cardholders who ask twice | Repeats come from the edited streams, where their number can be chosen. |
| **Which refunds are taken back** | Second records of a refund sent twice | A share of all refunds, with each of the three reasons | A duplicate is the one mistake whose correct outcome is known: the account ends with the balance that it has without the second, unless something was decided while the second stood: a purchase, a payout, a due test, the split of a later refund. |
| **The time of the second record** | The time of the first | Some minutes later | Two records with equal times and payloads show best whether a program tells refunds apart by their number alone. |
| **The refund that is taken back** | The second | Either | To the rules the two are alike. |
| **The seed of the set** | 2 | The seed of the other sets | With that one, three situations of the floor rest on one to three payouts, and a small change of the generator can empty them. With 2 every situation has six cases or more. |
| **A set of its own** | `credits` | Payouts in `refunds` | `refunds` is a version 9 stream with pinned bytes. |

## 23. Rules Version 15

A world of version 15 is a version 14 world in which some payments come back (`../rules/payments-design.md`). Everything above holds for it as it does for version 14, with what this section adds.

### 23.1 Parameters

Parameters of version 15, those of versions 17, 18, 20 and 21 among them, have these settings beside those of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1 and §22.1, and no other parameters have one (`NC-GYM-CARD-WORLD-1245`). The first is the run parameter `PLACES`; the rules read all else from the records alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `payment_places` | `2 × statements_per_account + 51` | that to 65,535 | The rules leaf's `PLACES` |
| `payment_return_permille` | 10 | `0 … 1000` | Payments per 1,000 that come back |
| `payment_return_days_max` | 5 | `1 … 90` | Most days from a payment to its return |
| `payment_again_permille` | 500 | `0 … 1000` | Payments that came back, per 1,000, whose amount is paid again |
| `payment_again_days_max` | 3 | `1 … 31` | Most days from the return to the new payment |

An account pays at most eight returned amounts again. That is a constant, because the least value of `payment_places` counts on it.

The numbers are the card year's own invention and describe no bank. `set_rules_version` adds the defaults when it makes version 15 of parameters without them (`NC-GYM-CARD-WORLD-1242`), changes nothing at version 15 (`NC-GYM-CARD-WORLD-1243`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-1244`). When `payment_places` is not given, it follows the range of dates (`NC-GYM-CARD-WORLD-1246`). Values outside the table are refused (`NC-GYM-CARD-WORLD-1247`), and those on its bounds are not (`NC-GYM-CARD-WORLD-1248`). Parameters whose `slot_count` does not fit are refused (`NC-GYM-CARD-WORLD-1250`).

**The set `returns`** is `interest` (§16.1) at this version, without stand-in, parts, refunds, disputes, credentials, estimates and payouts: 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles` and each share of §2.8, §15.1, §17.1 and §19.1 to §22.1, every request reading the chip, and the defaults for the rest; with `payment_return_permille = 400`, `payment_return_days_max = 62`, `payment_again_permille = 700` and `payment_again_days_max = 5`, `limit_bands` (1, 100,000, 300,000), `payment_over_max = 400,000`, and `payment_places` at its default, 79 (`NC-GYM-CARD-WORLD-1241`).

- **Fourteen months**, because what a return costs shows on the statements after it, and a return can belong to the calendar year after its payment.
- **Up to 62 days** from a payment to its return, so that some come after two closes and some too late.
- **Limits below what some accounts pay too much**, so that held money is missing where a purchase would need it.
- **Every payment behaviour.** A payment of the whole balance that comes back takes the period free of interest with it; one of the minimum brings a late fee.

What the oracle shows for this stream is the *return floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Back by the due day (`NC-GYM-CARD-WORLD-1258`) | a payment that came back in its cycle before the test was made |
| A minimum found missed (`NC-GYM-CARD-WORLD-1259`) | `MINIMUM_MISSED` on a payment |
| A late fee through a return (`NC-GYM-CARD-WORLD-1260`) | a `fee_charged` |
| Interest added after one close (`NC-GYM-CARD-WORLD-1261`) | an `interest_added` above 0 on a payment that came back in the cycle after its credit |
| Interest added after two closes (`NC-GYM-CARD-WORLD-1262`) | the same, one cycle later |
| Paid again, and back again (`NC-GYM-CARD-WORLD-1263`) | a payment that repeats a returned one and comes back itself |
| Held money that goes (`NC-GYM-CARD-WORLD-1264`) | a payment with `held` above 0 that came back |
| Too late (`NC-GYM-CARD-WORLD-1265`) | a payment marked `TOO_LATE` |
| Held money that opens no room (`NC-GYM-CARD-WORLD-1266`) | a request that is declined, and that the credit limit less the balance and the holds would have allowed |
| Across the turn of the year (`NC-GYM-CARD-WORLD-1267`) | a payment credited in 2028 that came back in 2029 |

### 23.2 Returns

| Concern | No. | Key | Draws |
|---|---|---|---|
| `RETURN` | 35 | account, payment number | `chance(payment_return_permille)`, `1 + below(payment_return_days_max)`, `below(86,400,000)`, `chance(payment_again_permille)`, `1 + below(payment_again_days_max)`, `below(86,400,000)`, always all six (`NC-GYM-CARD-WORLD-1252`) |

A payment that is written comes back when the first draw is a hit: by one `PAYMENT_RETURN`, stamped the drawn number of days after the payment's UTC day, at the drawn millisecond (`NC-GYM-CARD-WORLD-1309`). It names the payment by number, amount and time (`NC-GYM-CARD-WORLD-1310`) and goes to its place (`NC-GYM-CARD-WORLD-1311`). If the fourth draw is a hit too and the account has paid fewer than eight amounts again, a payment of the same amount follows, stamped the drawn number of days after the day of the return (`NC-GYM-CARD-WORLD-1253`). It is a payment like any other: it takes the account's next number, and can come back. What would be stamped after the range is not written; a return is then counted in `returns_beyond_range`, a payment in `payments_beyond_range`. At one time a return stands behind every message of another kind (`NC-GYM-CARD-WORLD-1312`).

Payments are addressed to their places (`NC-GYM-CARD-WORLD-1251`). No purchase attempt, limit, rate or payment behaviour changes with these settings (`NC-GYM-CARD-WORLD-1254`); what an account pays can, since it follows the statement. With `payment_return_permille = 0` the ingress differs from that of the version 14 world in the `domain_id`s of the payments alone, up to the first request that held money declines or the first payout that it makes smaller (`NC-GYM-CARD-WORLD-1255`).

The oracle needs `payment_places` and no other setting of this section (`NC-GYM-CARD-WORLD-1256`). The digests of the set `returns`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-1257`).

### 23.3 Manifest

A manifest of version 15 has `rules_version = 15`, the lines of version 14 and seven more, so that a well-formed one has 164 lines. Five are one parameter line for each name of §23.1, in the order of that table, directly after `refund_take_back_permille` (`NC-GYM-CARD-WORLD-1268`). For the set `returns` they are:

```
payment_places = 79
payment_return_permille = 400
payment_return_days_max = 62
payment_again_permille = 700
payment_again_days_max = 5
```

Two are counts: `records_payment_return` after `records_refund_take_back` (`NC-GYM-CARD-WORLD-1269`), and `returns_beyond_range` after `payments_beyond_range` (`NC-GYM-CARD-WORLD-1313`). `payments` counts the payments that repeat another one too. `slot_count` is that of `../rules/payments-design.md` §4.2 (`NC-GYM-CARD-WORLD-1272`). `to_bytes` writes these lines at versions 15, 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1273`), and `WorldParams::lines` gives those of the parameters (`NC-GYM-CARD-WORLD-1274`). The reader refuses the lines at another version (`NC-GYM-CARD-WORLD-1270`), and at this one their absence (`NC-GYM-CARD-WORLD-1271`) and values outside §23.1 (`NC-GYM-CARD-WORLD-1314`).

### 23.4 Well-formed streams

The properties of a version 14 stream hold for one of this version. A return is a message of one leg (`NC-GYM-CARD-WORLD-1275`, `NC-GYM-CARD-WORLD-1276`), which stands directly behind the take-backs in the order of W15, by slot id (`NC-GYM-CARD-WORLD-1277`), and is counted like the others (`NC-GYM-CARD-WORLD-1278`). W11 asks that a payment and a return are addressed to the place of their number (`NC-GYM-CARD-WORLD-1280`). Records of no known kind are passed over as at version 14 (`NC-GYM-CARD-WORLD-1279`). There is one property more, by which no stream of a lower version is judged (`NC-GYM-CARD-WORLD-1282`):

| # | Property |
|---|---|
| W35 | Every `PAYMENT_RETURN` names an earlier `PAYMENT` of its account by number, amount and time, and no other return names it (`NC-GYM-CARD-WORLD-1281`) |

### 23.5 Mutation kinds

Version 15 has the 148 kinds of version 14 and ten more, 158 in all (`NC-GYM-CARD-WORLD-1283`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1284`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 149 | `return_other_amount` | returns | the return | One cent more, or one less at `MAX_AMOUNT` | none | W35 |
| 150 | `return_other_time` | returns | the return | `paid_ns` one nanosecond later | none | W35 |
| 151 | `return_repeated` | returns | the return | A copy is inserted directly after the next TICK | none | W4, W10, W35 |
| 152 | `return_after_60_days` | returns for which that TICK stands in the stream and is not its last | the return | It moves to directly after the first TICK that is stamped 62 days or more after the payment's UTC day | none | W4, W5, W6 |
| 153 | `return_before_payment` | returns | the return and its payment | It moves to directly before the payment | none | W4, W5, W35 |
| 154 | `return_of_no_payment` | returns | the return | `payment_number` becomes `payment_places − 1`, and `domain_id` its place | none | W35 |
| 155 | `return_misaddressed` | returns | the return | `domain_id` becomes the same number's place of the next account, or the LEDGER slot of its own | `below(2)` | W11 |
| 156 | `return_byte_nonzero` | returns | the return | One payload byte of 6, 7 and 16 to 63 becomes 1 | `v = below(50)`; byte `6 + v` for `v < 2`, else `14 + v` | W3 |
| 157 | `return_out_of_range` | returns | the return | `primary_value` becomes the drawn value | `below(3)`; offers 0, −1, 100,000,000 | W12, W35 |
| 158 | `payment_number_reused` | payments with a number above 0 | the payment | It gets the number before its own, and that number's place | none | W17, and W35 where it comes back |

Their edits are `NC-GYM-CARD-WORLD-1288` to `NC-GYM-CARD-WORLD-1297`, and what they break is `NC-GYM-CARD-WORLD-1298`. A return is one more message and its leg one more data record for the kinds 1 to 148 (`NC-GYM-CARD-WORLD-1285`). Of these, the kinds that write a payment number write the `domain_id` of its place with it (`NC-GYM-CARD-WORLD-1286`), `payment_wrong_account` aims at the same number's place of the other account, and `wrong_slot_kind` takes the PAYMENT slots as the right kind of a payment and a return (`NC-GYM-CARD-WORLD-1287`). A kind that gives a payment another number, amount or time breaks W35 as well where that payment comes back. The settings stay as they are (`NC-GYM-CARD-WORLD-1299`), and the choice `file` of §8.4 counts returns as a kind (`NC-GYM-CARD-WORLD-1300`).

- **Rejected returns (155 to 157).** Each is dead-lettered with reason 11, and the payment stays credited (`NC-GYM-CARD-WORLD-1301`, `NC-GYM-CARD-WORLD-1316`).
- **Returns that fit nothing (149 to 151).** Each is counted at its place. In 149 and 150 the payment stays credited; in 151 no other byte of the last table changes (`NC-GYM-CARD-WORLD-1302`, `NC-GYM-CARD-WORLD-1315`).
- **Too late (152).** The payment stays credited, with the mark `TOO_LATE` (`NC-GYM-CARD-WORLD-1303`).
- **Too early (153).** It waits, and the payment is credited and taken back by one step (`NC-GYM-CARD-WORLD-1304`).
- **A return of no payment (154).** It waits for good (`NC-GYM-CARD-WORLD-1305`).
- **A number used twice (158).** The second payment is counted as refused, with its amount (`NC-GYM-CARD-WORLD-1306`). So is every payment with the number 65,535, whose kind (`payment_number_unusable`) brought a dead letter up to the version before (`NC-GYM-CARD-WORLD-1307`).

No kind makes a payment vanish: for each, the payments that the edited stream holds are the credited ones, the refused ones, the exact copies and the dead letters (`NC-GYM-CARD-WORLD-1308`).

### 23.6 Interface

```rust
pub enum Rules { /* those of version 14 */ V15(/* those of V14 */ ReturnParams) }
/// The settings of §23.1, in the order of their lines. `payment_places` is `None` for the default of the range.
pub struct ReturnParams { pub payment_places: Option<u32>, pub payment_return_permille: u32, pub payment_return_days_max: u32,
                          pub payment_again_permille: u32, pub payment_again_days_max: u32 }
impl Rules { /// The settings of §23.1, at versions 15, 16, 17, 18, 20 and 21.
    pub fn returns(&self) -> Option<&ReturnParams>; }
impl WorldParams { pub fn returns() -> Self; }
pub const PAID_AGAIN_MAX: u32 = 8;
```

`Rules::of(15)` has the settings of `Rules::of(14)` and the defaults of §23.1 (`NC-GYM-CARD-WORLD-1249`).

### 23.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What comes back** | Any payment, by one share | More often those of the behaviours `stop` and `short` | The behaviours of the versions before and their draws stay as they are. |
| **The key of the draws** | Account and payment number | Account and closing day | A statement can bring two payments, and a payment made again belongs to none. |
| **The amount paid again** | The same | The amount with the interest that the return brings | An account does not know it before the next statement. |
| **Aimed days** | None; the set spreads its returns over 62 days | Shares for the due day, a close and the 60th day | The worked examples and the models' streams aim. A generator with those days built in would show what it was told to show. |
| **Returns by default** | One payment in a hundred | None | A year in which no payment comes back tests nothing of this version. |

## 24. Rules Version 16

A world of version 16 is a version 15 world in which some accounts get an offer (`../rules/second-rate-design.md`). Everything above holds for it as it does for version 15, with what this section adds.

### 24.1 Parameters

Parameters of version 16, those of versions 17, 18, 20 and 21 among them, have these settings beside those of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1 and §23.1, and no other parameters have one (`NC-GYM-CARD-WORLD-1344`). The first is the run parameter `OFFERS`; the rules read all others from the records alone.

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
| `offer_payers` | (`own`, 4), (`free`, 2), (`free_cent`, 1), (`clear`, 2), (`clear_cent`, 1) | 1 to 6 rows, each name once, weight at least 1 | How an account pays while its offer runs (§24.2) |

The numbers are the card year's own invention and describe no market. `set_rules_version` adds the defaults when it makes version 16 of parameters without them (`NC-GYM-CARD-WORLD-1342`), changes nothing at version 16 (`NC-GYM-CARD-WORLD-1395`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-1343`). Values outside the table are refused (`NC-GYM-CARD-WORLD-1345`, `NC-GYM-CARD-WORLD-1396`), and those on its bounds are not (`NC-GYM-CARD-WORLD-1346`).

**The set `offers`** is `interest` (§16.1) at this version, without stand-in, refunds, disputes, credentials, estimates, payouts and returns: 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles`, `payment_return_permille` and each share of §2.8, §17.1 and §19.1 to §22.1, every request reading the chip, and the defaults for the rest; with `accounts = 32`, `end_date = 2028-10-31`, `offer_permille = 750`, `offer_deferred_permille = 500`, `offer_spread_days = 20`, `offer_window_max = 2`, `offer_further_max = 7`, `offer_least` (1, 1), (4, 4,000), `offer_payers` (`own`, 2), (`free`, 2), (`free_cent`, 1), (`clear`, 2), (`clear_cent`, 2), (`over`, 6), `burst_permille = 60` (`NC-GYM-CARD-WORLD-1341`).

- **Ten months.** An offer runs at least seven cycles after the one in which it arrives. In a shorter range none would end, and the end is where a wrong division becomes dear.
- **Two balances alone.** What refunds and take-backs do beside an offer is in the worked examples RO1 to RO8 of `../rules/versions-together-examples.md` and in the streams of the proof leaf.
- **One settlement step a day**, so the stream can be compared at every barrier.
- **Payers that follow the statement.** An account that pays the minimum, or everything, gets nearly the same division from any rule. The ways `free`, `free_cent`, `clear` and `clear_cent` put the payment on the amounts at which one cent decides. `over` leaves a credit behind.
- **Many bursts and a small least amount.** Together with `over` they bring what is rare: one step that posts a debit of each balance for an account in credit.

What the oracle shows for this stream is the *offer floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Two balances, more than the minimum (`NC-GYM-CARD-WORLD-1354`) | a payment above the minimum and below the statement, with both parts above 0: what 1026.53 orders |
| The same in the last two cycles (`NC-GYM-CARD-WORLD-1355`) | such a payment while the order is turned |
| Grace kept beside an open offer (`NC-GYM-CARD-WORLD-1356`) | a standard part covered, a statement not |
| Grace lost by one cent (`NC-GYM-CARD-WORLD-1357`) | one cent less than the interest-free amount |
| Interest at the offer's rate (`NC-GYM-CARD-WORLD-1358`) | at least a cent of it on a statement |
| Deferred interest waived (`NC-GYM-CARD-WORLD-1359`) | an offer that ends with nothing left and an accrued sum above 0 |
| One cent left (`NC-GYM-CARD-WORLD-1360`) | an offer that ends with one cent, and the accrued interest charged |
| A late fee with two balances (`NC-GYM-CARD-WORLD-1361`) | on a statement that follows one with both parts |
| Posted after the window (`NC-GYM-CARD-WORLD-1362`) | an amount posted to the offer after its `last_day` |
| Too small for the offer (`NC-GYM-CARD-WORLD-1363`) | a purchase in the window below the least amount |
| A reversal in part (`NC-GYM-CARD-WORLD-1364`) | of a purchase that belongs to the offer |
| A promotional offer that ends (`NC-GYM-CARD-WORLD-1365`) | with something left |
| Accrued interest in a minimum (`NC-GYM-CARD-WORLD-1366`) | a minimum above 2,500 and below the balance on the statement that charges it |
| A credit too small for both (`NC-GYM-CARD-WORLD-1400`) | one step that posts a standard debit and one of the offer for an account whose credit is smaller than their sum |

The last situation stands for the order of an ordinary cycle alone. That of the last two cycles, which is the other way round, shows in no generated stream. A purchase is cleared at most 31 days after it is made (`clearing_lag_weights`), and the last two cycles begin at least four cycles after the window. The example T36 of `../rules/second-rate-examples.md` has that order, as a case of the proof leaf's `attack oracle` at every scale.

### 24.2 Offers and payments

| Concern | No. | Key | Draws |
|---|---|---|---|
| `OFFER` | 36 | account | `chance(offer_permille)`, `chance(offer_deferred_permille)`, `chance(offer_zero_permille)`, `next()`, `below(offer_spread_days)`, `below(86,400,000)`, one `below` each for the window and the further cycles, `weighted(offer_least)`, always all of them |
| `OFFER_PAY` | 37 | account | `weighted(offer_payers)` |

An account with an offer gets one `RATE_OFFER`, stamped that day and millisecond after the start of the range (`NC-GYM-CARD-WORLD-1347`). One that would be stamped after the range is not written, and no line of the manifest counts it. An account with a rate of 0 gets none, because no rate is lower. The rate of a promotional offer is 0, or `next() mod min(rate of the account, offer_rate_max + 1)` (`NC-GYM-CARD-WORLD-1348`). At one time an offer stands after a payment, a limit and a reversal.

While its offer runs, an account pays for a statement by its way of `OFFER_PAY`. `S`, `O` and the minimum are those of the statement, asked of the oracle (`NC-GYM-CARD-WORLD-1349`):

| Way | Amount |
|---|---|
| `own` | what its payment behaviour gives without an offer |
| `free` | the amount that keeps purchases free of interest (`../rules/second-rate-design.md` §7); the minimum when `S` is 0 |
| `free_cent` | one cent less; the minimum when `S` is 0 |
| `clear` | the minimum, and for the last statement before the offer ends the offer part, if that is more |
| `clear_cent` | the same with one cent less than the offer part |
| `over` | `S + O` and 30,000 cents more |

Day, edge and split follow from the `PAYMENT` stream as for every payment. No purchase attempt, limit, rate or payment behaviour changes with these settings (`NC-GYM-CARD-WORLD-1351`). With `offers_per_account = 0` the ingress has the bytes of the version 15 world (`NC-GYM-CARD-WORLD-1350`).

**No dispute and no return beside an offer.** The rules have no lines for an account with both (`../rules/second-rate-design.md` §12). So an account that gets an offer disputes nothing (`NC-GYM-CARD-WORLD-1401`), and none of its payments comes back (`NC-GYM-CARD-WORLD-1402`). Its draws are taken and count as no hit, so no other account changes.

The oracle needs `offers_per_account` and no other setting of this section (`NC-GYM-CARD-WORLD-1352`). The digests of the set `offers`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-1353`).

### 24.3 Manifest

A manifest of version 16 has 16 as its `rules_version`, the lines of version 15 and thirteen more, so that a well-formed one has 177 lines. Twelve are one parameter line for each name of §24.1, in the order of that table, directly after `payment_again_days_max` (`NC-GYM-CARD-WORLD-1367`). With the defaults they are:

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

One is a count, `records_rate_offer`, after `records_payment_return` (`NC-GYM-CARD-WORLD-1368`). `slot_count` is that of `../rules/second-rate-design.md` §4.2 (`NC-GYM-CARD-WORLD-1371`), and its limit is judged with it (`NC-GYM-CARD-WORLD-1393`). `to_bytes` writes these lines at versions 16, 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1394`), and `WorldParams::lines` gives those of the parameters (`NC-GYM-CARD-WORLD-1398`). The reader refuses the lines at another version (`NC-GYM-CARD-WORLD-1369`), and at this one their absence and values outside §24.1 (`NC-GYM-CARD-WORLD-1370`).

### 24.4 Well-formed streams

The properties of a version 15 stream hold for one of this version. An offer is a message of one leg (`NC-GYM-CARD-WORLD-1372`, `NC-GYM-CARD-WORLD-1387`), which stands directly behind the returns in the order of W15, in account order (`NC-GYM-CARD-WORLD-1388`), and is counted like the others (`NC-GYM-CARD-WORLD-1389`, `NC-GYM-CARD-WORLD-1390`). W11 asks that it is addressed to the OFFER slot of the account whose AUTH slot it names (`NC-GYM-CARD-WORLD-1391`). There is one property more, by which no stream of a lower version is judged (`NC-GYM-CARD-WORLD-1374`):

| # | Property |
|---|---|
| W36 | Every `RATE_OFFER` stands after the opening of the account that its `account_slot` names and is that account's only one. Its terms lie in the ranges of the manifest's settings, and its rate is below that of the opening (`NC-GYM-CARD-WORLD-1373`) |

That an account with an offer has no dispute and no return is a property of generated streams alone. No W speaks of it, and a checker of the rules leaf names what it cannot judge (`NC-GYM-CARD-RULES-OFFER-134`).

### 24.5 Mutation kinds

Version 16 has the 158 kinds of version 15 and five more, 163 in all (`NC-GYM-CARD-WORLD-1375`), which have no target in a stream of a lower version or one without offers (`NC-GYM-CARD-WORLD-1376`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 159 | `offer_out_of_range` | offers | the offer | One field gets a value out of range | `below(8)`: `offer_kind` 0, 3; `window_cycles` 0, 13; `further_cycles` 5, 37; `rate` 10,001; least amount 0 | W36, and W12 for the last |
| 160 | `offer_byte_nonzero` | offers | the offer | One payload byte from 9 to 63 becomes 1 | `9 + below(55)` | W3 |
| 161 | `offer_repeated_other_terms` | offers | the offer | A copy of the other kind, at rate 0 and with 6 further cycles, or 7 where the offer has 6, is inserted directly after the next TICK | none | W4, W10, W36 |
| 162 | `offer_rate_not_lower` | offers | the offer | It becomes promotional at the rate of its account | none | W36 |
| 163 | `offer_misaddressed` | offers | the offer | `domain_id` becomes the OFFER slot of the next account, or an OFFER_STATEMENT slot | `below(2)`; for the second `below(accounts × statements_per_account)` | W11 |

Their edits are `NC-GYM-CARD-WORLD-1377` to `NC-GYM-CARD-WORLD-1381`, and what they break is `NC-GYM-CARD-WORLD-1382`. The settings stay as they are (`NC-GYM-CARD-WORLD-1383`), and the choice `file` of §8.4 counts offers as a kind (`NC-GYM-CARD-WORLD-1397`). For the kinds of the versions before an offer is one more message and its leg one more data record (`NC-GYM-CARD-WORLD-1399`).

- **Rejected offers (159, 160, 163).** The offer is dead-lettered with reason 11, and the account has one balance for the whole stream (`NC-GYM-CARD-WORLD-1384`).
- **A second offer (161).** The first one stays. No table changes (`NC-GYM-CARD-WORLD-1385`).
- **An offer that is refused (162).** The record is valid and is written to its slot; settlement gives it state 4 (`NC-GYM-CARD-WORLD-1386`).

### 24.6 Interface

```rust
pub enum Rules { /* those of version 15 */ V16(/* those of V15 */ OfferParams) }
/// The settings of §24.1, in the order of their lines. `default` gives the defaults.
pub struct OfferParams { pub offers_per_account: u32, pub offer_permille: u32, pub offer_deferred_permille: u32, pub offer_zero_permille: u32,
                         pub offer_rate_max: u16, pub offer_spread_days: u32, pub offer_window: (u8, u8), pub offer_further: (u8, u8),
                         pub offer_least: Vec<(u32, u32)>, pub offer_payers: Vec<(OfferPayer, u32)> }
pub enum OfferPayer { Own, Free, FreeCent, Clear, ClearCent, Over }
impl Rules { /// The settings of §24.1, at versions 16, 17, 18, 20 and 21.
    pub fn offers(&self) -> Option<&OfferParams>; }
impl WorldParams { pub fn offers() -> Self; }
```

`Rules::of(16)` has the settings of `Rules::of(15)` and the defaults of §24.1 (`NC-GYM-CARD-WORLD-1392`).

### 24.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Ways of paying** | Six of their own, drawn beside the behaviours | More rows in `payer_classes` | The behaviours of the versions before and their draws stay as they are. |
| **Asked of the oracle** | Both parts of a statement and its minimum | Computed by the generator | A third program for the division would have to be checked as well. |
| **An account at a rate of 0** | Gets no offer | Gets one that is refused | A stream described as well formed holds no refused offer. The mutation kind 162 makes one. |
| **Disputes and returns beside an offer** | Kept away by the generator | Left in, and skipped by the checker; the offer withheld from an account that disputes | A stream described as well formed must have one right table. Withholding the offer would ask for the claims before the offers are drawn. |
| **One set** | `offers`, with both kinds of offer | A set for each kind | Both share every rule but the end. |
| **Length of the set** | Ten months | The calendar year | Every offer that arrives early ends in it, and the models stay fast enough for every barrier. |

## 25. Stand-In Completed (Rules Version 17)

A version 17 world is a version 16 world with longer silences, with the issuer's late answers, with reports of refusals, and with a loss of some of both. What this document says of version 16 parameters, streams, manifests and mutations holds for version 17 as well, parts, reversals, interest, refunds, forgeries, numbers, estimates and payouts included, except as this section says. The rules are in `../rules/stand-in-complete-design.md`, and the reference model gets their six new parameters (`NC-GYM-CARD-WORLD-1433`).

### 25.1 Settings

Version 17 parameters have these eight *day settings* beside those of version 16, and only version 20 and version 21 parameters have them too (`NC-GYM-CARD-WORLD-1425`):

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `standin_day2_sum` | 75,000 | `0 … 99,999,999` | The rules' `STANDIN_DAY2_SUM`, in cents |
| `standin_day3_sum` | 75,000 | `0 … 99,999,999` | `STANDIN_DAY3_SUM` |
| `standin_day4_sum` | 75,000 | `0 … 99,999,999` | `STANDIN_DAY4_SUM` |
| `standin_day2_count` | 8 | `0 … 31` | `STANDIN_DAY2_COUNT` |
| `standin_day3_count` | 8 | `0 … 31` | `STANDIN_DAY3_COUNT` |
| `standin_day4_count` | 8 | `0 … 31` | `STANDIN_DAY4_COUNT` |
| `late_answer_lost_permille` | 50 | `0 … 1000` | Late answers per 1,000 that never arrive |
| `advice_lost_permille` | 50 | `0 … 1000` | Reports per 1,000 that never arrive |

Two settings of version 6 have another range here: `standin_day_count` is at most 31, and `outage_max_s` may be up to 432,000, which is five days. Neither the four sums nor the four numbers may fall from one day to the next. Values outside are refused (`NC-GYM-CARD-WORLD-1426`), those on the bounds are not (`NC-GYM-CARD-WORLD-1428`). In the interface they are the last part, `DayParams`, of `Rules::V17` (§11, `NC-GYM-CARD-WORLD-1427`). `set_rules_version` adds the defaults when it makes version 17 (`NC-GYM-CARD-WORLD-1422`), changes nothing at version 17 (`NC-GYM-CARD-WORLD-1423`) and takes the eight away when it makes a lower version (`NC-GYM-CARD-WORLD-1424`); a value of the other two that the lower version does not accept is then refused by `validate`.

**The set `standin-days`** is `standin` with `rules_version = 17` and these changes (`NC-GYM-CARD-WORLD-1421`): `end_date = 2028-04-30`, `approvals_per_account = 512`, `activity_classes` (1, 1,500), (1, 2,500), `standin_day_sum = 20000`, `standin_day2_sum = 30000`, `standin_day3_sum = 40000`, `standin_day4_sum = 45000`, `standin_day_count = 2`, `standin_day2_count = 4`, `standin_day3_count = 5`, `standin_day4_count = 6`, `answer_slow_permille = 200`, `answer_slow_max_ms = 20000`, `outage_permille = 60`, `outage_max_s = 432000`, `advice_delay_max_s = 43200`, `late_answer_lost_permille = 100` and `advice_lost_permille = 30`. Nothing that versions 7 to 14 add happens in it: `split_permille = 0`, `reversal_permille = 0`, `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0`, `refund_permille = 0`, `disputes_per_account = 0`, `dispute_permille = 0`, `missing_payment_permille = 0`, `authentication_failed_permille = 0`, `forged_permille = 0`, `wallet_permille = 0`, `second_token_permille = 0`, `virtual_card_permille = 0`, `number_misuse_permille = 0`, `estimate_permille = 0`, `payout_cycles = 0`, `payout_request_permille = 0` and `refund_duplicate_permille = 0`, and the other settings of §15.1, §17.1, §18.1, §20.1, §21.1 and §22.1 have their defaults. It has 12,231 records.

- **Silences of up to five days**, so that blocks reach day 4 and end there with the issuer still silent.
- **Many slow answers**, so that late answers come in numbers, and an answer in time soon ends a block.
- **Reports within half a day.** Most blocks then end with equal figures, and a break stands out.
- **No part, reversal, refund, forgery or number.** So each count below comes from the rules of stand-in alone. No set shows how those meet a block (`../proof/proof-design.md` §27.6).

What the oracle shows for this stream is its floor. Each count is at least what the table says:

| Situation | At least | There are |
|---|---|---|
| Approved by the network on each day of a block (`NC-GYM-CARD-WORLD-1444`) | 1 | 618 on day 1, 169, 73 and 32 |
| Refused by the block, where limits that start again each day approve (`NC-GYM-CARD-WORLD-1445`) | 5 | 52 |
| Approved by the block, where the limits of day 1 refuse (`NC-GYM-CARD-WORLD-1446`) | 5 | 191 |
| A block ends after an answer in time on each of the days 1 to 3, and after day 4 (`NC-GYM-CARD-WORLD-1447`) | 1 | 238, 191, 37 and 49 |
| A CHECKPOINT at which a block stands on day 2, 3 and 4 (`NC-GYM-CARD-WORLD-1448`) | 3 | 278, 86 and 49 |
| Refused by the issuer only because of a late yes in its window (`NC-GYM-CARD-WORLD-1449`) | 1 | 4 |
| A report of a refusal; a report that comes after the mark (`NC-GYM-CARD-WORLD-1450`) | 5; 1 | 208; 189 |
| A block that ends with a difference (`NC-GYM-CARD-WORLD-1451`) | 1 | 111 |

No CHECKPOINT of it lies between a request and its late answer (`../rules/stand-in-complete-design.md` §14). The streams for that are in `../proof/proof-design.md` §27.

### 25.2 Draws

| Concern | Number | Key | Draws, in order |
|---|---|---|---|
| `LATE_LOSS` | 38 | account, key day, candidate | `chance(late_answer_lost_permille)`; `chance(advice_lost_permille)`, both always (`NC-GYM-CARD-WORLD-1435`) |

It is drawn from in worlds of version 17 and of version 20 only, so every other world keeps its draws. A purchase attempt keeps its account, time, merchant and amount, and with `estimate_permille` at 0 its number, when the version changes from 14 to 17 or one of the eight settings changes (`NC-GYM-CARD-WORLD-1431`). A version 17 world with no silence and no answer above the timer has the ingress bytes of the version 13 world with the same settings (`NC-GYM-CARD-WORLD-1432`).

**Silences.** `OUTAGE` is drawn as at version 15. A silence can cover a request when it began on the same day or on one of the five days before (`NC-GYM-CARD-WORLD-1434`); at versions 6 to 14, where no silence is longer than a day, one day before is enough.

### 25.3 Late answers and reports

- **The late answer.** Every late request whose issuer answers at all has one, unless the first draw loses it (`NC-GYM-CARD-WORLD-1436`). It stands at the request's time plus its `answer_ms` (`NC-GYM-CARD-WORLD-1437`), after everything else of that millisecond (rank 13, by approval slot id, `NC-GYM-CARD-WORLD-1438`), the issue of a number included. It is a message of one `LATE_ANSWER` leg with the request's amount and its payload bytes 0 to 19 (`NC-GYM-CARD-WORLD-1439`). How the card was presented and under which number stands on the request alone. One at or after `end` is not written and counted in `late_answers_beyond_range` (`NC-GYM-CARD-WORLD-1440`). A late request that `card.edge` refuses as forged, one whose token the network refuses and one with a virtual card have a late answer too: the line asks for the time alone, and the record then answers no approval of the network and changes nothing.
- **The report.** Every late request with a log entry has one, whether the network approved or refused it, unless the second draw loses it (`NC-GYM-CARD-WORLD-1441`). A forged request that `card.edge` refuses has no log entry and no report. Its time is that of version 6: `1 + below(advice_delay_max_s)` seconds after the end of the silence, or after the request where the issuer was slow.
- **What is lost** is counted (`NC-GYM-CARD-WORLD-1442`). A generated world never writes a wrong amount, a repeat or a late answer without its request. Those are mutations.

**Breaks need no loss.** With both losses at 0 and `advice_delay_max_s = 1`, a world with silences still has blocks that end before their reports can arrive, and one without silences has none (`NC-GYM-CARD-WORLD-1443`). For `standin-days` with those settings up to 2028-02-29 the oracle counts 13 breaks with its silences and 0 with `outage_permille = 0`.

### 25.4 The manifest

A version 17 manifest has `rules_version = 17`, the lines of version 16 and thirteen more, so that a well-formed one has 190 lines (`NC-GYM-CARD-WORLD-1452`):

| Directly after | Lines |
|---|---|
| `standin_day_count` | `standin_day2_sum`, `standin_day3_sum`, `standin_day4_sum`, `standin_day2_count`, `standin_day3_count`, `standin_day4_count` |
| `advice_delay_max_s` | `late_answer_lost_permille`, `advice_lost_permille` |
| `records_advice` | `records_late_answer` |
| `advices_beyond_range` | `advices_lost`, `late_answers`, `late_answers_beyond_range`, `late_answers_lost` |

A manifest of version 20 or 21 has the five run parameters of version 20 between `standin_day_count` and the six (§28.4). The lines that version 7 puts directly after `advice_delay_max_s` and `advices_beyond_range`, and `records_reversal`, which it puts directly after `records_advice`, stand behind these here. Example S121 of `../rules/stand-in-complete-examples.md` has the thirteen with their default values. The reader refuses the thirteen at another version than 17, 18, 20 and 21 (`NC-GYM-CARD-WORLD-1454`), and at these their absence (`NC-GYM-CARD-WORLD-1455`) and values that §25.1 does not accept (`NC-GYM-CARD-WORLD-1456`), each with a message of its own (`NC-GYM-CARD-WORLD-1457`). `WorldParams::lines` has the parameter lines (`NC-GYM-CARD-WORLD-1453`), and an edited stream may have its records counted anew (`NC-GYM-CARD-WORLD-1472`).

### 25.5 Well-formed streams

| Id | Property at version 17 |
|---|---|
| W3, W15 | The known kinds are those of version 15, 16 and 17; `LATE_ANSWER` stands after `CREDENTIAL` in the order (`NC-GYM-CARD-WORLD-1458`, `NC-GYM-CARD-WORLD-1460`) |
| W9 | A message may be one `LATE_ANSWER` leg (`NC-GYM-CARD-WORLD-1459`) |
| W11 | A `LATE_ANSWER` names in `domain_id` the AUTH slot of its account, equal to its `account_slot`, an approval of that account, and its issuer (`NC-GYM-CARD-WORLD-1462`) |
| W16 | `late_answers` is the number of `LATE_ANSWER` legs in the file (`NC-GYM-CARD-WORLD-1463`) |
| W37 | Each `LATE_ANSWER` names a late request that stands before it and whose issuer answers at all, has its amount and its payload bytes 0 to 19, is stamped with the request's time plus its answer time, and is the only one for it (`NC-GYM-CARD-WORLD-1464`) |

The records of kind 17 are counted by themselves and compared with `records_late_answer` (`NC-GYM-CARD-WORLD-1461`). W21 holds as at version 12. An `ADVICE` for a request that the network refused keeps it. `check` judges no W37 below version 17 (`NC-GYM-CARD-WORLD-1466`), and from version 17 on reports every property that a stream breaks (`NC-GYM-CARD-WORLD-1465`). It does not see `advices_lost`, `late_answers_lost` or `late_answers_beyond_range`: a late request without a late answer or a report may have been declined unlogged, lost, or been too near the end.

### 25.6 Mutations

Kinds 164 to 173 come after those of version 16 (`NC-GYM-CARD-WORLD-1467`) and exist at versions 17, 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1468`). Late answers are messages, from which the older kinds choose as well (`NC-GYM-CARD-WORLD-1469`). `unknown_kind` offers 0, 18 and 65,535 here (`NC-GYM-CARD-WORLD-1470`). An edited stream keeps the settings and counts of its base (`NC-GYM-CARD-WORLD-1471`).

| No. | Name | Targets | Edit | Breaks |
|---|---|---|---|---|
| 164 | `late_answer_lost` | late answers | The record is removed (`NC-GYM-CARD-WORLD-1473`) | W16 |
| 165 | `late_answer_repeated` | late answers | A copy is inserted directly after it (`NC-GYM-CARD-WORLD-1474`) | W9, W16, W37 |
| 166 | `late_answer_after_step` | late answers | It moves to directly after the next TICK, contents unchanged (`NC-GYM-CARD-WORLD-1475`) | W4, W5 |
| 167 | `late_answer_before_request` | late answers | It moves to directly before its request, contents unchanged (`NC-GYM-CARD-WORLD-1476`) | W4, W37 |
| 168 | `late_answer_changed` | late answers | `primary_value` becomes 1, or 2 when it is 1 (`NC-GYM-CARD-WORLD-1477`) | W37 |
| 169 | `late_answer_other_issuer` | late answers | `issuer` becomes one higher, modulo 65,536 (`NC-GYM-CARD-WORLD-1478`) | W11, W37 |
| 170 | `late_answer_payload_nonzero` | late answers | Payload byte `20 + below(44)` becomes 1 (`NC-GYM-CARD-WORLD-1479`) | W3, W37 |
| 171 | `late_answer_bad_timestamp` | late answers | `timestamp_ns` becomes the drawn one of 0, `OPEN_NS − 1`, `END_NS` and the largest `u64` (`NC-GYM-CARD-WORLD-1480`) | W5, W37 |
| 172 | `late_answer_stray` | requests in time | A `LATE_ANSWER` with the request's message number, payload bytes 0 to 19 and amount, one nanosecond later, is inserted directly after its record leg (`NC-GYM-CARD-WORLD-1481`) | W9, W16, W37 |
| 173 | `late_answer_invented` | requests whose issuer never answers | The same (`NC-GYM-CARD-WORLD-1482`) | W9, W16, W37 |

What the oracle says of them over `standin-days`: a repeat and a stray leave every table as it is (`NC-GYM-CARD-WORLD-1483`); 170 and 171 give dead letters with reason 11 (`NC-GYM-CARD-WORLD-1484`); a late answer that is lost and one moved behind the step give the same tables (`NC-GYM-CARD-WORLD-1485`); and an invented one is taken where the account has the credit (`../rules/stand-in-complete-design.md` §14).

`GENERATOR_VERSION` stays 1: no stream of an older version changes. `standin-days` and its mutation with each of the kinds 1 to 64 and 164 to 173 once are pinned like the sets of §3.4 (`NC-GYM-CARD-WORLD-1429`, `NC-GYM-CARD-WORLD-1430`).

In the interface version 17 adds:

```rust
/// The settings of §25.1, in the order of their lines. `default` gives the defaults.
pub struct DayParams {
    pub standin_day2_sum: u32, pub standin_day3_sum: u32, pub standin_day4_sum: u32,
    pub standin_day2_count: u32, pub standin_day3_count: u32, pub standin_day4_count: u32,
    pub late_answer_lost_permille: u32, pub advice_lost_permille: u32,
}
impl Rules { /// The settings of §25.1, at versions 17, 18, 20 and 21.
    pub fn days(&self) -> Option<&DayParams>; }
impl WorldParams { pub fn standin_days() -> Self; }
// the counts of a manifest, beside `advices_beyond_range`
//     pub late_answer: u64, pub advices_lost: u64, pub late_answers: u64, pub late_answers_beyond_range: u64, pub late_answers_lost: u64
```

### 25.7 Decisions

| Decision | Chosen | Rejected | Why |
|---|---|---|---|
| **What a lost record is** | A draw of the generator, in a well-formed stream | A mutation alone | The comparison at the end of a block exists for it, and an ordinary year should show it at work |
| **Time of the late answer** | The request's time plus its answer time, to the millisecond | A second draw | The request already says how long the issuer takes |
| **Silences of five days** | A greater bound of `outage_max_s` | A setting for a long silence of its own | One kind of silence has one length |
| **A name for a long world** | `standin-days` beside `standin` | `standin` at version 17 | Its silences end within a day, so few of its blocks see a second one |

## 26. Rules Version 18

A version 18 world is a version 17 world in which some of the accounts open during the range (`../rules/account-openings-design.md`). Everything above holds for it as it does for version 17, with what this section adds.

### 26.1 Parameters

Version 18 parameters have these two settings beside those of version 17, those of versions 20 and 21 have them too, and no other parameters have one (`NC-GYM-CARD-WORLD-1505`). Neither is a run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `opening_permille` | 100 | `0 … 1000` | Accounts per 1,000 that open during the range |
| `opening_edge_permille` | 100 | `0 … 1000` | Of these, those per 1,000 that open on or beside a day or an instant at which the rules turn |

Both defaults are invented. They say nothing of how many accounts an issuer opens in a year: they give a stream enough late openings to look at without making them the rule. Over the 1,000 accounts and the seed of `slice`, in a range of the whole year 2028, 102 accounts open late, 30, 25, 19 and 28 in the four quarters.

`set_rules_version` adds the defaults when it makes version 18 of parameters without them (`NC-GYM-CARD-WORLD-1502`), changes nothing at version 18 (`NC-GYM-CARD-WORLD-1503`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-1504`). Values outside the table are refused (`NC-GYM-CARD-WORLD-1506`), and those on its bounds are not (`NC-GYM-CARD-WORLD-1507`). All other bounds are those of version 17.

**The set `openings`** is `parts` (§15.1) with `rules_version = 18` and these changes (`NC-GYM-CARD-WORLD-1501`): `accounts = 48`, `opening_permille = 800` and `opening_edge_permille = 700`. Nothing that versions 8 to 17 add happens in it: `rate_bands` (1, 0, 0); 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles`, `offers_per_account`, `late_answer_lost_permille`, `advice_lost_permille` and each share of §16.1 to §24.1; every request reads the chip; the defaults for the rest. Its cycle days are 5 to 8, its range is 1 January to 10 March 2028, and a step settles every four hours. The first cycles are short, most accounts have two statements, and an account that opens in the last days has none.

What the oracle shows for this stream is the *openings floor*. An account that opens during the range is called a *late* one here. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| The first and the last day (`NC-GYM-CARD-WORLD-1522`) | a late account that opens on the first day of the range, and one that opens on its last day |
| Its own cycle day (`NC-GYM-CARD-WORLD-1523`) | a late account that opens on its cycle day and has a statement |
| A cycle of one day (`NC-GYM-CARD-WORLD-1524`) | a late account whose first statement closes on the day after its opening day |
| The day after its cycle day (`NC-GYM-CARD-WORLD-1525`) | a late account that opens on the day after a day with its cycle day, and has a statement |
| The edges of a day (`NC-GYM-CARD-WORLD-1526`) | an opening in the first millisecond of a UTC day, and one in the last |
| Opening and purchase in one window (`NC-GYM-CARD-WORLD-1527`) | a request that is approved, with no TICK between the account's opening and it |
| A short cycle with a balance (`NC-GYM-CARD-WORLD-1528`) | a late account that is approved for a purchase before its first cycle closes, and whose first statement has a new balance above 0 |
| A late fee (`NC-GYM-CARD-WORLD-1529`) | a late account with a `late_fee` other than 0 on its second statement |
| No statement (`NC-GYM-CARD-WORLD-1530`) | a late account with a `cycles_closed` of 0 at the end |
| An expiry (`NC-GYM-CARD-WORLD-1531`) | a late account with an approval that is `EXPIRED` |
| A request limit (`NC-GYM-CARD-WORLD-1532`) | a late account with a `request_limit` other than 0 |

### 26.2 When an account opens

For each account the generator draws, before the first record, whether it opens during the range and when. All six draws are made for every account (`NC-GYM-CARD-WORLD-1508`):

| Concern | No. | Key | Draws |
|---|---|---|---|
| `OPENING` | 39 | account | `chance(opening_permille)`; `below(D)`; `below(86,400,000)`; `chance(opening_edge_permille)`; `below(6)`; `below(3)` |

When the first misses, the account opens before the range, with the opening message of §4.1 in its place there. Otherwise it opens on the day `start_date +` the second draw, at the millisecond of that UTC day which the third gives. When the fourth hits, the fifth and the sixth replace the two (`NC-GYM-CARD-WORLD-1509`):

| Fifth draw | Day | Sixth draw | Time |
|---|---|---|---|
| 0 | the first day of the range | 0 | the drawn one |
| 1 | the last day of the range | 1 | 00:00:00.000 |
| 2 | the first day at or after the drawn one that has the account's cycle day | 2 | 23:59:59.999 |
| 3 | the day before that | | |
| 4 | the day after that | | |
| 5 | the drawn one | | |

A day outside the range becomes the nearest one inside it. The message is the one of §4.1, with the same credit limit and cycle day (`NC-GYM-CARD-WORLD-1510`).

**What the cardholder buys before the account opens is not written.** Its attempts are drawn as in every world, and those timed before the opening are left out and counted in `requests_before_opening` (`NC-GYM-CARD-WORLD-1511`). Request numbers count the attempts that are written, from 0, so the pre-pass of §4.4 counts those alone. Without the purchase there is no clearing, reversal, merchant refund or dispute of it either. Everything else that is drawn for a time before the opening comes at the millisecond of the opening, after it and in the order of the times drawn (`NC-GYM-CARD-WORLD-1512`): a limit (§4.7), the issue and the end of a number (§20.3), an offer (§24.2), and a refund that names no purchase (§17.2).

**Statements.** The first statement of a late account is that of the first day after its opening day which has its cycle day. The generator asks the model for a statement on the closing days of the account that lie after its opening day, and on no other (`NC-GYM-CARD-WORLD-1513`). It gives the model nothing else: the rules find the opening day themselves.

**What stays put.** No other draw moves with the two settings, so accounts, attempts, merchants, amounts and limits are those of the version 17 world (`NC-GYM-CARD-WORLD-1515`), except that the request numbers of a late account start later. With `opening_permille = 0` the ingress has the bytes of the version 17 world (`NC-GYM-CARD-WORLD-1514`). A longer range moves the openings, since the day is drawn over the range. The digests of the set `openings`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-1533`, `NC-GYM-CARD-WORLD-1534`).

### 26.3 Manifest

A version 18 manifest has `rules_version = 18`, the lines of version 17 and four more, so that a well-formed one has 194 lines (`NC-GYM-CARD-WORLD-1516`). Two are parameter lines, directly after `reversal_permille`. With the defaults they are:

```
opening_permille = 100
opening_edge_permille = 100
```

The others are counts, directly after `approvals_split`: `accounts_opened_later`, the openings that stand after the first TICK, and `requests_before_opening`, the attempts inside the range that are left out (`NC-GYM-CARD-WORLD-1517`).

The reader refuses the four at another version than 18, 20 and 21 (`NC-GYM-CARD-WORLD-1518`), at these their absence (`NC-GYM-CARD-WORLD-1519`), and values outside §26.1 (`NC-GYM-CARD-WORLD-1520`). `to_bytes` writes them at versions 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1521`).

### 26.4 Well-formed streams

The properties of a version 17 stream but W8 hold for one of version 18. In place of W8 (`NC-GYM-CARD-WORLD-1535`) stands a property that only the streams of versions 20 and 21 are judged by too (`NC-GYM-CARD-WORLD-1539`):

| # | Property |
|---|---|
| W38 | There is exactly one `ACCOUNT_OPEN` per account. Those before the first TICK are in account order and stamped `start − P`, and nothing else stands there. Every other one is stamped inside the range. No other data record of an account stands before its opening (`NC-GYM-CARD-WORLD-1536`) |

- **W18.** The first closing day of an account is the first day after its opening day that has its cycle day. For an opening before the first TICK it is the first such day of the range (`NC-GYM-CARD-WORLD-1537`). The opening day is the UTC day of the timestamp, since in a stream with W5 the message stands in the window of its timestamp.
- **W16.** `accounts_opened_later` is the number of `ACCOUNT_OPEN` legs after the first TICK (`NC-GYM-CARD-WORLD-1538`).
- **The account of a leg** is for W38 the one whose AUTH slot its `account_slot` names, for a limit or a `CREDENTIAL` the one its `domain_id` names, and for a request of version 21 the one that the resolver finds. A leg that names no account is left to W11, and one that finds none to W40.

`check` does not see that `requests_before_opening` or one of the two settings is another number than the stream was made with. An opening stamped at another time of its day and moved to the place of that time, with the messages between renumbered, keeps every property when it passes no record of its account.

### 26.5 Mutation kinds

Version 18 has the 173 kinds of version 17 and four more, 177 in all (`NC-GYM-CARD-WORLD-1540`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1541`). A *late opening* is an `ACCOUNT_OPEN` after the first TICK. The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 174 | `opening_changed` | late openings | the opening | A copy with another cycle day, `(cycle day + v) mod 28 + 1`, and a credit limit higher by one cent is inserted directly after the next TICK | `v = below(27)` | W4, W10, W13, W16, W38 |
| 175 | `opening_after_request` | late openings after which a request of the account with a later timestamp stands | the opening and the account's first request | The opening moves to directly after the request, contents unchanged | none | W4, W10, W38 |
| 176 | `request_before_opening` | as 175 | the opening and the account's first request | The request moves to directly before the opening, contents unchanged | none | W4, W10, W38 |
| 177 | `opening_ticks_damaged` | late openings whose account has a closing day in the range after its opening day | the TICKs between the opening and the one that ends that closing day | In each of these TICKs the lowest bit of `record_crc32` flips | none | W2 |

Their edits are `NC-GYM-CARD-WORLD-1542` to `NC-GYM-CARD-WORLD-1545`, and what they break is `NC-GYM-CARD-WORLD-1546`. The settings and the two counts stay as they are (`NC-GYM-CARD-WORLD-1548`).

- **A second opening (174).** The rules ignore it. The last table is that of the base (`NC-GYM-CARD-WORLD-1549`).
- **A request before the opening (175, 176).** It is answered as a request of an account that is not open and has no egress record (`NC-GYM-CARD-WORLD-1550`). When kind 175 carries the opening past a TICK that ends a day, its window begins after the day that it states, and the account has a later opening day.
- **A closing day in the step that finds the account (177).** The first TICK that is left after the opening ends the account's first closing day. The day that the message states lies in the window, so the step finds the account on it and closes its first cycle at once. The account has the opening day and as many statements as in the base (`NC-GYM-CARD-WORLD-1551`). A program that takes the last day of the window has one statement less. Each damaged TICK is a dead letter.

A late opening is one more target of the kinds that draw from openings, from all messages or from the data records. In the column "Breaks" of the tables before this one, W38 stands from version 18 on where W8 stands. `limit_before_opening` promises W20 and W38 alone there, since the limit can have the timestamp of the opening and stand in its window (`NC-GYM-CARD-WORLD-1547`).

### 26.6 Interface

```rust
pub enum Rules { /* V1 to V17, Unknown */ V18(/* those of V17, */ OpeningParams) }
/// The settings of §26.1, in the order of their lines. `default` gives the defaults.
pub struct OpeningParams { pub opening_permille: u32, pub opening_edge_permille: u32 }
impl Rules { /// The settings of §26.1, at versions 18, 20 and 21.
    pub fn openings(&self) -> Option<&OpeningParams>; }
impl WorldParams { pub fn openings() -> Self; }
// the counts of a manifest, beside `approvals_split`
//     pub accounts_opened_later: u64, pub requests_before_opening: u64
```

`Rules::of(18)` has what `Rules::of(17)` has and the defaults of §26.1 (`NC-GYM-CARD-WORLD-1552`), and `lines` has the two of §26.3 at their place (`NC-GYM-CARD-WORLD-1553`). The two counts are 0 below version 18.

### 26.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Which accounts open late** | A draw for each account | A fixed number, or the accounts with the highest numbers | With a draw a larger world keeps the openings of the accounts it had. |
| **Hard days** | A share of the late openings, by a setting | At least one opening on the first day, the last day and a cycle day in every stream | A guarantee needs a second look at all accounts after the draws, and an account then depends on the others. The set `openings` has a floor instead. |
| **Attempts before the opening** | Left out and counted | Written, for the rules to decline; moved behind the opening | A cardholder without an account sends nothing. Declines for an account that is not open are a mutation. Moved attempts would change the rate of the account. |
| **A limit, a number or an offer before the opening** | Comes with the opening | Left out | The issuer who gives an account these before it exists gives them when it opens. A number left out would leave requests that name it without one. |
| **When openings are spread** | Evenly over the range | A weight for each month | No source gives one. |
| **Damaged TICKs** | One kind for all TICKs up to the closing day | `corrupt_tick` with a high count | The closing day falls into the finding step only when no TICK between the two is left. |

## 28. Rules Version 20

A version 20 world is a version 18 world in which some cards' numbers are stolen and used, and the run has limits for it (`../rules/entry-limits-design.md`). Everything above that this document says of version 18 holds for it, late answers, reports of refusals and the losses of both included, with what this section adds or changes.

### 28.1 Parameters

Version 20 parameters have five run parameters more, and five settings, the *theft settings*. Version 21 parameters have them too, and no others have one of the ten (`NC-GYM-CARD-WORLD-1674`).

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

All values are the card year's own. No published figure stands behind one, and least of all behind the number of thefts. `set_rules_version` adds the defaults, those of the older sections too where they lack, when it makes version 20 (`NC-GYM-CARD-WORLD-1671`), changes nothing at version 20 (`NC-GYM-CARD-WORLD-1672`) and removes the ten when it makes a lower version (`NC-GYM-CARD-WORLD-1673`). Values outside the table are refused (`NC-GYM-CARD-WORLD-1675`).

The factor is a constant 10 below version 20. It is a setting here because a reusable card of up to 3,000 dollars is seldom used up in a month, and then nobody sees whether anything came back.

### 28.2 The set `limited`

It is `credentialed` (§20.2) with `rules_version = 20` and these values (`NC-GYM-CARD-WORLD-1677`):

- run parameters: `hold_days = 5`, `entry_max_swiped = 8000`, `entry_max_keyed = 4000`, `entry_max_on_file = 7000`, `entry_max_online = 9000`, `entry_points = 9`;
- settings: `stolen_permille = 500`, `stolen_large_permille = 500`, `stolen_requests_max = 40`, `stolen_gap_max_s = 300`, `reusable_limit_factor = 1`, `uncleared_permille = 300`, `number_misuse_permille = 100`, `credential_ended_permille = 100`, `number_use_permille = 700`.

No issuer has limits that low, and no year has a thief on every second account. The set is there so that each limit refuses requests that every other test would let through, and so that a virtual card is used again after something came back. The settings of §15.1, §16.1 and §17.1 are those of `credentialed`, those of §21.1, §22.1, §23.1, §25.1 and §26.1 have their defaults, but for `estimate_permille`, `payout_cycles`, `payout_request_permille`, `refund_duplicate_permille`, `payment_return_permille` and `opening_permille`, which are 0. So it has late answers and reports of refusals. Counted without them, with the stand-in limits of version 12, it has 4,203 records with 1,656 requests, 176 of them by thieves, and 218 requests get code 11. The late answers and the reports come on top, and an answer of the issuer that differs after one of them moves the counts of the clearings; the oracle has the last word on every count of this section. All of them, those of the floor and of §28.6 with them, were made before the versions were joined, by a model without versions 7 to 9, 11, 13 to 17. They are not the numbers of this version, and are counted again with a model that has all of them.

What the oracle shows for this stream is the *entry floor*. It stays when the values of the set change:

| Situation | What there is |
|---|---|
| A ceiling alone refuses (`NC-GYM-CARD-WORLD-1688`) | for each of the entry modes 3, 4, 5 and 6 a request with response 11 that is above its ceiling and that the points, the request limit, the controls and the credit would have let through |
| The points alone refuse (`NC-GYM-CARD-WORLD-1689`) | the same of a request of a thief and of one of a cardholder, not above a ceiling and with a number that was not passed |
| The cycle gives them back (`NC-GYM-CARD-WORLD-1690`) | an approved claimed request on an account whose points had refused one in an earlier cycle |
| Proof is not limited (`NC-GYM-CARD-WORLD-1691`) | a proven request that is approved above every ceiling, and one that is approved in a cycle in which the points refused another of its account |
| The network lends all the same (`NC-GYM-CARD-WORLD-1692`) | late claimed requests with response 6 above the ceiling, and with the points used up |
| Used for nothing (`NC-GYM-CARD-WORLD-1693`) | requests that used points and got response 2, 5, 9 and 10 |
| It comes back (`NC-GYM-CARD-WORLD-1694`) | a request by a virtual card that is approved and is above the limit of the card less all that was approved before |
| Both ends (`NC-GYM-CARD-WORLD-1695`) | a marked approval that ends `CLEARED`, and one that ends `EXPIRED` |

### 28.3 Thieves

| Concern | No. | Key | Draws |
|---|---|---|---|
| `THEFT` | 40 | account | `chance(stolen_permille)`; `below(DAYS × 86,400,000)`; `chance(stolen_large_permille)`; `below(stolen_requests_max)` |
| `TRIES` | 41 | account, `i` | `below(merchants)`; `below(stolen_gap_max_s)` |

They are drawn from in version 20 and version 21 worlds only, and all draws of a row are made whatever the first one says.

**Who and when** (`NC-GYM-CARD-WORLD-1678`). When the first draw of `THEFT` hits, a thief uses the account's number `1 + v` times, with `v` the fourth draw. These are the account's *stolen attempts* `i = 0, 1, …`. The first is at the start of day 0 plus the second draw, in milliseconds. Each later one follows the one before by `1 + w` seconds, with `w` the second draw of its `TRIES`. One behind the last day is left out.

**What each asks for** (`NC-GYM-CARD-WORLD-1679`). The merchant is the first draw of `TRIES`. The amount is the greatest of the merchant's category when the third draw of `THEFT` hits, and the least otherwise. It is a forged request of §18.3 that only claims: a checkout without authentication at a merchant that sells online, a swipe elsewhere. It carries no number of §20.3 (`NC-GYM-CARD-WORLD-1680`).

**Its place among the others** (`NC-GYM-CARD-WORLD-1681`). It has the UTC day of its time as key day and `1,000 + i` as candidate, above every candidate of §4. With these it draws its answer time, what is lost after it (§25.2) and its clearing like any purchase, and takes its place in the order of §5.1. The manifest counts it in `requests_forged` and `requests_forged_claimed` too.

**What stays put** (`NC-GYM-CARD-WORLD-1682`). The theft settings move no purchase attempt of the cardholder: account, time, merchant, amount, presentation and answer time are the same with and without a thief. Request numbers move, and so do the answers. With `stolen_permille`, `virtual_card_permille`, `number_misuse_permille` and the five run parameters at 0 the ingress is that of the version 18 world, byte for byte (`NC-GYM-CARD-WORLD-1683`).

The digests of `limited`, and of `limited` mutated with each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 188 to 193 once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-1685`). `mutate` carries the ten lines and the count of its base unchanged (`NC-GYM-CARD-WORLD-1684`).

### 28.4 Manifest

A version 20 manifest has `rules_version = 20`, the lines of version 18, and eleven more, so that a well-formed one has 205 lines. The five run parameters stand directly after `standin_day_count`, before the six lines that version 17 puts there, the five settings directly after `number_misuse_permille`, both in the order of §28.1 (`NC-GYM-CARD-WORLD-1686`). `requests_stolen`, the number of requests by thieves, stands directly after `requests_numbered` (`NC-GYM-CARD-WORLD-1687`). A version 21 manifest has one line of its own at each of the last two places before these (§29.4). The reader refuses the eleven below version 20, their absence from there on, and values outside §28.1 (`NC-GYM-CARD-WORLD-1696`), and `to_bytes` writes them at the versions 20 and 21 alone (`NC-GYM-CARD-WORLD-1697`).

### 28.5 Well-formed streams

The properties hold for a version 20 stream as for one of version 18, W37 included, and none is added. A request that gets code 11 has no clearing, like every other that is declined.

**What `check` does not see.** `requests_stolen` is compared with nothing. A thief's request looks like the cardholder's, which is the point of it.

**What a well-formed stream does not reach.** The clearings and the reversal of a request are together at most its amount (W23, W24) and stand before the end of the term (W19). So a virtual card is never charged more than the approval took. In a stream without parts and reversals, as `limited` is, it gets something back only when a hold ends. The numbers of an account follow each other (W10), so no request is out of reach unless sixteen before it were lost on the way to the issuer. The rest comes from mutation: lower charges from kind 192, higher ones from kind 32, charges after the end of a hold from kind 46 (`NC-GYM-CARD-WORLD-1704`), and numbers far ahead from kind 18 (`NC-GYM-CARD-WORLD-1705`).

### 28.6 Mutation kinds

Version 20 has the kinds of version 18 and six more (`NC-GYM-CARD-WORLD-1699`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1700`). The columns are those of §8.3. "The ceiling" is that of the request's entry mode, and a request is a target only when that is not 0. One with a reversal or with more than one clearing is no target of the kinds 188 and 189, whose edit would break W23. An edit is made on both legs alike, but for kind 193. Where a leg had the correct evidence value before, it has the correct one after (`NC-GYM-CARD-WORLD-1701`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 188 | `claimed_at_ceiling` | claimed requests in time | the request and its clearing | The amount of both becomes the ceiling | none | none |
| 189 | `claimed_above_ceiling` | the same, with a ceiling below `MAX_AMOUNT` | the same | The amount of both becomes the ceiling and one cent | none | none |
| 190 | `claimed_flood` | the same, with a request number `n + 16 < N`, whatever the ceiling | the request | 16 copies of both legs are inserted directly after it, each with the amount 1, `secondary_value` 0 and the request numbers `n + 1` to `n + 16` in ascending order | none | W9, W16 |
| 191 | `request_numbers_exchanged` | claimed requests in time after which another request of their account stands, whatever the ceiling | the request and the account's next request | The two exchange their request numbers, so the higher one arrives first; clearings stay | none | W10 |
| 192 | `clearing_below_approval` | clearings above one cent | the clearing | The amount becomes `1 + v` | `v = below(amount − 1)` | none |
| 193 | `record_leg_by_virtual_card` | requests without a number | the request | `secondary_value` of the `AUTH_RECORD` leg alone becomes the account's number of class 3 | none | W9 |

What each breaks is `NC-GYM-CARD-WORLD-1702`. None makes a dead letter, and each changes the table (`NC-GYM-CARD-WORLD-1703`):

- **At and above the ceiling (188, 189).** The same request on two sides of one cent.
- **The flood (190).** Sixteen requests of one cent use sixteen points in one window, as many as the log holds.
- **Exchanged (191).** The second to arrive was overtaken. It gets 11 when it is claimed, in time and points are limited.
- **Charged for less (192).** The one way in which a generated stream gives a virtual card a part back.
- **Marked without a decision (193).** The case of legs that contradict each other (`../rules/entry-limits-design.md` §5.4). On an account without a virtual card the mark is all that differs.

**Two older kinds that the set needs.** Kind 46 `clearing_after_expiry` moves a charge behind the end of its hold. Of its 433 targets in `limited`, 14 are clearings of marked approvals, counted as in §28.2. Applied 150 times it is all but sure to meet one (`NC-GYM-CARD-WORLD-1704`), and each brings the flag `AFTER_END` and a step that lowers a `card_left`. Kind 18 `request_number_beyond_log` gives a request a number that is 16 to 31 above its own. Of its 1,656 targets 909 are claimed and accepted, and are out of reach then (`NC-GYM-CARD-WORLD-1705`).

### 28.7 Interface

```rust
pub enum Rules { /* V1 to V13, V17, Unknown */
    V20(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, KindParams, PayoutParams, DayParams, EntryParams) }
/// The run parameters and settings of §28.1, in the order of their lines. `default` gives the defaults.
pub struct EntryParams {
    pub entry_max_swiped: u32, pub entry_max_keyed: u32, pub entry_max_on_file: u32, pub entry_max_online: u32, pub entry_points: u32,
    pub stolen_permille: u32, pub stolen_large_permille: u32, pub stolen_requests_max: u32, pub stolen_gap_max_s: u32, pub reusable_limit_factor: u32,
}
impl Rules { /// The settings of §28.1, at versions 20 and 21.
    pub fn entry(&self) -> Option<&EntryParams>; }
impl WorldParams { pub fn limited() -> Self; }
// the count of a manifest, beside `requests_numbered`
//     pub requests_stolen: u64
```

`Rules::of(20)` has the default settings of every section (`NC-GYM-CARD-WORLD-1676`), and `WorldParams::lines` has the ten at their two places (`NC-GYM-CARD-WORLD-1698`). `requests_stolen` is 0 below version 20.

### 28.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Thefts** | Attempts of their own, by a thief for each account that is hit | Turn some of the cardholder's purchases into stolen ones | A thief's pattern is many requests in a short time. Purchases that stay put keep every earlier comparison of worlds |
| **Amounts of a thief** | The least or the greatest of the category | Drawn amounts | The small ones lock the account out, the large ones meet the ceilings. Drawn ones do either by chance |
| **A thief and the merchant's numbers** | He carries none of §20.3 | A token stolen from a merchant's file | A stolen token is claimed like the card and adds no case; `number_misuse_permille` has numbers in wrong places |
| **The limits of `limited`** | Far below the defaults | The defaults | With 100 points a small world never uses them up |
| **A property for the limits** | None | Count requests above a ceiling | It would be a statement about the answers, which only the oracle can make |

## 29. Rules Version 21

A version 21 world is a version 20 world in which every number has drawn digits and no request names its account (`../rules/card-numbers-design.md`). Everything above that this document says of version 20 holds for it, with what this section adds or changes.

### 29.1 Parameters

Version 21 parameters have one setting beside those of §28.1, and no other parameters have it (`NC-GYM-CARD-WORLD-1774`). It is no run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `early_number_permille` | 50 | `0 … 1000` | Issues per 1,000 directly before which the number is tried already |

The value is the card year's own; no published figure stands behind it. One above 1,000 is refused (`NC-GYM-CARD-WORLD-1775`). `set_rules_version` adds the default, and those of the older sections where they lack, when it makes version 21 (`NC-GYM-CARD-WORLD-1771`), changes nothing at version 21 (`NC-GYM-CARD-WORLD-1772`) and removes the setting when it makes a lower version (`NC-GYM-CARD-WORLD-1773`).

More than 50,000,000 accounts at one issuer are refused under the name of `issuers` (`NC-GYM-CARD-WORLD-1776`). Up to there at least every second draw of §29.3 finds a free number.

There is no setting for a request with a number that nobody has. The draws of §20.3 make them: `number_misuse_permille` lets a request carry the number of any class, held by its account or not, and `number_use_permille` one that is issued later.

### 29.2 The set `resolved`

It is `credentialed` (§20.2) with `rules_version = 21`, `early_number_permille = 500`, `stolen_permille = 0` and the five run parameters of §28.1 at 0 (`NC-GYM-CARD-WORLD-1778`). So it has no thieves and no limits by entry method, and what stands out in it is the list. The settings of §15.1, §16.1 and §17.1 are those of `credentialed`, those of §21.1, §22.1, §23.1, §25.1 and §26.1 have their defaults, but for `estimate_permille`, `payout_cycles`, `payout_request_permille`, `refund_duplicate_permille`, `payment_return_permille` and `opening_permille`, which are 0, so it has late answers and reports of refusals. The counts of this section and of §29.6 were made by a model without versions 7 to 9, 11, 13, 14, 15, 16, 17, 18 and 20, are not the numbers of this version, and are counted again with a model that has all of them. Without late answers and reports, with the stand-in limits of version 12, it has 3,909 records with 1,497 requests. Of these 173 find no account, 17 of them drawn by the new setting. The file has 62 entries at the end, 46 of them behind the first CHECKPOINT.

What the oracle shows for this stream is the *resolved floor*. It stays when the values of the set change:

| Situation | What there is |
|---|---|
| A number is tried before it exists, both behind the last commit (`NC-GYM-CARD-WORLD-1779`) | five numbers or more, of tokens and virtual cards, with a request before the creation and no CHECKPOINT between the two |
| Only the list says whose the request is (`NC-GYM-CARD-WORLD-1780`) | approved requests without an evidence value, by the card's own number, by a token and by a virtual card, whose number stands in an entry that an earlier barrier committed |
| A new number is used soon (`NC-GYM-CARD-WORLD-1781`) | requests that find their account in the interval of the creation or in the one after it |
| Ended is not unknown (`NC-GYM-CARD-WORLD-1782`) | a request answered with 9 because its number has ended, and one with the number of a class that its account never held, which is a dead letter |

### 29.3 Numbers in the stream

| Concern | No. | Key | Draws |
|---|---|---|---|
| `DIGITS` | 42 | account, class, attempt | `below(100,000,000)` |
| `EARLY` | 43 | account, class | `chance(early_number_permille)` |

They are drawn from in version 21 worlds only.

**Digits** (`NC-GYM-CARD-WORLD-1783`). Every account gets a number of each class 0 to 3, whether it holds it or not. The generator goes through the accounts in ascending order and through the classes in ascending order within an account, and draws with attempt 0, 1, 2 and so on until the number is none that it has given out already. Two numbers can only meet within one class and one issuer. So no number is given out twice, and which one an account gets depends on the accounts before it alone. The number of a class that an account does not hold is one that nobody has.

**What a record carries** (`NC-GYM-CARD-WORLD-1784`). An `ACCOUNT_OPEN` carries the number of class 0, a `CREDENTIAL` that of its class. A request carries the number of the class that the draws of `SHOWS` (§20.3) give, and that of class 0 where they give none. `domain_id` and `account_slot` are 0 on both legs, and `approval_slot` is the request number. The evidence value is made for the leg as it is behind the resolver, by the rules of §18.3 and §20.3. A clearing, an advice or a late answer names the account and the approval that the request got there, in the slot fields and in the payload that it repeats.

**A request before its number** (`NC-GYM-CARD-WORLD-1785`). When `EARLY` hits, a request of 100 cents stands directly before the issue: a message of its own, with the timestamp, the account's issuer and the merchant of the issue and that merchant's category, entry mode 5 without a value, and the request number `N − 1`. Such a request is called *early*. It finds no account, so the number `N − 1` is not spent.

**A request that finds no account** (`NC-GYM-CARD-WORLD-1786`). The generator asks the oracle as for every request. Nobody answers, so no advice, no late answer and no clearing follows, and the purchase is not tried again. The account's next request has the next number all the same, and the slot of this one stays empty.

**What stays put.** With `early_number_permille`, `number_use_permille` and `number_misuse_permille` at 0 the stream has the records of the version 20 world with the same settings, in the same order; only numbers, evidence values, CRCs and the fields that name an account differ (`NC-GYM-CARD-WORLD-1787`). With numbers in use this ends at the first request that finds no account.

The generator makes numbers with module `wire`, and the oracle has its own function. The oracle may dead-letter two sorts of legs: those that find no account, and those that a forger made to be refused (§18.3). When it dead-letters any other record, `generate_with` fails (`NC-GYM-CARD-WORLD-1788`).

The digests of `resolved`, and of `resolved` mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-1790`).

### 29.4 Manifest

A version 21 manifest has `rules_version = 21`, the lines of version 20, and two more, so that a well-formed one has 207 lines (`NC-GYM-CARD-WORLD-1791`): `early_number_permille` directly after `number_misuse_permille`, before the five lines that version 20 puts there, and `requests_unresolved`, the requests that find no account, directly after `requests_numbered`, before `requests_stolen`. The reader refuses the two at another version, their absence at 21, and a value outside §29.1 (`NC-GYM-CARD-WORLD-1792`).

`mutate` and an edit carry both lines over from their base (`NC-GYM-CARD-WORLD-1789`).

A directory that has lost its manifest does not say of which version it was. So `numbers.bin` tells `generate` and `mutate` of a lost stream at every version, as a sink does (`NC-GYM-CARD-WORLD-1804`).

Four counts of the versions before have to say what they mean here (`NC-GYM-CARD-WORLD-1793`):

| Line | At version 21 |
|---|---|
| `requests` | every request, early ones too |
| `requests_expected_declined` | the requests that find their account and are not approved, refused ones among them, so that this, the approved and the unresolved make up `requests` |
| `requests_numbered` | the requests by a number of class 1 to 3 |
| `requests_forged`, `requests_forged_claimed` | those among the requests that find their account. Nobody can judge the value of another |

The manifest does not hold the numbers, and not the digest of the list. The records say them.

### 29.5 Well-formed streams

The properties of a version 20 stream hold for one of version 21, with these readings (`NC-GYM-CARD-WORLD-1794`). `check` builds the list from the stream by the rules, as the resolver does, and reads each leg behind it:

- W3 wants a number on an `ACCOUNT_OPEN` and on every leg, and allows none on the other kinds that carry none at version 20.
- W9 wants the two legs to agree in `domain_id` too.
- W10 wants the request numbers of an account, over the requests that find it, to rise from 0 and stay below `N`. Where one is left out, a request that finds no account has to carry it, with a number of the account's issuer, between the two requests of the account that stand around the gap. That is all that can be asked of a request whose account nobody knows, beside a request number below `N`.
- W11, W14, W15, W19, W21, W23, W24, W27, W28 and W37 read a leg behind the resolver, and pass over a request that finds no account. Clearings, reversals, refunds, advices and late answers name their account and their approval as before. W11 wants an AUTH slot on a `CREDENTIAL` too.
- W13 and W16 count a request that finds no account like any other: it has a merchant, that merchant's category, and a place in `requests`.
- W31 takes for the number of an account's class the one that its creation brought, and lets a leg carry that of class 0 as well.

One property is added (`NC-GYM-CARD-WORLD-1795`):

| # | Property |
|---|---|
| W40 | Every opening carries a number of class 0 and every `CREDENTIAL` one of class 1 to 3, with the issuer of the account and a right check digit. No number is created twice, and none for a place that has one. An end carries the number that its place has. On every leg `domain_id` and `account_slot` are 0, the request number is below `N`, and the number has its form for some issuer. `requests_unresolved` is what the records say |

**What `check` does not see.** That a request carries a number which nobody has is part of a year. The manifest says how many there are, and not which.

**A request out of reach.** At version 20 no request of a well-formed stream is out of reach (§28.5). Here one can be: sixteen or more requests of an account in a row that find no account, or are refused for their value, raise the numbers and not the account's count, and a claimed one behind them is dropped (`../rules/card-numbers-design.md` §5.3). The generator does not avoid it. It asks the oracle as for every request, and a request that is dropped is one that is not approved. In `resolved` no request has a number more than 8 above `network_next`.

### 29.6 Mutation kinds

Version 21 has the 183 kinds of version 20 and nine more (`NC-GYM-CARD-WORLD-1796`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-1797`). The columns are those of §8.3. "Requests" are here those that find their account in the base. An edit of a request is made on both legs alike, and the evidence value stays as it is, since it was made for an account that the record does not name (`NC-GYM-CARD-WORLD-1798`):

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 194 | `request_number_unknown` | requests | the request | The eight digits rise by one, and again until the number is nobody's | none | W40 |
| 195 | `request_digit_changed` | requests | the request | The check digit rises by one, from 9 to 0 | none | W40 |
| 196 | `request_names_account` | requests | the request | `account_slot` becomes the account's, and `domain_id` that of the account on the `AUTH_DECIDE` leg | none | W40 |
| 197 | `request_beyond_n` | requests | the request | The request number becomes `N` | none | W10, W40 |
| 198 | `request_before_creation` | the first request by each number | the request | It is moved directly before the creation of its number and takes its timestamp | none | W40 |
| 199 | `opening_without_number` | openings | the record | `secondary_value` becomes 0 | none | W40 |
| 200 | `number_given_twice` | issues | the record | An issue of the same number for another account stands directly before it: the next one of the issuer, the first after the last, whose place of that class nothing before has settled. An issue without such an account is no target | none | W40 |
| 201 | `place_given_twice` | issues | the record | An issue for the same place, with a number that is nobody's, stands directly behind it | none | W40 |
| 202 | `end_of_another_number` | ends | the record | The number becomes one that is nobody's | none | W40 |

What each does (`NC-GYM-CARD-WORLD-1799`, `NC-GYM-CARD-WORLD-1800`):

- **A dead letter without an account (194 to 198).** Both legs, with reason 11 and `domain_id` 0.
- **An account that never opens (199).** The opening is dead-lettered, and every request by the card's own number is one that finds no account.
- **Another account pays (200).** The second creation settles its place without a number. Requests by the number find the account that got it first. That account's own number of the class, issued later, finds its place settled, so requests by that one find no account.
- **Nothing changes (201, 202).** The table is the base's, byte for byte, and so are the numbers in the file. For 202 the word ends as in the base.

**The kinds 1 to 64 and 95 to 105 at this version** (`NC-GYM-CARD-WORLD-1802`). An edit is made on the records as they come. Where §8.3 or §18.6 speaks of the account or the approval of a request, it is the one that the request gets behind the resolver, and a request that finds no account has neither. Every one of the 75 kinds 1 to 64 and 95 to 105 can be applied, and most hold as they are written:

| Reading | Kinds |
|---|---|
| As written. A request that finds no account is a target like any other | 1 to 4, 6 to 13, 22 to 30, 33 to 45, 47 to 52, 54 to 56, 58 to 60, 62 to 64 |
| As written. The request that a clearing or an advice names is the one that got the approval | 21, 32, 46, 57 |
| Targets, edit or "Breaks" differ, as the next table says | 5, 14 to 20, 31, 53, 61, 95 to 105 |
| Cannot be applied | none |

| No. | Targets | Edit | Breaks |
|---|---|---|---|
| 5 | requests that find their account, and clearings, with §8.3's condition on the account's next one | as written | W4 |
| 14 | any message | The right slot of a leg of a request is 0 alone, so `f = 0` and `z = 1` there; else as written | W9 and W40 on a leg of a request, W11 on any other |
| 15 | any message | as written | as 14 |
| 16 | requests that find their account, when `A >= 2` | as written: `domain_id` of the `AUTH_DECIDE` leg becomes `auth(a')` | W9, W40 |
| 17 | requests before which another request of their account stands | Both legs take the request number of the last one before it | W10 |
| 18 | requests with `n + 31 < N` whose account has a next request with a number below `n + 16` | Both legs take the request number `n + 16 + v` | W10 |
| 19 | requests that a clearing names, when `A >= 2` | Both legs take the number of class 0 of the account `a'`. The request number and the evidence value stay | W14, and W28 where the request was proven |
| 20 | requests that find their account and that no clearing names, except those of the last window | as written. The `CLEARING` is addressed to the approval slot that the request gets, and has the payload of the resolved leg | W10 |
| 31 | requests that find their account | as written | W11 |
| 53 | limits before which a request stands that finds their account | as written, with the last such request | W4, W10 |
| 61 | advices whose account has a request in time | as written. The copy names the approval slot that this request gets | W4, W16, W21 |
| 95 to 105 | those of §18.6 among the requests that find their account. Proven, claimed and refused are said of the resolved leg | The edit of §18.6 is made on the resolved leg, with the evidence value that is correct there. Then the fields that name the account become 0 and the request number again | as in §18.6 |

What some of them do now:

- **No account (14 to 16).** The leg names a slot, so the resolver takes it away and the leg is a dead letter with reason 11. Where only the `AUTH_DECIDE` leg is hit nobody answers; where only the `AUTH_RECORD` leg is, an approval has no record of its request.
- **Another account (19).** Up to version 20 this request named a foreign approval and was rejected. Now it leads to the other account. A proven one is refused there, since its value was made for another account, and is a dead letter. A claimed one is judged and charged there under its request number. The clearing names an approval that nobody asked for.
- **A later request (18).** The condition on the next request makes sure that the numbers of the account go down once, whatever requests without an account stand nearby. A claimed request is out of reach then and is dropped, as at version 20 (§28.6), so W10 breaks as before and the counts of the approvals and refusals change.

`hostile-resolved` asks for each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 190 to 202 once, 107 in all, and finds a target for each (`NC-GYM-CARD-WORLD-1803`). The kinds 188 and 189 have none in a set without ceilings.

**The kinds 65 to 94, 106 to 115, 125 to 135, 164 to 173 and 188 to 193 at this version** (`NC-GYM-CARD-WORLD-1805`). *These readings were added when the versions were joined. No text of a single version has them and no model has played them; the author of version 21 has to confirm them, and each kind is played once before a test rests on one.* A request among their targets is one that finds its account. An edit of a leg is made on the resolved leg, where "without a number" says "with the account's number of class 0" and a `secondary_value` of 0 becomes that number; then the fields that name the account become 0 and the request number again. A clearing, a reversal, a refund, an advice or a late answer names the account and the approval that the request gets behind the resolver. "Breaks" is as in §15.5, §16.5, §17.5, §21.5, §25.6 and §28.6, with these additions:

| No. | What is added |
|---|---|
| 82 | W40, since the copy of the opening creates its number again |
| 190 | The copies carry the number of class 0, so all sixteen find the account |
| 193 | Where the account's number of class 3 is not bound, the record leg finds no account and is a dead letter with reason 11 |

**The kinds 116 to 124 at this version** (`NC-GYM-CARD-WORLD-1801`). "Requests with a number" are those by a number of class 1 to 3 that find their account, and a leg that had the right evidence value has the one for the account that it was meant for, with its new number. What they do is not always what §20.6 says:

| No. | What becomes of the request | Breaks |
|---|---|---|
| 116, 118 | It finds no account | W40 |
| 117 | It is by the card itself, and is judged as such | W31 |
| 119 | Where the account does not hold the other number, it finds no account. Where it does, a request with an evidence value is a dead letter, since the value was made for the first number, and one without is judged by the other number | W28 where the value was right and the number is held, W40 where it is not |
| 120 | The record leg finds no account and is a dead letter | W9, W40 |
| 121, 124 | Every later one by the number finds no account | as in §20.6, and W40 where a leg or an end with the number stands behind it |
| 122 | As in §20.6 | as in §20.6, and W40 |
| 123 | The end settles the place, so the issue brings no number. Every later one by it finds no account | as in §20.6, and W40 |

A mutation that only this version can show needs no kind of its own: a file that was cut short, exchanged or changed is no matter of the stream (`../proof/proof-design.md` §31.5).

### 29.7 Interface

```rust
pub enum Rules { /* V1 to V13, V17, V20, Unknown */
    V21(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, DisputeParams, CredentialParams, DayParams, EntryParams, ResolvedParams) }
/// The setting of §29.1. `default` gives the default.
pub struct ResolvedParams { pub early_number_permille: u32 }
impl Rules { /// The setting of §29.1, at version 21.
    pub fn resolved(&self) -> Option<&ResolvedParams>; }
impl WorldParams { pub fn resolved() -> Self; }
// the count of a manifest, beside `requests_numbered`
//     pub requests_unresolved: u64
```

`Rules::of(21)` has the default settings of every section (`NC-GYM-CARD-WORLD-1777`), and `WorldParams::lines` has the new one at its place among them. The count is 0 below version 21.

### 29.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Drawn again until free** | Yes, by an attempt in the key | A permutation of the eight digits, computed from the account | A permutation is a rule by which the account could be computed again. Draws have none |
| **Numbers for classes that an account does not hold** | Drawn as well | Drawn only for what is issued | A request by a class that is not held needs a number that nobody has. The numbers of an account do not move when a setting changes |
| **Requests before their number** | One more setting | The draws of §20.3 alone | They give 37 numbers that are tried before they exist, and only one with no commit in between. That interval is where a file that was not cut shows |
| **The request number of a purchase that finds no account** | Passes | The next purchase takes it | The generator then draws nothing otherwise, and a gap in the numbers is a case for the decision log |
| **The early request's number** | `N − 1` | The account's next | The numbers of all later requests would move with the setting |

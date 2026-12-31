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

**Seven rules versions.** The rules leaf defines version 1, with authorizations, one full clearing per approval and statements, version 2, which adds cardholder payments, version 3, which adds the late fee and credits an overtaken payment whose number is at most five below the highest, version 4, in which a hold expires when its term has run out, version 5, in which a record can limit the number of requests of an account in a cycle, version 7, in which a purchase can be cleared in parts and taken back, and version 8, in which a balance that is not paid in full bears interest (`rules-design.md` §1). A stream is made for one of them, and its manifest names it in the line `rules_version`. The set `slice`, January 2028, is a version 1 world, the set `year` a version 2 world, the set `fees` a version 3 world, the set `expiry` a version 4 world, the set `limits` a version 5 world, the set `parts` a version 7 world and the set `interest` a version 8 world. Everything here holds for all unless it names a version. Each version contains the ones before it: "version 2" as a mark means `rules_version` 2 or a higher one that this program knows, and "version 3" and "version 4" likewise; where one version alone is meant the text writes `rules_version = 2`.

**Version 3 adds parameters and no events.** Its streams have the record kinds of version 2. What the generator adds is two lines in the manifest, the amounts of the fee (§2.5). The fee reaches the stream through the reference model in two ways: through the statements that cardholders pay from (§4.6), and through the open-to-buy, which it lowers, so that a purchase can be declined and then has no clearing (§4.4). No payment that the generator writes is overtaken (§4.6), so the second addition of version 3 shows in mutated and hand-made streams alone (§8.3). Section 10 lists what later areas add.

**Version 4 adds a term and purchases that nobody submits.** Its record kinds are those of version 2 as well. In a world of a lower version every approved purchase is cleared in time or after the end of the range, so no hold would ever reach the end of a term. A version 4 world has two settings more (§2.6): the term of a hold, which is the rules leaf's run parameter, and the share of approved purchases that are never cleared (§4.4). Every clearing it writes still comes in time. Late ones are made by a mutation (§8.3).

**Version 5 adds one kind of record.** A `LIMIT_SET` sets the request limit of an account. The rules need no run parameter for it, so what the generator adds are settings of its own (§2.7): how many accounts get a limit, how high it is, and from which day on. It writes at most one for each account (§4.7), somewhere in a day of the range and so in the middle of a cycle. Up to the first of them the stream is that of version 4, byte for byte. That is what a year needs in which a program of version 4 processes the first part and one of version 5 the rest (`../rules/mid-year-rule-design.md` §10).

**Version 7 adds one kind of record and a number on a clearing.** All that this leaf has of it is in §15.

**Version 11 adds claims and verdicts.** All that this leaf has of them is in §17.

**A version 1 stream is the same whether or not the program also knows a later one.** Its manifest matters as much as its records, because the run's tag is taken from the stream identity, a hash of the manifest's lines (§6.3). These points hold it:

- its manifest has no line that belongs to payments, neither a parameter nor a count (§6.1);
- no draw is made for a payment, and the payment draws of a version 2 world have concerns of their own (§3.1), so they shift no other draw;
- the reference model is asked for no statement (§4.5);
- the mutation kinds of version 1 keep their numbers, targets and draws, and those of version 2 come after them (§8.3); version 3 has the kinds of version 2 and no other, version 4 one more, after them, version 5 seven more, after that, version 7 fifteen more (§15.5), version 8 four more (§16.5) and version 11 ten more (§17.5);
- the manifest of the default world (§6.1) and two digests of version 1 streams (§3.4) are pinned.

The same holds for a stream with `rules_version = 2` beside version 3: its manifest has no line of a fee, no draw is added or moved, and two of its digests are pinned. And it holds for one with `rules_version = 3` beside version 4: its manifest has no line of a term or of purchases never cleared, the draw for them has a concern of its own and is not made, and the digest of `fees` is pinned. It holds in the same way for one with `rules_version = 4` beside version 5: its manifest has no line of a limit, the draws for limits have a concern of their own and are not made, and the digests of `expiry` are pinned. For one with `rules_version = 5` beside version 7 the same is true of the lines and draws of §15 and of the digests of `limits`.

**Exit codes.** Every function fails with an exit code and a message: 64 for a request that is wrong in itself or cannot be met, 65 for a stream or manifest that is not what it must be, 66 for an input that does not exist, 70 for a disagreement inside the program, 74 for a file operation that failed. A refusal by the manifest reader also carries the code name `CARD-E-MANIFEST`, the engine leaf's name for it (`../engine/engine-design.md` §5.6), so every command that meets a damaged manifest names it alike.

### 1.1 Terms

Message, leg and window are used as in `rules-design.md` §1.1, and the record kinds `ACCOUNT_OPEN`, `AUTH_DECIDE`, `AUTH_RECORD`, `CLEARING` and `PAYMENT` and their fields as in §3 there.

| Term | Meaning |
|---|---|
| Request | An authorization request: one `AUTH_DECIDE` leg and one `AUTH_RECORD` leg |
| Version 1 stream, version 2 stream, version 3 stream, version 4 stream, version 5 stream, version 7 stream, version 8 stream, version 11 stream | A stream whose manifest has `rules_version` 1; 2, 3, 4, 5, 7, 8 or 11; 3, 4, 5, 7, 8 or 11; 4, 5, 7, 8 or 11; 5, 7, 8 or 11; 7, 8 or 11; 8 or 11; 11. *Version 1 parameters* to *version 11 parameters* are those of such a stream |
| Payment | A message of one `PAYMENT` leg. Only a version 2 stream has payments |
| Payment number | The number of a payment among its account's payments of the whole run: 0, 1, 2, … in stream order |
| Limit | Short for a request limit, or for a message of one `LIMIT_SET` leg, which sets one. The *credit limit* is always called so. Only a version 5 stream has limits |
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

`WorldParams` holds everything the stream depends on. There is no other input: no environment variable, clock, host name, locale or thread count reaches the stream. One of the things it holds is the rules version, 1, 2, 3, 4, 5, 7, 8 or 11: the rules leaf's run parameter `R` and the manifest's line `rules_version`. It is set explicitly and follows from no other setting. Each named set below has its own, version 2 needs the payment settings of §2.4, which version 1 refuses, version 3 also the fee amounts of §2.5, which versions 1 and 2 refuse, version 4 also the settings of §2.6, which every lower version refuses, version 5 also those of §2.7, which every lower version refuses, and version 7 also those of §15.1, which every other version refuses. A stream's bytes also depend on the program, for which the generator's version stands (§3.4).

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

Seven named parameter sets exist:

- `slice`: the defaults of this section and §2.2, version 1.
- `year`: `rules_version = 2`, 366 days, 29 February among them. It is `slice` with `end_date = 2028-12-31`, `approvals_per_account = 2048`, the payment settings of §2.4 at their defaults but for `payer_classes`, and a population whose limits fit what it spends, so that most purchases are approved and some are still declined for funds in every month:
  - `limit_bands` (20, 300,000, 800,000), (40, 810,000, 2,000,000), (40, 2,010,000, 4,000,000);
  - `activity_classes` (60, 300), (30, 900), (10, 2,000);
  - `payer_classes` (`full`, 65), (`minimum`, 6), (`part`, 10), (`short`, 2), (`late`, 10), (`stop`, 3), (`over`, 4).
- `payments`: a small world with `rules_version = 2` for tests that run a stream many times (§2.4).
- `fees`: a small world with `rules_version = 3` of twelve cycles, with late fees of every kind (§2.5).
- `expiry`: a small version 4 world of ten weeks, with holds that expire (§2.6).
- `limits`: a small version 5 world of a whole year, with request limits from August on (§2.7).
- `parts`: `expiry` as a version 7 world, with purchases cleared in parts and taken back (§15.1).
- `interest`: a small version 8 world of fourteen months, with a rate for each account (§16.1).
- `disputes`: `interest` as a version 11 world, with claims, verdicts and payments that nobody credited (§17.1).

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

A value outside the accepted ones is a usage error (exit 64) that names the parameter in whose row of §2.1, §2.2, §2.4, §2.5, §2.6, §2.7, §15.1, §16.1 or §17.1 the broken bound stands. So is a `slot_count` above the rules leaf's limit (§5.2), whose message names `slot_count`, `accounts` and `approvals_per_account`. So is a rules version other than 1, 2, 3, 4, 5, 7, 8 and 11, whose message names `rules_version`. All are found from the parameters alone, before anything is read from disk. The rules version is checked first. Every parameter's own range follows, in the order of the parameter lines (§6.1). The rules that join two parameters come next, in the order of the rows that state them, and the limit on `slot_count` comes last. The first broken rule decides the refusal. An `approvals_per_account` that is too small for the busiest account is refused after the pre-pass (§4.4). Parameters are never adjusted silently, and §5.4 gives the order in which refusals are decided.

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
| `full` | the balance | a day up to the due day |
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

The defaults are those of the rules leaf (`rules-design.md` §2.1). No rule joins the two: the repeat amount may be the smaller, and 0 is accepted. `set_rules_version` adds the defaults when it makes version 3 of parameters without the amounts, so a request for version 3 that starts from a set of version 1 or 2 and names no amount runs with the defaults. The set `fees` keeps its own. It removes the amounts when it makes version 1 or 2, and keeps them when it makes version 4, 5, 7, 8 or 11. The manifest always states both (§6.1); a text of version 3 that lacks one is refused and not completed.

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

The default of `hold_days` is that of the rules leaf (`../rules/approval-life-design.md` §3). `set_rules_version` adds both defaults when it makes version 4, 5, 7, 8 or 11 of parameters without the settings (`NC-GYM-CARD-WORLD-370`), changes nothing at version 4 (`NC-GYM-CARD-WORLD-371`), and removes the settings when it makes a lower version (`NC-GYM-CARD-WORLD-372`, `NC-GYM-CARD-WORLD-373`). Values outside the table are refused (`NC-GYM-CARD-WORLD-375`, `NC-GYM-CARD-WORLD-376`), and those on its bounds are not (`NC-GYM-CARD-WORLD-377`). The manifest always states both (§6.1); a text of version 4 that lacks one is refused and not completed.

**Why the lag may not exceed the term.** A clearing with a lag of `L` days is stamped on the `L`-th day after its request and is posted at the latest by the step at the end of that day. A hold is confirmed after the midnight that begins the request's day, so with a term of `H` days it expires at the earliest at the end of the `H`-th day after it. With `L <= H` the clearing is posted no later than by that same step, which posts before it expires (`../rules/approval-life-design.md` §5). A prompt clearing comes within 86,400 seconds, hence at the latest on the day after the request, and is in time for every term. So every clearing of a well-formed stream finds its hold, and a version 4 stream from `generate` has no approval with a flag, like one of any other version (`NC-GYM-CARD-WORLD-403`).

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

Version 5 parameters have these five settings beside those of §2.4 to §2.6, and no other parameters have one (`NC-GYM-CARD-WORLD-409`). None is a run parameter: the rules read a limit from its record alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `request_limit_permille` | 500 | `0 … 1000` | Accounts per 1,000 that are given a request limit |
| `request_limit_min`, `request_limit_max` | 10, 40 | `1 <= min <= max <= 65,535` | Range of the limit, in requests per cycle |
| `request_limit_first_day` | 14 | `0 … 3,660` | Days from `start_date` to the first day on which a limit can be set |
| `request_limit_spread_days` | 14 | `1 … 366` | Number of days, from that one on, over which the limits are spread |

`set_rules_version` adds the defaults when it makes version 5, 7, 8 or 11 of parameters without the settings (`NC-GYM-CARD-WORLD-406`), changes nothing at version 5 (`NC-GYM-CARD-WORLD-407`) and removes the settings when it makes a lower version (`NC-GYM-CARD-WORLD-408`). Values outside the table are refused (`NC-GYM-CARD-WORLD-410`, `NC-GYM-CARD-WORLD-411`), and those on its bounds are not (`NC-GYM-CARD-WORLD-412`). A first day beyond the range is accepted: no limit is then written. The manifest always states all five (§6.1); a text of version 5 that lacks one is refused and not completed.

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

The concerns 10 and 11 are drawn from in version 2 worlds only, 12 in version 4 worlds only (`NC-GYM-CARD-WORLD-378`) and 13 in version 5 worlds only (`NC-GYM-CARD-WORLD-414`). A key day or closing day is a UTC day number since 1970-01-01, not an offset from `start_date`. A concern number is never reused. A feature that needs a new decision takes a new concern. A feature that needs one more draw for an existing decision appends it to that decision's list, except in `BURST`, whose list ends in a variable number of gaps: a new burst decision takes a new concern.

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
- **Rules version, payments, fees, terms and limits.** Changing the rules version, a payment setting, a fee amount or a setting of §2.6 or §2.7 changes no attempt. So worlds of different versions with the same other parameters see the same purchases, and only the approvals differ. Between `rules_version` 2 and 3, and between two pairs of fee amounts, an account also keeps its payment behaviour, and the payment for a statement keeps its time where both worlds make one, because the draws are the same; its amount follows the statement and so the fees on it. A version 4 world with `uncleared_permille = 0` has the ingress bytes of the world with `rules_version = 3` and the same other parameters: every hold is cleared in time, or its clearing and its expiry both lie beyond the range, so nothing expires (`NC-GYM-CARD-WORLD-380`). A world with `rules_version = 5` has the attempts of the world with `rules_version = 4` and the same other parameters (`NC-GYM-CARD-WORLD-419`), and its ingress has the same bytes up to the first `LIMIT_SET` (`NC-GYM-CARD-WORLD-420`), or to the end when no account is given a limit (`NC-GYM-CARD-WORLD-421`).

An account's request numbers depend on that account alone, so they share these relations. Message numbers and slot ids do not: they change with the number of messages and with the id plan. Which attempts are approved, and so which are cleared, can change with `P`, because the rules bound the decisions per window and apply effects at settlement steps. Payments free credit, so they change it too.

An account's payments depend on its own attempts, approvals and statements and on nothing of another account. Raising `accounts` therefore leaves the payments of the existing accounts unchanged: their times, amounts and numbers.

### 3.3 Forbidden inputs

The `world` module reads no wall clock, uses no floating-point type, uses no hash map or hash set, and starts no thread. Events wait in a binary heap ordered by the total key of §5.1, whose keys are unique, so insertion order cannot show. Integers are written little-endian through the rules leaf's codecs.

### 3.4 Generator version

`GENERATOR_VERSION` is an integer in the source, raised whenever the same parameters produce another stream or other lines of the manifest before its last one. The last line, `identity`, follows from the others (§6.1) and does not count. It is 1. The approvals and statements of the reference model decide which clearings and payments exist (§4.5), so a change to either raises it as well, and so does a change to the bytes `mutate` makes of the same base and request.

Twelve streams are pinned by values committed with the version they belong to. A test makes each stream again, so a change of bytes without a change of version fails:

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
- the set `parts`, and the set with every mutation kind of rules version 7 applied once (§15.2).

The first three are version 1 streams. A program that changes one of them has changed version 1.

## 4. The World

### 4.1 Accounts

Account `a` (`0 … A−1`) has a credit limit, a cycle day and an activity class. All accounts are open before the range starts and stay open.

- `limit = low + limit_step · below((high − low) / limit_step + 1)` for the drawn band.
- `cycle_day = cycle_day_min + below(cycle_day_max − cycle_day_min + 1)`.

State starts as zeroed slots, so the stream itself carries the accounts in: one opening message per account, with the credit limit and the cycle day. An opening is one `ACCOUNT_OPEN` leg addressed to the account's AUTH slot. All openings are stamped `start − P`, which the rules accept because `P` is at most a day, and stand in account order before the first TICK. The TICK at `start` closes the opening window, so every account is open before the first purchase.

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
3. **Clearing.** In a version 4 world the draw of `UNCLEARED` comes first. When it hits, no merchant ever submits the purchase: nothing is written, and the manifest's `approvals_never_cleared` rises by one, wherever in the range the request stands (`NC-GYM-CARD-WORLD-379`). Every other expected approval gets one clearing: a `CLEARING` leg addressed to `approval(a, n)`, with the request's amount and payload. Its time is
   - for a prompt clearing, the request's time plus `1 + below(prompt_max_s)` seconds;
   - otherwise 00:00 UTC of the request's timestamp day, plus the drawn lag in days, plus the merchant's submission time.

   A clearing that would fall at or after `end` is not written, and the manifest's `clearings_beyond_range` rises by one. Those approvals end the stream open. A purchase that is never submitted keeps its hold until the hold expires, or to the end of the stream when that comes first.

A request that is not expected approved gets no clearing.

Prompt clearings often arrive in the same window as their request, before settlement has confirmed the approval. Submission times fall on quarter hours, so many clearings are stamped exactly on a boundary, and clearings of one merchant and day share one timestamp. All three are deliberate.

### 4.5 The reference model in the loop

The generator asks a *reference model* two questions. For every record: does it go to egress, and is it dead-lettered? And in a version 2 world, for an account whose cycle has just closed: what does its last statement say? The model is a trait of this module with one method for each (§11). The first takes the 128 bytes of a record. The second takes an account, changes nothing in the model, and gives the closing day, the due day, the new balance and the minimum payment of the statement the account cut last, as of the last record pushed. It is asked once per account and cycle, so its cost should not grow with the number of slots. In a version 1 world it is never asked. The work is done by `generate_with`, which is given a model as a trait object. `generate` is a thin call of it with the independent oracle, package `nc-gym-card-oracle`, behind a small adapter.

The seam lets a test hand in a model that dead-letters a record, which no correct pair of generator and oracle ever does. It also lets the generator be built and tested without the oracle.

The oracle implements the rules leaf and depends on no nanocrick crate; its interface belongs to the proof leaf (`../proof/proof-design.md` §9.1). The adapter hands the oracle the rules version and, with the other parameters, at version 3 the two fee amounts and at version 4 the term of a hold (`NC-GYM-CARD-WORLD-387`). Version 5 has no parameter more to hand over. `RUN_TAG` is derived from the finished manifest and influences no outcome (`rules-design.md` §2.1), so `generate` builds the oracle with tag 1. An oracle that refuses parameters this leaf accepts is a disagreement inside the program (exit 70), found before the target directory is judged.

The generator pushes every record it writes, control records included, in stream order and as final bytes, and reads nothing from the model but the two answers.

- If the model dead-letters any record of a well-formed stream, `generate_with`, and `generate` with it, fails with exit 70, names the record's position, removes its temporary file and every directory the call itself created, and leaves no manifest. An `ingress.bin` that stood there without a manifest stays as it was. The generator encodes with the engine side's codecs and the model decodes with its own, so this also catches a disagreement about the layout.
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

Each payment is one `PAYMENT` leg addressed to `ledger(a)`, with `account_slot = auth(a)` and the account's next payment number. Numbers are given in stream order, not in the order in which payments are decided, so a late payment that is overtaken by the next statement's payment has the higher number. A range of 3,660 days holds at most 121 closing days of one account and a statement brings at most two payments, so an account has at most 242 and the numbers stay far below the rules' bound of 65,534: `generate` never makes a payment that the rules reject for its number. A payment at or after `end` is not written, and the manifest's `payments_beyond_range` rises by one for each.

What the cardholder decides rests on the statement alone. No behaviour looks at a late fee, at the fee amounts or at the mark of a missed payment. A fee changes what is paid only because the balance and the minimum payment of the next statement contain it. Purchases and payments after the closing day change nothing about it, so an account that pays late can pay a balance twice over and end in credit.

### 4.7 Request limits

In a version 5 world the generator decides for each account, before the first record, whether it is given a limit, how high it is and when it comes. The draws are those of `REQUEST_LIMIT`, keyed by the account, and all four are made for every account (`NC-GYM-CARD-WORLD-414`):

1. whether the account is given a limit;
2. the limit, `request_limit_min +` the second draw;
3. the day, `start_date + request_limit_first_day +` the third draw;
4. the milliseconds since 00:00 UTC of that day. No hour weights apply: the issuer sets a limit at any hour.

A limit is one `LIMIT_SET` leg addressed to `auth(a)`, with the limit as its amount, `secondary_value` 0 and a payload of zeros (`NC-GYM-CARD-WORLD-415`, `NC-GYM-CARD-WORLD-416`). One at or after `end` is not written, and the manifest's `limits_beyond_range` rises by one (`NC-GYM-CARD-WORLD-417`). Nobody in the world reacts to a limit: the attempts of §4.3 are made all the same, and those beyond the limit are declined and then have no clearing.

## 5. The Stream

### 5.1 Total order

Records are ordered by virtual time. At equal times the order is fixed by rank, then by the numbers shown:

| Rank | Record | Order within the rank |
|---|---|---|
| 0 | TICK | one per boundary |
| 1 | CHECKPOINT | at most one per boundary |
| 2 | Account opening | account |
| 3 | Request | account, key day, candidate |
| 4 | Clearing | approval slot id |
| 5 | Payment | account, closing day, first or second of a split |
| 6 | Limit | account |
| 7 | Reversal (§15.2) | approval slot id |
| last | END_OF_STREAM | one |

The key of rank 3 uses the key day, so it is unique: two bursts of one account that overlap across midnight have different key days. In the key of rank 5 the closing day decides only when payments for two statements of one account meet in one millisecond. No choice of parameters brings that about at will, so a test compares the keys themselves. A message stamped exactly on a boundary follows that boundary's TICK and belongs to the window the boundary opens. A limit at the millisecond of a request stands after it (`NC-GYM-CARD-WORLD-418`), so it does not judge it. A later record kind takes a new rank between the highest of them and END_OF_STREAM.

Every message has a *message number*, `1, 2, 3, …` in stream order, carried in `sequence_id` by all its legs.

### 5.2 Slot plan

The rules leaf owns the id plan (`rules-design.md` §2.4), and the parameters alone determine it:

```
slot_count = 1 + A · (2 + C + N)
```

`C`, the statement slots per account, is the number of calendar months the range touches: 1 for the slice, 12 for the year. A cycle closes at the end of its cycle day, at the TICK of the following 00:00 UTC, so an account closes at most one cycle per calendar month and the last TICK, at `end`, closes the last day of the range. Parameters whose `slot_count` exceeds `2^32 − 1` are refused (§2.3).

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

The *requested* manifest is, for `generate`, one of kind `well-formed` with the requested parameters, their rules version, which is 1, 2, 3, 4, 5, 7, 8 or 11 (§2), and this program's generator version. For `mutate` it is one of kind `mutated` with the base's parameters, versions and `ingress_sha256`, and the requested mutation seed, kinds and counts. The other lines are not compared: they follow from these. §7.2 says which of them `check` verifies.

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
- The lines of a version 1 manifest are exactly those of the example, in that order. A version 2 manifest has the further lines shown after it, a version 3 manifest two more, a version 4 manifest three more, a version 5 manifest seven more, and a version 7 manifest eight more (§15.3). A mutated or edited manifest has the lines of §6.2 between `ingress_sha256` and `identity`.
- The last line of every manifest, whatever its kind and rules version, is `identity`: the SHA-256 of all bytes before that line, the LF of the line before it included. It is the stream identity (§6.3).
- An integer is decimal, without sign, leading zeros or separators.
- `seed` and `mutation_seed` are exactly 16 lowercase hexadecimal digits without a prefix; a SHA-256 is exactly 64.
- A date is `YYYY-MM-DD`.
- A table is its rows joined by `,`, and a row its columns joined by `:`, without spaces. The columns are, in order: weight, low, high for `limit_bands`; weight, rate for `activity_classes`; code, weight, low, high for `categories`; behaviour, weight for `payer_classes`. `payment_lead_weights` is a list like `hour_weights`.

`format` is 1. It changes when a text of a rules version that the program knows would have to be read differently. A reader first compares the line `identity` with the bytes before it, and refuses with exit 65 a text whose last line is not such a line or states another hash. No other line is looked at before that, so a manifest that was changed after it was written is refused as damaged, whatever the change. The message says to generate the stream again into another directory, because nothing can tell which byte is wrong and `generate` does not replace a manifest it cannot read.

The hash guards against accident, not against forgery: whoever changes a line and recomputes the last one has written another manifest. The reader therefore judges such a text as well, and refuses with exit 65:

- a text that does not come out byte for byte when the values parsed from it are written again;
- any `format` but 1, and any `kind` or `base_kind` that §6.2 does not name;
- a parameter of §2.1, §2.2, §2.4, §2.5, §2.6, §2.7, §15.1, §16.1 or §17.1 outside its accepted values, or a `slot_count` limit exceeded by the parameters (§2.3);
- a line of the version 2 additions when `rules_version` is none of 2, 3, 4, 5, 7, 8 and 11, and the lack of one when it is;
- a line of the version 3 additions when `rules_version` is none of 3, 4, 5, 7, 8 and 11, and the lack of one when it is;
- a line of the version 4 additions when `rules_version` is none of 4, 5, 7, 8 and 11, and the lack of one when it is;
- a line of the version 5 additions when `rules_version` is none of 5, 7, 8 and 11, and the lack of one when it is;
- a line of the version 7 additions (§15.3) when `rules_version` is neither 7 nor 8, and the lack of one when it is;
- a line of the version 8 additions (§16.3) when `rules_version` is not 8, and the lack of one when it is;
- `mutation` and `applied` lines that no request could have produced: an unknown kind, a kind that the manifest's rules version does not have (§8.3), a count of 0, kinds out of table order or repeated, or applications that do not match the counts; and an `edit` label outside the grammar of §8.4.

The text is canonical for the values that come from `parse`, `read`, `generate`, `mutate` and `manifest_for_edited`. The fields of a `Manifest` are public, so a value can also be built by hand, and a line break in its name of a mutation kind or in its label gives a text that a reader can take for another manifest. No command builds such a value.

No function that takes a parsed manifest ever meets a settlement period of zero. The reader does not judge versions, counts or the stream: a manifest with `rules_version = 5` and the lines of version 1 parses, whoever needs a version it can follow compares it, and `check` looks at the rest.

The lines from `seed` to `prompt_max_s`, at `rules_version = 2` on to `payment_edge_permille`, at 3 on to `late_fee_repeat`, at 4 on to `uncleared_permille` at 5 on to `request_limit_spread_days` (`NC-GYM-CARD-WORLD-428`) and at 7 on to `reversal_permille` (§15.3), are the *parameter lines*. The proof leaf hashes them to name a directory before its stream exists.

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

**Version 2 additions.** A version 2 manifest has `rules_version` 2, 3, 4, 5, 7, 8 or 11 and ten further lines at three places. With the default settings of §2.4 the first seven, directly after `prompt_max_s`, are:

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

**Version 3 additions.** A version 3 manifest has `rules_version` 3, 4, 5, 7, 8 or 11, the ten lines of version 2, and two more directly after `payment_edge_permille`. With the default amounts they are:

```
late_fee_first = 3000
late_fee_repeat = 4100
```

They are parameter lines like those before them, so they stand among the refusals of §2.3 in this order, and two streams that differ in an amount alone have different manifests, identities and run tags. There is no count of fees: the generator does not know them, and no line promises how many a run will charge.

**Version 4 additions.** A version 4 manifest has `rules_version` 4, 5, 7, 8 or 11, the twelve lines of versions 2 and 3, and three more. Two are parameter lines, directly after `late_fee_repeat` (`NC-GYM-CARD-WORLD-381`). The reader refuses all three at another version (`NC-GYM-CARD-WORLD-383`), and at version 4 their absence (`NC-GYM-CARD-WORLD-384`) and values that §2.6 does not accept (`NC-GYM-CARD-WORLD-385`). With the defaults the two are:

```
hold_days = 7
uncleared_permille = 10
```

The third, `approvals_never_cleared`, stands directly after `payments_beyond_range` (`NC-GYM-CARD-WORLD-382`). It counts the expected approvals for which the draw of §4.4 gave no clearing. No line counts expiries: they are an outcome of the rules.

**Version 5 additions.** A version 5 manifest has `rules_version` 5, 7, 8 or 11, the fifteen lines of versions 2 to 4, and seven more. Five are parameter lines, directly after `uncleared_permille` (`NC-GYM-CARD-WORLD-423`). With the defaults they are:

```
request_limit_permille = 500
request_limit_min = 10
request_limit_max = 40
request_limit_first_day = 14
request_limit_spread_days = 14
```

`records_limit_set`, the number of `LIMIT_SET` records, stands directly after `records_payment`, and `limits_beyond_range` directly after `approvals_never_cleared` (`NC-GYM-CARD-WORLD-424`). The reader refuses all seven at another version (`NC-GYM-CARD-WORLD-425`), and at version 5 their absence (`NC-GYM-CARD-WORLD-426`) and values that §2.7 does not accept (`NC-GYM-CARD-WORLD-427`), each with a message of its own and not with that for a damaged text (`NC-GYM-CARD-WORLD-431`). So a manifest that names version 5 and has the lines of a lower one only is refused by every command that reads it (`NC-GYM-CARD-WORLD-430`). A limit is one record, so its record count is the count of limits as well. No line counts the requests declined for a limit: `requests_expected_declined` holds them together with the others.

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
| W8 | Before the first TICK there is exactly one `ACCOUNT_OPEN` per account, in account order, stamped `start − P`, and nothing else. None follows |
| W9 | A message is a maximal run of consecutive data records with one `sequence_id`. Each message holds exactly the legs of one kind of message, each once, in the rules leaf's order. Its legs agree in timestamp, amount and payload |
| W10 | Message numbers run `1, 2, 3, …` in stream order. Each account's requests have the request numbers `0, 1, 2, …` in stream order |
| W11 | Every leg's `domain_id` is the slot `rules-design.md` §3.2 names for its kind. `account_slot` is `auth(a)` of the account `a` that `approval_slot` names, and `issuer` is that account's issuer. For a `PAYMENT`, `account_slot` is `auth(a)` of the account `a` whose LEDGER slot is `domain_id`. A `LIMIT_SET` names its account by `domain_id` alone, which is an AUTH slot |
| W12 | The `primary_value` of every data record lies in `1 … MAX_AMOUNT` |
| W13 | Every opening's credit limit is one the `limit_bands` and `limit_step` can give, and its cycle day lies in the parameters' range. Every `merchant` is below `merchants`, and its `mcc` is in the category table and the same throughout the file |
| W14 | In a stream of `rules_version` 1 to 5 every clearing names a request that stands earlier, with a smaller timestamp and with the clearing's amount and payload, and is the only clearing of that request |
| W15 | Records at equal timestamps follow the ranks of §5.1. Within a rank, openings follow account order, requests account and then request number, clearings approval slot id, payments account and then payment number, limits account |
| W16 | `statements_per_account` and `slot_count` are those the parameters give, `requests` is the number of `AUTH_DECIDE` legs in the file and the sum of the two expectations, and `clearings` is the number of `CLEARING` legs in the file. In a version 2 stream `payments` is the number of `PAYMENT` legs in the file |
| W17 | Each account's `PAYMENT` legs have the payment numbers `0, 1, 2, …` in stream order |
| W18 | Each `PAYMENT` leg stands after its account's opening and after the TICK that ends the account's first closing day in the range. An account without such a day has no payments |
| W19 | In a version 4 stream each clearing stands before the TICK that ends the term of the request it names: the TICK of the first boundary at 00:00 UTC that lies at least `hold_days` days after the boundary that ends the request's window |
| W20 | In a version 5 stream each account has at most one `LIMIT_SET`. It stands after the account's opening, and its amount lies in `request_limit_min … request_limit_max` |

W14 does not say that the cleared request was approved, and no property says that a payment fits its statement. These are statements about the rules, which only the oracle can check. W18 needs no more than the calendar, and neither does W19: it looks at the term of the request's hold as if the request had been approved (`NC-GYM-CARD-WORLD-388`). A version 1 stream has no payments, so W17 and W18 hold for it, and a record with `category_code` 5 in it is one of no known kind. W19 holds for every stream of a lower version than 4.

### 7.1 Reading a broken stream

`check` gives a stream one reading, however damaged it is. It judges complete records only; the bytes of an incomplete last record are W1's business.

- **Kinds.** A record is counted as a TICK, CHECKPOINT or END_OF_STREAM by its `status_flag`, otherwise as one of the data kinds by its `category_code`, otherwise as `records_other`. The data kinds are 1 to 4, and in a stream whose manifest has `rules_version` 2, 3 or 4 also 5, with `rules_version` 5, 7, 8 or 11 also 5 and 6, with 7, 8 or 11 also 8, and with 11 also 9 and 10 (§17.3) (`NC-GYM-CARD-WORLD-432`, `NC-GYM-CARD-WORLD-433`, `NC-GYM-CARD-WORLD-434`, `NC-GYM-CARD-WORLD-435`, `NC-GYM-CARD-WORLD-436`). A stream of a rules version other than 1, 2, 3, 4, 5, 7, 8 and 11 is judged by the kinds and the slot plan of version 1. No CRC is consulted. A data record of no known kind breaks W3 and W9; W11, W13, W14, W15 and W17 to W20 pass over it.
- **W1 on a mutated stream.** The manifest counts a damaged record under the kind it had in the base (§6.2), `check` by what it looks like now. A mutation that changes a kind therefore breaks W1 as well.
- **W5.** The TICK of boundary `start + k·P` is the `k`-th TICK of the file, whatever its timestamp says.
- **W8.** In a file without a TICK, all records are the records before the first TICK.
- **W10.** A request is a message, in the sense of W9, whose first leg is an `AUTH_DECIDE` or `AUTH_RECORD`. Its account is the one its first leg's `account_slot` names, and its `approval_slot` must be `approval(a, m)`, with `m` the number of that account's requests before it. An `m` at or beyond `N` has no approval slot and breaks W10, whatever `approval_slot` holds. A request whose `account_slot` is no AUTH slot is left to W11.
- **W14.** The request a clearing names is the nearest earlier request, in the sense of W10, whose first leg has the clearing's `approval_slot`. A request whose own message holds the `CLEARING` leg counts as earlier; that message breaks W9 in any case.
- **W15.** Each record is compared with the one directly before it when their timestamps are equal. A data record of no known kind is passed over as if it were absent, so its neighbours are compared with each other. Records with equal keys are in order. The two legs of a request therefore share a place; which comes first is W9's business. An `ACCOUNT_OPEN` is ordered by its `domain_id` as a number, whatever slot that names. A payment is ordered by its `account_slot` and then its `payment_number`, both as numbers, and a limit by its `domain_id` as a number.
- **W17 and W18.** The account of a `PAYMENT` leg is the one its `account_slot` names; a leg whose `account_slot` is no AUTH slot is left to W11. For W17 every such leg counts, whatever message it stands in. W17 judges the order alone and not the rules' bound on the number: the 65,536th payment of an account carries 65,535 and keeps W17, and the rules dead-letter it. No stream of `generate` comes near it (§4.6). For W18 the opening is the account's first `ACCOUNT_OPEN` by `domain_id`, and the cycle day is the one it carries. The TICK that ends the closing day is found by its number, as for W5. A cycle day outside 1 to 28 is left to W13: no closing day follows from it, so W18 is not reported for a payment that stands after the opening.
- **W19.** The request a clearing names is that of W14; a clearing that names none is left to W14. The request's window ends with the first TICK after its first leg. That TICK and the one that ends the term are found by their numbers, as for W5. When the file has no TICK after the request, or the term ends beyond the range, the clearing keeps W19 (`NC-GYM-CARD-WORLD-389`).
- **W20.** The account of a `LIMIT_SET` is the one whose AUTH slot its `domain_id` names; a `LIMIT_SET` with another `domain_id` is left to W11 (`NC-GYM-CARD-WORLD-437`). The opening is the account's first `ACCOUNT_OPEN` by `domain_id`. A `LIMIT_SET` breaks W20 when an earlier one of its account stands in the stream, whatever its amount, when the opening does not stand before it, or when its amount lies outside the range (`NC-GYM-CARD-WORLD-438`). At another version there is no W20 (`NC-GYM-CARD-WORLD-439`).

**Positions.** The position reported with a property is the smallest `i` for which the records `0 … i` cannot be the beginning of any file that has this property. A record that breaks the property by itself is reported at its own position. A missing record is reported at the index at which it was expected, and that is the number of complete records when the file ends too early. W1 and W16 are statements about the whole and have no position.

### 7.2 What `check` does not see

`check` finds a stream that breaks a property. It does not find every stream that `generate` would not write.

The manifest it is given has passed the reader, so no line of it was damaged after it was written (§6.1). What follows is about a manifest that was written with a wrong value.

**Manifest lines.** `check` verifies `ingress_bytes`, `ingress_sha256`, every `records_…` line (W1), `statements_per_account`, `slot_count`, `requests`, `clearings`, the sum of `requests_expected_approved` and `requests_expected_declined` and, in a version 2 manifest, `payments` (W16). It does not verify:

- **How that sum is split.** Which requests are approved is a statement about the rules. For a `well-formed` manifest, `card-year run` compares `requests_expected_approved` with the number of egress records (the end check `EgressRecords`, `../engine/engine-design.md` §5.5), which finds a wrong split with the right sum.
- **`clearings_beyond_range`.** No command compares it with anything. In every manifest `generate` writes, `requests_expected_approved = clearings + clearings_beyond_range`, and in versions 4 and 5 `+ approvals_never_cleared`, because each approved request is either cleared inside the range or counted in one of the other two (`NC-GYM-CARD-WORLD-386`). W16 does not include this relation.
- **`payments_beyond_range`**, a line of version 2. No command compares it with anything, and no other line of the manifest gives it: a payment that is not written leaves no trace in the stream.
- **`approvals_never_cleared`**, a line of version 4. An approval without a clearing looks the same in the stream whether its clearing lies beyond the range or never comes.
- **`limits_beyond_range`**, a line of version 5. A limit that is not written leaves no trace in the stream.
- **`seed`, `generator_version`, `rules_version`, `late_fee_first`, `late_fee_repeat` and `uncleared_permille`.** A manifest that names another seed, generator version or fee amount than the one that made the stream is well formed, and so is one with `rules_version` 3 for 2, or 2 for 3, and the lines of that version. Under `rules_version` 1 a payment is a record of no known kind and breaks W3 and W9. A version 3 stream is judged by the properties of version 2: no record tells a fee, and that a payment fits the fee on its statement is a statement about the rules, as for W14. A version 4 stream has W19 beside them. `hold_days` is read for W19 alone, so a manifest that names a longer term than the one the stream was made with is well formed, and one that names a shorter term is as long as no clearing comes after it. Under `rules_version` 4 a limit is a record of no known kind and breaks W3 and W9. `request_limit_min` and `request_limit_max` are read for W20 alone, and the other three settings of §2.7 for nothing: how many accounts have a limit, and since when, follows from draws that `check` does not make.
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
2. a base whose manifest does not exist (66), cannot be read (74), is refused by the reader (§6.1), is not `well-formed`, has another generator version than this program, or has a rules version other than 1, 2, 3, 4, 5, 7, 8 and 11 (65); then a base whose `ingress.bin` does not exist (66), cannot be read (74), or does not match the manifest in length and SHA-256 (65);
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

"Any message" includes openings, payments and limits, and "each data record" the records of payments and limits (`NC-GYM-CARD-WORLD-445`). A *leg draw* is `below(number of legs of the message)`, made also for a message of one leg. "Offers" lists values; the draw is an index into the list, from 0.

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
| 13 | `unknown_kind` | any message | the message | `category_code` of the drawn leg becomes the drawn value | leg; `below(3)`; offers 0, one above the highest kind the stream's rules version defines (5 at version 1, 6 at versions 2 to 4, 7 at version 5, 9 at version 7), 65,535 | W3 |
| 14 | `wrong_slot_kind` | any message | the message | `domain_id` of the drawn leg becomes a slot of another kind | leg; `v = below(slot_count − z)`, with `z` the number of slots of the leg's right kind and `f` the first of them; the new id is `v` when `v < f`, else `v + z` | W11 |
| 15 | `slot_out_of_plan` | any message | the message | `domain_id` of the drawn leg becomes the drawn value | leg; `below(2)`; offers `slot_count`, the largest `u32` | W11 |
| 16 | `wrong_account` | requests, when `A >= 2` | the request | `domain_id` of the `AUTH_DECIDE` leg becomes `auth(a')`; the payload stays | *other account* (below) | W11 |
| 17 | `request_number_repeated` | requests with `n >= 1` | the request and the account's previous request | The request takes the number `n − 1` of the account's previous request | none | W10 |
| 18 | `request_number_beyond_log` | requests with `n + 31 < N` | the request | The request takes the number `n + 16 + v` | `v = below(16)` | W10 |
| 19 | `request_number_foreign` | requests, when `A >= 2` | the request | The request takes the slot `approval(a', n)` of another account, while `account_slot` stays | *other account* | W11 |
| 20 | `orphan_clearing` | requests that no clearing in the base names, except those of the last window | the request | A `CLEARING` leg is inserted directly after the next TICK, stamped with the timestamp that TICK has in the base, with the request's `sequence_id`, amount and payload, addressed to its `approval_slot` | none | W10 |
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
| 32 | `clearing_above_approval` | clearings with `amount + 100 <= MAX_AMOUNT` | the clearing | The clearing's amount rises by `1 + v` | `v = below(100)` | W14 |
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

- **Bits (8 to 10).** Bit `m` of a record is bit `m mod 8`, from the least significant, of byte `m / 8`. The draw is `v = below(1023)`, and the bit is `v` when `v < 352`, else `v + 1`. Bit 352 is `CRC_PRESENT`; flipping it would switch off the check that kinds 8 to 10 aim at, and kind 11 covers it.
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

The "Breaks" column names properties that a stream mutated with this kind alone always breaks, whatever the count and the draws; `check` must report them, which proves the mutation took effect. It may report others. With several kinds in one stream, one edit could by chance hide what another broke, so nothing is promised there. The table does not say what the path does with such a stream. The rules leaf decides that, and the oracle predicts it.

**Wrong stream on resume.** A mutated stream is also the attack on manifest binding. A stream from another seed over the same `A`, dates, `P`, `N` and `I` has the same `slot_count`. Its first CHECKPOINT stands at the same position too, after the openings and one TICK, but the later ones nearly always stand elsewhere, and restore then refuses the stream by itself. A mutation that neither adds, removes nor moves a record, such as `amount_out_of_range` applied before the committed CHECKPOINT, keeps `slot_count` and every CHECKPOINT position and epoch. Only the run's tag (§6.3) then tells the two streams apart.

### 8.4 Edited streams

A harness sometimes needs a stream that no mutation kind produces, for example one cut after a CHECKPOINT or one with a raised epoch number. It writes that stream itself and calls `manifest_for_edited` with the base's manifest, the finished file, a label of 1 to 64 characters from `a … z`, `0 … 9` and `-`, and a choice of counts.

- A label outside the grammar is refused with exit 64. After that, a base of kind `edited` is refused with 65, a missing `ingress.bin` with 66 and an unreadable one with 74.
- The function writes `ingress.manifest` beside the file through `ingress.manifest.tmp`, as step 3 of §5.4 does, with `kind = edited` (§6.2). It replaces a manifest that is already there and does not change the stream. When it fails before the rename, that manifest stays. When the directory sync after the rename fails, the function removes the manifest it wrote and fails with exit 74, as in §5.4.
- `ingress_bytes` and `ingress_sha256` are the file's.
- With the choice `base`, every `records_…` line keeps the base's value. The manifest then still promises what the base held, and a harness can see that the edit took something away.
- With the choice `file`, the `records_…` lines count the file as it stands, by the kinds of §7.1, a `LIMIT_SET` of a version 5 base among them (`NC-GYM-CARD-WORLD-440`). `records_total` counts complete records; the bytes of an incomplete last record count in `ingress_bytes` only.

The function promises nothing about the stream beyond these lines, and `check` reports what it breaks.

## 9. Scale

Symbols: `A` accounts, `N` approvals per account, `D` days, `K = 86400 / P`, `C` months touched, `H` requests, `X` clearings, `Y` payments (0 in a version 1 stream), `V` limits (0 below version 5, at most `A`). Version 7 adds the reversals (§15.6).

```
records     = A + 2·H + X + Y + V + (D·K + 1) + (D + 1) + 1
file bytes  = 128 · records
slot_count  = 1 + A · (2 + C + N)
state bytes = 64 · slot_count
```

Before the cut at the end of the range, the expected number of requests is

```
E[H] ≈ A · D · (r / 1000 + b / 1000 · s)
```

with `r` the weighted mean class rate, `b` = `burst_permille` and `s` the mean burst size. `X <= H` always, and `Y <= 2 · A · C`.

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
| Stand-in | Issuer answer latency on each request, silent periods per issuer | Answers on, just before and just after the deadline; advice dropped, repeated, reordered |
| Full year | Seasonal and day-of-week weights, accounts opened during the range including its last day | Messages before their account's opening |
| The other side of a dispute | What the issuer asks of the merchant's bank | An answer before the question; two answers |
| Clearing positions, or the front of the path, whichever comes first | Acquirers, with each merchant bound to one | A merchant presented by another acquirer |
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

/// The rules version. From version 2 on it carries the payment settings, from 3 on the fee amounts, from 4 on the settings of a hold's life from 5 on those of the limits and at 7 those of parts and reversals (§15.6), and no other version can.
pub enum Rules {
    V1,
    V2(PaymentParams),
    V3(PaymentParams, LateFeeParams),
    V4(PaymentParams, LateFeeParams, HoldParams),
    V5(PaymentParams, LateFeeParams, HoldParams, LimitParams),
    Unknown(UnknownRules),
}
/// A version that is none of 1, 2, 3, 4, 5, 7, 8 and 11, as a manifest can name it. Its number is private.
pub struct UnknownRules(u32);

impl Rules {
    /// `V1` for 1, `V2` to `V5` with the default settings for 2 to 5, `V7` for 7, `Unknown` for any other number.
    pub fn of(version: u32) -> Rules;
    pub fn version(&self) -> u32;
    /// The payment settings, at versions 2 to 5, 7, 8 and 11.
    pub fn payments(&self) -> Option<&PaymentParams>;
    /// The fee amounts, at versions 3 to 5, 7, 8 and 11.
    pub fn late_fees(&self) -> Option<&LateFeeParams>;
    /// The settings of §2.6, at versions 4, 5, 7, 8 and 11.
    pub fn holds(&self) -> Option<&HoldParams>;
    /// The settings of §2.7, at versions 5, 7, 8 and 11.
    pub fn limits(&self) -> Option<&LimitParams>;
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
pub struct PayerClass { pub behaviour: Behaviour, pub weight: u32 }
pub enum Behaviour { Full, Minimum, Part, Short, Late, Stop, Over } // Copy

impl WorldParams {
    pub fn slice() -> Self;
    pub fn year() -> Self;
    pub fn payments() -> Self;
    pub fn fees() -> Self;
    pub fn expiry() -> Self;
    pub fn limits() -> Self;
    /// Gives the parameters the settings of this version: missing ones at their defaults, present ones kept,
    /// those of a higher version removed. 64 for a value other than 1, 2, 3, 4, 5, 7, 8 and 11.
    pub fn set_rules_version(&mut self, version: u32) -> Result<(), WorldError>;
    /// Sets one parameter from its manifest name and text form. 64 for an unknown name, a malformed
    /// value, or a setting of §2.4 to §2.7, §15.1, §16.1 or §17.1 that the rules version does not have.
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
/// The payment counts have a line at rules versions 2 to 5, 7, 8 and 11 only and are 0 at version 1.
/// `approvals_never_cleared` has one at versions 4, 5, 7, 8 and 11 only and is 0 below them.
/// `limit_set` and `limits_beyond_range` have one at versions 5, 7, 8 and 11 only and are 0 below them.
pub struct RecordCounts {
    pub total: u64, pub account_open: u64, pub auth_decide: u64, pub auth_record: u64, pub clearing: u64,
    pub payment: u64, pub limit_set: u64,
    pub tick: u64, pub checkpoint: u64, pub end_of_stream: u64, pub other: u64,
}
pub struct WorldCounts {
    pub requests: u64, pub requests_expected_approved: u64, pub requests_expected_declined: u64,
    pub clearings: u64, pub clearings_beyond_range: u64,
    pub payments: u64, pub payments_beyond_range: u64,
    pub approvals_never_cleared: u64, pub limits_beyond_range: u64,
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
    pub fn kind(&self) -> Kind;
    pub fn base_kind(&self) -> Option<Kind>;                    // of an edited stream
}

/// The kinds of §8.3 by name, in table order. The first 33 are those of rules version 1, the first 45 those of 2 and 3, the first 46 those of 4.
pub const MUTATION_KINDS: [&str; 53];
/// The kinds a stream of this rules version has: the first 33 for 1, the first 45 for 2 and 3, the first 46 for 4, all for 5, none for another value.
pub fn mutation_kinds(rules_version: u32) -> &'static [&'static str];

pub struct MutationRequest { pub seed: u64, pub kinds: Vec<(String, u32)> }

impl MutationRequest {
    /// The lines `mutation_seed` and `mutation`, in table order, each with its LF. 64 as in §8.1, step 1.
    pub fn lines(&self) -> Result<String, WorldError>;
}

/// What the generator asks of a model (§4.5). It is handed in fresh, before the first record.
pub trait ReferenceModel {
    fn push(&mut self, record: &[u8; 128]) -> ModelAnswer;
    /// The statement the account cut last, as of the last push. Asked at rules versions 2 to 5, 7, 8 and 11 only.
    fn last_statement(&self, account: u32) -> Option<StatementAsked>;
}
pub struct StatementAsked { pub closing_day: u32, pub due_day: u32, pub new_balance: i64, pub minimum_due: u32 }
pub struct ModelAnswer { pub egress: bool, pub dead_lettered: bool }

/// A well-formed property by its number in §7, 1 to 20, and the position of §7.1.
pub struct Broken { pub property: u8, pub position: Option<u64> }

pub enum RecordCountChoice { Base, File }

/// `dir` is the directory that receives, or already holds, both files.
pub fn generate(params: &WorldParams, dir: &Path) -> Result<Manifest, WorldError>;
pub fn generate_with(params: &WorldParams, dir: &Path, model: &mut dyn ReferenceModel) -> Result<Manifest, WorldError>;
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
- `rules_version` is not a parameter line, so `set` does not know it. A caller that takes settings by name calls `set_rules_version` before it sets a payment setting, a fee amount or a setting of §2.6 or §2.7.
- The rules version of a manifest is that of `params.rules` and is held nowhere else. A `Manifest` of version 2 to 5, 7, 8 or 11 without payment settings, one of version 3 to 5, 7, 8 or 11 without fee amounts, one of version 4, 5, 7, 8 or 11 without the settings of §2.6, one of version 5, 7, 8 or 11 without those of §2.7, one of version 7, 8 or 11 without those of §15.1, one of version 8 or 11 without those of §16.1, one of version 11 without those of §17.1, or one of another version with any of them, cannot be built. A caller who asks for one meets a refusal earlier: `set` with 64 for a setting that the version does not have, and the reader with 65 for such a text.
- `Rules::of(5)` has the default settings of every section from §2.4 to §2.7 (`NC-GYM-CARD-WORLD-413`).
- `Rules::Unknown` is what the reader gives for a version it does not know. The reader applies the refusals of §2.3 without the first, that of the rules version. `validate` refuses such a version, and so does whoever runs such a manifest.
- `to_bytes` has a text for every `Manifest` value and never panics; §6.1 says for which values the text is canonical. It writes the version 2 additions of §6.1 exactly when the rules version is 2, 3, 4, 5, 7, 8 or 11, the version 3 additions exactly when it is 3, 4, 5, 7, 8 or 11, the version 4 additions exactly when it is 4, 5, 7, 8 or 11, the version 5 additions exactly when it is 5, 7, 8 or 11, the version 7 additions exactly when it is 7, 8 or 11, the version 8 additions exactly when it is 8 or 11, and the version 11 additions exactly when it is 11. At any other version it leaves out the payment counts, `approvals_never_cleared` and the two counts of limits, whatever they hold, at 2 and 3 the last three, and at 4 the last two (`NC-GYM-CARD-WORLD-429`).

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
| **Clearings after the expiry** | A mutation; a term shorter than the longest lag is refused | Lags beyond the term in well-formed streams | A well-formed stream then has no flagged approval at any version, which is a check on engine and oracle. The mutation reaches the case in every stream it is applied to. |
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

A version 7 world is a version 5 world whose merchants can clear a purchase in parts and take back all or part of it (`../rules/approval-parts-design.md`). Everything above holds for it as it does for version 5, with what this section adds. The rules leaf has no version 6, and this leaf refuses it like any other unknown number.

### 15.1 Parameters

Parameters of version 7 and higher have these four settings beside those of §2.4 to §2.7, and no other parameters have one (`NC-GYM-CARD-WORLD-469`). None is a run parameter.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `split_permille` | 100 | `0 … 1000` | Approved purchases per 1,000 that are cleared in parts |
| `split_parts_max` | 4 | `2 … 32` | Most parts of one purchase |
| `split_open_permille` | 200 | `0 … 1000` | Purchases cleared in parts, per 1,000, whose merchant never closes them |
| `reversal_permille` | 20 | `0 … 1000` | Approved purchases per 1,000 of which the merchant takes back all or a part before it clears anything |

`set_rules_version` adds the defaults when it makes version 7 of parameters without them (`NC-GYM-CARD-WORLD-466`), changes nothing at version 7 (`NC-GYM-CARD-WORLD-467`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-468`). Values outside the table are refused (`NC-GYM-CARD-WORLD-470`), and those on its bounds are not (`NC-GYM-CARD-WORLD-472`).

At version 7 `approvals_per_account` is at most 2,047, the bound of the rules (`NC-GYM-CARD-WORLD-471`). The set `year` has 2,048. Its busiest account makes 834 requests, so a version 7 stream over its parameters names 1,024, for example. `set_rules_version` does not change the value, since parameters are never adjusted silently.

**The set `parts`** is `expiry` (§2.6) with `rules_version = 7`, the settings of §2.7 at their defaults, and these changes (`NC-GYM-CARD-WORLD-465`): `uncleared_permille = 100`, `request_limit_min = 20`, `request_limit_max = 50`, `split_permille = 400`, `split_parts_max = 6`, `split_open_permille = 250` and `reversal_permille = 150`.

- **Every way to end an approval.** A fourth of the split purchases stays open and expires with something posted. The others close by a final part or a reversal of the rest, in like shares.
- **A lag as long as the term, six steps a day.** Parts of one purchase fall into one step, into different steps of a day, and into the last window of the term.
- **Three cycles.** Purchases around a closing day have their parts on two statements.
- **Low limits.** Whether later purchases are approved depends on what a part or a reversal released.

What the oracle shows for this stream is the *parts floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Two statements (`NC-GYM-CARD-WORLD-491`) | an approval whose `posted` rose in two cycles of its account that are both closed at the end |
| Two statements, one with a fee (`NC-GYM-CARD-WORLD-492`) | the same, with a `late_fee` other than 0 on one of the two statements |
| A part in the last window (`NC-GYM-CARD-WORLD-493`) | an approval that is `EXPIRED`, at the same step at which a part was posted |
| Expired after a part (`NC-GYM-CARD-WORLD-494`) | an approval that is `EXPIRED` with a `posted` other than 0 and no flag |
| Two parts in one step (`NC-GYM-CARD-WORLD-495`) | a step that posts two parts or more of one approval |
| A part with its confirmation (`NC-GYM-CARD-WORLD-496`) | an approval that one step confirms and posts a part of, and leaves open |
| A smaller purchase (`NC-GYM-CARD-WORLD-497`) | an approval that is `CLEARED` by a final part, with a `reversed_amount` other than 0 |
| Cancelled (`NC-GYM-CARD-WORLD-498`) | an approval that is `REVERSED` |
| The rest taken back (`NC-GYM-CARD-WORLD-499`) | an approval that is `CLEARED` without a final part, with two parts or more |
| Closed for less (`NC-GYM-CARD-WORLD-500`) | an approval with a final part whose `posted` and `reversed_amount` together are less than its `request_amount` |
| As many parts as the setting allows (`NC-GYM-CARD-WORLD-501`) | an approval with six parts |
| Credit that a reversal freed is used (`NC-GYM-CARD-WORLD-502`) | a request that is approved, and declined for insufficient credit when the oracle takes the same stream without its `REVERSAL` records |

### 15.2 What a merchant sends

The *submission time* `T` of an approved purchase is the time at which its clearing would stand in a version 5 stream (`NC-GYM-CARD-WORLD-482`), and `t` is the time of the request, both in milliseconds. `T` is above `t`. The last message of every approval stands at `T`, so by §2.6 every message is in time for its hold, and no approval of the stream has a flag (`NC-GYM-CARD-WORLD-486`).

For each expected approval of `x` cents the generator decides in this order:

1. **Never submitted**: the draw of `UNCLEARED` (§4.4).
2. **Taken back before it is cleared** (`NC-GYM-CARD-WORLD-474`). Either all of it, by one `REVERSAL` at `T` (`NC-GYM-CARD-WORLD-475`), or a part, by one `REVERSAL` before `T` and one final clearing of the rest at `T` (`NC-GYM-CARD-WORLD-476`).
3. **Cleared in parts** (`NC-GYM-CARD-WORLD-477`), when `x` is 33 or more, so that each of 32 parts and a rest have a cent.
4. **Cleared at once** in every other case (`NC-GYM-CARD-WORLD-478`).

A purchase in `n` parts is closed in one of four ways (`NC-GYM-CARD-WORLD-480`):

| Third draw, `split_open_permille` | Fourth draw | Last part | After it |
|---|---|---|---|
| misses | 0 | final, for all that is left | nothing |
| misses | 1 | final, for less than is left | nothing |
| misses | 2 | not final, for less than is left | a `REVERSAL` of the requested amount less all parts |
| hits | any | not final, for less than is left | nothing |

The parts before the last message lie between the request and `T` (`NC-GYM-CARD-WORLD-481`). The part numbers follow the times. Each part has at least one cent, and so has a rest (`NC-GYM-CARD-WORLD-479`). The contents of the legs are those of the request (`NC-GYM-CARD-WORLD-483`). What would fall at or after `end` is not written and counted (`NC-GYM-CARD-WORLD-484`); such an approval keeps what is left of its hold to the end of the stream or of the term.

| Concern | No. | Key | Draws |
|---|---|---|---|
| `PARTS` | 14 | account, key day, candidate | `chance(split_permille)`; `below(split_parts_max − 1)`; `chance(split_open_permille)`; `below(3)`; one for the amount of each part but a last one that claims all; one for the time of each part but one that is the last message |
| `REVERSAL` | 15 | account, key day, candidate | `chance(reversal_permille)`; `below(2)`; for a part of the amount `below(x − 1)` and `below(T − t)` |

They are drawn from in worlds of version 7 and higher only. No attempt and no limit changes with these settings (`NC-GYM-CARD-WORLD-488`), and with `split_permille` and `reversal_permille` at 0 the ingress has the bytes of the version 5 world (`NC-GYM-CARD-WORLD-487`). The digests of the set `parts`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-489`, `NC-GYM-CARD-WORLD-490`).

In the total order (§5.1) clearings of one approval slot follow their part number, and a reversal has rank 7, after limits (`NC-GYM-CARD-WORLD-485`). A part and the reversal of the rest that meet in one millisecond therefore stand in this order.

### 15.3 Manifest

A version 7 manifest has `rules_version` 7, 8 or 11, the 22 lines of versions 2 to 5, and eight more. Four are parameter lines, directly after `request_limit_spread_days` (`NC-GYM-CARD-WORLD-503`, `NC-GYM-CARD-WORLD-509`). With the defaults they are:

```
split_permille = 100
split_parts_max = 4
split_open_permille = 200
reversal_permille = 20
```

The others are counts (`NC-GYM-CARD-WORLD-504`). `records_reversal` stands directly after `records_limit_set`. Directly after `limits_beyond_range` stand `reversals_beyond_range`, `approvals_reversed`, the approvals of which the merchant takes back all or a part before it clears anything, and `approvals_split`, those cleared in parts (`NC-GYM-CARD-WORLD-505`). The reversal of the rest of a split purchase is a record and counts in `records_reversal`, not in `approvals_reversed`. `clearings` stays the number of `CLEARING` legs, so the relation of §7.2 between it and `requests_expected_approved` holds up to version 5 only.

The reader refuses the eight at another version (`NC-GYM-CARD-WORLD-506`), their absence at versions 7, 8 and 11 (`NC-GYM-CARD-WORLD-507`), and values outside §15.1 (`NC-GYM-CARD-WORLD-508`). `to_bytes` writes them at versions 7, 8 and 11 alone (`NC-GYM-CARD-WORLD-510`).

### 15.4 Well-formed streams

W1 to W13 and W15 to W20 hold for a version 7 stream, with a `REVERSAL` as a leg like a clearing (`NC-GYM-CARD-WORLD-511`, `NC-GYM-CARD-WORLD-512`, `NC-GYM-CARD-WORLD-513`, `NC-GYM-CARD-WORLD-514`, `NC-GYM-CARD-WORLD-515`, `NC-GYM-CARD-WORLD-516`, `NC-GYM-CARD-WORLD-518`). In place of W14 (`NC-GYM-CARD-WORLD-517`) stand two properties, which no other stream is judged by (`NC-GYM-CARD-WORLD-521`):

| # | Property |
|---|---|
| W21 | Every clearing names a request that stands earlier, with a smaller timestamp and with the clearing's payload but for `part` and `more`. The clearings of a request have the part numbers 0, 1, 2, … in stream order, none follows a final one, and each is for at most the request's amount less the parts and the greatest reversal before it (`NC-GYM-CARD-WORLD-519`) |
| W22 | Every reversal names a request that stands earlier, with the reversal's payload. Its amount is above that of any earlier reversal of the request, and at most the request's amount less the parts before it (`NC-GYM-CARD-WORLD-520`) |

Like W14, they do not say that the request was approved. `check` does not compare `approvals_reversed` and `approvals_split` with the stream: a merchant that closed a purchase by a final part for less and one that will send another part after the range can leave the same records.

### 15.5 Mutation kinds

Version 7 has the 53 kinds of version 5 and fifteen more (`NC-GYM-CARD-WORLD-522`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-523`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 54 | `part_repeated` | clearings | the clearing | A copy is inserted directly after the next TICK | none | W4, W10, W21 |
| 55 | `part_changed` | clearings | the clearing | A copy with another amount, the drawn value, and the other `more` is inserted directly after the next TICK | `v = below(MAX_AMOUNT − 1)`; `v + 1` when that is below the amount, else `v + 2` | W4, W10, W21 |
| 56 | `part_after_final` | clearings with `more` 0 and `part` below 31 | the clearing | A copy with the next part number is inserted directly after the next TICK | none | W4, W10, W21 |
| 57 | `second_final_part` | as 56 | the clearing | A copy with the next part number is inserted directly after the clearing | none | W9, W21 |
| 58 | `parts_exchanged` | clearings after which another clearing of their approval stands | both clearings | The clearing and the approval's next clearing change places in the file, contents unchanged | none | W21 |
| 59 | `part_number_out_of_range` | clearings | the clearing | `part` becomes the drawn value | `below(3)`; offers 32, 33, 255 | W3, W21 |
| 60 | `part_mark_out_of_range` | clearings | the clearing | `more` becomes the drawn value | `below(2)`; offers 2, 255 | W3 |
| 61 | `reversal_repeated` | reversals | the reversal | A copy is inserted directly after the next TICK | none | W4, W10, W22 |
| 62 | `reversal_lowered` | reversals of 2 cents or more | the reversal | A copy with a lower amount, the drawn value, is inserted directly after the next TICK | `1 + below(amount − 1)` | W4, W10, W22 |
| 63 | `reversal_above_request` | reversals whose request has an amount of at most `MAX_AMOUNT − 100` | the reversal | `primary_value` becomes the request's amount plus `1 + v` | `v = below(100)` | W22 |
| 64 | `reversal_out_of_range` | reversals | the reversal | `primary_value` becomes the drawn value | `below(5)`; offers as 12 | W12 |
| 65 | `reversal_before_request` | reversals | the reversal and the request it names | The reversal moves to directly before the request, contents unchanged | none | W22 |
| 66 | `reversal_after_expiry` | reversals for which the TICK of W19 stands in the stream and is not its last TICK | the reversal | The reversal moves to directly after that TICK, before the CHECKPOINT there, contents unchanged | none | W4, W5, W6, W19 |
| 67 | `reversal_payload_nonzero` | reversals | the reversal | One of the payload bytes 16 to 63 becomes 1 | `16 + below(48)`, the byte | W3 |
| 68 | `reversal_bad_timestamp` | reversals | the reversal | `timestamp_ns` becomes the drawn value | `below(4)`; offers as 22 | W5 |

Their edits are `NC-GYM-CARD-WORLD-528` to `NC-GYM-CARD-WORLD-542`, and what they break is `NC-GYM-CARD-WORLD-543`.

For the kinds 1 to 53 a reversal is one more message and its leg one more data record (`NC-GYM-CARD-WORLD-524`). `unknown_kind` offers 9, one above the highest kind. `clearing_above_approval` aims at version 7 only at clearings that claim all that is left, since a smaller part raised by a few cents can still fit (`NC-GYM-CARD-WORLD-527`); where §8.3 names W14 for it, W21 breaks. Over bases with equal records every other kind makes the same bytes at versions 5, 7, 8 and 11 (`NC-GYM-CARD-WORLD-525`). The settings and the counts of approvals stay as they are (`NC-GYM-CARD-WORLD-526`), and the choice `file` of §8.4 counts reversals as a kind (`NC-GYM-CARD-WORLD-548`).

- **Repeats (54, 55, 61, 62).** The number, or the greater total, is in the slot already. No approval changes (`NC-GYM-CARD-WORLD-544`).
- **A part after the final one (56).** It is posted in full and flagged (`NC-GYM-CARD-WORLD-546`).
- **Two final parts in one window (57).** Both are posted, and the mark in `legs` is the one trace of it (`NC-GYM-CARD-WORLD-545`), beside `OVER_CLEARED` where the two exceed the approval.
- **Overtaking (58).** When the two stand in different windows and the later one is final, the other one is flagged `AFTER_END`. In one window nothing can be seen of the exchange but the time of the part taken last.
- **Rejected records (59, 60, 64, 67, 68).** Each is dead-lettered with reason 11 (`NC-GYM-CARD-WORLD-547`).
- **A reversal that comes too early or too late (65, 66).** Before its request it waits in the slot. After the expiry it releases nothing.

### 15.6 Scale and interface

With `Z` reversals, `records` of §9 grows by `Z`. `X <= 32 · H` holds in place of `X <= H`, and `Z <= H`, since the generator gives an approval at most one reversal.

```rust
pub enum Rules { /* V1 to V5, Unknown */ V7(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams) }
/// The settings of §15.1, in the order of their lines. `default` gives the defaults.
pub struct PartParams { pub split_permille: u32, pub split_parts_max: u32, pub split_open_permille: u32, pub reversal_permille: u32 }
impl Rules { /// The settings of §15.1, at version 7.
    pub fn parts(&self) -> Option<&PartParams>; }
impl WorldParams { pub fn parts() -> Self; }
// the counts of a manifest: `reversal` among the record counts, and beside `limits_beyond_range`
//     pub reversals_beyond_range: u64, pub approvals_reversed: u64, pub approvals_split: u64
pub const MUTATION_KINDS: [&str; 68];
```

`Rules::of(7)` has the default settings of every section from §2.4 to §2.7 and of §15.1 (`NC-GYM-CARD-WORLD-473`). The four counts are 0 below version 7.

### 15.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Time of the last message** | The submission time of the version 5 clearing | A lag of its own for each part | Every message is in time by the one rule of §2.6, and the last window of the term is reached as before. |
| **Merchants that never close a purchase** | A share of the split ones | None, as a well-behaved merchant reverses the rest | A hold that outlives its last part is what the term is for. |
| **Amounts** | Drawn cent by cent of what is left | Equal parts | Equal amounts would hide a program that tells parts apart by their amount. |
| **Late, repeated and exchanged parts** | Mutations | Some in every stream | A flag in a well-formed stream would make every reader ask whether it is a defect. |
| **Name of the set** | `parts` | `reversals`; `year` at version 7 | The set has both. `year` is too large to be compared at every barrier. |

## 16. Rules Version 8

A version 8 world is a version 7 world whose accounts have a rate (`../rules/interest-design.md`). Everything above holds for it as it does for version 7, with what this section adds.

### 16.1 Parameters

Version 8 parameters have these three settings beside those of §2.4 to §2.7 and §15.1, and no other parameters have one (`NC-GYM-CARD-WORLD-558`). None is a run parameter: the rules read a rate from its record alone.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `rate_bands` | (weight, low, high): (1, 0, 0), (4, 1,200, 1,999), (3, 2,000, 2,499), (2, 2,500, 3,000) | 1 to 16 rows, weight at least 1, `0 <= low <= high <= 10,000` | The annual rates of the accounts, in hundredths of a percent |
| `full_lapse_permille` | 100 | `0 … 1000` | Statements per 1,000 of which an account that pays in full pays the minimum only |
| `full_cent_permille` | 20 | `0 … 1000`, with the one above at most 1,000 | Statements per 1,000 of which such an account pays one cent less than the balance |

The bands are the card year's own invention, from 0% to 30%, and describe no market. `set_rules_version` adds the defaults when it makes version 8 of parameters without them (`NC-GYM-CARD-WORLD-555`), changes nothing at version 8 (`NC-GYM-CARD-WORLD-556`) and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-557`). Values outside the table are refused (`NC-GYM-CARD-WORLD-559`, `NC-GYM-CARD-WORLD-560`), and those on its bounds are not (`NC-GYM-CARD-WORLD-561`).

**Why accounts lapse.** An account that always pays in full never loses grace, and one that pays the minimum or part of the balance never regains it. An account that misses the full balance once and pays the next one in full does both.

**The set `interest`** is `limits` (§2.7) with `rules_version = 8`, `end_date = 2029-02-28`, `approvals_per_account = 512`, `request_limit_permille = 200`, `request_limit_min = 8`, `request_limit_max = 20`, the settings of §15.1 at their defaults but for `split_permille = 300` and `reversal_permille = 50`, `payer_classes` (`full`, 6), (`minimum`, 2), (`part`, 2), (`short`, 1), (`late`, 2), (`stop`, 2), (`over`, 1), `rate_bands` (1, 0, 0), (2, 1,200, 1,999), (2, 2,000, 2,499), (2, 2,500, 3,000), `full_lapse_permille = 250` and `full_cent_permille = 100` (`NC-GYM-CARD-WORLD-554`).

- **Fourteen cycles.** They contain 29 February and the end of a calendar year, so a total of interest for the year to date starts again.
- **One settlement step a day.** The stream has about 15,000 records and can be compared at every barrier.
- **Every payment behaviour.** Accounts keep grace, lose it by a cent, by a part or by a late payment, regain it, and never regain it.

What the oracle shows for this stream is the *interest floor*. Like the other floors it stays when the values of the set change:

| Situation | What there is |
|---|---|
| Free (`NC-GYM-CARD-WORLD-572`) | a cycle with purchases that is free, as the one before it |
| Grace lost after a part payment (`NC-GYM-CARD-WORLD-573`) | the unpaid part alone is charged up to the due day |
| Grace lost by one cent (`NC-GYM-CARD-WORLD-574`) | a statement whose balance was paid but for one cent |
| Grace regained (`NC-GYM-CARD-WORLD-575`) | a statement with `NO_GRACE` and two without after it |
| 29 February (`NC-GYM-CARD-WORLD-576`) | a cycle charged from its first day that contains it |
| With a late fee (`NC-GYM-CARD-WORLD-577`) | interest and a late fee on one statement |
| A further part (`NC-GYM-CARD-WORLD-578`) | a part posted in a charged cycle to an approval that has something posted |
| The minimum (`NC-GYM-CARD-WORLD-579`) | a minimum payment above 2,500 cents because of interest |
| A rate of 0 (`NC-GYM-CARD-WORLD-580`) | a sum that is charged at a rate of 0 |
| Two years (`NC-GYM-CARD-WORLD-581`) | interest on the last statement of 2028 and on the first of 2029 |
| A credit balance (`NC-GYM-CARD-WORLD-582`) | an account in credit in a charged cycle |
| Credit used up by interest (`NC-GYM-CARD-WORLD-583`) | a request that is declined for insufficient credit, and approved when every rate is 0 |

### 16.2 Rates and payments

| Concern | No. | Key | Draws |
|---|---|---|---|
| `RATE` | 17 | account | `weighted(rate_bands)`; `below(high − low + 1)` |
| `LAPSE` | 18 | account, closing day | `below(1000)`, made for the behaviour `full` only |

The rate stands in the opening (`NC-GYM-CARD-WORLD-563`, `NC-GYM-CARD-WORLD-564`). An account with the behaviour `full` pays the balance, the minimum or one cent less than the balance (`NC-GYM-CARD-WORLD-565`, `NC-GYM-CARD-WORLD-566`); day, edge and split follow from the `PAYMENT` stream as for every payment. They are drawn from in version 8 worlds only. No attempt, no limit and no behaviour changes with these settings (`NC-GYM-CARD-WORLD-568`), and with every rate and both shares at 0 the ingress has the bytes of the version 7 world (`NC-GYM-CARD-WORLD-567`). The number 16 is left free.

The oracle needs no setting of this section: it takes rates from the records (`NC-GYM-CARD-WORLD-569`). The digests of the set `interest`, and of the set mutated with every kind once, are pinned like those of the other sets (§3.4; `NC-GYM-CARD-WORLD-570`, `NC-GYM-CARD-WORLD-571`).

### 16.3 Manifest

A version 8 manifest has `rules_version = 8`, the lines of version 7, and three parameter lines more, directly after `reversal_permille` (`NC-GYM-CARD-WORLD-584`, `NC-GYM-CARD-WORLD-588`). With the defaults they are:

```
rate_bands = 1:0:0,4:1200:1999,3:2000:2499,2:2500:3000
full_lapse_permille = 100
full_cent_permille = 20
```

It has no further count: every opening has a rate, and the openings are counted. The reader refuses the three at another version (`NC-GYM-CARD-WORLD-585`), their absence at version 8 (`NC-GYM-CARD-WORLD-586`), and values outside §16.1 (`NC-GYM-CARD-WORLD-587`). `to_bytes` writes them at version 8 alone (`NC-GYM-CARD-WORLD-589`).

### 16.4 Well-formed streams

The properties of a version 7 stream hold for one of version 8. W3 allows a rate in an opening (`NC-GYM-CARD-WORLD-590`), and there is one property more, which no other stream is judged by (`NC-GYM-CARD-WORLD-592`):

| # | Property |
|---|---|
| W23 | The `rate` of every opening lies in a row of `rate_bands` (`NC-GYM-CARD-WORLD-591`) |

`check` does not say whether a payment is a lapse: a payment of the minimum looks like one of an account that always pays it.

### 16.5 Mutation kinds

Version 8 has the 68 kinds of version 7 and four more (`NC-GYM-CARD-WORLD-593`), which have no target in a stream of a lower version (`NC-GYM-CARD-WORLD-594`). The columns are those of §8.3:

| No. | Kind | Targets | Touches | Edit | Draws after the target | Breaks |
|---|---|---|---|---|---|---|
| 69 | `rate_out_of_range` | openings | the opening | `rate` becomes the drawn value | `below(3)`; offers 10,001, 32,768, 65,535 | W23 |
| 70 | `opening_byte_nonzero` | openings | the opening | One payload byte becomes 1: byte 1, or one from 4 to 63 | `v = below(61)`; byte 1 when `v` is 0, else byte `3 + v` | W3 |
| 71 | `opening_repeated_other_rate` | openings | the opening | A copy with another rate, the drawn value, is inserted directly after the next TICK | `v = below(10,000)`; `v` when that is below the rate, else `v + 1` | W4, W8, W10, and W23 where the value lies in no row of `rate_bands` |
| 72 | `opening_with_rate_zero` | openings with a `rate` other than 0 | the opening | `rate` becomes 0 | none | W23, where no row of `rate_bands` contains 0 |

Their edits are `NC-GYM-CARD-WORLD-597` to `NC-GYM-CARD-WORLD-600`, and what they break is `NC-GYM-CARD-WORLD-601`. Every other kind makes the same bytes at versions 7, 8 and 11 over bases with equal records (`NC-GYM-CARD-WORLD-595`), and the settings stay as they are (`NC-GYM-CARD-WORLD-596`).

- **Rejected openings (69, 70).** The opening is dead-lettered with reason 11, and the account stays closed for the whole stream (`NC-GYM-CARD-WORLD-602`): its requests are declined, and what is posted to it is owed by an account that no statement is cut for.
- **A second opening (71).** The first rate stays. No table changes (`NC-GYM-CARD-WORLD-603`).
- **An account that pays no interest (72).** The records are valid, and what differs is the balance of one account and what follows from it. It shows a program that keeps no sums at a rate of 0.

### 16.6 Interface

```rust
pub enum Rules { /* V1 to V7, Unknown */ V8(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams) }
/// The settings of §16.1, in the order of their lines. `default` gives the defaults.
pub struct InterestParams { pub rate_bands: Vec<RateBand>, pub full_lapse_permille: u32, pub full_cent_permille: u32 }
pub struct RateBand { pub weight: u32, pub low: u16, pub high: u16 }
impl Rules { /// The settings of §16.1, at version 8.
    pub fn interest(&self) -> Option<&InterestParams>; }
impl WorldParams { pub fn interest() -> Self; }
pub const MUTATION_KINDS: [&str; 72];
```

`Rules::of(8)` has the default settings of every section from §2.4 to §2.7, of §15.1 and of §16.1 (`NC-GYM-CARD-WORLD-562`).

### 16.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **Rates** | Bands drawn for each account | One rate for the run; a rate for each limit band | One rate gives one numeric case for each run. A rate bound to the credit limit would say something about a market that no source was read for. |
| **Lapses** | A share of the statements of accounts that pay in full | A payment behaviour of its own in `payer_classes` | The behaviours of versions 2 to 7 and their table stay as they are. |
| **Range of the set `interest`** | Fourteen months | The calendar year | The year to date starts again only after a year's end. |
| **Name of the set** | `interest` | `year` at version 8 | `year` is too large to be compared at every barrier. |
| **No property for a rate of 0** | W23 judges the bands alone | A warning when every rate is 0 | A stream without interest is well formed; the floor judges the set. |

## 17. Rules Version 11

A version 11 world is a version 8 world in which cardholders object to what they were charged (`../rules/disputes-design.md`). Everything above holds for it as it does for version 8, with what this section adds.

### 17.1 Parameters

Version 11 parameters have these four settings beside those of version 8, and no other parameters have one (`NC-GYM-CARD-WORLD-605`). `disputes_per_account` is the run parameter `D`; the rules read none of the others.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `disputes_per_account` | 8 | `0 … 65,535` | Places for claims of an account |
| `dispute_permille` | 20 | `0 … 1000` | Posted parts per 1,000 that are claimed |
| `missing_payment_permille` | 2 | `0 … 1000` | Payments per 1,000 that the cardholder sent and nobody credited, and that are claimed |
| `verdict_weights` | 4, 1, 3, 1, 1 | 5 weights from 0, not all 0 | Of 10 claims: found wrong, found wrong in part, denied, withdrawn, never answered |

The numbers are the card year's own invention and describe no issuer. `set_rules_version` adds the defaults when it makes version 11 of parameters without them, changes nothing at version 11 and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-606`, `NC-GYM-CARD-WORLD-607`). Values outside the table are refused (`NC-GYM-CARD-WORLD-608`).

**The set `disputes`** is `interest` (§16.1) with `rules_version = 11`, `disputes_per_account = 40`, `dispute_permille = 60`, `missing_payment_permille = 60` and `verdict_weights` 4, 2, 3, 1, 2 (`NC-GYM-CARD-WORLD-604`). It is small enough to be compared at every barrier.

What the oracle shows for this stream is the *disputes floor*. It stays when the values of the set change (`NC-GYM-CARD-WORLD-609`):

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

### 17.2 Claims, payments and verdicts

| Concern | No. | Key | Draws |
|---|---|---|---|
| `DISPUTE` | 19 | account, request number, part | `below(1000)`; when the part is claimed `below(2)` for the reason 1 or 3, `below(4)`, `below(60)`, and `below(x)` when the second was 0 |
| `VERDICT` | 20 | account, number of the claim | `weighted(verdict_weights)`; `below(1000)` for the edge; `below(2)` or `below(n)` for the day; `below(x)` |
| `MISSING` | 21 | account, closing day | `below(1000)`; when the payment is missing `below(10)` |

- **A claim of a part** of `x` cents comes 1 to 60 days after the part, at the same time of the day, about all of it or, in one of four cases, about `1 + below(x)` cents (`NC-GYM-CARD-WORLD-610`). It names the day of the part and the statement that shows it. Claims of an account take its places in the order of their times. A part whose claim would come after the range has none.
- **A payment that nobody credited** is one that §4.5 would write. It is left out, and 1 to 10 days after its time a claim with `reason` 4 names its day, its amount and the statement after the one it was for (`NC-GYM-CARD-WORLD-611`).
- **A verdict** comes on one of the days from the claim to the last day, or with `edge_permille` in the last millisecond of the last day or in the first after it (`NC-GYM-CARD-WORLD-612`). A finding in part is `1 + below(x)` of the claimed amount. For the fifth weight there is none.
- **Who pays in full** leaves out what is in dispute: the amount of §16.2 is taken from the new balance less the disputed amounts of the open disputes that the statement shows (`NC-GYM-CARD-WORLD-613`). The other behaviours do not change.
- **Too few places** for the busiest account are found when its claims have been made, and `generate` refuses with a message that names `disputes_per_account` (`NC-GYM-CARD-WORLD-615`).

With `dispute_permille` and `missing_payment_permille` at 0 the ingress has the bytes of the version 8 world (`NC-GYM-CARD-WORLD-616`). The digests of the set `disputes`, and of the set mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-617`).

### 17.3 Manifest

A version 11 manifest has `rules_version = 11`, the lines of version 8, and four parameter lines more, directly after `full_cent_permille` (`NC-GYM-CARD-WORLD-618`). With the defaults they are:

```
disputes_per_account = 8
dispute_permille = 20
missing_payment_permille = 2
verdict_weights = 4,1,3,1,1
```

Its counts have three lines more: `records_dispute_claim` and `records_dispute_verdict` directly after `records_reversal`, and `disputes_most_per_account`, the number of claims of the account that has most of them, directly after `approvals_split` (`NC-GYM-CARD-WORLD-619`). `slot_count` is `1 + A × (2 + C + N + D)` (`NC-GYM-CARD-WORLD-614`).

The reader refuses these lines at another version, their absence at version 11, and values outside §17.1 (`NC-GYM-CARD-WORLD-620`). It refuses a manifest whose `disputes_most_per_account` is above its `disputes_per_account` (`NC-GYM-CARD-WORLD-621`): a stream whose maker knows that an account has more claims than places does not start. The count is what the generator wrote. An edited stream keeps the count of its base, so a claim that an edit sends beyond the last place reaches the rules, which dead-letter it.

### 17.4 Well-formed streams

The properties of a version 8 stream hold for one of version 11. W3 and W4 cover the records of the two new kinds (`NC-GYM-CARD-WORLD-622`), and there are two properties more (`NC-GYM-CARD-WORLD-623`, `NC-GYM-CARD-WORLD-624`):

| # | Property |
|---|---|
| W24 | A claim with `reason` 1 or 3 names a part that stands before it, with its day, the statement that shows it and at most its amount. One with `reason` 4 names a day that is not after its own, and the statement that has the payments of that day. No claim is refused, and none is about less than it says |
| W25 | A verdict stands after its claim and is the only one for it |

### 17.5 Mutation kinds

Version 11 has the 72 kinds of version 8 and ten more (`NC-GYM-CARD-WORLD-625`), which have no target in a stream of a lower version. The columns are those of §8.3:

| No. | Kind | Targets | Edit | Breaks |
|---|---|---|---|---|
| 73 | `claim_repeated` | claims | A copy directly after the next TICK | W4 |
| 74 | `claim_repeated_other_amount` | claims | A copy with one cent more, 1 for 99,999,999, directly after the next TICK | W4 |
| 75 | `claim_beyond_places` | claims | `domain_id` becomes that of the same place of the next account, or `slot_count` for the last account | W3 |
| 76 | `claim_reason_unknown` | claims | `reason` becomes 2 | W3 |
| 77 | `claim_part_unknown` | claims with `reason` 1 or 3 | `part` becomes 31 | W24 |
| 78 | `claim_day_after` | claims | `posted_day` rises by 1 | W24 |
| 79 | `claim_above_posting` | claims with `reason` 1 or 3 | The amount becomes 99,999,999 | W24 |
| 80 | `verdict_repeated_other` | verdicts | A copy with the next verdict, 1 after 3, directly after the next TICK | W4 |
| 81 | `verdict_before_claim` | verdicts | The verdict is moved directly before its claim | W25 |
| 82 | `verdict_lost` | verdicts | The verdict is removed | nothing |

Each kind makes the edit of its row and no other (`NC-GYM-CARD-WORLD-626`), and breaks what the last column says (`NC-GYM-CARD-WORLD-627`). A claim whose record is dead-lettered (75, 76) leaves its verdict without a claim, which breaks W25 as well. What the kinds do to a table is in `NC-GYM-CARD-WORLD-628`: a repeated leg changes a bit of `legs` alone; a claim that names another part or posting day ends in state 8 or is taken in with the wrong day; an amount above the posting is cut down to what is left; a verdict before its claim counts; and a lost verdict makes the dispute lapse where its last day is within the range.

### 17.6 Interface

```rust
pub enum Rules { /* V1 to V8, Unknown */ V11(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams, DisputeParams) }
pub struct DisputeParams { pub disputes_per_account: u32, pub dispute_permille: u32, pub missing_payment_permille: u32, pub verdict_weights: [u32; 5] }
impl Rules { pub fn disputes(&self) -> Option<&DisputeParams>; }
impl WorldParams { pub fn disputes() -> Self; }
pub const MUTATION_KINDS: [&str; 82];
```

### 17.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What is claimed** | A share of the posted parts | A share of the accounts | Most accounts then have several claims, and disputes meet each other. |
| **A missing payment** | One that is left out of the stream | A claim of a payment that never was | The account then misses a statement that it meant to pay, which is what the rule is for. |
| **`disputes_most_per_account`** | A line of the manifest | A count by the program that runs the stream | A program would have to read the whole stream before its first record. |
| **The same money claimed twice** | Not generated | A second claim after a denial | The worked examples and the streams of the models have it. |

## 18. Rules Version 23

A version 23 world is a version 11 world in which some purchases are claimed outside their approval, the issuer takes money back from the merchant's bank, and the bank answers (`../rules/chargebacks-design.md`). Where a passage above lists rules versions with 11 among them, or says "version 11 stream", it means version 23 as well, with what this section adds.

### 18.1 Parameters

Version 23 parameters have these nine settings beside those of version 11, and no other parameters have one (`NC-GYM-CARD-WORLD-630`). The first four are the run parameters of `../rules/chargebacks-design.md` §4.1; the rules read none of the others.

| Name | Default | Accepted values | Meaning |
|---|---|---|---|
| `chargebacks_per_account` | `disputes_per_account` + 8 | `0 … 65,535` | Places for chargebacks of an account |
| `chargeback_send_days` | 60 | `1 … 366` | Days to send an order |
| `chargeback_answer_days` | 30 | `1 … 50` | Days to answer it |
| `chargeback_tip_percent` | 30 | `0 … 100` | The excess over an approval that is let pass |
| `irregular_permille` | 4 | `0 … 1000` | Requests per 1,000 whose merchant claims outside the approval, or claims a declined purchase |
| `tip_permille` | 1 | `0 … 1000` | Of the other approved purchases per 1,000, those cleared with a tip |
| `chargeback_permille` | 800 | `0 … 1000` | Causes per 1,000 for which the issuer's desk sends an order |
| `answer_permille` | 400 | `0 … 1000` | Applied orders per 1,000 that the merchant's bank answers |
| `answer_part_permille` | 250 | `0 … 1000` | Answers per 1,000 that take only a part |

The numbers are the card year's own invention and describe no issuer and no merchant. `set_rules_version` adds the defaults when it makes version 23 of parameters without them, changes nothing at version 23 and removes them when it makes a lower version (`NC-GYM-CARD-WORLD-631`). Values outside the table are refused (`NC-GYM-CARD-WORLD-632`).

**The set `chargebacks`** is `disputes` (§17.1) with `rules_version = 23`, `disputes_per_account = 60`, `dispute_permille = 100`, the one row (1, 150,000, 400,000) of `limit_bands`, `chargebacks_per_account = 64`, `irregular_permille = 150`, `tip_permille = 40`, `answer_permille = 500` and `answer_part_permille = 300` (`NC-GYM-CARD-WORLD-629`). It is small enough to be compared at every barrier.

What the oracle shows for this stream is the *chargebacks floor*. It stays when the values of the set change (`NC-GYM-CARD-WORLD-633`):

| Situation | What there is |
|---|---|
| Endings | an exchange in each of the states 1, 2, 3 and 4, and an order that came too late |
| Grounds | an order for a dispute, and one for want of approval |
| Purchases | one posted after a decline, one for more than its approval and the tip, one posted late that the account could honour and one that it could not, and one with a part after a complete final part |
| Credits | an exchange that credits the cardholder, with a new part, and after the due test of its cycle |
| Both sides of the last day | an answer on it, and one after it |
| Due tests | an exchange of which one test left something out, and one of which two did |
| Beside a dispute | an exchange for want of approval of a purchase that is disputed as well, and a dispute that ends with more than its verdict |
| Twice | two exchanges of one purchase |

Orders without a right or for too much, answers that do not fit and refused claims are not in it, since a well-formed stream has none. The worked examples have them.

### 18.2 Claims outside the approval, orders and answers

| Concern | No. | Key | Draws |
|---|---|---|---|
| `IRREGULAR` | 22 | account, attempt | `below(1000)` for `irregular_permille`; `below(3)` for the way; of a declined request that is claimed `below(5)`; otherwise, of an approved one that is not irregular, `below(1000)` for `tip_permille`; then the draws of the table below |
| `ORDER` | 23 | account, 1, number of the dispute; or account, 2, request number, number of parts posted | `below(1000)`; when an order is sent `below(71)` for the days and `below(86,400,000)` for the milliseconds after |
| `ANSWER` | 24 | account, number of the order | `below(1000)`; when it is answered `below(1000)` for a part, `below(36)`, `below(1000)` for the edge; `below(2)` at the edge and `below(86,400,000)` otherwise; `below(x − 1)` for a part |

- **An irregular purchase** of `x` cents is cleared, in place of what §4.4 and §15.2 would write, in one of these ways (`NC-GYM-CARD-WORLD-634`). `T` is the time of its clearing.

  | Way | What the merchant sends | Draws |
  |---|---|---|
  | 0, and every way when `x` is 1 | one clearing for 31% to 60% more, rounded up to a cent | `below(30)` |
  | 1 | one clearing `HOLD_DAYS` + 2 to `HOLD_DAYS` + 11 days after the request | `below(10)` |
  | 2 | a final part of `y = 1 + below(x − 1)`, and 1 to 5 days later part 1 with the rest | `below(x − 1)`, `below(5)` |
  | tip | one clearing for 1% to 30% more, rounded down | `below(30)` |
  | declined | one clearing for `x`, 1 to 5 days after the request | `below(5)` |

- **Flags.** Every purchase whose final part has come without a gap has `FINAL_COMPLETE` set. The other bits are set only on irregular purchases and on those with a tip (`NC-GYM-CARD-WORLD-654`).
- **Orders.** After each settlement step the generator looks at its reference model. A credited purchase dispute and a purchase with a contestable amount are causes, a purchase again when another part is posted. For a cause that is taken up an order follows 0 to 70 days later, so that some come too late. It asks for the most that is applied at that moment, waits a day while an earlier order for the purchase waits, and is left out when there is nothing to ask for (`NC-GYM-CARD-WORLD-635`). Orders of an account take its places in the order of their times.
- **Answers.** An order that a step has applied is answered 0 to 35 days later, or with `edge_permille` in the last millisecond of its last day or in the first after it, in full or for `1 + below(x − 1)` cents (`NC-GYM-CARD-WORLD-636`).
- **Claims** of a cardholder are left out, not lowered, when less is left of the purchase than they would name (`NC-GYM-CARD-WORLD-637`).
- **Too few places** for the busiest account are found when its orders have been made, and `generate` refuses with a message that names `chargebacks_per_account` (`NC-GYM-CARD-WORLD-638`).

With `irregular_permille`, `tip_permille` and `chargeback_permille` at 0 the ingress has the bytes of the version 11 world (`NC-GYM-CARD-WORLD-639`). The digests of the set `chargebacks`, and of the set mutated with every kind once, are pinned like those of the other sets (`NC-GYM-CARD-WORLD-640`).

### 18.3 Manifest

A version 23 manifest has `rules_version = 23`, the lines of version 11, and nine parameter lines more, directly after `verdict_weights` (`NC-GYM-CARD-WORLD-641`). With the defaults they are:

```
chargebacks_per_account = 16
chargeback_send_days = 60
chargeback_answer_days = 30
chargeback_tip_percent = 30
irregular_permille = 4
tip_permille = 1
chargeback_permille = 800
answer_permille = 400
answer_part_permille = 250
```

Its counts have three lines more: `records_chargeback` and `records_second_presentment` directly after `records_dispute_verdict`, and `chargebacks_most_per_account`, the number of orders of the account that has most of them, directly after `disputes_most_per_account` (`NC-GYM-CARD-WORLD-642`, `NC-GYM-CARD-WORLD-655`). `slot_count` is that of `CHARGEBACK-011` (`NC-GYM-CARD-WORLD-643`, `NC-GYM-CARD-WORLD-656`).

The reader refuses these lines at another version, their absence at version 23, and values outside §18.1 (`NC-GYM-CARD-WORLD-644`). It refuses a manifest whose `chargebacks_most_per_account` is above its `chargebacks_per_account` (`NC-GYM-CARD-WORLD-645`). An edited stream keeps the count of its base, as at version 11.

### 18.4 Well-formed streams

The properties of a version 11 stream hold for one of version 23, but for W19 and W21 on irregular purchases: a clearing may stand after the term of its request, a part after the final one, a sum of parts above what is approved, and a declined request may have a clearing (`NC-GYM-CARD-WORLD-647`). In the order of W15 an order follows the verdicts of its timestamp, and an answer the orders. W3 and W4 cover the records of the two new kinds (`NC-GYM-CARD-WORLD-646`), and there are two properties more (`NC-GYM-CARD-WORLD-648`, `NC-GYM-CARD-WORLD-649`):

| # | Property |
|---|---|
| W26 | An order stands after the step that gave its cause and after the one that judged every earlier order for the purchase, and asks for at most what `CHARGEBACK-058` or `CHARGEBACK-059` allows at that moment. It can come too late |
| W27 | An answer stands after the step that applied its order, names the purchase of the order and at most its amount. It can come after the last day |

### 18.5 Mutation kinds

Version 23 has the 82 kinds of version 11 and twelve more (`NC-GYM-CARD-WORLD-650`), which have no target in a stream of a lower version. The columns are those of §8.3:

| No. | Kind | Targets | Edit | Breaks |
|---|---|---|---|---|
| 83 | `order_repeated` | orders | A copy directly after the next TICK | W4 |
| 84 | `order_repeated_other_amount` | orders | A copy with one cent more, 1 for 99,999,999, directly after the next TICK | W4 |
| 85 | `order_beyond_places` | orders | `domain_id` becomes that of the same place of the next account, or `slot_count` for the last account | W3 |
| 86 | `order_reason_unknown` | orders | `reason` becomes 3 | W3 |
| 87 | `order_one_cent_more` | orders | The amount rises by 1, or becomes 1 for 99,999,999 | W26 |
| 88 | `order_other_purchase` | orders | `approval_slot` becomes that of the next request number of the account, 0 after the last | W26 |
| 89 | `answer_repeated_other_amount` | answers | A copy with one cent more, 1 for 99,999,999, directly after the next TICK | W4 |
| 90 | `answer_other_purchase` | answers | `approval_slot` changes as in 88 | W27 |
| 91 | `answer_before_order` | answers | The answer is moved directly before its order | W27 |
| 92 | `answer_lost` | answers | The answer is removed | nothing |
| 93 | `answer_above_order` | answers | The amount becomes 99,999,999 | W27 |
| 94 | `answer_of_one_cent` | answers | The amount becomes 1 | nothing |

Each kind makes the edit of its row and no other (`NC-GYM-CARD-WORLD-651`), and breaks what the last column says (`NC-GYM-CARD-WORLD-652`). A kind that leaves an answer without its order breaks W27 as well: 85, 86 and 88 do where the order is answered, and 87 with them. A kind that changes how an exchange ends (90 to 94) can break W24 or W26 of what comes later for the same purchase. What the kinds do to a table is in `NC-GYM-CARD-WORLD-653`.

### 18.6 Interface

```rust
pub enum Rules { /* V1 to V11, Unknown */ V23(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams, DisputeParams, ChargebackParams) }
pub struct ChargebackParams { pub chargebacks_per_account: u32, pub chargeback_send_days: u32, pub chargeback_answer_days: u32, pub chargeback_tip_percent: u32,
    pub irregular_permille: u32, pub tip_permille: u32, pub chargeback_permille: u32, pub answer_permille: u32, pub answer_part_permille: u32 }
impl Rules { pub fn chargebacks(&self) -> Option<&ChargebackParams>; }
impl WorldParams { pub fn chargebacks() -> Self; }
pub const MUTATION_KINDS: [&str; 94];
```

### 18.7 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **How much an order asks for** | The most that is applied at that moment, read from the reference model | An amount drawn at random | Most random amounts would be refused, and the exchange would never begin. Refusals are in the worked examples and in the mutations. |
| **Irregular purchases** | A share of all requests, declined ones among them | A mutation kind | Want of approval would then have no ordinary stream at all. |
| **When orders and answers come** | Some after their last day | All in time | A deadline that nobody misses is not tested. |
| **`chargebacks_most_per_account`** | A line of the manifest | A count by the program that runs the stream | As for disputes (§17.7). |

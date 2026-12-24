# world — EARS Specs (`NC-GYM-CARD-WORLD`)

Design: `world-design.md`. Markers: `[x]` implemented, `[ ]` active gap, `[D]` deferred.

`world::generate`, `world::generate_with`, `world::check`, `world::mutate` and `world::manifest_for_edited` are functions of the module `world` of package `nc-gym-card`, with the signatures of `world-design.md` §11. What a line says of `world::generate` holds for `world::generate_with` too, which does its work with a reference model handed in by the caller. `auth(a)`, `approval(a, n)`, `MAX_AMOUNT`, `OPEN_NS`, `END_NS` and the record and field names are those of `../rules/rules-design.md`. `below` and `weighted` are the samplers of `NC-GYM-CARD-WORLD-014` and `NC-GYM-CARD-WORLD-015`.

A *control record* has `status_flag` `0xFC` (TICK), `0xFE` (END_OF_STREAM) or `0xFF` (CHECKPOINT); every other record is a *data record*. A *position* is the index of a record in its file, counted from 0. A *message*, on any stream, is a maximal run of consecutive data records with one `sequence_id`. A line that lists several clauses needs a test for each.

## Parameters and refusals

- [ ] **NC-GYM-CARD-WORLD-001** — The card year's named parameter set `slice` shall have the default values of `world-design.md` §2.1 and §2.2, among them seed `0x4341524459454152`, 1,000 accounts, dates 2028-01-01 to 2028-01-31, `settlement_period_s = 3600`, `approvals_per_account = 256` and `issuers = 4`.
- [ ] **NC-GYM-CARD-WORLD-002** — The card year's named parameter set `year` shall equal the set `slice` except for `end_date = 2028-12-31` and `approvals_per_account = 2048`.
- [ ] **NC-GYM-CARD-WORLD-003** — `world::generate` shall write the same `ingress.bin` bytes for equal `WorldParams` in different processes, directories, environments and time zones.
- [ ] **NC-GYM-CARD-WORLD-004** — If any parameter of `WorldParams` lies outside the accepted values given for it in `world-design.md` §2.1 or §2.2 (`settlement_period_s`, for one, must divide 86,400), then `world::generate` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-005** — If `world::generate` refuses a parameter as outside its accepted values, then its error message shall contain the name of the parameter in whose row of `world-design.md` §2.1 or §2.2 the broken bound stands.
- [ ] **NC-GYM-CARD-WORLD-235** — If the parameters of `world::generate` break several rules, then `world::generate` shall refuse them for the first broken rule in this order: each parameter's own range, in the order of the parameter lines; the rules that join two parameters, in the order of their rows in `world-design.md` §2.1 and §2.2; the limit on `slot_count`.
- [ ] **NC-GYM-CARD-WORLD-006** — If `world::generate` refuses its parameters, then it shall leave the target directory as it was, without creating, changing or removing a file.
- [ ] **NC-GYM-CARD-WORLD-007** — If the parameters of `world::generate` give `slot_count = 1 + accounts × (2 + C + approvals_per_account)`, with `C` the number of calendar months the date range touches, above `2^32 − 1`, then `world::generate` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-008** — `world::generate` shall evaluate its `slot_count` limit without integer overflow for every accepted combination of `accounts`, dates and `approvals_per_account`.
- [ ] **NC-GYM-CARD-WORLD-009** — If any account has more purchase attempts inside the date range than `approvals_per_account`, then `world::generate` shall fail with exit code 64, unless a refusal for the target directory comes first.
- [ ] **NC-GYM-CARD-WORLD-010** — If `world::generate` refuses `approvals_per_account` as too small, and the largest number of purchase attempts of any account inside the date range is at most 65,535 and as `approvals_per_account` would keep `slot_count` at most `2^32 − 1`, then its error message shall name that number as the smallest sufficient value.
- [ ] **NC-GYM-CARD-WORLD-011** — If `world::generate` refuses `approvals_per_account` as too small, and the largest number of purchase attempts of any account inside the date range exceeds 65,535 or as `approvals_per_account` would raise `slot_count` above `2^32 − 1`, then its error message shall say that no accepted value suffices.
- [ ] **NC-GYM-CARD-WORLD-012** — The `world` module shall convert a `YYYY-MM-DD` date to days since 1970-01-01 in the proleptic Gregorian calendar, so that 2028-01-01 is day 21,184 and 2028-03-01 is the day after 2028-02-29.
- [ ] **NC-GYM-CARD-WORLD-198** — If `world::generate` refuses its parameters because of `slot_count`, then its error message shall contain `slot_count`, `accounts` and `approvals_per_account`.
- [ ] **NC-GYM-CARD-WORLD-199** — If parameters of `world::generate` lie outside their accepted values or give a `slot_count` above `2^32 − 1`, then `world::generate` shall refuse them with exit code 64 whatever the target directory holds.
- [ ] **NC-GYM-CARD-WORLD-200** — If the target directory of `world::generate` holds an `ingress.manifest` for which `world::generate` fails with 64 or 65, then that refusal shall decide exit code and message also when `approvals_per_account` is too small.
- [ ] **NC-GYM-CARD-WORLD-201** — `WorldParams::set` shall fail with exit code 64 for a name that is not a parameter line of the manifest and for a value that is not in the manifest's text form for that parameter.

## Keyed draws

- [ ] **NC-GYM-CARD-WORLD-013** — For a concern number `c` and key components `x1 … xn`, the `world` module shall seed `nc_datagen::SplitMix64` with `k`, where `k` starts as `splitmix64_once(seed)` and becomes `splitmix64_once(k XOR v)` for each `v` of `c, x1, …, xn` in turn, every `v` zero-extended to `u64`, and `splitmix64_once(x)` is the first `next()` of `SplitMix64::new(x)`, so that `splitmix64_once(0) = 0xE220A8397B1DCDAF`.
- [ ] **NC-GYM-CARD-WORLD-014** — The `world` module's sampler `below(n)` shall return `next() mod n` and consume exactly one `next()`, also when `n = 1`.
- [ ] **NC-GYM-CARD-WORLD-015** — The `world` module's sampler `weighted(table)` shall consume one `next()` and return the smallest row index, from 0, whose cumulative weight exceeds `next() mod (sum of weights)`.
- [ ] **NC-GYM-CARD-WORLD-016** — The `world` module's sampler `chance(p)` shall consume one `next()` and report true exactly when `next() mod 1000 < p`.
- [ ] **NC-GYM-CARD-WORLD-017** — `world::generate` shall draw every world decision from the concern number, key and draw order that the concern table of `world-design.md` §3.1 gives for it.
- [ ] **NC-GYM-CARD-WORLD-018** — Where a draw key of the `world` module contains a day, that component shall be the UTC day number since 1970-01-01, not an offset from `start_date`.
- [ ] **NC-GYM-CARD-WORLD-019** — When `accounts` is raised and every other parameter is kept, `world::generate` shall keep the account, time, merchant and amount of every purchase attempt of the accounts that existed before.
- [ ] **NC-GYM-CARD-WORLD-020** — When `end_date` is moved later and no other parameter but `approvals_per_account` changes, `world::generate` shall keep the account, time, merchant and amount of every purchase attempt timed before the old end of the range.
- [ ] **NC-GYM-CARD-WORLD-021** — When only `settlement_period_s`, `approvals_per_account` or `issuers` changes between two accepted parameter sets, `world::generate` shall keep the account, time, merchant and amount of every purchase attempt.
- [ ] **NC-GYM-CARD-WORLD-022** — The source files of the `world` module shall contain no wall-clock read, no floating-point type or literal, and no hash map or hash set.
- [ ] **NC-GYM-CARD-WORLD-023** — If the reference stream (the set `slice` with `accounts = 24`, `end_date = 2028-01-08`, `settlement_period_s = 14400`, `approvals_per_account = 64`, `burst_permille = 100`, `cycle_day_min = 5`, `cycle_day_max = 7`), generated anew, has another `ingress_sha256` than the one the repository holds for the current `GENERATOR_VERSION`, or the repository holds none for it, then the `world` module's version test shall fail.
- [ ] **NC-GYM-CARD-WORLD-202** — When only `accounts` is raised, only `end_date` is moved later (with or without another `approvals_per_account`), or only `settlement_period_s`, `approvals_per_account` or `issuers` changes, `world::generate` shall keep the request number of every purchase attempt that lies in both worlds.
- [ ] **NC-GYM-CARD-WORLD-203** — `world::generate` shall give an account the same purchase attempts in all worlds that contain the account and agree in `seed`, `start_date`, `end_date`, `merchants` and the parameters of `world-design.md` §2.2, whatever the other accounts are.
- [ ] **NC-GYM-CARD-WORLD-204** — The source files of the `world` module shall start no thread.
- [ ] **NC-GYM-CARD-WORLD-205** — The constant `world::GENERATOR_VERSION` shall be 1, and `world::generate` shall write it as `generator_version`.
- [ ] **NC-GYM-CARD-WORLD-206** — If the reference stream of `NC-GYM-CARD-WORLD-023`, mutated with every kind once under mutation seed 1, has another `ingress_sha256` than the one the repository holds for the current `GENERATOR_VERSION`, or the repository holds none for it, then the `world` module's version test shall fail.

## Accounts and merchants

- [ ] **NC-GYM-CARD-WORLD-024** — For each account `a`, `world::generate` shall set the credit limit to `low + limit_step × below((high − low) / limit_step + 1)` of the row of `limit_bands` drawn by the `LIMIT` stream (concern 1) of `a`.
- [ ] **NC-GYM-CARD-WORLD-025** — For each account `a`, `world::generate` shall set the cycle day to `cycle_day_min + below(cycle_day_max − cycle_day_min + 1)`, drawn from the `CYCLE` stream (concern 2) of `a`.
- [ ] **NC-GYM-CARD-WORLD-026** — For each account `a`, `world::generate` shall take the ordinary purchase rate from the row of `activity_classes` drawn by the `CLASS` stream (concern 3) of `a`.
- [ ] **NC-GYM-CARD-WORLD-027** — For each account `a`, `world::generate` shall write exactly one `ACCOUNT_OPEN` leg, addressed to AUTH slot `auth(a)`, with the account's credit limit in `primary_value` and its cycle day in payload field `cycle_day`.
- [ ] **NC-GYM-CARD-WORLD-028** — `world::generate` shall stamp every `ACCOUNT_OPEN` leg with 00:00 UTC of `start_date` minus `settlement_period_s` seconds.
- [ ] **NC-GYM-CARD-WORLD-029** — `world::generate` shall write all `ACCOUNT_OPEN` legs before the first TICK, in ascending account order.
- [ ] **NC-GYM-CARD-WORLD-030** — For each merchant `m`, `world::generate` shall take the merchant category code and the amount range from the row of `categories` drawn by the `MERCHANT` stream (concern 4) of `m`.
- [ ] **NC-GYM-CARD-WORLD-031** — For each merchant `m`, `world::generate` shall set the clearing submission time to `submission_step_s × below(86400 / submission_step_s)` seconds after 00:00 UTC, from the second draw of the `MERCHANT` stream (concern 4) of `m`.

## Purchase attempts

- [ ] **NC-GYM-CARD-WORLD-032** — For each account, UTC day of the range and candidate `j` in `0 … candidates_per_day − 1`, `world::generate` shall make an ordinary purchase attempt exactly when the first draw of that key's `PURCHASE` stream (concern 5), `below(1000 × candidates_per_day)`, is less than the account's class rate.
- [ ] **NC-GYM-CARD-WORLD-033** — `world::generate` shall time an ordinary purchase attempt at 00:00 UTC of its key day (the day it is generated for) plus the hour drawn from `hour_weights` plus `below(3,600,000)` milliseconds.
- [ ] **NC-GYM-CARD-WORLD-034** — `world::generate` shall take the merchant of an ordinary purchase attempt from the first draw of the attempt's `BASKET` stream (concern 6), `below(merchants)`.
- [ ] **NC-GYM-CARD-WORLD-035** — For each account and UTC day of the range, `world::generate` shall start a burst of purchase attempts exactly when the first draw of that key's `BURST` stream (concern 7) satisfies `below(1000) < burst_permille`.
- [ ] **NC-GYM-CARD-WORLD-036** — When a burst of purchase attempts starts, `world::generate` shall give it `burst_size_min + below(burst_size_max − burst_size_min + 1)` attempts.
- [ ] **NC-GYM-CARD-WORLD-037** — `world::generate` shall time the first purchase attempt of a burst at 00:00 UTC of the day the burst is keyed by, plus the hour drawn from `hour_weights`, plus `below(3,600,000)` milliseconds.
- [ ] **NC-GYM-CARD-WORLD-038** — `world::generate` shall time each later purchase attempt of a burst `1 + below(burst_gap_max_s)` seconds after the attempt of that burst before it, also when that passes midnight.
- [ ] **NC-GYM-CARD-WORLD-039** — `world::generate` shall give all purchase attempts of one burst the one merchant drawn from the burst's `BURST` stream (concern 7).
- [ ] **NC-GYM-CARD-WORLD-040** — `world::generate` shall key the purchase attempts of a burst as candidates `candidates_per_day, candidates_per_day + 1, …` of the day the burst starts, also those timed after midnight.
- [ ] **NC-GYM-CARD-WORLD-041** — `world::generate` shall set a purchase attempt's amount to `low + min(x, y)`, where `x` and `y` are the second and third draws of the attempt's `BASKET` stream (concern 6), each `below(high − low + 1)`, and `low` and `high` bound the amounts of the merchant's category; for an attempt of a burst the first draw, `below(merchants)`, is made and discarded.
- [ ] **NC-GYM-CARD-WORLD-042** — If a purchase attempt is timed at or after 00:00 UTC of the day after `end_date`, then `world::generate` shall write no record for it.

## Authorization requests

- [ ] **NC-GYM-CARD-WORLD-043** — `world::generate` shall write one authorization request (its `AUTH_DECIDE` leg and its `AUTH_RECORD` leg) for every purchase attempt inside the date range, also for the seventeenth and later attempts of one account between two TICKs.
- [ ] **NC-GYM-CARD-WORLD-044** — `world::generate` shall number each account's authorization requests `n = 0, 1, 2, …` in stream order over the whole run.
- [ ] **NC-GYM-CARD-WORLD-045** — `world::generate` shall write the two legs of an authorization request next to each other, `AUTH_DECIDE` first.
- [ ] **NC-GYM-CARD-WORLD-046** — `world::generate` shall address the `AUTH_DECIDE` leg of account `a`'s request `n` to slot `auth(a)`.
- [ ] **NC-GYM-CARD-WORLD-047** — `world::generate` shall address the `AUTH_RECORD` leg of account `a`'s request `n` to slot `approval(a, n)`.
- [ ] **NC-GYM-CARD-WORLD-048** — `world::generate` shall set `primary_value` of both legs of an authorization request to the purchase attempt's amount.
- [ ] **NC-GYM-CARD-WORLD-049** — `world::generate` shall set `timestamp_ns` of both legs of an authorization request to the purchase attempt's time in milliseconds times 1,000,000.
- [ ] **NC-GYM-CARD-WORLD-050** — `world::generate` shall set in both legs of account `a`'s request `n` the payload fields `account_slot = auth(a)`, `approval_slot = approval(a, n)`, `merchant` = the merchant number, `mcc` = the merchant's category code and `issuer = 1 + (a mod issuers)`.

## Reference model and clearings

- [ ] **NC-GYM-CARD-WORLD-051** — `world::generate_with` shall push every record it writes to `ingress.bin`, control records included, to its reference model in stream order and with the bytes it writes.
- [ ] **NC-GYM-CARD-WORLD-052** — `world::generate` shall call `world::generate_with` with a new `nc-gym-card-oracle` model built from the run parameters with `RUN_TAG = 1`.
- [ ] **NC-GYM-CARD-WORLD-053** — If the reference model handed to `world::generate_with` dead-letters a record, then `world::generate_with` shall fail with exit code 70.
- [ ] **NC-GYM-CARD-WORLD-054** — If the reference model handed to `world::generate_with` dead-letters a record, then the error message shall name the 0-based position of the first such record.
- [ ] **NC-GYM-CARD-WORLD-055** — If the reference model handed to `world::generate_with` dead-letters a record, then `world::generate_with` shall leave neither an `ingress.manifest` nor an `ingress.bin.tmp` in the target directory, and an `ingress.bin` that stood there before unchanged.
- [ ] **NC-GYM-CARD-WORLD-237** — If the reference model handed to `world::generate_with` dead-letters a record, then `world::generate_with` shall remove every directory that the call itself created.
- [ ] **NC-GYM-CARD-WORLD-056** — When the reference model puts the `AUTH_DECIDE` leg of an authorization request in egress and the clearing time drawn for the request lies before 00:00 UTC of the day after `end_date`, `world::generate` shall write exactly one `CLEARING` leg for that request.
- [ ] **NC-GYM-CARD-WORLD-057** — When the reference model does not put the `AUTH_DECIDE` leg of an authorization request in egress, `world::generate` shall write no `CLEARING` leg for that request.
- [ ] **NC-GYM-CARD-WORLD-058** — `world::generate` shall address a `CLEARING` leg to the approval slot of the authorization request it clears.
- [ ] **NC-GYM-CARD-WORLD-059** — `world::generate` shall give a `CLEARING` leg the `primary_value` and the 64 payload bytes of the authorization request it clears.
- [ ] **NC-GYM-CARD-WORLD-060** — When the first draw of an authorization request's `CLEARING` stream (concern 8, keyed by account, key day and candidate of the request's purchase attempt) satisfies `below(1000) < prompt_permille`, `world::generate` shall time the request's clearing `1 + below(prompt_max_s)` seconds after the request.
- [ ] **NC-GYM-CARD-WORLD-061** — When the first draw of an authorization request's `CLEARING` stream (concern 8, keyed by account, key day and candidate of the request's purchase attempt) does not satisfy `below(1000) < prompt_permille`, `world::generate` shall time the request's clearing at 00:00 UTC of the day that contains the request's own timestamp, plus `1 + weighted(clearing_lag_weights)` days, plus the merchant's submission time.
- [ ] **NC-GYM-CARD-WORLD-062** — If the clearing time drawn for an authorization request lies at or after 00:00 UTC of the day after `end_date`, then `world::generate` shall write no `CLEARING` leg for that request.
- [ ] **NC-GYM-CARD-WORLD-063** — `world::generate` shall set the manifest's `clearings_beyond_range` to the number of requests whose `AUTH_DECIDE` leg the reference model put in egress and whose clearing time lies at or after 00:00 UTC of the day after `end_date`.
- [ ] **NC-GYM-CARD-WORLD-207** — If the `nc-gym-card-oracle` model refuses parameters that `WorldParams::validate` accepts, then `world::generate` shall fail with exit code 70, whatever the target directory holds, and change no file.

## Stream order and control records

- [ ] **NC-GYM-CARD-WORLD-064** — `world::generate` shall order the records of `ingress.bin` by ascending timestamp.
- [ ] **NC-GYM-CARD-WORLD-065** — Where records written by `world::generate` have equal timestamps, `world::generate` shall order them TICK, CHECKPOINT, `ACCOUNT_OPEN`, authorization requests, clearings, END_OF_STREAM.
- [ ] **NC-GYM-CARD-WORLD-066** — Where authorization requests written by `world::generate` have equal timestamps, `world::generate` shall order them by account, then key day (the day the purchase attempt was generated for), then candidate number.
- [ ] **NC-GYM-CARD-WORLD-067** — Where `CLEARING` legs written by `world::generate` have equal timestamps, `world::generate` shall order them by approval slot id.
- [ ] **NC-GYM-CARD-WORLD-068** — `world::generate` shall number the messages of a stream (openings, authorization requests, clearings) `1, 2, 3, …` in stream order and carry a message's number in `sequence_id` of each of its legs.
- [ ] **NC-GYM-CARD-WORLD-069** — `world::generate` shall write exactly one TICK for each `k = 0 … days × 86400 / settlement_period_s`, stamped 00:00 UTC of `start_date` plus `k × settlement_period_s` seconds.
- [ ] **NC-GYM-CARD-WORLD-070** — `world::generate` shall set `sequence_id = k + 1` on the TICK stamped 00:00 UTC of `start_date` plus `k × settlement_period_s` seconds.
- [ ] **NC-GYM-CARD-WORLD-071** — `world::generate` shall write a CHECKPOINT with the TICK's timestamp directly after every TICK stamped 00:00 UTC, and no other CHECKPOINT.
- [ ] **NC-GYM-CARD-WORLD-072** — `world::generate` shall set the `sequence_id` of the CHECKPOINTs of a stream to `1, 2, 3, …` in stream order.
- [ ] **NC-GYM-CARD-WORLD-073** — `world::generate` shall end a stream with one END_OF_STREAM record that has `sequence_id = 0` and is stamped 00:00 UTC of the day after `end_date`.
- [ ] **NC-GYM-CARD-WORLD-074** — `world::generate` shall set `CRC_PRESENT` and a valid `record_crc32` on every record it writes, control records included.
- [ ] **NC-GYM-CARD-WORLD-075** — `world::generate` shall write zero into every record field and payload byte that `rules-design.md` §3.1 and §3.2 list as zero for the record's kind.

## Files and durability

- [ ] **NC-GYM-CARD-WORLD-076** — `world::generate` shall write the stream as `ingress.bin`, consecutive 128-byte records without header or trailer, in the target directory.
- [ ] **NC-GYM-CARD-WORLD-077** — `world::generate` shall write the manifest as `ingress.manifest` in the target directory.
- [ ] **NC-GYM-CARD-WORLD-078** — If the target directory of `world::generate` or `world::mutate` does not exist and no check refuses the call, then that function shall create the directory.
- [ ] **NC-GYM-CARD-WORLD-079** — When `world::generate` or `world::mutate` writes `ingress.bin`, it shall write `ingress.bin.tmp`, sync the file, rename it to `ingress.bin`, and sync the directory, in this order.
- [ ] **NC-GYM-CARD-WORLD-080** — When `world::generate` or `world::mutate` writes a stream, it shall create `ingress.manifest` only after `ingress.bin` has been renamed into place and the directory synced.
- [ ] **NC-GYM-CARD-WORLD-081** — When `world::generate`, `world::mutate` or `world::manifest_for_edited` writes `ingress.manifest`, it shall write `ingress.manifest.tmp`, sync the file, rename it to `ingress.manifest`, and sync the directory, in this order.
- [ ] **NC-GYM-CARD-WORLD-082** — If a file operation that writes, syncs, renames or creates fails while `world::generate`, `world::mutate` or `world::manifest_for_edited` writes its output, then that function shall fail with exit code 74.
- [ ] **NC-GYM-CARD-WORLD-083** — If the target directory of `world::generate` or `world::mutate` holds no `ingress.manifest` and no check refuses the call, then that function shall write both files, replacing an `ingress.bin`, `ingress.bin.tmp` or `ingress.manifest.tmp` left there.
- [ ] **NC-GYM-CARD-WORLD-084** — If the target directory of `world::generate` or `world::mutate` holds an `ingress.manifest` that the manifest reader refuses, then that function shall fail with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-085** — If the target directory of `world::generate` holds a manifest of another `kind` than `well-formed`, or with another parameter value, generator version or rules version than requested, then `world::generate` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-086** — If `world::generate` or `world::mutate` refuses a target directory because its manifest is not the requested one, then its error message shall contain the directory's path exactly as it was passed in.
- [ ] **NC-GYM-CARD-WORLD-087** — If the target directory of `world::generate` holds the requested manifest and `ingress.bin` is missing or differs from that manifest in length or SHA-256, then `world::generate` shall fail with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-088** — While the target directory holds a `well-formed` manifest with the requested parameters and the current generator and rules versions, and `ingress.bin` has that manifest's length and SHA-256, `world::generate` shall succeed.
- [ ] **NC-GYM-CARD-WORLD-089** — While the target directory of `world::generate` holds an `ingress.manifest`, `world::generate` shall change no file in that directory.
- [ ] **NC-GYM-CARD-WORLD-208** — If `world::generate` or `world::mutate` fails while it writes, then it shall leave neither `ingress.bin.tmp`, `ingress.manifest.tmp` nor `ingress.manifest` in the target directory.
- [ ] **NC-GYM-CARD-WORLD-209** — If `world::generate` or `world::mutate` refuses a call for a target directory that does not exist, then the directory shall still not exist.
- [ ] **NC-GYM-CARD-WORLD-210** — If a manifest or stream file that `world::generate`, `world::mutate`, `world::check`, `world::manifest_for_edited` or `Manifest::read` has to read exists and cannot be read, then that function shall fail with exit code 74.
- [ ] **NC-GYM-CARD-WORLD-211** — If the stream file given to `world::check`, the `ingress.bin` to be described by `world::manifest_for_edited`, the file given to `Manifest::read`, or the base `ingress.manifest` or base `ingress.bin` of `world::mutate` does not exist, then that function shall fail with exit code 66.
- [ ] **NC-GYM-CARD-WORLD-212** — While the target directory of `world::generate` holds a manifest with the requested kind, parameters and versions and an `ingress.bin` of that manifest's length and SHA-256, `world::generate` shall succeed without comparing the manifest's counts and slot plan.
- [ ] **NC-GYM-CARD-WORLD-320** — When `world::mutate` reads its base `ingress.bin` or `world::manifest_for_edited` the edited `ingress.bin`, that function shall read the file through one open and take the length, the SHA-256, the records it edits and the records it counts from the bytes of that one reading.

## Manifest

- [ ] **NC-GYM-CARD-WORLD-090** — The card year's manifest writer shall write every line as name, space, `=`, space, value and one LF, the last line included, with no other line and no other whitespace around the value.
- [ ] **NC-GYM-CARD-WORLD-091** — The card year's manifest writer shall write the lines of a `well-formed` manifest with the names and in the order of the example in `world-design.md` §6.1.
- [ ] **NC-GYM-CARD-WORLD-092** — The card year's manifest writer shall write integers in decimal without sign, leading zeros or separators.
- [ ] **NC-GYM-CARD-WORLD-093** — The card year's manifest writer shall write `seed` and `mutation_seed` as exactly 16 lowercase hexadecimal digits without a prefix.
- [ ] **NC-GYM-CARD-WORLD-094** — The card year's manifest writer shall write every SHA-256 as 64 lowercase hexadecimal digits.
- [ ] **NC-GYM-CARD-WORLD-095** — The card year's manifest writer shall write dates as `YYYY-MM-DD`.
- [ ] **NC-GYM-CARD-WORLD-096** — The card year's manifest writer shall write a table parameter as its rows joined by `,` with the columns of a row joined by `:`, in the column order weight, low, high for `limit_bands`, weight, rate for `activity_classes`, and code, weight, low, high for `categories`.
- [ ] **NC-GYM-CARD-WORLD-097** — If writing again the values parsed from a manifest does not give the bytes that were read, then the card year's manifest reader shall refuse the manifest with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-098** — `world::generate` shall write byte-identical manifests for equal parameters, whatever the directory, host and time.
- [ ] **NC-GYM-CARD-WORLD-099** — The card year's manifest shall carry `statements_per_account` as the number of calendar months the date range touches.
- [ ] **NC-GYM-CARD-WORLD-100** — The card year's manifest shall carry `slot_count` as `1 + accounts × (2 + statements_per_account + approvals_per_account)`.
- [ ] **NC-GYM-CARD-WORLD-101** — The manifest written by `world::generate` shall carry in `records_total` the number of records in `ingress.bin` and in the other `records_…` lines the number of records of each kind, with `records_other = 0`.
- [ ] **NC-GYM-CARD-WORLD-102** — The manifest written by `world::generate` shall carry in `requests` the number of authorization requests and in `clearings` the number of `CLEARING` legs in `ingress.bin`.
- [ ] **NC-GYM-CARD-WORLD-103** — The manifest written by `world::generate` shall carry in `requests_expected_approved` the number of requests whose `AUTH_DECIDE` leg the reference model put in egress, and in `requests_expected_declined` the number of all other requests.
- [ ] **NC-GYM-CARD-WORLD-104** — The card year's manifest shall carry the length in bytes and the SHA-256 of the `ingress.bin` it was written for in `ingress_bytes` and `ingress_sha256`.
- [ ] **NC-GYM-CARD-WORLD-105** — The `world` module shall define the stream identity as the SHA-256 of the bytes of `ingress.manifest`.
- [ ] **NC-GYM-CARD-WORLD-213** — `world::generate` for the parameter set `slice` shall write the manifest of `world-design.md` §6.1 byte for byte.
- [ ] **NC-GYM-CARD-WORLD-214** — The card year's manifest writer shall write `format = 1` as the first line, and the manifest reader shall refuse any other `format` with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-215** — If a manifest has a `kind` other than `well-formed`, `mutated` and `edited`, or a `base_kind` other than `well-formed` and `mutated`, then the manifest reader shall refuse it with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-216** — If a manifest has a parameter outside the accepted values of `world-design.md` §2.1 or §2.2, or parameters that give a `slot_count` above `2^32 − 1`, then the manifest reader shall refuse it with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-217** — If the `mutation` lines of a manifest name an unknown kind, have a count of 0, or are not in table order with each kind once, or its `applied` lines are not one per application in that order, then the manifest reader shall refuse it with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-218** — If the `edit` label of a manifest is not 1 to 64 characters from `a … z`, `0 … 9` and `-`, then the manifest reader shall refuse it with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-219** — `WorldParams::lines` shall return the lines from `seed` to `prompt_max_s` as the manifest of these parameters holds them, each with its LF.
- [ ] **NC-GYM-CARD-WORLD-220** — `MutationRequest::lines` shall return the `mutation_seed` line and the `mutation` lines in table order as the manifest of the mutated stream holds them, each with its LF.
- [ ] **NC-GYM-CARD-WORLD-221** — `Manifest::identity` of a parsed manifest shall equal the SHA-256 of the bytes it was parsed from.
- [ ] **NC-GYM-CARD-WORLD-222** — `requests_expected_approved` of a `well-formed` manifest shall equal the number of egress records that the `nc-gym-card-oracle` model gives for that manifest's stream.

## The stream checker

- [ ] **NC-GYM-CARD-WORLD-106** — `world::check` shall report no broken property for any stream and manifest that `world::generate` wrote.
- [ ] **NC-GYM-CARD-WORLD-107** — The source file of `world::check` shall name neither the crate `nc_gym_card_oracle` nor the source file of the generator.
- [ ] **NC-GYM-CARD-WORLD-108** — `world::check` shall return a list of properties without a panic for any stream bytes, an empty file and an incomplete last record included, and any manifest the manifest reader accepts, whatever its `kind`.
- [ ] **NC-GYM-CARD-WORLD-109** — `world::check` shall report every property W1 to W16 of `world-design.md` §7 that the stream breaks, not only the first.
- [ ] **NC-GYM-CARD-WORLD-110** — `world::check` shall report with a broken property other than W1 and W16 the smallest `i` for which the records at positions `0 … i` cannot be the beginning of any file that has the property, and the number of complete records when the file breaks it only by ending too early.
- [ ] **NC-GYM-CARD-WORLD-111** — If the length or SHA-256 of a stream, or its number of records in all or of any kind, differs from its manifest, or the length is not a multiple of 128, then `world::check` shall report property W1.
- [ ] **NC-GYM-CARD-WORLD-112** — If a record of a stream lacks `CRC_PRESENT` or has a CRC that does not match its bytes, then `world::check` shall report property W2.
- [ ] **NC-GYM-CARD-WORLD-113** — If a data record of a stream has a status other than `0x01`, a layout other than `0xA0`, a `category_code` outside 1 to 4, a non-zero `secondary_value`, or a non-zero payload byte that `rules-design.md` §3.2 lists as zero, then `world::check` shall report property W3.
- [ ] **NC-GYM-CARD-WORLD-114** — If a control record of a stream has a non-zero byte in a field that `rules-design.md` §3.1 lists as zero for control records, or any record has a non-zero DLQ field, reserved flag or scratch byte, then `world::check` shall report property W3.
- [ ] **NC-GYM-CARD-WORLD-115** — If a record of a stream has a smaller timestamp than the record before it, then `world::check` shall report property W4.
- [ ] **NC-GYM-CARD-WORLD-116** — If the TICKs of a stream, taken in file order, are not exactly one per `k = 0 … days × 86400 / settlement_period_s`, the `k`-th stamped 00:00 UTC of `start_date` plus `k × settlement_period_s` seconds with `sequence_id = k + 1`, then `world::check` shall report property W5.
- [ ] **NC-GYM-CARD-WORLD-117** — If a data record of a stream stands before the `k`-th TICK of the file, counted from 0, and is stamped at or after `start_date` 00:00 UTC plus `k × settlement_period_s` seconds, or stands after that TICK and is stamped before that instant, then `world::check` shall report property W5.
- [ ] **NC-GYM-CARD-WORLD-118** — If a TICK of a stream stamped 00:00 UTC is not directly followed by a CHECKPOINT with its timestamp, a CHECKPOINT stands anywhere else, or the CHECKPOINTs' `sequence_id`s are not `1, 2, 3, …` without a gap, then `world::check` shall report property W6, which does not compare the number of CHECKPOINTs with the manifest's days.
- [ ] **NC-GYM-CARD-WORLD-119** — If the last three records of a stream are not TICK, CHECKPOINT and END_OF_STREAM, the END_OF_STREAM is not stamped 00:00 UTC of the day after `end_date` with `sequence_id = 0`, or a second END_OF_STREAM exists, then `world::check` shall report property W7.
- [ ] **NC-GYM-CARD-WORLD-120** — If the records before the first TICK of a stream, which are all its records when it has no TICK, are not exactly one `ACCOUNT_OPEN` per account, in account order, stamped one settlement period before 00:00 UTC of `start_date`, or an `ACCOUNT_OPEN` follows the first TICK, then `world::check` shall report property W8.
- [ ] **NC-GYM-CARD-WORLD-121** — If a message of a stream is not exactly one `ACCOUNT_OPEN`, one `AUTH_DECIDE` followed by one `AUTH_RECORD`, or one `CLEARING`, or its legs differ in timestamp, amount or payload, then `world::check` shall report property W9.
- [ ] **NC-GYM-CARD-WORLD-122** — If the messages of a stream, in file order, do not have the `sequence_id`s `1, 2, 3, …`, or a message whose first leg is an `AUTH_DECIDE` or `AUTH_RECORD` with `account_slot = auth(a)`, with `m` the number of earlier such messages of `a`, has `m >= approvals_per_account` or an `approval_slot` other than `approval(a, m)`, then `world::check` shall report property W10.
- [ ] **NC-GYM-CARD-WORLD-123** — If a leg's `domain_id` is not the slot `rules-design.md` §3.2 names for its kind, its `account_slot` is not `auth(a)` of the account `a` that its `approval_slot` names, or its `issuer` is not `1 + (account mod issuers)`, then `world::check` shall report property W11.
- [ ] **NC-GYM-CARD-WORLD-124** — If a data record's `primary_value` lies outside `1 … 99,999,999` (`MAX_AMOUNT` of the rules leaf), then `world::check` shall report property W12.
- [ ] **NC-GYM-CARD-WORLD-125** — If an `ACCOUNT_OPEN` leg has a credit limit that `limit_bands` and `limit_step` cannot give or a cycle day outside `cycle_day_min … cycle_day_max`, then `world::check` shall report property W13.
- [ ] **NC-GYM-CARD-WORLD-126** — If the `merchant` of an authorization or clearing leg is not below `merchants`, its `mcc` is not in `categories`, or two legs with one `merchant` differ in `mcc`, then `world::check` shall report property W13.
- [ ] **NC-GYM-CARD-WORLD-127** — If the nearest message whose first leg stands before a `CLEARING` leg and is an `AUTH_DECIDE` or `AUTH_RECORD` with that leg's `approval_slot`, the message that holds the `CLEARING` leg included, does not exist, does not have a smaller timestamp, differs from the leg in amount or payload, or is also the one an earlier `CLEARING` leg names, then `world::check` shall report property W14.
- [ ] **NC-GYM-CARD-WORLD-128** — If, in a stream taken without its data records with a `category_code` outside 1 to 4, a record and the record directly before it have equal timestamps and do not stand in the order TICK, CHECKPOINT, `ACCOUNT_OPEN` by `domain_id` as a number, whatever slot that names, authorization request legs by `approval_slot`, `CLEARING` by `approval_slot`, END_OF_STREAM, then `world::check` shall report property W15; records with equal keys in that order do not break it.
- [ ] **NC-GYM-CARD-WORLD-129** — If the manifest's `statements_per_account` or `slot_count` differs from what its parameters give, `requests` differs from the number of `AUTH_DECIDE` legs in the stream or from the sum of `requests_expected_approved` and `requests_expected_declined`, or `clearings` differs from the number of `CLEARING` legs in the stream, then `world::check` shall report property W16.
- [ ] **NC-GYM-CARD-WORLD-223** — `world::check` shall count the records of a stream, whatever their CRC, as TICK, CHECKPOINT or END_OF_STREAM by `status_flag`, otherwise by `category_code` when that is 1 to 4, otherwise as `records_other`.
- [ ] **NC-GYM-CARD-WORLD-224** — `world::check` shall report the properties W1 and W16 without a position.
- [ ] **NC-GYM-CARD-WORLD-225** — When the records of a stream are judged for the properties W11, W13 and W14, `world::check` shall pass over data records with a `category_code` outside 1 to 4.

## Mutation: request, targets and output

- [ ] **NC-GYM-CARD-WORLD-130** — If a mutation request names an unknown kind, names a kind twice, has a count of 0, or is empty, then `world::mutate` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-131** — If the target directory of `world::mutate` holds a manifest that the manifest reader accepts and that is not the requested one (of kind `mutated`, with the base's parameters, versions and `ingress_sha256` and the requested mutation seed, kinds and counts), then `world::mutate` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-132** — If the base manifest of `world::mutate` is refused by the manifest reader, is not of kind `well-formed`, or has another generator or rules version than the program, or the base `ingress.bin` does not have that manifest's length and SHA-256, then `world::mutate` shall fail with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-133** — If no target is eligible for an application that a mutation request asks for, then `world::mutate` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-134** — If `world::mutate` refuses a call, then it shall create, change or remove no file and no directory.
- [ ] **NC-GYM-CARD-WORLD-135** — `world::mutate` shall leave the base stream and the base manifest unchanged.
- [ ] **NC-GYM-CARD-WORLD-136** — `world::mutate` shall write the same bytes for the same base stream, mutation seed, kinds and counts, whatever the order in which the request lists the kinds.
- [ ] **NC-GYM-CARD-WORLD-137** — `world::mutate` shall choose all targets on the unchanged base stream, taking the kinds in the table order of `world-design.md` §8.3 and the applications of a kind by number from 0.
- [ ] **NC-GYM-CARD-WORLD-138** — `world::mutate` shall draw for application `i` of kind number `k` from the keyed stream of concern 9 with components `k` and `i`, rooted in `mutation_seed` in place of `seed`.
- [ ] **NC-GYM-CARD-WORLD-139** — `world::mutate` shall pick the target of an application as the `below(E)`-th, from 0 and in stream order, of the `E` targets eligible at that moment, by the first draw of the application's stream.
- [ ] **NC-GYM-CARD-WORLD-140** — `world::mutate` shall treat a target as eligible for a kind only while no earlier application, of any kind, has touched a message or control record that the target's own application would touch, where an application touches exactly what the column "Touches" of `world-design.md` §8.3 names for its kind.
- [ ] **NC-GYM-CARD-WORLD-141** — `world::mutate` shall keep a target eligible when an earlier application only used a TICK or CHECKPOINT to mark the place of an insertion.
- [ ] **NC-GYM-CARD-WORLD-142** — When several applications of `world::mutate` insert or move records into one gap between two adjacent records of the base stream, `world::mutate` shall write them in table order of the kinds and then by application number.
- [ ] **NC-GYM-CARD-WORLD-143** — `world::mutate` shall give every record it changes or inserts a valid CRC, except in the kinds `corrupt_record`, `corrupt_tick`, `corrupt_checkpoint` and `clear_crc_flag`.
- [ ] **NC-GYM-CARD-WORLD-144** — `world::mutate` shall leave the first TICK of the base stream unchanged and shall write no CHECKPOINT before it.
- [ ] **NC-GYM-CARD-WORLD-145** — `world::mutate` shall leave the last CHECKPOINT of the base stream unchanged and in place directly before END_OF_STREAM.
- [ ] **NC-GYM-CARD-WORLD-146** — `world::mutate` shall write `kind = mutated` and the base's versions, parameters and slot plan into the manifest of its stream.
- [ ] **NC-GYM-CARD-WORLD-147** — `world::mutate` shall append to its manifest, after `ingress_sha256`, the lines `base_ingress_sha256` (the base manifest's `ingress_sha256`), `mutation_seed`, one `mutation = KIND:COUNT` per requested kind in table order, and one `applied = KIND:I:POSITION` per application in table order and then by `I`.
- [ ] **NC-GYM-CARD-WORLD-148** — `world::mutate` shall give as `POSITION` of an `applied` line the 0-based position in the base stream of the target message's first leg, or of the target record itself for the kinds whose targets are single records (`corrupt_record`, `corrupt_tick`, `corrupt_checkpoint`, `clear_crc_flag`, `status_alert`, `status_poison`, `status_unknown`, `reserved_nonzero`, `layout_unknown`, `layout_catalogue`, `checkpoint_repeated`, `control_nonzero`).
- [ ] **NC-GYM-CARD-WORLD-149** — `world::mutate` shall count in the `records_…` lines of its manifest each record of the mutated stream under the kind it had in the base, and each inserted record under the kind of the record it copies or the leg it is.
- [ ] **NC-GYM-CARD-WORLD-150** — `world::mutate` shall copy `requests`, `requests_expected_approved`, `requests_expected_declined`, `clearings` and `clearings_beyond_range` from the base manifest.
- [ ] **NC-GYM-CARD-WORLD-151** — When `world::mutate` has applied one kind, and no other, at least once, `world::check` on the mutated stream shall report every property that the "Breaks" column of `world-design.md` §8.3 names for that kind.
- [ ] **NC-GYM-CARD-WORLD-226** — If a mutation request names an unknown kind, names a kind twice, has a count of 0, or is empty, then `world::mutate` shall fail with exit code 64 whatever the base and the target directory hold.
- [ ] **NC-GYM-CARD-WORLD-227** — If both the base and the target directory of `world::mutate` give cause for a refusal, then the base shall decide exit code and message.
- [ ] **NC-GYM-CARD-WORLD-228** — If the target directory of `world::mutate` gives cause for a refusal, then that refusal shall decide exit code and message also when a kind has too few eligible targets.
- [ ] **NC-GYM-CARD-WORLD-229** — While the target directory of `world::mutate` holds the requested manifest (of kind `mutated`, with the base's parameters, versions and `ingress_sha256` and the requested mutation seed, kinds and counts) and an `ingress.bin` of that manifest's length and SHA-256, `world::mutate` shall succeed and change no file.
- [ ] **NC-GYM-CARD-WORLD-230** — If the target directory of `world::mutate` holds the requested manifest and `ingress.bin` is missing or differs from that manifest in length or SHA-256, then `world::mutate` shall fail with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-231** — `world::mutate` shall choose the target of an application without regard to the values the application's later draws take.
- [ ] **NC-GYM-CARD-WORLD-232** — When `world::mutate` has applied every kind at least once, the `nc-gym-card-oracle` model shall dead-letter at least one record of the mutated stream with each of the reasons 1 to 11.

## Mutation kinds

- [ ] **NC-GYM-CARD-WORLD-152** — When applying mutation kind `duplicate_leg`, `world::mutate` shall choose any message, draw one of its legs by `below(number of legs)`, and write that leg a second time directly after itself.
- [ ] **NC-GYM-CARD-WORLD-153** — When applying mutation kind `duplicate_message`, `world::mutate` shall choose an authorization request or a clearing and insert a copy of all its legs directly after the next TICK.
- [ ] **NC-GYM-CARD-WORLD-154** — When applying mutation kind `drop_leg`, `world::mutate` shall choose an authorization request, draw one of its two legs by `below(2)`, and remove it.
- [ ] **NC-GYM-CARD-WORLD-155** — When applying mutation kind `swap_legs`, `world::mutate` shall choose an authorization request and write its `AUTH_RECORD` leg before its `AUTH_DECIDE` leg.
- [ ] **NC-GYM-CARD-WORLD-156** — When applying mutation kind `swap_messages`, `world::mutate` shall choose an authorization request or clearing whose account's next request or clearing in the base has a later timestamp, and let these two messages take over each other's positions with their contents unchanged.
- [ ] **NC-GYM-CARD-WORLD-157** — When applying mutation kind `split_by_tick`, `world::mutate` shall choose a target among these: for each window (the records between two TICKs) that has an authorization request, its last one, whatever clearings follow it; it shall move that request's `AUTH_RECORD` leg to directly after the next TICK, before a CHECKPOINT there.
- [ ] **NC-GYM-CARD-WORLD-158** — When applying mutation kind `split_by_checkpoint`, `world::mutate` shall choose a target among these: for each window that ends at 00:00 UTC and has an authorization request, the last window of the range excepted, its last request; it shall move that request's `AUTH_RECORD` leg to directly after the CHECKPOINT that follows the next TICK.
- [ ] **NC-GYM-CARD-WORLD-159** — When applying mutation kind `corrupt_record`, `world::mutate` shall choose a data record and flip bit `v` when `v < 352`, else bit `v + 1`, with `v = below(1023)` and bit `m` being bit `m mod 8`, from the least significant, of byte `m / 8`, without resealing the CRC.
- [ ] **NC-GYM-CARD-WORLD-160** — When applying mutation kind `corrupt_tick`, `world::mutate` shall choose a TICK other than the first and flip bit `v` when `v < 352`, else bit `v + 1`, with `v = below(1023)` and bit `m` being bit `m mod 8`, from the least significant, of byte `m / 8`, without resealing the CRC.
- [ ] **NC-GYM-CARD-WORLD-161** — When applying mutation kind `corrupt_checkpoint`, `world::mutate` shall choose a CHECKPOINT other than the last and flip bit `v` when `v < 352`, else bit `v + 1`, with `v = below(1023)` and bit `m` being bit `m mod 8`, from the least significant, of byte `m / 8`, without resealing the CRC.
- [ ] **NC-GYM-CARD-WORLD-162** — When applying mutation kind `clear_crc_flag`, `world::mutate` shall choose a data record and set its `record_flags` and `record_crc32` to zero.
- [ ] **NC-GYM-CARD-WORLD-163** — When applying mutation kind `amount_out_of_range`, `world::mutate` shall choose an authorization request or a clearing and set `primary_value` of every leg to the `below(5)`-th, from 0, of 0, −1, 100,000,000, the largest `i64` and the smallest `i64`.
- [ ] **NC-GYM-CARD-WORLD-164** — When applying mutation kind `unknown_kind`, `world::mutate` shall choose any message, draw one of its legs by `below(number of legs)`, and set that leg's `category_code` to the `below(3)`-th, from 0, of 0, 5 and 65,535.
- [ ] **NC-GYM-CARD-WORLD-165** — When applying mutation kind `wrong_slot_kind`, `world::mutate` shall choose any message, draw one of its legs by `below(number of legs)`, and set that leg's `domain_id` to `v` when `v < f`, else `v + z`, where `f` is the first slot id and `z` the number of slots of the leg's right slot kind and `v = below(slot_count − z)`.
- [ ] **NC-GYM-CARD-WORLD-166** — When applying mutation kind `slot_out_of_plan`, `world::mutate` shall choose any message, draw one of its legs by `below(number of legs)`, and set that leg's `domain_id` to the `below(2)`-th, from 0, of `slot_count` and 4,294,967,295.
- [ ] **NC-GYM-CARD-WORLD-167** — When applying mutation kind `wrong_account`, `world::mutate` shall choose an authorization request of some account `a` and set `domain_id` of its `AUTH_DECIDE` leg to `auth(b)`, with `v = below(accounts − 1)` and `b = v` when `v < a`, else `v + 1`, leaving the payload unchanged.
- [ ] **NC-GYM-CARD-WORLD-168** — When applying mutation kind `request_number_repeated`, `world::mutate` shall choose an authorization request with request number `n >= 1` of an account `a` and set `approval_slot` of both legs and `domain_id` of the `AUTH_RECORD` leg to `approval(a, n − 1)`.
- [ ] **NC-GYM-CARD-WORLD-169** — When applying mutation kind `request_number_beyond_log`, `world::mutate` shall choose an authorization request of an account `a` whose request number `n` satisfies `n + 31 < approvals_per_account` and set `approval_slot` of both legs and `domain_id` of the `AUTH_RECORD` leg to `approval(a, n + 16 + below(16))`.
- [ ] **NC-GYM-CARD-WORLD-170** — When applying mutation kind `request_number_foreign`, `world::mutate` shall choose an authorization request `n` of some account `a` and set `approval_slot` of both legs and `domain_id` of the `AUTH_RECORD` leg to `approval(b, n)`, with `v = below(accounts − 1)` and `b = v` when `v < a`, else `v + 1`, leaving `account_slot` unchanged.
- [ ] **NC-GYM-CARD-WORLD-171** — When applying mutation kind `orphan_clearing`, `world::mutate` shall choose an authorization request outside the last window of the range that no clearing in the base names, and insert directly after the next TICK a `CLEARING` leg addressed to the request's `approval_slot`, with the timestamp that TICK has in the base and the request's `sequence_id`, amount and payload.
- [ ] **NC-GYM-CARD-WORLD-172** — When applying mutation kind `early_clearing`, `world::mutate` shall choose a clearing and move it to directly before the authorization request it names.
- [ ] **NC-GYM-CARD-WORLD-173** — When applying mutation kind `bad_timestamp`, `world::mutate` shall choose an authorization request or a clearing and set `timestamp_ns` of every leg to the `below(4)`-th, from 0, of 0, `OPEN_NS − 1` (one nanosecond before the day that precedes `start_date`), `END_NS` (00:00 UTC of the day after `end_date`) and the largest `u64`.
- [ ] **NC-GYM-CARD-WORLD-174** — When applying mutation kind `status_alert`, `world::mutate` shall choose a data record and set its `status_flag` to `0x02`.
- [ ] **NC-GYM-CARD-WORLD-175** — When applying mutation kind `status_poison`, `world::mutate` shall choose a data record and set its `status_flag` to `0xEE`.
- [ ] **NC-GYM-CARD-WORLD-176** — When applying mutation kind `status_unknown`, `world::mutate` shall choose a data record and set its `status_flag` to the `below(3)`-th, from 0, of `0x00`, `0x7F` and `0xFD`.
- [ ] **NC-GYM-CARD-WORLD-177** — When applying mutation kind `reserved_nonzero`, `world::mutate` shall choose a data record and apply the `below(4)`-th, from 0, of: `record_flags = 0x03`; `dlq_op_index = 1`; `dlq_reason = 1`; `op_scratch[below(16)] = 1`, with the second draw made only for that offer.
- [ ] **NC-GYM-CARD-WORLD-178** — When applying mutation kind `layout_unknown`, `world::mutate` shall choose a data record and set its `layout_id` to the `below(4)`-th, from 0, of `0x00`, `0x06`, `0x7F` and `0xA1`.
- [ ] **NC-GYM-CARD-WORLD-179** — When applying mutation kind `layout_catalogue`, `world::mutate` shall choose a data record and set its `layout_id` to `1 + below(5)`.
- [ ] **NC-GYM-CARD-WORLD-180** — When applying mutation kind `checkpoint_repeated`, `world::mutate` shall choose a CHECKPOINT other than the last and insert an unchanged copy of it directly after the next TICK.
- [ ] **NC-GYM-CARD-WORLD-181** — When applying mutation kind `control_nonzero`, `world::mutate` shall choose a TICK other than the first or a CHECKPOINT other than the last and apply the `below(6)`-th, from 0, of: `domain_id = 1`; `category_code = 1`; `primary_value = 1`; `secondary_value = 1`; `layout_id = 0xA0`; payload byte 0 set to 1.
- [ ] **NC-GYM-CARD-WORLD-182** — When applying mutation kind `wrong_issuer`, `world::mutate` shall choose an authorization request and set `issuer` of both legs to the `below(2)`-th, from 0, of 0 and `(issuer mod 65,535) + 1`.
- [ ] **NC-GYM-CARD-WORLD-183** — When applying mutation kind `clearing_above_approval`, `world::mutate` shall choose a clearing whose amount is at most `MAX_AMOUNT − 100` and raise its `primary_value` by `1 + below(100)`.
- [ ] **NC-GYM-CARD-WORLD-184** — When applying mutation kind `drop_opening`, `world::mutate` shall choose an `ACCOUNT_OPEN` leg and remove it.
- [ ] **NC-GYM-CARD-WORLD-185** — While the base stream has one account, `world::mutate` shall treat no authorization request as eligible for the kinds `wrong_account` and `request_number_foreign`.

## Edited streams

- [ ] **NC-GYM-CARD-WORLD-186** — `world::manifest_for_edited` shall write `ingress.manifest` beside the edited stream with `kind = edited` and the versions, parameters and slot plan of the base manifest.
- [ ] **NC-GYM-CARD-WORLD-187** — `world::manifest_for_edited` shall append to its manifest, after `ingress_sha256`, the lines `base_ingress_sha256` (the `ingress_sha256` of the base manifest handed in), `base_kind` (`well-formed` or `mutated`) and `edit` (the caller's label), in this order, and no further line of a mutated base.
- [ ] **NC-GYM-CARD-WORLD-188** — If an `ingress.manifest` already stands beside the edited stream, then `world::manifest_for_edited` shall replace it.
- [ ] **NC-GYM-CARD-WORLD-189** — `world::manifest_for_edited` shall not change the edited stream.
- [ ] **NC-GYM-CARD-WORLD-190** — Where the caller of `world::manifest_for_edited` chooses base counts, `world::manifest_for_edited` shall copy every `records_…` line from the base manifest.
- [ ] **NC-GYM-CARD-WORLD-191** — Where the caller of `world::manifest_for_edited` chooses file counts, `world::manifest_for_edited` shall count each complete 128-byte record of the edited stream, whatever its CRC, as a TICK, CHECKPOINT or END_OF_STREAM by its `status_flag`, otherwise by its `category_code` when that is 1 to 4, otherwise in `records_other`.
- [ ] **NC-GYM-CARD-WORLD-192** — Where the caller of `world::manifest_for_edited` chooses file counts, `world::manifest_for_edited` shall set `records_total` to the number of complete 128-byte records of the edited stream.
- [ ] **NC-GYM-CARD-WORLD-193** — `world::manifest_for_edited` shall set `ingress_bytes` to the full length of the edited stream, the bytes of an incomplete last record included.
- [ ] **NC-GYM-CARD-WORLD-194** — `world::manifest_for_edited` shall copy `requests`, `requests_expected_approved`, `requests_expected_declined`, `clearings` and `clearings_beyond_range` from the base manifest.
- [ ] **NC-GYM-CARD-WORLD-195** — If the base manifest given to `world::manifest_for_edited` is of kind `edited`, then `world::manifest_for_edited` shall fail with exit code 65.
- [ ] **NC-GYM-CARD-WORLD-196** — If the label given to `world::manifest_for_edited` is not 1 to 64 characters from `a … z`, `0 … 9` and `-`, then `world::manifest_for_edited` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-197** — If `world::manifest_for_edited` refuses its input, then it shall create, change or remove no file.
- [ ] **NC-GYM-CARD-WORLD-233** — If both the label and the base manifest given to `world::manifest_for_edited` are unacceptable, then `world::manifest_for_edited` shall fail with exit code 64.
- [ ] **NC-GYM-CARD-WORLD-234** — If `world::manifest_for_edited` fails before it renames the new manifest into place, then an `ingress.manifest` that stood beside the edited stream shall be unchanged and no `ingress.manifest.tmp` shall remain.
- [ ] **NC-GYM-CARD-WORLD-236** — If the directory sync after the rename fails in `world::manifest_for_edited`, then it shall remove the `ingress.manifest` it wrote.

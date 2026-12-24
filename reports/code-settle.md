Lines: 106 as written, 0 differs, 0 not found, 3 not decidable in this part (SETTLE-011, -052, -054 state what intake writes or emits) of 109. BLOCKING 0, NON-BLOCKING 4, FORK 2. Shown 1, suspected 0; the rest is by reading.

Part `settle`, commit 980cbd5. Code: `gym/card-year/src/settle/settlement.rs` (S below).
My test: `~/projects/card-year-run/scratch/code-settle/gym/card-year/tests/insp_settle.rs`.
Command: `cargo test [--release] -p nc-gym-card --test insp_settle -- --nocapture`.

## BLOCKING

None.

## FORK

**F1. A clearing of amount 0 (SETTLE-032 to -035 against -047, -048).** S:229-256, S:160. Unreachable from an accepted stream (WIRE-073 refuses amounts below 1); only a damaged table has `legs` bit 1 with `clearing_amount` 0.
- Reading A: the post rule applies whenever bit 1 is set and `posted` is 0 (SETTLE-032 to -035), so it applies again at every TICK.
- Reading B: "applies" means `posted` goes from 0 to not 0 (the words of SETTLE-047 and -048), so `settled_s` must stay.
- The code took A. Shown by `a_zero_clearing_is_posted_at_every_tick`: `count 1 settled_s 86400`, `count 2 settled_s 90000`, `count 3 settled_s 93600`. One approval raises `cycle_purchase_count` at each TICK.
- Smallest fix: one clause in the lines that says which.

**F2. `APPROVAL.response` from 16 to 255 (SETTLE-026, -027).** S:222. The lines and `rules-design.md` §6.3 name the codes 2 to 15. The window close writes at most 15, so only a damaged table has more.
- Reading A: any code that is neither 0 nor 1 declines. Reading B: the confirm rule covers 2 to 15 only, and another value leaves the approval PENDING.
- The code took A (`_ =>`). By reading.
- Smallest fix: "from 2 to 255" in the lines.

## NON-BLOCKING

**N1. TICK-013 is held by a word scan only** (`tests/settle.rs:1272-1282`). The scan sees neither an allocation inside a called function of `wire` or the engine, nor code after a `//` inside a string literal, since each line is cut at the first `//`. The claim itself holds: a counting allocator around `on_tick` saw 0 allocations over every TICK of my run that did not end in a panic, debug and release. A mutant that boxes one byte was caught. Fix: keep a counting-allocator test; mine can be taken over.

**N2. SETTLE-059 has no `@spec` in the code**, nor is it cited in `tests/settle.rs`, although S:134-136 carries it out (`.min(self.k.approvals())`). Fix: add it to the list at S:123 and to the test of the block limit (`tests/settle.rs:507`). The other uncited ids (SETTLE-051 to -055, STMT-033, -034) are worked examples and need none. Every cited id exists.

**N3. A damaged `last_settle_ns` between 1 and `START_NS − 1` is accepted silently.** S:78-79. STMT-001 read literally gives this, so the code is as written. The step then closes every day since that value, up to about 63,660 days, and cuts statements for days before the range until `C` is reached. Neither bound of §4.3 catches it. By reading; my random tables include such values and the code equals the lines there. Fix, if wanted: a third bound in the design. TICK-015 forbids adding the panic without changing the line.

**N4. Cost shape (dispatch point g).** By reading.
- An effective TICK reads the whole table's AUTH, LEDGER and APPROVAL slots whatever changed: work grows as accounts × approvals per account, plus accounts × closed days, plus one statement per cycle closed. The bounds check and the open-to-buy pass are two more walks over the accounts.
- `dom` is computed once per closed day. The due-day search takes at most 31 steps per statement cut.
- Halving the settlement period doubles the year's total, also for settled approvals, which are read again at every later TICK.
- An ignored TICK touches slot 0 only, but the runtime marks the whole table dirty after it too (`exec.rs:534-539`), so an ignored TICK before a barrier still costs a full commit.
- `engine-design.md` §4.1 and §4.4 choose and state the scan. Nothing is quadratic.

## What was tried

1. **Model comparison.** I wrote a byte-level model from the requirement lines, with raw offsets and its own calendar, and compared every slot byte after every TICK on 60,000 generated runs of random tables. The tables hold random bytes in every slot, reserved bytes included. The ranges start on day 1, on day 60,000, around 29 February 2028 and elsewhere, with up to 3,660 days. The TICKs include `START_NS`, `END_NS`, `END_NS + 1`, `u64::MAX`, midnights and the last timestamp plus 1 ns. `last_settle_ns` is 0, below the start, in range or wild.
   - Debug and release print the same line: `effective 49904 ignored 121521 bound-panics 3493 statements 303193 digest fd505798e1326f1a bad []`.
   - So on these tables: no panic but the two bounds, no byte changed by a panicking call, no byte written that the lines do not name, no difference between the builds.
   - The model takes reading A in both forks, so it is no evidence on F1 and F2.
2. **Is the comparison able to fail?** Four mutants of S: the log sum cut at `window_next`, an allocation, and a write before the bounds check each failed the test. The fourth, `cycle_day <= 4` in the due-day rule, never finished and was stopped by my time limit: its due day of the month is 0, which no day has. In the real code that loop ends, because a closing account's `cycle_day` is 1 to 31 and the due day of the month therefore 1 to 28. The source was restored and compared with the commit.
3. **Due dates.** Cycle days 1 to 28, daily TICKs, ranges covering epoch days 1 to 60,000: 55,198 statements, each equal to a direct search, and 23, 24, 25 or 26 days after closing (STMT-032).
4. **Worked example by hand** from the rules text: C = 1, slots 3, 5 and 7; `settled_s` 86,400 + 36,000 = 122,400 and 86,400 + 57,600 = 144,000; 25 effective TICKs; cut day 21,185, plus 21 is 23 January, the first day with `dom` 24 is 21,207. All equal to SETTLE-051, -053, -055 and STMT-033, -034.
5. **Arithmetic by reading.** Every stored sum on slot values is a `wrapping_` call. The plain ones are bounded: at most 16 `u32` amounts in a `u64`; `base + 16` in a `u32`; `closed.end - closed.start` with end >= start on an effective TICK; `cut_day + 21` with `cut_day` at most 63,660; `cycle_day + 23` only for `cycle_day <= 5`.
6. **Determinism by reading.** Accounts, approvals and days are visited in ascending order. Between accounts only the wrapping break count is shared, so account order cannot change the result; day order matters and is ascending. The handler holds the run constants and nothing else.
7. **House rules.** No `unsafe`, clock, hash container, floating point, I/O or environment read in the part.

The existing `tests/settle.rs` also passes in my copy (51 tests, release build only).

## Not checked

- Intake and egress (SETTLE-011, -052, -054), and the codecs in `wire/` beyond what the comparison exercises.
- Tables with more than 3 accounts or 40 approvals per account in the random comparison; the due-date run has 28 accounts.
- `window_base` near 65,535 was read, not run by me.
- Nothing under `gym/card-year/oracle/` was opened. It is a build dependency of the crate, so cargo compiled it in my copy.

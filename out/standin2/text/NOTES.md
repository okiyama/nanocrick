# Stand-in completed, text lane: notes

30 Dec 2026. Read: brief, rulings, allocation, review, report, inspect v6, v6 text/specs/models/examples.

## Sources read by me as text
- TPR 9 June 2026: 2.2.2 global (l. 2146-2212), US (5195-5262), AP (3714-3758 Table 9), Canada (3976-4000 Table 10, day 4 COUNT 5, below day 3's 6), Europe (Table 12), LAC (Table 14); 2.3; 2.4.2 global + US; 2.11.1, .2, .3, .4; definition.
- Switch Rules 16 Dec 2025: 5.4.2 (liability "provided that the Network correctly uses the Stand-In Parameters"), 5.4.2.1, 5.4.2.2 (31, 82, 96 summed), 5.4.3.
- Mastercard Rules 1 Dec 2026: only the definition, same words as TPR.
- Differences from rulings/prompt: debit day-1..4 tables are printed for five places, not the US only; all floors. 2.11.4 speaks of single-message POS; general duty is 2.11.1.

## Decisions taken while writing (30 December, afternoon)

- Own files `rules/stand-in-complete-{design,specs,examples}.md`, facet STANDIN from 092 on, examples from S73 on. The prompt names `stand-in-design.md` and its two companions. `standin_docs.py` and `standin_examples.py` of version 6 read those files whole (every field, every S section), and version 6 is still moving, so its files get bounds and pointers only. Same shape as `front-of-path-*` on cc/fop-text.
- An answer in time marks the block only when its request number is at least `network_next`: the network cannot tell a repeat from an overtaken request, and STANDIN-051 says that a repeat changes nothing.
- The draft's approximation "a request the limit refused because it was overtaken can get a late yes" cannot happen: `limit_next <= network_next` always, so the network has refused such a request too. Only the other direction is left (the last permitted request gets a late no).
- Reports of refusals: the headline of the area and the draft's "given up" disagree. Taken: the network sends the same ADVICE for a refusal; it sets the bit, makes no hold, counts nowhere. No byte, no kind, no rule needed.
- G2 has a price the draft does not name: where the two legs of a request disagree, the network's right report is disregarded as well (version 6's S39 changes).
- Change 6 -> 17 inside a year: byte 38 is 0 at every clean midnight barrier of version 6, so it reads as "no block". The draft's reason against holds inside a day only.

## Checks, evening of 30 December

- The planted program "a late yes needs no open account" broke no example: every account that is not open had nothing left. A credit left by a payment is the one case. S81 has it now for account 1. Both models agreed at the first run.
- "A late yes for exactly what is left is a no" showed on no stream of the first streams. The streams now ask for exactly what is left, or a cent more. All stream runs were done again after that.
- `complete_docs.py` found while I wrote it: six requirement lines not cited, two with two or no "shall", one count (ten silent days) that my own stream could not reach because it had too few request numbers.
- Four Python processes ran for some minutes instead of three.
- VS11 was first judged with the model's own knowledge of which late answers were a yes. A checker has no such record, so the line and the judge now read it from `response` 12. After that 16 of 55 planted programs pass every invariant; before it, some of them seemed to be caught.
- Three planted programs broke no example at first (an answer a millisecond late, an answer on day 4, a report of too high an amount), one more showed on no stream and in no example (the credit reserved in the window left out). S88, S94, S95 and S110 have the cases now; streams from seed 1,000,000 on aim at them.
- Results of all runs: FOR-INSPECTOR.md.

## Fix round, night of 30 December

- S122 to S127 were worked by hand; both models gave every value at the first run.
- A misreading that stops at ten differing streams says little about the invariants: three of fifteen "silent" ones were seen when all differing streams were judged. The figure 13 of 62 rests on all 240 streams.
- `STANDIN-169` caught one misreading only because my judge took the expiry of an approval from the right model. Not counted.
- VS12 as the inspector states it reports a right program where the two legs of a request disagree. It has that condition now.
- `ENGINE-SETTLE-091` came out of the search for siblings of B1: an approval with a disregarded report would have counted as due.
- Aimed streams had been judged as well-formed at every fourth seed. No result changed by it.
- Version 10 changed while I wrote N4: a failed card check is a dead letter. The version of the sentences limited to late requests was never committed.

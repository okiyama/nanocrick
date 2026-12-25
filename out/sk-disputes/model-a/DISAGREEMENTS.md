# DISAGREEMENTS: model A against `disputes-examples.md`

`python3 score.py <disputes-examples.md>`: 39 examples (E1 to E3, G1 to G36), 39 equal, 0 not equal, 1,717 values
compared (every table cell, the dates in brackets, slot ids, the values stated in prose, both records byte for byte).
`model.py` was not changed after the examples were opened. So there is no misreading, no error in an example.

Agreement is only as strong as what the examples reach. `alt.py` swaps one reading in the model and scores again:

| Reading swapped | Caught by |
|---|---|
| **U2** payments after the due day do not lift the late fee (`DISP-061`, `-063`) | **no example** |
| **U3** the fee of an earlier statement credited with the item also comes off `q` (`DISP-063`) | **no example** |
| **U4** `W(c)` leaves out what was already credited of a fee (`DISP-054`) | **no example** |
| **`DISP-055`** ignored: `f(c)` stays the fee although the fee is in `W(c)` | **no example** |
| U5 an ended dispute no longer counts | G3 and others (the model's own invariant check stops the run first) |
| C1 the verdict's own time decides | G32 |
| C2 the claim's own day is `opened_day` | G31 |
| C3 only an open dispute blocks | G16 (invariant DV6 stops the run first) |
| C5 `e > r` | E1 |
| claims taken in by stream order | G15 |

## Findings about the text, by weight

1. **U3, the formula leaves fees caused by the item with the cardholder.** 600,000 bought on 1 January, nothing paid, fees
   3,000 (24 January) and 4,100 (24 February), claim 26 February, upheld in full 28 February. `G(0)` = 3,000 − M(0, 0) = 3,000.
   `G(1)`: `q` = M(603,000 − 600,000, 3,000) = 3,000, so 4,100 − 3,000 = 1,100. Credited 604,100 of 607,100: 3,000 is still owed,
   although without the item there would have been no balance and no fee. `DISP-063` calls `G(i)` "the part of `F(i)` that would
   not have been charged without the credited amounts"; the formula does not give that. The cause: `W(1)` sums only fees of
   disputes that *count* for S1, and this one *touches* S1. Claimed on 26 January instead, the same item leaves 0.
2. **U2, a payment after the due day lifts the whole fee.** Claim 26 January, 2,500 paid 27 January, upheld 400,000 on
   28 January: `P(0)` = 2,500 >= M(200,000, 0), so `fee_credited` = 3,000. On 24 January 0 had been paid, less than the 2,500 still
   due, so by the explaining words 500 is right. With the payment one day after the verdict the lines give 500 (U6).
3. **F1, `WIRE-017` contradicts `DISP-026` and `DISP-028` at `R = 4`.** It allows a changed timestamp of a data record to show
   in `request_s` and `clearing_s` only, has no condition on `R`, and has no row in "Lines of version 3 that read differently".
   It needs one, naming `claim_s` and `verdict_s` (and `WIRE-016` one that names them as stored seconds).
4. **U4, `W(c)` takes off a fee that was already credited in part.** Items 590,000 / 8,000 / 2,000, the first two claimed
   26 January, the first upheld 28 January with 500 of the fee. `req(1)` = M(12,500 − 8,000 − 3,000, 0) = 1,500; with the 2,500 of
   the fee that is left it is 2,000. The error favours the cardholder, by at most the part credited.

## Examples worth adding

The inputs of 1, 2 and 4, and for `DISP-055`: 600,000 bought 1 January, 590,000 of it claimed 26 January, nothing paid. At
the TICK of 25 February `req(1)` = M(603,000 − 590,000 − 3,000, 0) = 2,500 and the fee is 2,500; with `f` = 3,000 kept it
would be M(10,000, 3,000) = 3,100 and a fee of 3,100.

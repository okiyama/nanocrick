# Model B against the examples of `approval-life-examples.md`

`python3 score.py <examples file>`: 52 of 52 equal (L1 to L21, P1 to P13, R1 to R15, X1 to X3), 121 table
rows, with the statement lines, `recon_breaks`, emit / decline / dead-letter outcomes and X3's parameter rows.
No mismatch, so there is no entry to classify as misreading, fork or example error. `model.py` was not changed
after the examples were opened. The scorer does catch a wrong model: with expiry at `>` in place of `>=`, L2 and
L19 fail.

## What this agreement does not cover (`FORKS.md`)
- F1 (`STMT-027` against several postings): no example shows a second statement after a second posting. P13
  shows the first statement only. `python3 f1.py` gives second-statement `purchases` 18,000; the letter of
  `STMT-027` gives 30,000. This is the one finding that needs a change to the text: a row in the table of the
  life specs that replaces `STMT-027` at `R = 5`, or a restatement of it in the `d`s of the post rule.
- F2 (L093 "on its account"): no example has a payment.
- F3 (L065 "stays `PENDING`"): P10's first row agrees with reading A.
- F4 (L073 citing `SETTLE-048`): every expiry example agrees with reading A (L1 `settled_s` 777,600).

# Disagreements of version 3 (model B)

Text: commit 26409af. No program of version 3 was compared, because none exists.

**Numbers: none.** `tests3.py` builds 23 streams for F0 to F20 (F7 and F9 have two, F10 has two; F1 is F0 continued)
by hand from rules-design.md 10.3, and 51 more by reading the words of SETTLE-077 to 090 and STMT-065 to 101. 1,906
values are compared, the 11 pairs of STMT-060 among them, in both scan modes. All agree.

Two sentences of 10.3 are wider than the cases (wording only, no number is wrong):

1. "Every statement closes on the first day of a month and is due on the 24th of the same month; in F10 on the 5th
   and the 28th." F19 is a second exception: its statements close on the 28th and are due on the 23rd of the next month.
2. "On every later statement both [`purchases` and `purchase_count`] are 0." In F15, S1 has 600,000 and 1.
Both cases state their own values, so no reader can build a wrong stream from them.

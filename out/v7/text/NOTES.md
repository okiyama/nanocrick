# Notes, text of rules version 7 (branch cc/v7-text, base c73a4fde)

## My own reading of the manual (edition 9 June 2026, text copy) against RULINGS-V7.md
- 2.10.1.1 item 1: the duty to reverse after a last 1403 is written for a *preauthorized* transaction only. The rulings page leaves the condition out.
- 2.10.1.1 is itself a reversal AFTER parts were cleared. The rulings page says "reversals are spoken of before clearing only": not so.
- 2.10.1.1 "applicable clearing time frame" refers to 2.8 AND to 3.15.1 (page names 2.8 only). 3.15.1, not on the list to read: counts from the *latest* authorization approval date; and "an issuer must accept" a transaction beyond the time frame if the account is in good standing or it can be honoured and posted. That is direct support for ruling L4 / 5.
- 2.8 footnote 3: installment billing preauthorization is not limited in time (a further exception to "nothing else extends").
- 2.7 item 2 (presented amount equals authorized) and 2.10.1.1 (parts also of a final authorization) stand beside each other; the manual does not say the sum rule.
- 2.10.1.1 item 4 is "advised to" release for 1403/1404; 2.8 and 2.11.2 are "must".
- 1403's text is "partial amount, multi-clearing"; "more may follow" is the page's gloss.

## Plan settled (30 Dec, after a context break)
- New trio in rules/: approval-parts-design.md, -specs.md (LIFE-038 on), -examples.md. approval-life-* keeps version 4 and only gets bounds and pointers. Reason: section numbers of the version 4 design are cited 29 times in code and documents, and step B merges less.
- Models in gym/card-year/third-model/approval-parts/. Files of versions 4 and 5 stay untouched.
- Invariants of version 7: V8, V9, V11, V18, V27 in a form of their own, and VP1.. (parts), so that no V number collides with version 6.
- Bounds: "6 or lower" where version 6 is expected to leave the line alone, "5 or lower"/"is 5" where it is known to change it (legs bit 2, list of kinds, bytes a record may change).
- Six misreadings that fooled every invariant (REPORT.md of sk-approval-life, line 46, not INSPECT-A.md): expiry at a step that closes no day; a repeat that says final ends the approval; no mark for a second final part; reversals that add up; expiry before the posting; each part counted as a purchase.
- Source tension: RULINGS-LIST L8 says "One approval is one purchase, however it clears" as the reason, and "one step that posts several parts counts once" as the rule. The bound 32 x 2,047 fits only the rule counted per step. Text follows the rule; fork for Julian.
- Coordinator, 30 Dec: leave APPROVAL byte 51 free (a later version takes it at an approval's first posting) and say so in FOR-INSPECTOR.md. Done in design section 11: the first posting is the step with d > 0 and posted = 0 before; byte 51 stays reserved and zero. No text of that later area written.
- 12:12 examples page (47 examples) written with hand-worked values before either model was run on it; first run of both models: 47 of 47 equal, 2,789 values each, no correction needed. Copy from before the run kept in scratch until the end.
- First compare run: 250 streams (200 mixed, 50 regular), 0 differences, 0 violations, 5,512 restarts.

## Second constraint from the coordinator (30 Dec)

Leave APPROVAL bytes 32..36 free beside byte 51 (merchant refunds will take them). Version 7 uses neither: reserved and zero, by the layout line LIFE-054 and V13. To tell the coordinator: `rules-design.md` §12 on this base holds APPROVAL `32..40` for stand-in, so version 6 and refunds would both claim 32..36. Not changed by me.

## End of the work (30 Dec)
- World leaf (§15, WORLD-465 to 553) and proof leaf (§17, PROOF-1318 to 1373) written; generator `parts_world.py` chose the values of the set `parts`.
- Compare run of 1,000+ streams first gave 48 differences between versions 5 and 7, all on one spoiled stream outside the premise of LIFE-039. The checker tests the premise now; rerun of 1,500 streams: 0 / 0.
- Rust tests: built, queued for the machine lock, withdrawn, not run. The parts of the documents they read are unchanged by script.
- Scripts beside this file: `lines_check.py`, `sections_check.py`.

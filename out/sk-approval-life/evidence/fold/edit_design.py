D='/home/claude/nc/wt/sk-approval-life/docs/intent/gym/card-year/rules/approval-life-design.md'
t=open(D,encoding='utf8').read()
def rep(a,b):
    global t
    assert t.count(a)==1,(t.count(a),a[:80]); t=t.replace(a,b)
rep("something was posted after the approval had ended |","something was posted after the approval had been cleared, had expired or had been reversed |")
rep("| 60 | u32 | `settled_s` | S | version 5: stored second of the step that last changed `state`, or posted to an approval that was not open |","| 60 | u32 | `settled_s` | S | stored second of the step that last changed `state`, or posted to an approval that was not open. An expiry and a late posting set it in version 4 as well |")
rep("- Neither a part nor a partial reversal renews the term.","- Neither a part nor a partial reversal renews the term. The draft has a part renew it; §9, question 7, puts the choice.")
rep("The parts of one purchase can stand on two statements; the slot then keeps their sum,","The parts of one purchase can stand on two statements, each with the amounts that the steps of its own cycle posted; the slot then keeps their sum,")
rep("Two are new in kind. From one table: no open approval has reached its term by the last closed day. From two tables: an approval that was open at the first and is `EXPIRED` at the second has a `settled_s` at least one term later. The first catches a hold that never ends, the second one that ends too soon.",
"""Three are new in kind.

| Read from | Predicate | Catches |
|---|---|---|
| one table | no open approval has reached its term by the last closed day | a hold that never ends |
| two tables | an approval that was open at the first and is `EXPIRED` at the second has a `settled_s` at least one term later | a hold that ends too soon |
| two tables | an approval that is open at both has one `settled_s` | a term that something renewed |

Without the third, a program that renews the term with every part satisfies every other invariant: its holds end late by its own `settled_s`, which the first two trust.

Three predicates of version 5 hold at a clean barrier only, and a checker that does not know its barrier to be clean does not report them. The specs say which predicates a checker reads from one table and which need an earlier one.""")
rep("The questions of `../decisions/approval-life.md` §6, each with the option taken here.","Questions 1 to 6 are those of `../decisions/approval-life.md` §6, each with the option taken here, which is the one the draft recommends. Question 7 is not among them. There the text departs from the draft, which says in §4 that a posted part renews the term.")
rep("| 6. Should the engine offer timers first? | No | Nothing: these rules say when an approval expires, not how a program finds it |",
"""| 6. Should the engine offer timers first? | No | Nothing: these rules say when an approval expires, not how a program finds it |
| 7. Does a posted part, or a partial reversal, renew the term of what is still held? | **No, against the draft.** The term runs once, from the step that confirms | See below |

**Question 7, both options.** Neither changes version 4, where nothing but the confirming step touches an open approval.

| | A. The term runs once (taken here) | B. A posted part renews it (the draft, §4) |
|---|---|---|
| What the cardholder sees | A hold ends at most `HOLD_DAYS` and a day after its approval was confirmed | Each part keeps the rest held for up to `HOLD_DAYS` and a day more, 32 times at most |
| What the merchant sees | A part shipped after the term is posted, flagged `AFTER_END`, and nothing is held for it | A part within the term of the part before it is in time |
| P19: parts on 5 and 10 January | `EXPIRED` on 9 January, then `flags` 4 | `OPEN` until 10 January, then `CLEARED`, `flags` 0 |
| `settled_s` of an open approval | the confirming step | the last posting |
| Lines | as written | `LIFE-066` and `LIFE-078` set `settled_s` at every posting; `LIFE-119` compares only approvals whose `posted` is the same at both barriers; `LIFE-101` regains the draft's "with nothing posted" |
| Examples | as written | other values in P1, P4, P6, P7, P12, P13, P14, P19, R10, R15, R18 and R19 |
| Rest of this document | as written | §2 "Term", §7 and HR-L2; the row "Interest" of §10; two rows of §12 |

The draft is silent on a partial reversal: §3.2 counts "from the last step that changed the approval", §4 names only a part. If a partial reversal renews the term as well, `LIFE-091` and the clause on `hold` in `LIFE-097` change too, `LIFE-119` and `LIFE-101` compare only approvals with the same `hold` at both barriers, and R2, R3 and R11 get other values.

A is taken because it follows the public Mastercard rules 2.8 to 2.10 as far as they are known here. **They were read only through a summarising reader.** It reports that the period counts from the approval, that every part must fall within it, and that a further preauthorization extends it. It does not report a sentence that says a part leaves the period alone; that is an inference. A reading of the manual's own text could overturn it. A is also the cheaper to reverse: B needs no new byte, only the changes above.""")
rep("| Tokens and virtual card numbers | Nothing is claimed on the authorization legs |","""| Tokens and virtual card numbers | Nothing is claimed on the authorization legs |
| World | The parameter set `year` has `N = 2,048`, which version 5 refuses; a full year of version 4 or 5 takes 1,024. The generator needs purchases that are never cleared, some that are split and some that are reversed, and it refuses parameters under which an ordinary clearing would be late |
| Engine | An approval falls due by the passage of time and not only by a leg. Its term is fixed once it is confirmed, so an index of open approvals by `settled_s` is never reordered. Under option B of question 7 it would be |
| Proof | The predicates of §8 that need an earlier table; a floor for the number of holds that expire, that are posted after it, and that are cleared in the last window |""")
rep("| The period runs from the approval; the issuer releases the hold when it ends; amounts past it count as zero | 2.8 | the same |","| The period runs from the approval; the issuer releases the hold when it ends; amounts past it count as zero | 2.8 | the same: read only through a summarising reader |")
rep("| Only a further preauthorization extends the period | 2.9 | the same |","| A further preauthorization extends the period. That nothing else does is inferred | 2.9 | the same: read only through a summarising reader |")
rep("| Several clearings for one approval, the last one marked; all within the original period | 2.10.1.1 | the same |","| Several clearings for one approval, the last one marked; all within the original period. That a part does not restart the period is inferred | 2.10.1.1 | the same: read only through a summarising reader |")
rep("A leg's timestamp decides nothing in these rules. By Transaction Processing Rules 2.8 the period runs from the approval, and by 2.10.1.1 a part does not restart it.","A leg's timestamp decides nothing in these rules. The last posting is the draft's choice and stays open as question 7 of §9.")
rep("| The term needs the confirming time, and there are no four free bytes that are not held for another area. The time of the last part is in `clearing_s`. |","| Follows from the row above: the term needs the confirming time, and there are no four free bytes that are not held for another area. The time of the last part is in `clearing_s`. |")
rep("| **Count of postings beyond 16 bits** |","| **`purchases` of a statement** | What the steps of the cycle posted | `posted` of the approvals posted to in the cycle | An approval posted to in two cycles would be charged twice, and the statement would not add up to its balance. |\n| **Count of postings beyond 16 bits** |")
open(D,'w',encoding='utf8').write(t)

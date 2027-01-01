import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
s='engine/engine-specs.md'; d='engine/engine-design.md'; T='NC-GYM-CARD-ENGINE-'
sub(s,("holds for all ten. `PAYMENT`","holds for all eleven. `PAYMENT`"),
("`category_code` 8 in a run with `R` 7, and *rest*","`category_code` 8 in a run with `R` 7 or higher, and *rest*"),
(f"| `{T}TICK-039`, `{T}TICK-043`, `{T}TICK-045`, `{T}TICK-101` | `{T}TICK-131` |",f"| `{T}TICK-091`, `{T}TICK-092`, `{T}TICK-101` | `{T}TICK-131` |\n| `{T}RUN-304`, `{T}RUN-321` | `{T}RUN-351` |\n| `{T}RUN-306`, `{T}RUN-322` | `{T}RUN-352` |\n| `{T}RUN-323` | `{T}RUN-353` |"))
line(s,'ENGINE-TICK-091','Where `R` is 9 or higher,','Where `R` is 9, 10 or 11,')
line(s,'ENGINE-TICK-092','Where `R` is 9 or higher,','Where `R` is 9, 10 or 11,')
line(s,'ENGINE-RUN-274','1 to 10 and no other','1 to 10 and 12 and no other')
line(s,'ENGINE-RUN-277','at rules versions 7 to 10 and','at rules versions 7 to 10 and 12 and')
line(s,'ENGINE-RUN-351','the seven kinds of','the nine kinds of')
line(s,'ENGINE-RUN-303','is 9 or higher','is 9 or higher')
sub(d,("RULES_VERSIONS: RangeInclusive<u32> = 1..=10;","RULES_VERSIONS: [u32; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12]; // 11 names no version"),
("in code order: nine for 9 and 10,","in code order: ten for 12, nine for 9 and 10,"),
("`Some(RecordKind::Payment)` for versions 2 to 10 and `None`","`Some(RecordKind::Payment)` for versions 2 to 10 and 12 and `None`"),
("`Some(RecordKind::LimitSet)` for versions 5 to 10 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 10 alone. What version 7 adds is in §11.4, what version 9 adds in §13.4.","`Some(RecordKind::LimitSet)` for versions 5 to 10 and 12 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 10 and 12 alone. What version 7 adds is in §11.4, what version 9 adds in §13.4, what version 12 adds in §16.6."),
("for any number but 2 to 10 LEDGER `28..64`","for any number but 2 to 10 and 12 LEDGER `28..64`"),
("For any number but 1 to 10 the answers are those for 1.","For any number but 1 to 10 and 12 the answers are those for 1."),
("What they answer for 10 is in §14.4.","What they answer for 10 is in §14.4, for 12 in §16.6."),
("**A rules version that is none of 1 to 10, given to `assemble`**","**A rules version that is none of 1 to 10 and 12, given to `assemble`**"),
("The program runs the versions 1 to 10 (`NC-GYM-CARD-ENGINE-RUN-274`).","The program runs the versions 1 to 10 and 12 (`NC-GYM-CARD-ENGINE-RUN-274`)."),
("Code 8 names `Reversal` for versions 7 to 10 and no kind","Code 8 names `Reversal` for versions 7 to 10 and 12 and no kind"),
("| LEDGER | `cycle_payments` | `past_due`, reserved byte 57, `cycle_late_fee`, reserved `60..64` |\n| STATEMENT | `payments` | reserved |\n","| LEDGER | `cycle_payments` | `past_due`, `grace`, `cycle_late_fee`, reserved `60..64` |\n| STATEMENT | `payments` | `interest_sum` |\n| REFUND | `state`, `marks`, `credited_cycle`, reserved byte 51, `credited_day` | `new_part`, reserved `60..64` |\n"),
("| APPROVAL | `state`, `response`, `flags`, reserved byte 51, `hold` |","| APPROVAL | `state`, `response`, `flags`, `last_cycle`, `hold` |"),
("pub const RULES_VERSIONS: [u32; 8] = [1, 2, 3, 4, 5, 6, 10, 12];\n",""),
("pub enum RecordKind { /* 1 to 7 */ Credential = 12 }","pub enum RecordKind { /* 1 to 8 and 11 */ Credential = 12 }"),
("`RecordKind::all(12)` has the seven of version 6 and `Credential`;","`RecordKind::all(12)` has the nine of version 10 and `Credential`;"),
("- on 2 to 4 it does what it does at version 10.","- on 2 to 4 it does what it does at version 10.\n\nA `CLEARING`, a `REVERSAL` and a `REFUND` it takes as at version 10. None of them carries a number, and none gives a virtual card an amount back (`../rules/tokens-design.md` §5.4)."),
)
print(bad)

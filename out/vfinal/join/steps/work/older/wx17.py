import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
import subs; from subs import sub
R='rules/'; X=R+'stand-in-complete-examples.md'
sub(R+'stand-in-complete-design.md',('(`front-of-path-design.md` §4, `tokens-design.md` §3.1)','(`front-of-path-design.md` §2, `tokens-design.md` §3.1)'),('before anybody reads the account (`front-of-path-design.md` §3)','before anybody reads the account (`front-of-path-design.md` §5.1)'),('such a request is a dead letter (`front-of-path-design.md` §3).','such a request is a dead letter (`front-of-path-design.md` §5.1).'))
sub(R+'rules-design.md',('issuer the message is routed to; read only on `AUTH_DECIDE` |','issuer the message is routed to; read only on `AUTH_DECIDE` and, in version 17, on `LATE_ANSWER` |'),
('and 32 zero bytes from 32 (`front-of-path-design.md` §2) |','and 32 zero bytes from 32 (`front-of-path-design.md` §2); in version 17, on `LATE_ANSWER`, `answer_ms` at 16 and 44 zero bytes from 20 (`stand-in-complete-design.md` §3) |'),
('take the place of VS2, VS3, VS4 and VS6 there (`stand-in-complete-design.md` §13).','take the place of VS2, VS3, VS4 and VS6 there (`stand-in-complete-design.md` §13). In a run with `R <= 16` they are neither evaluated nor named.'))
sub(X,('`STANDIN_DAY4_COUNT = 8`.\n','`STANDIN_DAY4_COUNT = 8`, and `F = 0`.\n- Every account opens with a rate of 0. No example has a clearing in more than one part, a reversal, a refund or a `CREDENTIAL`, no request carries a presentation or a number, and a clearing has `part` 0 and `more` 0. The fields of versions 7 to 12 are not stated, but for `legs`, where 8 is the final part that such a clearing is.\n'),
('APPROVAL 8: `state` 2, `legs` 7, `flags` 1; APPROVAL 9: `state` 2, `flags` 33','APPROVAL 8: `state` 2, `legs` 15, `flags` 1; APPROVAL 9: `state` 2, `flags` 33'),
('the thirteen lines that version 6 does not have','the thirteen lines that version 12 does not have'),
('| `rules_version = 17`, the lines of version 6 and these thirteen | accepted |','| `rules_version = 17`, the lines of version 12 and these thirteen | accepted |'),
('| `rules_version = 17` and the lines of version 6 only |','| `rules_version = 17` and the lines of version 12 only |'),
('| `rules_version = 6`, the lines of version 6 and `records_late_answer = 0` at its place |','| `rules_version = 12`, the lines of version 12 and `records_late_answer = 0` at its place |'),
('| `rules_version = 6` and the lines of version 6 | accepted |','| `rules_version = 12` and the lines of version 12 | accepted |'),
('except for what this table names. Fields','except for what this table and the one after it name. Fields'),
('S43 to S45 and S66 are about version 5,','''**What version 7 adds.** A clearing of these examples is one final part, so bit 3 of `legs` stands beside bit 1. These values are larger by 8, and two records of S42 are accepted:

| Example | When | Outcome or state at version 17 |
|---|---|---|
| S27, S71 | after the clearing | APPROVAL 7: `legs` 11 |
| S29, S30, S61, S63, S69, S72 | after the clearing | APPROVAL 7: `legs` 15 |
| S49 | 1 Jan 11:00 | APPROVAL 23: `legs` 15 |
| S52 | 1 Jan 10:00 | APPROVAL 7: `legs` 14 |
| S42 | 1 Jan 09:30, `category_code` 8 | dropped: a `REVERSAL` with the same fields |
| S42 | 1 Jan 09:30, a `CLEARING` with record byte 80 = 1 | dropped: part 1 |
| S42 | 1 Jan 09:30, the state | APPROVAL 7: `legs` `4 + 32 + 2 + 8 = 46` |

S43 to S45 and S66 are about version 5,'''))
W=R+'stand-in-complete-examples-waiting.md'
s=open(subs.D+W,encoding='utf-8').read(); k=s.index('Design: `stand-in-complete-design.md` §17.'); e=s.index('**Common to all:**')
s=s[:k]+'''Design: `stand-in-complete-design.md` §11 and §17. These cases stand on the reversal (rules version 7, `approval-parts-design.md`) and on the check of how the card was presented (rules version 10, `front-of-path-design.md`). Each is to be played on models that have those rules and the ones of version 17 together, and then becomes an example of `stand-in-complete-examples.md`. Until then no requirement line and no test cites one.

**How far each is checked.** T1 to T6 have no stand-in. The model of version 7 gives their values. T7 to T14 and U1 were worked out by hand from the requirement lines.

'''+s[e:]
open(subs.D+W,'w',encoding='utf-8').write(s)
print('bad',subs.bad)

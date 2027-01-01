import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
G,GS='engine/engine-design.md','engine/engine-specs.md'
# the version lists
def lists(f):
    p=subs.D+f; t=open(p).read(); n=0
    for a,b in ((r'10 or 12\b(?! or higher)','10, 12 or 17'),(r'10 and 12\b','10, 12 and 17')):
        t,k=re.subn(a,b,t); n+=k
    open(p,'w').write(t); print(f,n,'lists')
lists(G); lists(GS)
sub(G,
('[u32; 11] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12]; // 11 names no version','[u32; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17]; // 11 and 13 to 16 name no version'),
('in code order: ten for 12,','in code order: eleven for 17, ten for 12,'),
('what version 12 adds in §16.6.','what version 12 adds in §16.6, what version 17 adds in §21.'),
('9 (§13), 10 (§14) and 12 (§16) stand at the end','9 (§13), 10 (§14), 12 (§16) and 17 (§21) stand at the end'),
('(`NC-GYM-CARD-ENGINE-OPS-079`), and so has one of version 17, whose differences are in §21. It differs','(`NC-GYM-CARD-ENGINE-OPS-079`). It differs'),
('and settlement ends those whose last month is over.\n\n## 3.','and settlement ends those whose last month is over.\n\nA run of version 17 is as one of version 12, but for what §21 says: a record kind brings the late answer of an issuer, `card.network` keeps the day of a block in the three high bits of a byte it owns, and settlement moves the block on and compares it at its end.\n\n## 3.'),
("A run at `R >= 17` has the chain, the partitions and the masks of version 6. The rules are those of `../rules/stand-in-complete-design.md`; this section says which operator does which part. Everything above that speaks of version 6 holds as well, except where a line below takes its place: the lines of `engine-specs.md` that end at 16.",
 "A run at `R >= 17` has the chain, the partitions, the masks and the scratch bytes of version 12 (`NC-GYM-CARD-ENGINE-OPS-211` to `NC-GYM-CARD-ENGINE-OPS-213`). The rules are those of `../rules/stand-in-complete-design.md`; this section says which operator does which part. Everything above that holds at version 12 holds as well, except where a line below takes its place: the lines of `engine-specs.md` that end at 16."),
('every other kind has at `R = 17` the verdict of version 6 (`NC-GYM-CARD-ENGINE-OPS-352`)','every other kind has at `R = 17` the verdict of version 12 (`NC-GYM-CARD-ENGINE-OPS-352`)'),
('does for every other record what it does at `R = 5` (`NC-GYM-CARD-ENGINE-OPS-360`)','does for every other record what it does at `R = 12` (`NC-GYM-CARD-ENGINE-OPS-360`)'),
('The value it leaves in `op_scratch[1]` has the meanings of §3.2 (`NC-GYM-CARD-ENGINE-OPS-354`).','The value it leaves in `op_scratch[1]` has the meanings of §16.3 (`NC-GYM-CARD-ENGINE-OPS-354`): 6 for a token that is not good, 4 for a virtual card with a late issuer. A leg with the note 6 opens, counts and marks nothing, in time as well, because the network has answered it itself; it raises `network_next` alone.'),
('and then the block (`NC-GYM-CARD-ENGINE-TICK-221`). At `R >= 17` it writes these bytes beside those of §4.3 at `R >= 5` (`NC-GYM-CARD-ENGINE-TICK-223`):','and then the block (`NC-GYM-CARD-ENGINE-TICK-221`). The approvals, the refunds, the interest and the numbers it settles as at version 12. At `R >= 17` it writes these bytes beside those that it writes at `R = 12` (`NC-GYM-CARD-ENGINE-TICK-223`):'),
('Without a block, a 6 and a 12 in the table it leaves the table that it leaves at version 6 (`NC-GYM-CARD-ENGINE-TICK-224`).','Without a block, a 6 and a 12 in the table it leaves the table that it leaves at version 12 (`NC-GYM-CARD-ENGINE-TICK-224`).'),
('The handler reads bytes of `card.network` here, which it does not at version 6.','The handler reads the block of `card.network` here, which it does not at version 12.'),
('one with `response` 6 is due when a report has taken effect (`NC-GYM-CARD-ENGINE-SETTLE-265`).','one with `response` 6 is due when a report has taken effect (`NC-GYM-CARD-ENGINE-SETTLE-265`). Every other approval and every refund is noted and due as at version 12 (`NC-GYM-CARD-ENGINE-SETTLE-266`), so a part or a reversal of an approval by the network makes it due as it does there.'),
('are refused as for the four of version 6','are refused as for the four of version 6') if False else ('**`--apply-rules`.** A run under a version 17 manifest','**Interface.** `RecordKind::all(17)` has the ten kinds of version 12 and `LateAnswer` (code 17, name `LATE_ANSWER`, addressed to `SlotKind::Auth`), which code 17 names at no lower version (`NC-GYM-CARD-ENGINE-RUN-447`). `fields`, `field`, `reserved` and `byte_name` know `block_first` and `standin_breaks` at version 17 and call their bytes reserved below it (`NC-GYM-CARD-ENGINE-RUN-448`). `RunConstants::new` accepts for version 17 what it accepts for version 12, but for the six new values (`NC-GYM-CARD-ENGINE-RUN-449`).\n\n**`--apply-rules`.** A run under a version 17 manifest'),
)
# older lines
T='NC-GYM-CARD-ENGINE-'
for i in ('OPS-214','OPS-217','OPS-218','TICK-131'): line(GS,'ENGINE-'+i,'Where `R` is 12 or higher','Where `R` is 12 to 16')
line(GS,'ENGINE-SETTLE-161','Where `R` is 10 or higher','Where `R` is 10 to 16')
line(GS,'ENGINE-RUN-353','with `R` = 12 exactly','with `R` = 12 exactly') if False else None
# version 17
sub(GS,('Where an older line of this file lists rules versions by number and its list ends with 6, 17 is in the list as well: "none of 1, 2, 3, 4, 5 and 6" is none of these and 17. A line that names 6 alone, or that ends at 16, says nothing of 17.',
'''Design: `engine-design.md` §21. *Token*, *virtual card* and *good* are the words of `../rules/tokens-design.md` §1 and §5.1. A line above that says "where `R` is 12 or higher", or the same of a lower version, holds at 17 as well. These lines end at `R` = 16:

| Line | Its counterpart where `R` is 17 or higher |
|---|---|
| `NC-GYM-CARD-ENGINE-OPS-092` | `NC-GYM-CARD-ENGINE-OPS-364` |
| `NC-GYM-CARD-ENGINE-OPS-095` | `NC-GYM-CARD-ENGINE-OPS-359`, `NC-GYM-CARD-ENGINE-OPS-360` |
| `NC-GYM-CARD-ENGINE-OPS-098` | `NC-GYM-CARD-ENGINE-OPS-365` |
| `NC-GYM-CARD-ENGINE-OPS-214` | `NC-GYM-CARD-ENGINE-OPS-351`, `NC-GYM-CARD-ENGINE-OPS-352` |
| `NC-GYM-CARD-ENGINE-OPS-217` | `NC-GYM-CARD-ENGINE-OPS-354` |
| `NC-GYM-CARD-ENGINE-OPS-218` | `NC-GYM-CARD-ENGINE-OPS-355` |
| `NC-GYM-CARD-ENGINE-TICK-040` | `NC-GYM-CARD-ENGINE-TICK-222` |
| `NC-GYM-CARD-ENGINE-TICK-044` | `NC-GYM-CARD-ENGINE-TICK-221`, `NC-GYM-CARD-ENGINE-TICK-224` |
| `NC-GYM-CARD-ENGINE-TICK-131` | `NC-GYM-CARD-ENGINE-TICK-221`, `NC-GYM-CARD-ENGINE-TICK-223`, `NC-GYM-CARD-ENGINE-TICK-224` |
| `NC-GYM-CARD-ENGINE-SETTLE-090` | `NC-GYM-CARD-ENGINE-SETTLE-265` |
| `NC-GYM-CARD-ENGINE-SETTLE-161` | `NC-GYM-CARD-ENGINE-SETTLE-264` to `NC-GYM-CARD-ENGINE-SETTLE-266` |'''))
line(GS,'ENGINE-OPS-352','that it returns at `R` = 6','that it returns at `R` = 12')
line(GS,'ENGINE-OPS-354',"when an `AUTH_DECIDE` leg carries the issuer that holds the account it names and is late, `card.network` shall set `op_scratch[1]` to 3 where the network approves it by `../rules/stand-in-complete-design.md` §5.1 and to 4 where the network declines it.",
"when `card.network` receives an `AUTH_DECIDE` leg that carries the issuer that holds the account it names, it shall set `op_scratch[1]` to 6 where the leg carries a token that is not good, in time and late; otherwise to 1 where it is in time; and otherwise to 4 where the leg carries a virtual card, and to 3 or 4 where the network approves or declines the request by `../rules/stand-in-complete-design.md` §5.1.")
line(GS,'ENGINE-OPS-355',"it shall change bytes `32..40` of the addressed AUTH slot exactly as `../rules/stand-in-complete-design.md` §5.1 and §5.2 prescribe.","it shall leave `token_1` and `token_2` unchanged and change bytes `32..40` of the addressed AUTH slot exactly as `../rules/stand-in-complete-design.md` §5.1 and §5.2 prescribe, where a leg for which it sets `op_scratch[1]` to 6 raises `network_next` at most.")
line(GS,'ENGINE-OPS-360','that it writes at `R` = 5 for','that it writes at `R` = 12 for')
line(GS,'ENGINE-TICK-221',"exactly as `rules-design.md` §6 together with `../rules/approval-life-design.md` §5, `../rules/mid-year-rule-design.md` §6 and `../rules/stand-in-complete-design.md` §6 and §10 prescribe",
"exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-091` names prescribe together with `../rules/tokens-design.md` §4.3 and, before those that it contradicts, `../rules/stand-in-complete-design.md` §6 and §10,")
line(GS,'ENGINE-TICK-223',"those that `NC-GYM-CARD-ENGINE-TICK-024` names for `R` = 4, bytes `42..44`, `32..36` and 38 of AUTH slots, bytes `28..30`","those that `NC-GYM-CARD-ENGINE-TICK-092` names for `R` = 9, the state in `token_1`, `token_2` and `card_word` of AUTH slots, bytes `28..30`")
line(GS,'ENGINE-TICK-224','that it leaves at `R` = 6 for','that it leaves at `R` = 12 for')
sub(GS,("- [ ] **NC-GYM-CARD-ENGINE-RUN-441** —","- [ ] **NC-GYM-CARD-ENGINE-SETTLE-266** — Where `R` is 17 or higher, a REFUND slot shall be noted, and an approval whose log entry and `response` are neither 6 nor 12 be noted and be due, exactly when it is at `R` = 12.\n- [ ] **NC-GYM-CARD-ENGINE-RUN-441** —"))
p=subs.D+GS; t=open(p).read().rstrip('\n')
t+='''
- [ ] **NC-GYM-CARD-ENGINE-RUN-447** — `RecordKind::all(17)` shall return the ten kinds of `RecordKind::all(12)` and after them `LateAnswer`, and `RecordKind::from_code` give `Some(RecordKind::LateAnswer)` for code 17 at rules version 17 and `None` for it at every rules version below 17, and for every other code at 17 what it gives at 12.
- [ ] **NC-GYM-CARD-ENGINE-RUN-448** — `wire::fields`, `wire::field`, `wire::reserved` and `wire::byte_name` shall give bytes `28..30` of a LEDGER slot as the field `block_first` and bytes `32..36` of the WORLD slot as the field `standin_breaks` at rules version 17 and as reserved bytes at every rules version below 17, and every other byte at 17 as at 12.
- [ ] **NC-GYM-CARD-ENGINE-RUN-449** — `RunConstants::new` shall accept parameters with `R` = 17 exactly when it accepts them with `R` = 12 and `../rules/stand-in-complete-design.md` §2 accepts the ten parameters of stand-in.
'''
open(p,'w').write(t)
subs.done() if hasattr(subs,'done') else None

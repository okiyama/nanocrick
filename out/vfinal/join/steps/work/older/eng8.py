import re
R='/tmp/claude-1000/s/932045526554/scratchpad/join/line8/docs/intent/gym/card-year/'
def head(s):   # keep the line's side of each conflict; returns blocks for checks
    return re.sub(r'^<<<<<<< [^\n]*\n(.*?)^\|{7}[^\n]*\n.*?^>>>>>>> [^\n]*\n',r'\1',s,flags=re.M|re.S)
def ed(p,*ab):
    s=head(open(R+p,encoding='utf-8').read())
    for a,b in ab:
        assert s.count(a)==1,(p,s.count(a),a[:90]); s=s.replace(a,b)
    open(R+p,'w',encoding='utf-8').write(s)
ed('engine/engine-specs.md',
 ('A line that names no value of `R` holds for all seven.','A line that names no value of `R` holds for all eight.'),
 ('**NC-GYM-CARD-ENGINE-TICK-039** — Where `R` is 6 or higher, when','**NC-GYM-CARD-ENGINE-TICK-039** — Where `R` is 6 or 7, when'),
 ('and, where `R` is 7 or higher, `../rules/approval-parts-design.md` §7 prescribe','and, where `R` is 7, `../rules/approval-parts-design.md` §7 prescribe'),
 ('**NC-GYM-CARD-ENGINE-TICK-043** — Where `R` is 6 or higher,','**NC-GYM-CARD-ENGINE-TICK-043** — Where `R` is 6 or 7,'),
 ('`RULES_VERSIONS` of module `wire` shall hold the numbers 1 to 7 and no other.','`RULES_VERSIONS` of module `wire` shall hold the numbers 1 to 8 and no other.'),
 ('for code 8 at rules version 7 and `None`','for code 8 at rules versions 7 and 8 and `None`'),
 ('`../rules/mid-year-rule-design.md` §6, `../rules/approval-parts-design.md` §7 and `../rules/interest-design.md` §6 prescribe','`../rules/mid-year-rule-design.md` §6, `../rules/stand-in-design.md` §6, `../rules/approval-parts-design.md` §7 and `../rules/interest-design.md` §6 prescribe'),
 ('those that it may change at `R` = 7 (`NC-GYM-CARD-ENGINE-TICK-024`, bytes `42..44` of AUTH slots) and','those that it may change at `R` = 7 (`NC-GYM-CARD-ENGINE-TICK-043`) and'),
 ('with `32..40` and `46..64` as the reserved ranges of AUTH','with `39..40` and `46..64` as the reserved ranges of AUTH'),
)
ed('engine/engine-design.md',
 ('| | `R = 1` | `R = 2` | `R = 3` | `R = 4` | `R = 5` | `R = 6` | `R = 7` |\n|---|---|---|---|---|---|---|---|','| | `R = 1` | `R = 2` | `R = 3` | `R = 4` | `R = 5` | `R = 6` | `R = 7` | `R = 8` |\n|---|---|---|---|---|---|---|---|---|'),
 ('the others keep names, masks and scratch | as at 5 | as at 5 |','the others keep names, masks and scratch | as at 5 | as at 5 | as at 5 |'),
 ('and lets a clearing name its part (§11.1) |','and lets a clearing name its part (§11.1) | as at 7, and lets an opening bring a rate (§12.1) |'),
 ('within limits it counts on AUTH `32..39` (§3.2) | as at 6 |','within limits it counts on AUTH `32..39` (§3.2) | as at 6 | as at 6 |'),
 ('notes its result for the issuer (§3.5) | as at 5 | as at 6 |','notes its result for the issuer (§3.5) | as at 5 | as at 6 | as at 6 |'),
 ('as at 6, and takes parts and reversals (§11.1) |','as at 6, and takes parts and reversals (§11.1) | as at 7, and keeps the rate of an opening (§12.1) |'),
 ('releases what is left or taken back (§11.2) |','releases what is left or taken back (§11.2) | as at 7, and adds up the balance of each closed day and charges interest at a cycle close (§12.2) |'),
 ('A run of version 7 has the chain, names, masks and scratch of version 6. `card.edge`, `card.issuer` and settlement do more in it; §11 has all of it.','A run of version 7 has the chain, names, masks and scratch of version 6. `card.edge`, `card.issuer` and settlement do more in it; §11 has all of it. The same holds of a run of version 8 beside one of version 7, with §12.'),
 ('RangeInclusive<u32> = 1..=7;','RangeInclusive<u32> = 1..=8;'),
 ('in code order: eight for 7, seven for 6,','in code order: eight for 7 and 8, seven for 6,'),
 ('for versions 2 to 7 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 7 alone, code 7 `Some(RecordKind::Advice)` for versions 6 and 7 alone.','for versions 2 to 8 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 8 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 8 alone.'),
 ('The layouts of the first and the last do not depend on the version; that of `LegPayload` does in one field (*Kinds*, above).','The layout of the last does not depend on the version. That of `LegPayload` does in one field (*Kinds*, above), and that of `AccountOpenPayload` in the rate, whose two bytes are reserved below version 8 (§12.3).'),
 ('For any number but 1 to 7 the answers are those for 1.','For any number but 1 to 8 the answers are those for 1.'),
 ('**A rules version that is none of 1 to 7, given to','**A rules version that is none of 1 to 8, given to'),
 ('The program runs the versions 1 to 7 (`NC-GYM-CARD-ENGINE-RUN-274`).','The program runs the versions 1 to 8 (`NC-GYM-CARD-ENGINE-RUN-274`).'),
 ('Code 8 names `Reversal` for version 7 and no kind for any other number','Code 8 names `Reversal` for versions 7 and 8 and no kind for any other number'),
 ('`RecordKind::all(7)` holds the seven kinds of version 6 and `Reversal`.','`RecordKind::all` holds for both the seven kinds of version 6 and `Reversal`.'),
 ('looks for a `CLEARING` at version 7 at payload bytes 18 to 63','looks for a `CLEARING` from version 7 on at payload bytes 18 to 63'),
 ('A full scan at every TICK of version 7 |','A full scan at every TICK from version 7 on |'),
 ('are those of version 5 and 7, and nothing is asked','are those of version 7, and nothing is asked'),
 ('- **Every account on every closed day.** The addition reads LEDGER, AUTH and the last statement of the account, and no approval.','- **Every account on every closed day.** The addition reads LEDGER and the last statement of the account, and no approval. What the issuer or the network approved it: a posted purchase is in the balance.') if False else ('A step visits the approvals that it visits at version 7,','A step visits the approvals that it visits at version 7, those of the network included,'),
 ('impl<S: SlotRead> AuthSlot<S> { pub fn rate(&self) -> u16; }                 // 6','impl<S: SlotRead> AccountOpenPayload<S> { pub fn rate(&self) -> u16; }       // 2\nimpl<S: SlotRead> AuthSlot<S> { pub fn rate(&self) -> u16; }                 // 6'),
 ('- **Slots.** `fields`, `field`, `reserved` and `byte_name` know the four new fields','- **Payload.** From version 8 on `reserved_is_zero()` of an `AccountOpenPayload` looks at payload byte 1 and at 4 to 63, and `card.edge` judges the rate between them.\n- **Slots.** `fields`, `field`, `reserved` and `byte_name` know the four new fields'),
)

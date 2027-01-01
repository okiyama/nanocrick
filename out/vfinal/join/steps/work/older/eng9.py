import re
R='docs/intent/gym/card-year/'
def side(t,first='o'):            # settle every conflict with the line's side
    return re.sub(r'<<<<<<< HEAD\n(.*?)\|\|\|\|\|\|\| .*?\n.*?=======\n.*?>>>>>>> [^\n]*\n',r'\1',t,flags=re.S)
def sub(f,prs,conf=True):
    s=open(R+f,encoding='utf-8').read(); s=side(s) if conf else s
    for a,b in prs:
        if s.count(a)!=1: print('!!',f,s.count(a),a[:110]); continue
        s=s.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(s)
P='NC-GYM-CARD-ENGINE-'
# --- decisions
sub('decisions/regulation-z-gaps.md',[("**What would reopen it**\n\n- A second rate or another kind of fee lands.","**What would reopen it**\n\n- A payout of credit balances is asked for. Merchant refunds (`../rules/refunds-design.md`) make a credit balance more common, since a purchase that was paid for comes back; the choice for gap 2 stays, and a payout is a money flow of its own.\n- A second rate or another kind of fee lands.")])
sub('decisions/year-change.md',[("| Interest (rules version 8) | no | Accounts, statements and sums of days before the change lack what the first charge is computed from |\n","| Interest (rules version 8) | no | Accounts, statements and sums of days before the change lack what the first charge is computed from |\n| Merchant refunds (rules version 9) | no | The table has further slots, so a savepoint of another version does not fit it, and an approval lacks the cycle in which it was last posted |\n")],False)
# --- specs
sp=open(R+'engine/engine-specs.md',encoding='utf-8').read()
sub('engine/engine-specs.md',[
 ("1, 2, 3, 4, 5, 6, 7 or 8: that of the manifest","1, 2, 3, 4, 5, 6, 7, 8 or 9: that of the manifest"),
 ("A line that names no value of `R` holds for all eight.","A line that names no value of `R` holds for all nine."),
 ("and *rest* is used as in `../rules/approval-parts-design.md` §2. ","and *rest* is used as in `../rules/approval-parts-design.md` §2. `REFUND` is the record kind with `category_code` 11 in a run with `R` 9; in a run with a lower `R` that code names no record kind. `F` is the run parameter of `../rules/refunds-design.md` §3, which a run with `R` 9 takes from the line `refunds_per_account`. "),
 ("`HOLD_DAYS`, the four parameters of stand-in, `C` or `RUN_TAG`, except","`HOLD_DAYS`, the four parameters of stand-in, `F`, `C` or `RUN_TAG`, except"),
 (P+"TICK-062** — Where `R` is 7 or higher, `Settlement`",P+"TICK-062** — Where `R` is 7 or 8, `Settlement`"),
 ("`RULES_VERSIONS` of module `wire` shall hold the numbers 1 to 8 and no other.","`RULES_VERSIONS` of module `wire` shall hold the numbers 1 to 9 and no other."),
 ("for code 8 at rules versions 7 and 8 and `None`","for code 8 at rules versions 7, 8 and 9 and `None`"),
 (P+"OPS-132** — Where `R` is 8 or higher, the operators",P+"OPS-132** — Where `R` is 8, the operators"),
 (P+"TICK-071** — Where `R` is 8 or higher, when",P+"TICK-071** — Where `R` is 8, when"),
 (P+"TICK-072** — Where `R` is 8 or higher, `Settlement`",P+"TICK-072** — Where `R` is 8, `Settlement`"),
 (P+"TICK-074** — Where `R` is 8 or higher, when",P+"TICK-074** — Where `R` is 8, when"),
 ("that they return and write at `R` = 7 for the same record and the same slots.\n- [ ] **"+P+"OPS-153","that they return and write at `R` = 8 for the same record and the same slots.\n- [ ] **"+P+"OPS-153"),
 ("`Settlement` shall leave the table that the order and the rules of `../rules/refunds-design.md` §7 give.","`Settlement` shall leave the slot table exactly as the documents that `"+P+"TICK-071` names prescribe together with `../rules/refunds-design.md` §7 and §11, whose order and rules go before theirs, for the TICK's `timestamp_ns` and the run constants; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table."),
 ("shall change no byte outside those that `"+P+"TICK-036` names for `R` = 7, bytes `32..36`","shall change no byte outside those that `"+P+"TICK-072` names for `R` = 8, bytes `32..36`"),
 ("set `flags` of the new statement to 1 (`PAST_DUE`) and its `late_fee` to 2,000, because the due test of a day comes before its cycle close.","set `flags` of the new statement to 3 (`PAST_DUE` and `NO_GRACE`) and its `late_fee` to 2,000, because the due test and the full-balance test of a day come before its cycle close."),
 ("and to 65,535 where that required amount is 65,536 or 4,294,967,295 and `LATE_FEE_FIRST` is 65,535.\n","and to 65,535 where that required amount is 65,536 or 4,294,967,295 and `LATE_FEE_FIRST` is 65,535.\n- [ ] **"+P+"TICK-097** — Where `R` is 9 or higher, when a step that does not end at 00:00 UTC posts an amount to an approval, credits a refund that names the approval and closes a day, `Settlement` shall leave out of the day's addition to `LEDGER.interest_sum`, on behalf of the approval, the lesser of that amount and its `last_cycle_posted` after the step's postings less the `new_part` of every refund credited in the current cycle that names it, and only that.\n"),
 ("`None` for the codes 7, 9 and 10 at version 9, and for the codes 1 to 6 and 8 at version 9 what it gives at version 7.","`None` for the codes 9 and 10 at version 9, and for the codes 1 to 8 at version 9 what it gives at version 8."),
 ("and for each slot below them what it gives at version 7.","and for each slot below them what it gives at version 8."),
 ("shall answer at rules version 9 for APPROVAL as at version 7 with the fields `last_cycle_posted`","shall answer at rules version 9 for APPROVAL as at version 8 with the fields `last_cycle_posted`"),
 ("and for every other kind of slot as at rules version 7.\n- [ ] **"+P+"RUN-307","and for every other kind of slot as at rules version 8.\n- [ ] **"+P+"RUN-307"),
])
# --- design
c8=lambda t:t
sub('engine/engine-design.md',[
 ("| `R = 7` | `R = 8` |\n|---|---|---|---|---|---|---|---|---|\n","| `R = 7` | `R = 8` | `R = 9` |\n|---|---|---|---|---|---|---|---|---|---|\n"),
 ("| as at 5 | as at 5 | as at 5 |\n","| as at 5 | as at 5 | as at 5 | as at 5 |\n"),
 ("as at 7, and lets an opening bring a rate (§12.1) |","as at 7, and lets an opening bring a rate (§12.1) | as at 8, and checks 11 as a `REFUND` (§13.1) |"),
 ("within limits it counts on AUTH `32..39` (§3.2) | as at 6 | as at 6 |","within limits it counts on AUTH `32..39` (§3.2) | as at 6 | as at 6 | as at 6 |"),
 ("notes its result for the issuer (§3.5) | as at 5 | as at 6 | as at 6 |","notes its result for the issuer (§3.5) | as at 5 | as at 6 | as at 6 | as at 6 |"),
 ("as at 7, and keeps the rate of an opening (§12.1) |","as at 7, and keeps the rate of an opening (§12.1) | as at 8, and takes refunds (§13.1) |"),
 ("charges interest at a cycle close (§12.2) |","charges interest at a cycle close (§12.2) | as at 8, and credits the refunds that wait and notes the cycle of each posting (§13.2) |"),
 ("The same holds of a run of version 8 beside one of version 7, with §12.","The same holds of a run of version 8 beside one of version 7, with §12, and of a run of version 9 beside one of version 8, with §13."),
 ("RangeInclusive<u32> = 1..=8;","RangeInclusive<u32> = 1..=9;"),
 ("for versions 2 to 8 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 8 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 8 alone. What version 7 adds is in §11.4.","for versions 2 to 9 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 9 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 9 alone. What version 7 adds is in §11.4, what version 9 adds in §13.4."),
 ("that is none of 1 to 8, given to `assemble`**","that is none of 1 to 9, given to `assemble`**"),
 ("The lines of versions 7 (§11) and 8 (§12) stand","The lines of versions 7 (§11), 8 (§12) and 9 (§13) stand"),
 ("The program runs the versions 1 to 8 (`","The program runs the versions 1 to 9 (`"),
 ("Code 8 names `Reversal` for versions 7 and 8 and no kind","Code 8 names `Reversal` for versions 7, 8 and 9 and no kind"),
 ("`RecordKind::all` holds for both the seven kinds of version 6 and `Reversal`.","`RecordKind::all` holds for 7 and 8 the seven kinds of version 6 and `Reversal`."),
 ("is one whose `params.rules` is `Rules::of(8)`, for example","is one whose `params.rules` is `Rules::of(10)`, for example"),
 ("For any number but 1 to 8 the answers are those for 1.","For any number but 1 to 9 the answers are those for 1."),
 ("and for 8 as for 7, but for the four fields of interest (§12.3).","for 8 as for 7, but for the four fields of interest (§12.3), and for 9 as for 8, but for the REFUND slot and two fields of APPROVAL (§13.4)."),
 ("The chain, the partitions, the masks and the scratch bytes are those of versions 5 and 7, and nothing is asked of the engine. A manifest that names 6 or 8 is refused.","The chain, the partitions, the masks and the scratch bytes are those of version 8, and nothing is asked of the engine."),
 ("For every other kind the four do what they do at `R = 7` (`"+P+"OPS-152`)","For every other kind the four do what they do at `R = 8` (`"+P+"OPS-152`)"),
 ("A step follows `../rules/refunds-design.md` §7 (`"+P+"TICK-091`). It writes these bytes beside those of version 7 and no other","A step follows `../rules/refunds-design.md` §7, and §11 there where it charges interest (`"+P+"TICK-091`). It writes these bytes beside those of version 8 and no other"),
 ("APPROVAL `32..36` lies in the mask of `card.network`, which writes nothing there.","APPROVAL `32..36` lies in the mask of `card.network`, which writes there on AUTH and LEDGER slots alone."),
 ("The two fields of the approval are written where `d` is added to `posted`.\n","The two fields of the approval are written where `d` is added to `posted`.\n- **What is fresh.** At version 8 it is the sum of these amounts (§12.2). At version 9 a refund that the same step credits can have taken back a part of one, so the sum is formed after the refunds are credited, from the lesser of `d` and `last_cycle_posted` less the new parts of the cycle's refunds of that approval (`"+P+"TICK-097`). A day's addition of a free cycle and the full-balance test read the account's refunds of the current cycle as well (`../rules/refunds-design.md` §11).\n"),
 ("Code 11 names `Refund` at version 9, codes 7, 9 and 10 no kind (`"+P+"RUN-304`). `RecordKind::all(9)` holds the seven kinds of version 7 and `Refund`.","Code 11 names `Refund` at version 9, codes 9 and 10 no kind (`"+P+"RUN-304`). `RecordKind::all(9)` holds the eight kinds of version 8 and `Refund`."),
 ("pub enum RecordKind { /* 1 to 6, 8 */ Refund = 11 }","pub enum RecordKind { /* 1 to 8 */ Refund = 11 }"),
 ("/// The kinds of a rules version in code order: eight for 7 and 8, seven for 6, six for 5, five for 2 to 4, for 7 and 9 also those of §11.4 and §13.4, the first four for any other number.","/// The kinds of a rules version in code order: nine for 9, eight for 7 and 8, seven for 6, six for 5, five for 2 to 4, the first four for any other number."),
])

import re
R='docs/intent/gym/card-year/'
def side(t): return re.sub(r'<<<<<<< HEAD\n(.*?)\|\|\|\|\|\|\| .*?\n.*?=======\n.*?>>>>>>> [^\n]*\n',r'\1',t,flags=re.S)
def sub(f,prs):
    s=side(open(R+f,encoding='utf-8').read())
    for a,b in prs:
        if s.count(a)!=1: print('!!',f,s.count(a),a[:130]); continue
        s=s.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(s)
P='NC-GYM-CARD-ENGINE-'
sub('card-year-design.md',[
 ("no document retrieved and no SHA-256 obtained, but for the Mastercard rules. The rules named above were read as text","no document retrieved and no SHA-256 obtained, but for the three RFCs and the W3C draft on payment confirmation, opened on 2026-12-30, and for the Mastercard rules. The rules named above were read as text"),
])
sub('decisions/year-change.md',[("so a savepoint of another version does not fit it, and an approval lacks the cycle in which it was last posted |\n","so a savepoint of another version does not fit it, and an approval lacks the cycle in which it was last posted |\n| How a card was presented (rules version 10) | no | An approval from before the change has a record leg and no presentation, which no rule of version 10 gives a meaning |\n")])
sub('engine/engine-specs.md',[
 ("1, 2, 3, 4, 5, 6, 7, 8 or 9: that of the manifest","1, 2, 3, 4, 5, 6, 7, 8, 9 or 10: that of the manifest"),
 ("A line that names no value of `R` holds for all nine.","A line that names no value of `R` holds for all ten."),
 ("with `category_code` 11 in a run with `R` 9; in a run","with `category_code` 11 in a run with `R` 9 or higher; in a run"),
 ("§3, which a run with `R` 9 takes from the line `refunds_per_account`","§3, which a run with `R` 9 or higher takes from the line `refunds_per_account`"),
 ("shall hold the numbers 1 to 9 and no other.","shall hold the numbers 1 to 10 and no other."),
 ("for code 8 at rules versions 7, 8 and 9 and `None`","for code 8 at rules versions 7 to 10 and `None`"),
 (P+"OPS-152** — Where `R` is 9 or higher,",P+"OPS-152** — Where `R` is 9,"),
 ("If `RunConstants::new` is given parameters with `R` 9 and a `refunds_per_account`","If `RunConstants::new` is given parameters with `R` 9 or higher and a `refunds_per_account`"),
 ("If `RunConstants::new` is given parameters with `R` 9 for which","If `RunConstants::new` is given parameters with `R` 9 or higher for which"),
 ("If the rules version of `ingress.manifest` is 9 and its `refunds_most_per_account`","If the rules version of `ingress.manifest` is 9 or higher and its `refunds_most_per_account`"),
 ("`RunConstants::locate` shall give at rules version 9 for each slot","`RunConstants::locate` shall give from rules version 9 on for each slot"),
 ("names, order and slot masks that it has at `R` = 6, and","names, order and slot masks that it has at `R` = 9, and"),
 ("and for every other data record the verdict that it returns at `R` = 6.","and for every other data record the verdict that it returns at `R` = 9."),
 ("and write the slot bytes and the scratch byte that it returns and writes at `R` = 6 for the same slot","and write the slot bytes and the scratch byte that it returns and writes at `R` = 9 for the same slot"),
 ("every byte of the slot table as it leaves it at `R` = 6 for the same table","every byte of the slot table as it leaves it at `R` = 9 for the same table"),
 (P+"SETTLE-161** — Where `R` is 10 or higher, an approval shall be noted, and be due, exactly when it is at `R` = 6.",P+"SETTLE-161** — Where `R` is 10 or higher, an approval shall be noted, and be due, and a REFUND slot be noted, exactly when it is at `R` = 9."),
 ("`RecordKind::all(10)` shall return the seven kinds of `RecordKind::all(6)`, and `RecordKind::from_code` give for every code at rules version 10 what it gives at 6.","`RecordKind::all(10)` shall return the nine kinds of `RecordKind::all(9)`, and `RecordKind::from_code` give for every code at rules version 10 what it gives at 9."),
 ("at every rules version below 10, and every other byte at 10 as at 6.","at every rules version below 10, and every other byte at 10 as at 9."),
 ("with `R` = 10 exactly when it accepts them with `R` = 6, and","with `R` = 10 exactly when it accepts them with `R` = 9, and"),
])
sub('engine/engine-design.md',[
 ("| `R = 8` | `R = 9` |\n|---|---|---|---|---|---|---|---|---|---|\n","| `R = 8` | `R = 9` | `R = 10` |\n|---|---|---|---|---|---|---|---|---|---|---|\n"),
 ("RangeInclusive<u32> = 1..=9;","RangeInclusive<u32> = 1..=10;"),
 ("for versions 2 to 9 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 9 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 9 alone.","for versions 2 to 10 and `None` for any other number, code 6 `Some(RecordKind::LimitSet)` for versions 5 to 10 alone, code 7 `Some(RecordKind::Advice)` for versions 6 to 10 alone."),
 ("that is none of 1 to 9, given to `assemble`**","that is none of 1 to 10, given to `assemble`**"),
 ("The lines of versions 7 (§11), 8 (§12) and 9 (§13) stand","The lines of versions 7 (§11), 8 (§12), 9 (§13) and 10 (§14) stand"),
 ("The program runs the versions 1 to 9 (`","The program runs the versions 1 to 10 (`"),
 ("Code 8 names `Reversal` for versions 7, 8 and 9 and no kind","Code 8 names `Reversal` for versions 7 to 10 and no kind"),
 ("`params.rules` is `Rules::of(10)`, for example","`params.rules` is `Rules::of(11)`, for example"),
 ("For any number but 1 to 9 the answers are those for 1.","For any number but 1 to 10 the answers are those for 1."),
 ("but for the REFUND slot and two fields of APPROVAL (§13.4).","but for the REFUND slot and two fields of APPROVAL (§13.4). What they answer for 10 is in §14.4."),
 ("/// The kinds of a rules version in code order: nine for 9,","/// The kinds of a rules version in code order: nine for 9 and 10,"),
 ("at `R = 9` `F` stands directly after `N` (§13.4).","from `R = 9` on `F` stands directly after `N` (§13.4)."),
 ("Code 11 names `Refund` at version 9, codes 9 and 10 no kind","Code 11 names `Refund` from version 9 on, codes 9 and 10 no kind"),
 ("for the slots after the approvals at version 9 and at no other","for the slots after the approvals from version 9 on and at no other"),
 ("The table ends at version 6. A run of version 10 is as in its last column, but for what §14 says:","A run of version 10 is as one of version 9, but for what §14 says:"),
 (" What §2 to §5 say of `R = 6` holds at 10 too, with that difference.",""),
 ("and the interface to the engine that a run of version 6 has.","and the interface to the engine that a run of version 9 has."),
 ("the rest of the chain is declared as at version 6 (","the rest of the chain is declared as at version 9 ("),
 ("treat an `AUTH_DECIDE` as they do at version 6**","treat an `AUTH_DECIDE` as they do at version 9**"),
 ("pub const RULES_VERSIONS: [u32; 7] = [1, 2, 3, 4, 5, 6, 10]; // a list, since versions are left out\n",""),
 ("- **Versions.** The versions a program knows are a list with gaps. What is asked of a version is `R >= 10`, never a position in the list. The kinds of version 10 are the seven of version 6 (","- **Kinds.** The kinds of version 10 are the nine of version 9 ("),
 ("- **Response codes** are those of version 6.","- **Response codes** are those of version 9."),
 ("Version 10 has the parameters of version 6 and refuses the same values","Version 10 has the parameters of version 9 and refuses the same values"),
])
p=R+'engine/engine-design.md'; L=open(p,encoding='utf-8').read().split('\n')
i=next(k for k,l in enumerate(L) if '| `R = 9` | `R = 10` |' in l)
add={'Chain':'as at 5, and `card.edge` has a scratch byte (§14.1)','`card.edge`':'as at 9, and judges how the card was presented (§14.1)','`card.network`':'as at 6','`card.limit`':'as at 6','`card.issuer`':'as at 9, and keeps the presentation (§14.2)','Settlement':'as at 9'}
for k in range(i+2,i+8):
    n=next(n for n in add if L[k].startswith('| '+n)); L[k]+=' '+add.pop(n)+' |'
assert not add
open(p,'w',encoding='utf-8').write('\n'.join(L))

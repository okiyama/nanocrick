import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
t='rules/tokens-specs.md'; d='rules/tokens-design.md'; r='rules/rules-design.md'
line('rules/rules-specs.md','RULES-INV-013',', its bytes 32 to 38 where it is 6 or higher, and its bytes 48 to 63 where it is 12 or higher;',', and its bytes 32 to 38 where it is 6 or higher;') 
line('rules/interest-specs.md','RULES-INTEREST-013','is 8 or higher,','is 8 to 11,')
for i in ('017','054'): line('rules/refunds-specs.md','RULES-REFUND-'+i,'is 9 or higher,','is 9 to 11,')
line('rules/refunds-specs.md','RULES-REFUND-065','is 9 or higher,','is 9 to 11,')
sub(t,("`LIFE-…`, `LIMIT-…`, `SWITCH-…`, `STANDIN-…`, `FRONT-…` and `TOKEN-…`","`LIFE-…`, `LIMIT-…`, `SWITCH-…`, `STANDIN-…`, `INTEREST-…`, `REFUND-…`, `FRONT-…` and `TOKEN-…`"),
("| `STANDIN-018` | `TOKEN-021` |\n| `STANDIN-026` | `TOKEN-023` |\n","| `REFUND-017` | `TOKEN-021` |\n| `STANDIN-026`, `INTEREST-013` | `TOKEN-023` |\n"),
("| `STANDIN-072` | `TOKEN-059` |","| `STANDIN-072`, `REFUND-054` | `TOKEN-059` |\n| `REFUND-065` | `TOKEN-073` |"))
line(t,'RULES-TOKEN-021','other than 1, 2, 3, 4, 5, 6, 7 and 12','other than 1, 2, 3, 4, 5, 6, 7, 8, 11 and 12')
line(t,'RULES-TOKEN-023','as `STANDIN-026` states at `R = 6` for bytes 0 to 47,','as `INTEREST-013` states at `R = 8` for bytes 0 to 47, `AUTH.rate` (`u16` at byte 6) included,')
line(t,'RULES-TOKEN-053','whatever a clearing charges and whichever hold expires','whatever a clearing charges, whichever hold expires and whatever a reversal or a refund gives back to the account')
line(t,'RULES-TOKEN-059','those that `SETTLE-057` names for `R = 4`, bytes 42 to 43 of AUTH slots, bytes 32 to 35 and 38 of AUTH slots and bytes 48 to 55 and 60 to 63 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN or TOKEN line states','those that `REFUND-054` names for `R = 9` and bytes 48 to 55 and 60 to 63 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN, INTEREST, REFUND or TOKEN line states')
line(t,'RULES-TOKEN-062','only as an AUTH, a LIMIT, a STANDIN, a FRONT or a TOKEN line states','only as an AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST, a REFUND, a FRONT or a TOKEN line states')
line(t,'RULES-TOKEN-073','the reserved bytes of an AUTH slot that `INV-013` names shall be 6 to 7, 39 and 46 to 47 (V13)','the bytes that `REFUND-065` names for `R = 10` shall be zero, bytes 48 to 63 of every AUTH slot excepted, so that 39 and 46 to 47 are the reserved bytes of an AUTH slot (V13)')
line(t,'RULES-TOKEN-078','a violation of V13 (`INV-013`) alone','a violation of V13 (`INV-013`, `INTEREST-068` or `REFUND-065`) alone')
sub(d,("Stands on: `front-of-path-design.md` (rules version 10), `stand-in-design.md` (rules version 6),","Stands on: `front-of-path-design.md` (rules version 10), `refunds-design.md` (rules version 9), `interest-design.md` (rules version 8), `approval-parts-design.md` (rules version 7), `stand-in-design.md` (rules version 6),"),
("Version 12 contains the versions before it that stand in this tree.","Version 12 contains the versions 1 to 10."),
("A clearing, an advice and a payment carry no number:","A clearing, an advice, a payment, a reversal and a refund carry no number:"),
("The account gets credit back in three cases,","The account gets credit back in four cases,"),
("| The purchase is reversed | the credit comes back, in a version that has reversals | the same |","| The purchase is reversed, in full or in part | the hold falls or goes, or what was posted comes back | the same |\n| The merchant refunds the purchase | the balance falls | the same |"),
("A clearing carries no number and is posted in full, as in every version.","A clearing carries no number and is posted in full, as in every version, and so are the parts of a purchase that is cleared in several."),
("| 10, presentation | §6.","| 7, parts and reversal | Nothing on the account's side. A single-use card is used up by the approval, not by a clearing, so a purchase under it can be cleared in as many parts as any other. A reversal lowers a hold or a balance and gives the virtual card nothing back (§5.4). For a request that got 9 or 10 it does what it does for one that got 2 |\n| 8, interest | Nothing: a purchase is part of the balance, whichever number it was made with, and the account has one rate |\n| 9, refunds | Nothing: a refund names its purchase by the approval slot and never by a number, and gives the virtual card nothing back (§5.4) |\n| 10, presentation | §6."),
("| Reversal and parts | In this version an approval does not say which number it came under, and a clearing carries none. A reversal gives a virtual card nothing back (§5.4) unless that area writes the number, or its class, on the approval |","| Giving an amount back to a virtual card | An approval does not say which number it came under, and a clearing, a reversal and a refund carry none. A reversal and a refund give a virtual card nothing back (§5.4) until an area writes the number, or its class, on the approval |"),
("| Refunds and disputes | A credit goes to the account.","| Disputes | A credit goes to the account."),
)
sub(r,('and "version 10" every run with `R >= 10`. Where one version','"version 10" every run with `R >= 10`, and "version 12" every run with `R >= 12`. A number that the table leaves out is no version, and a run that names it is refused. Where one version'),
("or, in version 9, 11.","or, in version 9, 11, or, in version 12, 12."),
("8 `REVERSAL`, 11 `REFUND` |","8 `REVERSAL`, 11 `REFUND`, in version 12 also 12 `CREDENTIAL` |"),
("| Tokens and virtual card numbers | AUTH `48..64`; `secondary_value` and payload `32..64` of the authorization legs, and in version 10 bit 7 of `APPROVAL.presentation`. The evidence value of version 10 covers `secondary_value` and not the payload from 32 on (`front-of-path-design.md` §11). Card numbers begin with 9 (HR-23) |","| Card numbers, resolved in front of the intake; an account that changes its number | payload `32..64` of the authorization legs. AUTH `48..64` and `secondary_value` are used by version 12 (`tokens-design.md` §4.1), which leaves both of these to later areas (§12 there) |\n| Limits by entry method | bit 7 of `APPROVAL.presentation` (`front-of-path-design.md` §11, `tokens-design.md` §12) |"),
)
s=open(D+r,encoding='utf-8').read()
import re
m=re.search(r"and in version 10 the byte of `front-of-path-design.md` §5.3\.",s); print(bool(m))
sub(r,("and in version 10 the byte of `front-of-path-design.md` §5.3.","in version 10 the byte of `front-of-path-design.md` §5.3, and in version 12 those that `tokens-design.md` §4.2 and §5.4 name. A settlement step of version 12 also ends numbers (`tokens-design.md` §4.3)."))
print('bad',bad)

import re
R='docs/intent/gym/card-year/rules/'
def side(t): return re.sub(r'<<<<<<< HEAD\n(.*?)\|\|\|\|\|\|\| .*?\n.*?=======\n.*?>>>>>>> [^\n]*\n',r'\1',t,flags=re.S)
def sub(f,prs):
    s=side(open(R+f,encoding='utf-8').read())
    for a,b in prs:
        if s.count(a)!=1: print('!!',f,s.count(a),a[:140]); continue
        s=s.replace(a,b)
    open(R+f,'w',encoding='utf-8').write(s)
sub('rules-design.md',[
 ("`refunds-design.md` (rules version 9, merchant refunds)\n","`refunds-design.md` (rules version 9, merchant refunds), `front-of-path-design.md` (rules version 10, how a card was presented)\n"),
 ("| 10 | version 6 and `front-of-path-design.md`","| 10 | version 9 and `front-of-path-design.md`"),
 ("\"version 8\" every run with `R >= 8`, and \"version 9\" every run with `R >= 9`.","\"version 8\" every run with `R >= 8`, \"version 9\" every run with `R >= 9`, and \"version 10\" every run with `R >= 10`."),
 ("differ in `APPROVAL.last_cycle_posted` and `APPROVAL.last_cycle` alone (`refunds-design.md` §1).","differ in `APPROVAL.last_cycle_posted` and `APPROVAL.last_cycle` alone (`refunds-design.md` §1). One with `R = 9` and one with `R = 10` need streams that differ, since each refuses the authorization legs of the other. When no leg is refused for its presentation, they differ in `APPROVAL.presentation` alone (`front-of-path-design.md` §10)."),
 ("the first two bytes of a `CLEARING` are `part` and `more` (`approval-parts-design.md` §4) |","the first two bytes of a `CLEARING` are `part` and `more` (`approval-parts-design.md` §4); in version 10, on `AUTH_DECIDE` and `AUTH_RECORD`, the presentation at 20 to 31 and 32 zero bytes from 32 (`front-of-path-design.md` §2) |"),
 ("those of version 9 in `refunds-examples.md` and `refunds-interest-examples.md`.","those of version 9 in `refunds-examples.md` and `refunds-interest-examples.md`, those of version 10 in `front-of-path-examples.md`."),
 ("those of interest HR-I1 to HR-I8 in `interest-design.md` §12.","those of interest HR-I1 to HR-I8 in `interest-design.md` §12, those of the presentation HR-F1 to HR-F13 in `front-of-path-design.md` §12."),
 ("9, with these and merchant refunds |","9, with these and merchant refunds; 10, with these and the presentation of the card |"),
 ("V13 has one in version 8 and one in version 9.","V13 has one in version 8, one in version 9 and one in version 10."),
])
s=open(R+'rules-design.md',encoding='utf-8').read(); print([l[:1500] for l in s.split('\n') if l.startswith('`settled_s` becomes')])
sub('rules-specs.md',[
 ("A line here or in `stand-in-specs.md` that says \"where `R` is 9 or lower\" or \"where `R` is 6 to 9\" and is untrue at 10 has a counterpart there; every other line that holds at version 6 holds at version 10 as well.","A line here, in `stand-in-specs.md` or in `refunds-specs.md` that says \"where `R` is 9 or lower\" or \"is 9\", or gives a range that ends with 9, has a counterpart there for 10 and higher; every other line that holds at version 9 holds at version 10 as well."),
 ("a `part` of at most 31 and a `more` of 0 or 1 (`LIFE-044`), and zero in the payload bytes that must be zero, the card year","a `part` of at most 31 and a `more` of 0 or 1 (`LIFE-044`), zero in the payload bytes that must be zero and, where the run parameter `R` is 10 or higher, for codes 2 and 3 a presentation that neither one of `FRONT-006` to `FRONT-010` nor `FRONT-025` rejects, the card year"),
])
sub('stand-in-specs.md',[
 ("`INTEREST-…` and `REFUND-…` abbreviate","`INTEREST-…`, `REFUND-…` and `FRONT-…` abbreviate"),
 ("every other line here holds at versions 7, 8 and 9 as well.","every other line here holds at versions 7, 8 and 9 as well, and those that do not say \"is 6 to 9\" at version 10. The counterparts of these are `FRONT-005` and `FRONT-006` to `FRONT-010` in `front-of-path-specs.md`."),
 ("`LIFE-051` and `LIFE-056` end at version 8; `REFUND-017` and `REFUND-023` take their place from 9 on.","At version 10 `FRONT-001` and `FRONT-043` take the place of `REFUND-003` and `REFUND-028`. `LIFE-051` and `LIFE-056` end at version 8; `REFUND-017` and `REFUND-023` take their place from 9 on."),
])
sub('refunds-specs.md',[
 ("`INTEREST-…` and `REFUND-…` abbreviate","`INTEREST-…`, `REFUND-…` and `FRONT-…` abbreviate"),
 ("**NC-GYM-CARD-RULES-REFUND-007** — Where the run parameter `R` is 9, the card year shall apply every record of the run with version 9: `SWITCH-037` refuses any other version on such a stream, and version 9 on a stream whose `R` is another.","**NC-GYM-CARD-RULES-REFUND-007** — Where the run parameter `R` is 9 or higher, the card year shall apply every record of the run with version `R`: `SWITCH-037` refuses any other version on such a stream, and a version of 9 or higher on a stream whose `R` is another."),
 ("REFUND-017** — Where the run parameter `R` is 9, if","REFUND-017** — Where the run parameter `R` is 9 or higher, if"),
 ("REFUND-023** — Where the run parameter `R` is 9, the","REFUND-023** — Where the run parameter `R` is 9 or higher, the"),
 ("REFUND-028** — Where the run parameter `R` is 9 or higher, when","REFUND-028** — Where the run parameter `R` is 9, when"),
 ("REFUND-078** — Where the run parameter `R` is 9 or higher, when","REFUND-078** — Where the run parameter `R` is 9, when"),
 ("bytes 32 to 35 and 51 of every APPROVAL slot excepted, and so shall","bytes 32 to 35 and 51 of every APPROVAL slot excepted, and its byte 1 where `R` is 10 or higher, and so shall"),
 ("and lay out every other byte of the slot as `LIFE-054` says.","and lay out every other byte of the slot as `LIFE-054` says, but for byte 1 where `R` is 10 or higher (`FRONT-039`)."),
 ("Every other line that holds at version 8 holds at version 9 as well.","Every other line that holds at version 8 holds at version 9 as well. `REFUND-003`, `REFUND-028` and `REFUND-078` say \"is 9\"; their counterparts for 10 and higher are in `front-of-path-specs.md`, and a line that cites one of them means the counterpart where `R` is 10 or higher."),
])
sub('front-of-path-specs.md',[
 ("`SWITCH-…`, `STANDIN-…` and `FRONT-…` abbreviate","`SWITCH-…`, `STANDIN-…`, `INTEREST-…`, `REFUND-…` and `FRONT-…` abbreviate"),
 ("Every line of `rules-specs.md`, `approval-life-specs.md`, `mid-year-rule-specs.md` and `stand-in-specs.md` that does not end","Every line of `rules-specs.md`, `approval-life-specs.md`, `mid-year-rule-specs.md`, `stand-in-specs.md`, `approval-parts-specs.md`, `interest-specs.md` and `refunds-specs.md` that does not end"),
 ("When the run parameter `R` is 10 and every run parameter that exists at `R = 6` is in the range that `STANDIN-005` gives, `1 + A × (2 + C + N) <= 2^32 − 1` included,","When the run parameter `R` is 10 and every other run parameter is in the range that `REFUND-003` gives for `R = 9`, `F` and `1 + A × (2 + C + N + F) <= 2^32 − 1` included,"),
 ("run with `R = 10` and the second with `R = 6` and equal","run with `R = 10` and the second with `R = 9` and equal"),
 ("every `answer_ms` (`u32` at record byte 80) in them is 0, they have no data record with `category_code` (`u16` at record byte 20) 7, and the second is run with `R = 5` in place of 6, the card year","`F` is 0 and `N` at most 2,047, every `answer_ms` (`u32` at record byte 80) in them is 0, they have no data record with `category_code` (`u16` at record byte 20) 7, 8 or 11, no `CLEARING` in which record byte 80 or 81 is not 0 and no `ACCOUNT_OPEN` in which record byte 66 or 67 is not 0, and the second is run with `R = 5` in place of 9, the card year"),
 ("equal slots at every barrier except `APPROVAL.presentation` (`u8` at byte 1) and `AUTH.network_next` (`u16` at byte 36).","equal slots at every barrier except the fields that version 5 does not have: `APPROVAL.presentation` (byte 1), `AUTH.network_next` (`u16` at byte 36), and what `LIFE-039`, `INTEREST-003` and `REFUND-004` except."),
 ("reserved bytes 24 to 47, `APPROVAL.state` (`u8` at byte 48), `APPROVAL.response` (`u8` at byte 49), `APPROVAL.flags` (`u8` at byte 50), reserved byte 51,","bytes 24 to 31 the two fields of `LIFE-054`, bytes 32 to 35 the first field of `REFUND-022`, reserved bytes 36 to 47, `APPROVAL.state` (`u8` at byte 48), `APPROVAL.response` (`u8` at byte 49), `APPROVAL.flags` (`u8` at byte 50), byte 51 the second field of `REFUND-022`,"),
 ("the card year shall change no bytes of the addressed slot other than, for an `ACCOUNT_OPEN`, bytes 0, 1, 8 to 15 and 24 to 27; for an `AUTH_DECIDE`, bytes 4 to 5, 16 to 23, 28 to 38 and 42 to 45; for an `AUTH_RECORD`, bytes 0 to 15; for a `CLEARING`, bytes 0 and 16 to 23; for a `PAYMENT`, bytes 32 to 39; for a `LIMIT_SET`, bytes 40 to 41; for an `ADVICE`, byte 0; and these only as an AUTH, a LIMIT, a STANDIN or a FRONT line states.","the card year shall change no bytes of the addressed slot other than those that `REFUND-028` names for `R = 9` and, for an `AUTH_RECORD`, byte 1, and these only as an AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST, a REFUND or a FRONT line states."),
 ("it shall evaluate VF1 beside the invariants that `STANDIN-086` names for `R = 6`, with `APPROVAL.presentation` (`u8` at byte 1) left out of the reserved bytes of V13, and name VF2, VF3 and VF4,","it shall evaluate VF1 beside the invariants that `REFUND-078` names for `R = 9`, with `APPROVAL.presentation` (`u8` at byte 1) left out of the reserved bytes of V13 (`REFUND-065`), name as skipped what `REFUND-078` does, and name VF2, VF3 and VF4,"),
 ("other than 0 is reported as a violation of V13 (`INV-013`) alone.","other than 0 is reported as a violation of V13 (`INV-013`, `INTEREST-068` where `R` is 8, `REFUND-065` where it is 9) alone."),
 ("| `STANDIN-057` | `FRONT-043` |\n| `STANDIN-086` | `FRONT-051` |","| `REFUND-003` | `FRONT-001` |\n| `REFUND-028` | `FRONT-043` |\n| `REFUND-078` | `FRONT-051` |"),
])
sub('front-of-path-design.md',[
 ("Stands on: `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5)","Stands on: `refunds-design.md` (rules version 9), `interest-design.md` (rules version 8), `approval-parts-design.md` (rules version 7), `stand-in-design.md` (rules version 6), `mid-year-rule-design.md` (rules version 5)"),
 ("Version 10 contains the versions before it that stand in this tree.","Version 10 contains the versions 1 to 9."),
 ("| 3 | otherwise | the leg goes on, and version 6 answers it: `stand-in-design.md` §5 |","| 3 | otherwise | the leg goes on and is answered as in version 9: `stand-in-design.md` §5 |"),
 ("In version 6 a request that is declined still costs","From version 6 on a request that is declined still costs"),
 ("| **Clearing**, every version | One that comes for a refused request is posted in full and flagged `NO_APPROVAL`, as for a request that never came | F25 |","| **Clearing**, every version | One that comes for a refused request is posted in full and flagged `NO_APPROVAL`, as for a request that never came. It carries no presentation, nor does a part of it | F25 |\n| **Reversal**, version 7 | One that names a refused request is recorded on the approval and releases nothing, since nothing is held. It carries no presentation | — |\n| **Interest**, version 8 | Untouched. A clearing that came for a refused request bears interest like every purchase | — |\n| **Refunds**, version 9 | One that names a refused request finds nothing posted. It is credited in full and marked `NOT_POSTED`; after a clearing it counts as for every purchase. It carries no presentation | — |"),
 ("when it has the properties of `rules-design.md` §9 and of `stand-in-design.md` §11, and the two legs","when it has the properties of `refunds-design.md` §10, and the two legs"),
 ("no clearing and no advice names it.","no clearing, no advice, no reversal and no refund names it."),
 ("as `stand-in-design.md` §12 has it for version 6.","as `refunds-design.md` has it for version 9."),
 ("Version 6 on this stream and version 10 on the first one","Version 9 on this stream and version 10 on the first one"),
 ("When, in addition, every `answer_ms` is 0 and the stream has no advice, version 5 gives the same as well, but for `network_next` (`stand-in-design.md` §1).","Version 5 gives the same as well, but for the fields that it does not have, when the stream also has nothing of the versions between: every `answer_ms` is 0, no advice, reversal or refund, no part number, every rate 0 and `F` 0 (`NC-GYM-CARD-RULES-FRONT-004`)."),
 ("003 versions 6 and 10, 004 versions 5 and 10","003 versions 9 and 10, 004 versions 5 and 10"),
])
sub('front-of-path-examples.md',[
 ("`mid-year-rule-specs.md` and `stand-in-specs.md`. Two models","`mid-year-rule-specs.md`, `stand-in-specs.md`, `approval-parts-specs.md`, `interest-specs.md` and `refunds-specs.md`. Two models"),
 ("`STANDIN_DAY_COUNT = 5`.\n","`STANDIN_DAY_COUNT = 5`, and `F = 0`. Every account opens with a rate of 0, and no example has a part, a reversal or a refund. The fields of versions 7 to 9 are not stated.\n"),
])
sub('stand-in-examples.md',[("| `R = 10` | refused |","| `R = 11` | refused |")])
sub('approval-life-examples.md',[("| 10 | 7 | refused |","| 11 | 7 | refused |")])
sub('approval-parts-examples.md',[("| 10 | 4 | 7 | refused |","| 11 | 4 | 7 | refused |")])
sub('refunds-examples.md',[("| 10 | 4 | 4 | 2 | refused |","| 11 | 4 | 4 | 2 | refused |")])
sub('approval-parts-design.md',[("nor to or from version 8 or 9 |","nor to or from version 8, 9 or 10 |")])

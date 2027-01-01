import re
D='docs/intent/gym/card-year/'
bad=0
def sub(f,*p):
    global bad
    s=open(D+f,encoding='utf-8').read()
    for a,b in p:
        c=s.count(a)
        if c!=1: bad+=1; print('!!',f,c,a[:150])
        else: s=s.replace(a,b)
    open(D+f,'w',encoding='utf-8').write(s)
W='NC-GYM-CARD-WORLD-'
sub('world/world-specs.md',
 ("`category_code` 11 that rules version 9 defines.","`category_code` 11 that rules versions 9 and 10 define."),
 ("which only parameters of rules version 9 have.","which only parameters of rules versions 9 and 10 have."),
 ("and for any number above 9 and for 0 an `Unknown`","and for any number above 10 and for 0 an `Unknown`"),
 ("W25 where it is 8, 9 or 10, and W26 and W27 where it is 9, that the stream breaks","W25 where it is 8, 9 or 10, W26 and W27 where it is 9 or 10, and W28 where it is 10, that the stream breaks"),
 ("9 at versions 7 and 8, 12 at version 9)","9 at versions 7 and 8, 12 at versions 9 and 10)"),
 ("name of a refund setting on parameters of another rules version than 9,","name of a refund setting on parameters of another rules version than 9 and 10,"),
 # section head of version 10
 ("""A line above that says "where the rules version is 6", or the same of a manifest, a base or a stream, holds for 10 as well. These lines are the exceptions. The first three name no version and do not hold at 10:""","""A line above that says "where the rules version is 9 or higher", or the same of another version from 2 on, holds for 10 as well. A line above that speaks of one version alone does not. Where it is about a matter that version 10 has too, one of the lines below speaks for 10:"""),
 (f"""| Line | Its counterpart at rules version 10 |
|---|---|
| `{W}059` | `{W}869` |
| `{W}127` | `{W}892` |
| `{W}171`, for the payload of the clearing | `{W}869` |
| `{W}502` | `{W}889` |
| `{W}507` | `{W}891` |
| `{W}516` | `{W}896` |
""",f"""| Line | Its counterpart at rules version 10 |
|---|---|
| `{W}762`, `{W}764`, `{W}765` | `{W}851`, `{W}852`, `{W}853` |
| `{W}770` | `{W}858` |
| `{W}804` | `{W}891` |
| `{W}812` | `{W}896` |
"""),
 ("give them the default presentation settings of `world-design.md` §18.1, give them the default settings of §2.4 to §2.8 there where they have none,","give them the default presentation settings of `world-design.md` §18.1, give them the default settings of §2.4 to §2.8, §15.1, §16.1 and §17.1 there, `refunds_per_account` by the formula of §17.1, where they have none,"),
 ("is called with 1, 2, 3, 4, 5 or 6 on parameters of rules version 10, it shall set the rules version to that number, remove the presentation settings and those settings of `world-design.md` §2.4 to §2.8 that parameters","is called with 1, 2, 3, 4, 5, 6, 7, 8 or 9 on parameters of rules version 10, it shall set the rules version to that number, remove the presentation settings and those settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1 and §17.1 that parameters"),
 ("a `V10` with the settings that its `V6` for 6 has and","a `V10` with the settings that its `V9` for 9 has and"),
 ("shall equal the set `standin` except for rules version 10 and the presentation settings, which are","shall equal the set `standin` except for rules version 10, the part settings `split_permille = 0` and `reversal_permille = 0` and the other two at their defaults, the interest settings `rate_bands` (1, 0, 0), `full_lapse_permille = 0` and `full_cent_permille = 0`, the refund settings `refunds_per_account = 0` and `refund_permille = 0` and the others at their defaults, and the presentation settings, which are"),
 ("""`world::generate` shall give a `CLEARING` leg, and `world::mutate` the clearing that `orphan_clearing` inserts, the `primary_value` and the payload bytes `0..16` of the request it names and zero in payload bytes `16..64`.""","""`world::generate` shall write nothing of the presentation of a request into the `CLEARING`, `REVERSAL`, `ADVICE` and `REFUND` legs that name it, so zero in their payload bytes `18..64`."""),
 ("that `WorldParams::set_rules_version(6)` makes of them, but for payload bytes `20..32`","that `WorldParams::set_rules_version(9)` makes of them, but for payload bytes `20..32`"),
 ("mutated with every kind of rules version 10 once under mutation seed 1, has another","mutated under mutation seed 1 with each of the kinds 1 to 64 and 95 to 105 once, has another"),
 ("in this order, directly after the line `advice_delay_max_s`, as decimal integers.","in this order, directly after the line `refund_days_max`, as decimal integers."),
 ("in this order, directly after the line `advices_beyond_range`, as decimal integers, the second being the number of forged","in this order, directly after the line `refunds_beyond_range`, as decimal integers, the second being the number of forged"),
 ("a `category_code` outside 1 to 7, a non-zero `secondary_value`, or a non-zero payload byte among 22, 23 and `32..64` of an authorization leg or among those that `rules-design.md` §3.2 lists as zero for another kind, so not for a presentation of any form.","a `category_code` that is neither 1 to 8 nor 11, a non-zero `secondary_value`, a `part` above 31 or a `more` above 1 in a `CLEARING`, or a non-zero payload byte among 22, 23 and `32..64` of an authorization leg or among those that `rules-design.md` §3.2, `../rules/approval-parts-design.md` §4 or `../rules/refunds-design.md` §4 lists as zero for another kind, so neither for a presentation of any form nor for an `answer_ms` or a `rate` other than 0."),
 ("""if the nearest message whose first leg stands before a `CLEARING` leg and is an `AUTH_DECIDE` or `AUTH_RECORD` with that leg's `approval_slot`, the message that holds the `CLEARING` leg included, does not exist, does not have a smaller timestamp, differs from the leg in amount or in one of the payload bytes `0..16`, or is also the one an earlier `CLEARING` leg names, then `world::check` shall report property W14.""","""if a `CLEARING`, `REVERSAL` or `ADVICE` leg differs from the request it names in none of the payload bytes `0..16`, then `world::check` shall report none of the properties W21, W23 and W24 for what stands in the payload bytes `20..32` of that request."""),
 ("or a `CLEARING` or `ADVICE` leg stands after a refused `AUTH_DECIDE` leg with its `approval_slot`,","or a `CLEARING`, `REVERSAL` or `ADVICE` leg stands after a refused `AUTH_DECIDE` leg with its `approval_slot`,"),
 ("shall return for rules version 10 the kinds 1 to 64 of the table in `world-design.md` §8.3 and after them the kinds 95 to 105","shall return for rules version 10 the kinds that it returns for rules version 9 and after them the kinds 95 to 105"),
)

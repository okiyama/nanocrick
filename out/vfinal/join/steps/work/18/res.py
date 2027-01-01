"""Step 18: the conflicts of the merge.  Ours everywhere, then what version 18 adds.  usage: res.py CLONE (a merge with diff3 markers)"""
import re,sys,subprocess,glob
W=sys.argv[1]+'/'; D='docs/intent/gym/card-year/'
H=re.compile(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',re.S)
theirs=lambda f: subprocess.run(['git','-C',W,'show','join/openings-text:'+D+f],capture_output=True,text=True,check=True).stdout
def run(f,*p):
    t=open(W+D+f,encoding='utf-8').read(); t=H.sub(lambda m:m[1],t); assert '<<<<<<<' not in t and '>>>>>>>' not in t
    for a,b in p:
        if t.count(a)!=1: print('!!',f,t.count(a),a[:130]); continue
        t=t.replace(a,b)
    open(W+D+f,'w',encoding='utf-8').write(t)
def section(f,head):
    t=theirs(f); i=t.index('\n## '+head)+1; j=t.find('\n## ',i); return t[i:j+1 if j>0 else None].rstrip('\n')+'\n'
AO='`account-openings-design.md`'
run('rules/rules-design.md',
 ('`entry-limits-design.md` (rules version 20, limits by entry method, and giving back','`account-openings-design.md` (rules version 18, accounts opened during the year), `entry-limits-design.md` (rules version 20, limits by entry method, and giving back'),
 ('| 20 | version 17 and `entry-limits-design.md`','| 18 | version 17 and %s: the day that an `ACCOUNT_OPEN` states as a field of the AUTH slot, the opening day of the account as a field of its LEDGER slot, and cycle closes on days after it alone |\n| 20 | version 18 and `entry-limits-design.md`'%AO),
 ('"version 20" every run with `R >= 20`','"version 18" every run with `R >= 18`, "version 20" every run with `R >= 20`'),
 ('Version 20 bounds what a request that proves nothing can take','Version 18 stores the day on which an account opened and closes no cycle on that day or an earlier one. Below it, an account that opens while settlement steps are missing can get a statement for a day before its opening (§6.4). All of its rules are in %s.\n\nVersion 20 bounds what a request that proves nothing can take'%AO),
 ('do not differ at all when no record is of the kind 16 (`second-rate-design.md` §1).','do not differ at all when no record is of the kind 16 (`second-rate-design.md` §1). For one with `R = 17` and one with `R = 18` see %s §1.'%AO),
 ('in version 17 `block_first`, a u16, at 28 (`stand-in-complete-design.md` §4) |','in version 17 `block_first`, a u16, at 28 (`stand-in-complete-design.md` §4); in version 18 `opening_day`, a u16, at 30: the day from which the account counts as open, 1 for the day before the range, and 0 while no step has found it open (%s §3) |'%AO),
 ('- **VA1 to VA7** belong to version 16','- **VO1 to VO7** belong to version 18 and are stated in %s §8. In a run with `R <= 17` they are neither evaluated nor named.\n- **VA1 to VA7** belong to version 16'%AO),
 ('those of version 20 in `entry-limits-examples.md`, those of version 21','those of version 18 in `account-openings-examples.md`, those of version 20 in `entry-limits-examples.md`, those of version 21'),
 ('those of the limits by entry method HR-E1 to HR-E12','those of openings during the year HR-O1 to HR-O7 in %s §13, those of the limits by entry method HR-E1 to HR-E12'%AO),
 ('17, with these and stand-in completed; 20, with these, limits','17, with these and stand-in completed; 18, with these and accounts opened during the year; 20, with these, limits'),
 ('| LEDGER `28..32`, `60..64`; bits 2 to 7 of `grace`','| LEDGER `60..64`; bits 2 to 7 of `grace`'),
 ('| A further rule added to a running year | AUTH `46..48`; APPROVAL `40..44` |','| A further rule added to a running year | APPROVAL `40..44`. AUTH `46..48` holds `stated_day` from version 18 on (%s §3) |'%AO),
 ('| `ENTRY` | `entry-limits-design.md`:','| `OPEN` | %s: the two fields of version 18, the step that finds an account, the condition on a cycle close, the days on which interest counts, VO1 to VO7 and the version 18 form of V13. Its lines are in `account-openings-specs.md` |\n| `ENTRY` | `entry-limits-design.md`:'%AO),
 ('- `entry-limits-design.md`: limits by entry method, and what','- %s: accounts opened during the year\n- `entry-limits-design.md`: limits by entry method, and what'%AO),
 ('may be short. Up to version 7 an account opened','may be short. Up to version 17 an account opened'))
run('rules/rules-specs.md',
 ('A line here that says "where `R` is 17 or lower" has a counterpart there for 18 and higher; every other line that holds at version 7 holds at version 18 as well. No rules have the numbers 8 to 17.','A line here that says "where `R` is 17 or lower" has a counterpart there for 18 and higher; every other line that holds at version 17 holds at version 18 as well.'))
run('rules/approval-parts-specs.md'); run('rules/mid-year-rule-specs.md')
run('card-year-design.md',
 ('| Terminal or online checkout |','| Opening of an account | simplified | one message with a credit limit and a cycle day, accepted on any day; in version 18 the day that the message states is stored, held inside its settlement window, and the first cycle closes on the first cycle day after it; no application, no check of the ability to pay and no disclosures |\n| Terminal or online checkout |'),
 ('1026.14, 1026.60 and Supplement I as of 2024-05-01: 2026-12-25.','1026.14, 1026.60 and Supplement I as of 2024-05-01: 2026-12-25; 1026.6 and 1026.51: 2026-12-30.'))
E18=section('engine/engine-design.md','22. Rules Version 18')
run('engine/engine-design.md',
 ('\n## 24. Rules Version 20\n','\n'+E18+'\n## 24. Rules Version 20\n'),
 ('`40..48` of any AUTH slot (`NC-GYM-CARD-ENGINE-TICK-037`)','`40..48` of any AUTH slot, from version 18 on of `40..46` (`NC-GYM-CARD-ENGINE-TICK-037`)'),
 ('At `R >= 6` a step that closes at least one day sets `standin_sum`','At `R >= 18` it also writes LEDGER `30..32` (`opening_day`), when it finds an account, and reads AUTH `46..48` for it (§22.2).\n\nAt `R >= 6` a step that closes at least one day sets `standin_sum`'),
 ('14 (§18) and 17 (§21) stand at the end','14 (§18), 17 (§21) and 18 (§22) stand at the end'),
 ('- `../rules/rules-design.md`; `../rules/mid-year-rule-design.md`;','- `../rules/rules-design.md`; `../rules/account-openings-design.md`; `../rules/mid-year-rule-design.md`;'))
S18=section('engine/engine-specs.md','Rules version 18')
run('engine/engine-specs.md',
 ('nor a `LIMIT_SET` nor, where `R` is 13 or higher, an `AUTH_RECORD`, `card.limit` shall','nor a `LIMIT_SET` nor, where `R` is 13 or higher, an `AUTH_RECORD` nor, where it is 18 or higher, an `ACCOUNT_OPEN`, `card.limit` shall'),
 ('shall be the same for any content of bytes `40..48` of AUTH slots, at every `R`.','shall be the same for any content of bytes `40..46` of AUTH slots at every `R`, and where `R` is 17 or lower for any content of bytes `46..48` of them as well.'))
P18=section('proof/proof-design.md','28. Rules Version 18'); run('proof/proof-design.md')
Q18=section('proof/proof-specs.md','23. Accounts opened'); run('proof/proof-specs.md')
W18=section('world/world-design.md','26. Rules Version 18')
run('world/world-design.md',
 ('\n## 28. Rules Version 20\n','\n'+W18+'\n## 28. Rules Version 20\n'),
 ('| W8 | In a stream of `rules_version` 1 to 7, before','| W8 | In a stream of `rules_version` 1 to 17, before'),
 ('| Full year | Seasonal and day-of-week weights, accounts opened during the range including its last day | Messages before their account\'s opening |','| Full year | Seasonal and day-of-week weights | None |'),
 ('in a version 18 world some open during the range (§26.2)','in a world of version 18 or higher some can open during the range (§26.2)'))
X18=section('world/world-specs.md','Rules version 18')
run('world/world-specs.md',
 ('- [x] **NC-GYM-CARD-WORLD-202** — When only `accounts`','- [x] **NC-GYM-CARD-WORLD-202** — Where the rules version is 17 or lower, when only `accounts`'),
 ('- [x] **NC-GYM-CARD-WORLD-120** — If the records','- [x] **NC-GYM-CARD-WORLD-120** — Where the manifest\'s rules version is 17 or lower, if the records'),
 ('- [x] **NC-GYM-CARD-WORLD-151** — When `world::mutate`','- [x] **NC-GYM-CARD-WORLD-151** — Where the base stream\'s rules version is 17 or lower, when `world::mutate`'))
for f,x,y in (("engine/engine-specs.md",S18,"\n## Rules version 20: "),("proof/proof-design.md",P18,"\n## 30. "),("proof/proof-specs.md",Q18.replace("## 23. Accounts","## Accounts",1),"\n## Rules version 20: "),("world/world-specs.md",X18,"\n## Rules version 20: ")):
    run(f,(y,"\n"+x+y))
open(W+'../w18/sections.txt','w').write('\n=====\n'.join((S18,P18,Q18,X18)))

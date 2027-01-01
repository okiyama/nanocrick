import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
E,SC,F='rules/entry-limits-specs.md','rules/stand-in-complete-specs.md','rules/front-of-path-specs.md'
line(F,'RULES-FRONT-048','`R` is 10 or higher','`R` is 10 to 19')
# ---- version 17 lines that end at 19
for i in (113,117,126,138,147,157,170): line(SC,'RULES-STANDIN-%d'%i,'Where the run parameter `R` is 17 or higher','Where the run parameter `R` is 17 to 19')
s=lambda i,a,b: line(SC,'RULES-STANDIN-%d'%i,a,b)
s(122,'also when `STANDIN-126` applies to the request','also when `i >= 16`')
s(124,'whichever of the codes 1, 2, 3, 5, 9 and 10 the issuer gives and also when `i >= 16`','whichever of the codes 1, 2, 3, 5, 9, 10 and 11 the request gets and also when `i >= 16`')
s(127,'the entries 0, 1 to 5, 7, 9, 10 and 12 are such entries','the entries 0, 1 to 5, 7 and 9 to 12 are such entries')
# ---- ENTRY
e=lambda i,a,b: line(E,'RULES-ENTRY-%03d'%i,a,b)
sub(E,('`FRONT-…`, `TOKEN-…` and `ENTRY-…` abbreviate','`INTEREST-…`, `REFUND-…`, `FRONT-…`, `TOKEN-…` and `ENTRY-…` abbreviate'),
 ('**The version below.** What a line here takes from `R = 12`, it takes from the highest rules version below 20 that this tree has.','**The version below.** Version 20 stands on version 17. Where a line of `tokens-specs.md` or an older file ends below 17, its counterpart in `stand-in-complete-specs.md` holds here, unless it ends at 19 itself; the table at the end names what holds for those.'),
 ('*proven*, *claimed* and *refused* those of `front-of-path-specs.md`, and','*proven*, *claimed* and *refused* those of `front-of-path-specs.md`, where a refused leg is never accepted, *late yes* and the *day* of an open block those of `stand-in-complete-specs.md`, and'),
 ('when it carries a number that is not good, when it is refused and its account is open, and when','when it carries a number that is not good, and when'),
)
e(1,'every run parameter that exists at `R = 12` is in the range that `TOKEN-001` gives,','every run parameter that exists at `R = 17` is in the range that `STANDIN-096` gives,')
e(3,'that it has at `R = 12` for','that it has at `R = 17` for')
for i in (4,5): e(i,'with `R = 12` and with `R = 20`','with `R = 17` and with `R = 20`')
e(13,'because it is proven or refused, late,','because it is proven, late,')
e(15,'the response code that `TOKEN-033` and `TOKEN-039` to `TOKEN-042` name','the response code that `TOKEN-033`, `TOKEN-040`, `TOKEN-041` and `STANDIN-118` to `STANDIN-121` name')
e(17,'is proven or claimed, routed and in time and carries','is routed and in time and carries')
e(18,'is proven or claimed, routed and in time, an','is routed and in time, an')
e(20,'`TOKEN-032` to `TOKEN-036`, `TOKEN-039` to `TOKEN-041` and `ENTRY-016` to `ENTRY-018` gives (1 to 11)','`TOKEN-032` to `TOKEN-035`, `TOKEN-040`, `TOKEN-041` and `ENTRY-016` to `ENTRY-018` gives (1 to 7 or 9 to 11)')
e(21,'and bytes 32 to 35, 38 and 48 to 63 of the AUTH slot unchanged','bytes 32 to 35 and 48 to 63 and bits 0 to 4 of byte 38 of the AUTH slot unchanged')
e(23,'`AUTH.entry_points` (`u8` at byte 39) by `ENTRY-011` and, when the network approves the request, `AUTH.standin_sum` (`u32` at byte 32) and `AUTH.standin_count` (`u8` at byte 38), and','`AUTH.entry_points` (`u8` at byte 39) by `ENTRY-011`, byte 38 and, when the network approves the request, `AUTH.standin_sum` (`u32` at byte 32), and')
e(26,'as `TOKEN-023` states at `R = 12`, except','as `STANDIN-113` states at `R = 17`, except')
e(27,'result (1 proven, 2 claimed, 3 refused), plus','result (1 proven, 2 claimed), plus')
e(28,'given the same result by `FRONT-019` to `FRONT-021`,','given the same result by `FRONT-019` and `FRONT-020`,')
e(29,'the post rule or the expiry rule to','the post rule, the release rule or the expiry rule to')
e(30,'neither the post rule nor the expiry rule applies','none of the post rule, the release rule and the expiry rule applies')
e(37,'as `TOKEN-060` states at `R = 12` for 0 to 10 and 15, or as 11','as `STANDIN-117` states at `R = 17` for 0 to 7, 9, 10, 12 and 15, or as 11')
e(38,'of 2 to 5 or 7 to 15 (12 to 14, which no stream produces, like the others)','of 2 to 5, 7 to 11 or 13 to 15 (8, 13 and 14, which no stream produces, like the others)')
e(39,'that `TOKEN-062` names for its kind at `R = 12` and,','that `STANDIN-138` names for its kind at `R = 17` and,')
e(39,'an AUTH, a LIMIT, a STANDIN, a FRONT, a TOKEN or an ENTRY line states','an AUTH, a LIMIT, a STANDIN, a LIFE, an INTEREST, a REFUND, a FRONT, a TOKEN or an ENTRY line states')
e(41,'than those that `SETTLE-057` names for `R = 4`, bytes 42 to 43 of AUTH slots, bytes 32 to 35, 38 and 39 of AUTH slots and bytes 48 to 63 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN, TOKEN or ENTRY line states','than those that `STANDIN-157` names for `R = 17` and bytes 39 and 56 to 59 of AUTH slots, and these only as a SETTLE, STMT, LIFE, LIMIT, STANDIN, INTEREST, REFUND, TOKEN or ENTRY line states')
e(51,'the reserved bytes of an AUTH slot that `INV-013` names shall be 6 to 7 and 46 to 47 (V13)','the bytes that `TOKEN-073` names for `R = 17` shall be zero but for byte 39 of every AUTH slot, so that 46 to 47 are the reserved bytes of an AUTH slot (V13)')
e(52,'bits 5 to 6 a result `r` of 1 to 3,','bits 5 to 6 a result `r` of 1 or 2,')
e(54,'that `TOKEN-077` names for `R = 12`, with V13','that `STANDIN-170` names for `R = 17`, with V13')
e(55,'a violation of V13 (`INV-013`) alone','a violation of V13 (`INV-013`, `INTEREST-068`, `REFUND-065` or `TOKEN-073`) alone')
e(58,'whether it is claimed or refused, in time or late,','whether it is in time or late,')
t=open(subs.D+E).read(); k=t.index('## Lines that end at version 19')
rows=[('FRONT-040','ENTRY-027'),('FRONT-046','ENTRY-052'),('FRONT-048','ENTRY-053'),('TOKEN-011','ENTRY-028'),('TOKEN-037','ENTRY-016`, `ENTRY-017'),('TOKEN-038','ENTRY-018'),('TOKEN-047','ENTRY-020'),('TOKEN-053','ENTRY-035'),('TOKEN-057','ENTRY-036'),('TOKEN-063','ENTRY-040'),('TOKEN-066','ENTRY-042`, `ENTRY-048'),('TOKEN-068','ENTRY-046`, `ENTRY-049'),('TOKEN-071','ENTRY-050'),('TOKEN-073','ENTRY-051'),
 ('STANDIN-113','ENTRY-026'),('STANDIN-117','ENTRY-037'),('STANDIN-126','ENTRY-023'),('STANDIN-138','ENTRY-039'),('STANDIN-147','ENTRY-038'),('STANDIN-157','ENTRY-041'),('STANDIN-170','ENTRY-054')]
t=t[:k]+'## Lines that end at version 19\n\n| Line | Its counterpart where `R` is 20 or higher |\n|---|---|\n'+''.join('| `%s` | `%s` |\n'%r for r in rows)
open(subs.D+E,'w').write(t)
print('bad',subs.bad)

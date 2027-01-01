import sys,re; sys.path.insert(0,'..')
from ed import *; from ed import T
S='engine/engine-specs.md'; E='engine/engine-design.md'; C='NC-GYM-CARD-'
def drop(i):
    p,m=line(i); T[p]=T[p][:m.start()]+T[p][m.end()+1:]
o=lambda n:'ENGINE-OPS-%03d'%n; k=lambda n:'ENGINE-TICK-%03d'%n; s=lambda n:'ENGINE-SETTLE-%03d'%n; r=lambda n:'ENGINE-RUN-%03d'%n
sub(o(63),'where `R` is 13, an','where `R` is 13 or higher, an'); sub(o(64),'where `R` is 13, an','where `R` is 13 or higher, an')
for n in (112,118): sub(o(n),' other than 4 and 8, where `R` is 13 also other than 2 and 3,',' other than 4 and 8')
sub(o(118),'other than 4 and 8 the slot bytes','other than 4 and 8 the slot bytes') if 0 else None
sub(o(214),'`R` is 12 to 16,','`R` is 12,'); sub(k(131),'`R` is 12 to 16,','`R` is 12,')
sub(o(352),'at `R` = 12','at `R` = 13'); sub(o(360),'at `R` = 12','at `R` = 13')
sub(k(221),'`../rules/tokens-design.md` §4.3 and `../rules/stand-in-complete-design.md` §6 and §10 prescribe, the last going before the others,','`../rules/tokens-design.md` §4.3, `../rules/approval-kinds-design.md` §7 and `../rules/stand-in-complete-design.md` §6 and §10 prescribe, each going before those named ahead of it,')
sub(k(223),'bytes `28..30` of LEDGER slots','what `NC-GYM-CARD-ENGINE-TICK-142` names of APPROVAL slots, bytes `28..30` of LEDGER slots')
sub(k(224),'at `R` = 12','at `R` = 13'); sub(s(266),'at `R` = 12','at `R` = 13')
sub(s(91),'and `NC-GYM-CARD-ENGINE-SETTLE-076`.','and `NC-GYM-CARD-ENGINE-SETTLE-076` and, where `R` is 13 or higher, `NC-GYM-CARD-ENGINE-SETTLE-194`.')
sub(r(449),'with `R` = 12','with `R` = 13'); sub(r(447),'what it gives at 12','what it gives at 13','`RecordKind::all(12)`','`RecordKind::all(13)`'); sub(r(448),'at 17 as at 12','at 17 as at 13')
sub(r(492),'unsigned one at 12 and 17','unsigned one at 12, 13 and 17')
# version 13's own
whole(o(241),'Where `R` is 13 to 16, `card.edge` shall return `REJECT` for an `AUTH_DECIDE` or an `AUTH_RECORD` that fails an application check of `rules-design.md` §3.4 with the additions of `../rules/front-of-path-design.md` §2 and §3, `../rules/tokens-design.md` §3 and `../rules/approval-kinds-design.md` §4, and `PASS` for every other one.')
for i in (o(242),o(243),k(143),k(144),k(146),s(191),s(192),s(193),s(194),s(195),s(196),s(197)): sub(i,'Where `R` is 13,','Where `R` is 13 or higher,')
sub(o(244),'Where `R` is 13,','Where `R` is 13 or higher,','beside the bytes that it writes at `R` = 7','beside the bytes that it writes for a record with `kind` 0')
sub(o(245),'Where `R` is 13,','Where `R` is 13 to 16,','with a `category_code` other than 2 and 3,','with a `category_code` other than 2 and 3, an `ADVICE` of amount 0 excepted,','at `R` = 7 for','at `R` = 12 for')
after(o(246),o(247),'Where `R` is 13 or higher, `card.edge` shall return `PASS` for an `ADVICE` with a `primary_value` of 0 that passes every other application check.')
sub(k(141),'Where `R` is 13,','Where `R` is 13 to 16,','exactly as `rules-design.md` §6 together with `../rules/approval-kinds-design.md` §7 prescribe','exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-111` names, `../rules/tokens-design.md` §4.3 and `../rules/approval-kinds-design.md` §7 prescribe, the last going before the others,')
sub(k(142),'Where `R` is 13,','Where `R` is 13 or higher,','`request_amount` and `first_day`','`request_amount`, `first_day` and `last_cycle_posted`')
sub(k(145),'Where `R` is 13,','Where `R` is 13 to 16,','`NC-GYM-CARD-ENGINE-TICK-024` names for `R` = 4, bytes `42..44` of AUTH slots, and those','`NC-GYM-CARD-ENGINE-TICK-112` names for `R` = 11, the state in `token_1`, `token_2` and `card_word` of AUTH slots, and those')
drop(r(361))
for n in (362,363,364): sub(r(n),'with `R` 13 and','with `R` 13 or higher and')
sub(r(366),'at rules version 7','at rules version 12')
sub(r(367),'with the fields of rules version 7','with the fields of rules version 12')
whole(r(368),'`reserved` of module `wire` shall answer at rules version 13 for APPROVAL with the range `36..44`.')
whole(r(369),'`byte_name` of module `wire` shall answer at rules version 13 for the offsets 44 and 45 of APPROVAL with the field `first_number`, for 46 and 47 with the field `first_day`, for 36 to 43 with the reserved range `36..44`, and for every other offset of APPROVAL as at rules version 12.')
sub(r(370),'as at rules version 7','as at rules version 12')
after(r(370),r(371),'`RunConstants::new` shall accept parameters with `R` = 13 exactly when it accepts them with `R` = 12 and `ESTIMATE_DAYS` and `ESTIMATE_LIFE_DAYS` are in `1 ..= 3,660`, and refuse them otherwise under the same name as at `R` = 12 where it refuses them there.')
# tables
def row(a,b): return f'| `{C}ENGINE-{a}` | '+', '.join(f'`{C}ENGINE-{x}`' for x in b)+' |\n'
txt(S,'| `NC-GYM-CARD-ENGINE-OPS-214` | `NC-GYM-CARD-ENGINE-OPS-351`','| `NC-GYM-CARD-ENGINE-OPS-241` | `NC-GYM-CARD-ENGINE-OPS-351`')
txt(S,'| `NC-GYM-CARD-ENGINE-TICK-131` | `NC-GYM-CARD-ENGINE-TICK-221`,','| `NC-GYM-CARD-ENGINE-TICK-141`, `NC-GYM-CARD-ENGINE-TICK-145` | `NC-GYM-CARD-ENGINE-TICK-221`,')
txt(S,'Design: `engine-design.md` §17.\n','Design: `engine-design.md` §17. These lines end at `R` = 12:\n\n| Line | Its counterpart where `R` is 13 or higher |\n|---|---|\n'+row('OPS-214',['OPS-241','OPS-245'])+row('SETTLE-070',['SETTLE-191'])+row('SETTLE-076',['SETTLE-194','SETTLE-197'])+row('SETTLE-087',['SETTLE-193'])+row('SETTLE-112',['SETTLE-192'])+row('SETTLE-114',['SETTLE-193'])+row('SETTLE-115',['SETTLE-194'])+row('TICK-033',['TICK-146'])+row('TICK-061',['TICK-141'])+row('TICK-131',['TICK-141','TICK-145']))
# move the section of specs behind version 12
t=T[D+S]; i=t.index('## Rules version 13: '); blk=t[i:].rstrip('\n')+'\n\n'; t=t[:i].rstrip('\n')+'\n'
j=t.index('## Stand-in completed (rules version 17)'); T[D+S]=t[:j]+blk+t[j:]
# design
t=T[D+E]; i=t.index('## 17. Rules Version 13'); blk=t[i:].rstrip('\n')+'\n\n'; t=t[:i].rstrip('\n')+'\n'
def b(a,c,n=1):
    global blk
    if blk.count(a)!=n: ERR.append(('blk',blk.count(a),a[:80]))
    blk=blk.replace(a,c)
b(' The program knows no version 6 and none from 8 to 12, and `run_constants` refuses each of them (`NC-GYM-CARD-ENGINE-RUN-361`).','')
b('the checks of version 7, with','the checks of version 12, with'); b('| `card.network` | as at version 7 | nothing |','| `card.network` | as at version 12 | nothing |')
b('as at version 7, but an amount','as at version 12, but an amount'); b('as at version 7, and bits 6','as at version 12, and bits 6')
b('Every other record has at version 13 the slot bytes, scratch bytes, egress and dead letters of version 7 (`NC-GYM-CARD-ENGINE-OPS-245`).','Every other record has at version 13 the slot bytes, scratch bytes, egress and dead letters of version 12 (`NC-GYM-CARD-ENGINE-OPS-245`), but for an `ADVICE` of amount 0, which `card.edge` lets pass (`NC-GYM-CARD-ENGINE-OPS-247`).')
b('It writes no byte outside those of version 5 and the three fields below','It writes no byte outside those of version 12 and the three fields below')
b('Version 13 has those of version 7 (','Version 13 has those of version 12 (')
b('for every other kind the answers of version 7','for every other kind the answers of version 12')
b('The bound of version 7 on `N` holds (`NC-GYM-CARD-ENGINE-RUN-364`).','The bound of version 7 on `N` holds (`NC-GYM-CARD-ENGINE-RUN-364`), and so does everything else that `RunConstants::new` asks at version 12 (`NC-GYM-CARD-ENGINE-RUN-371`).')
b('pub mod approval_legs { /* bits 0, 1 and 3 to 5 */','pub mod approval_legs { /* bits 0 to 5 */')
j=t.index('## 21. Stand-In Completed'); T[D+E]=t[:j]+blk+t[j:]
save()

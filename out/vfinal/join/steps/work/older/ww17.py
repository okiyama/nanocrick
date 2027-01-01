import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
W,WS='world/world-design.md','world/world-specs.md'
L='WORLD-'
KEEP={470,471,497,501,505,629,630}                      # these do not go on to 17
# spec lists, line by line
p=subs.D+WS; t=open(p).read(); n=0; out=[]
for l in t.split('\n'):
    m=re.match(r'- \[.\] \*\*NC-GYM-CARD-WORLD-(\d+)\*\*',l)
    if m and int(m[1]) not in KEEP and not 1421<=int(m[1])<=1485 and int(m[1])!=304:
        for a,b in ((r'\b10 or 12\b(?! or higher)','10, 12 or 17'),(r'(?<!neither )\b10 and 12\b','10, 12 and 17'),(r'neither 10 nor 12\b','none of 10, 12 and 17')):
            l,k=re.subn(a,b,l); n+=k
    out.append(l)
open(p,'w').write('\n'.join(out)); print('specs lists',n)
p=subs.D+W; t=open(p).read(); head,tail=t.split('\n## 25. '); n=0; out=[]
for l in head.split('\n'):
    if not l.startswith('`../rules/year-change-design.md` defines a year') or 1:
        for a,b in ((r'\b10 or 12\b(?! or higher)','10, 12 or 17'),(r'\b10 and 12\b','10, 12 and 17'),(r'neither 10 nor 12\b','none of 10, 12 and 17')):
            l,k=re.subn(a,b,l); n+=k
    out.append(l)
open(p,'w').write('\n'.join(out)+'\n## 25. '+tail); print('design lists',n)
# --- older lines that end or go on with a change
for i in (480,482): line(WS,L+str(i),'is 6 or higher','is 6 to 16')
sub(WS,('W28 where it is 10, 12 or 17, and W31 where it is 12,','W28 where it is 10, 12 or 17, W31 where it is 12 or 17, and W37 where it is 17,'),
 ('12 at versions 9 and 10, 13 at version 12) and 65,535','12 at versions 9 and 10, 13 at version 12, 18 at version 17) and 65,535'))
line(WS,L+'984','of another rules version than 12,','of another rules version than 12 and 17,')
for i in ('985','986'): line(WS,L+i,'of rules version 12 have','of rules version 12 or 17 have')
line(WS,L+'992','behind every other record with a timestamp not above its own','behind every other record but a `LATE_ANSWER` with a timestamp not above its own')
line(WS,L+'996','of a rules version 12 base','of a rules version 12 or 17 base')
for i in ('998','999'): line(WS,L+i,'Where the rules version is 12,','Where the rules version is 12 or 17,')
line(WS,L+'1000','whose `rules_version` is not 12 has','whose `rules_version` is neither 12 nor 17 has')
line(WS,L+'1000','one whose `rules_version` is 12 lacks one, or one of rules version 12 has','one whose `rules_version` is 12 or 17 lacks one, or one of rules version 12 or 17 has')
line(WS,L+'1020','when the rules version is 12, and','when the rules version is 12 or 17, and')
line(WS,L+'1024',"rules version is 12, `world::check`","rules version is 12 or 17, `world::check`")
line(WS,L+'1002',"rules version is 12, `world::check`","rules version is 12 or 17, `world::check`")
line(WS,L+'1002','and where it is not 12 never','and where it is neither 12 nor 17 never')
line(WS,L+'1022','has rules version 12,','has rules version 12 or 17,')
# --- head of version 17
p=subs.D+WS; t=open(p).read(); k=t.index('Where an older line of this file lists rules versions by number and its list ends with 6'); e=t.index('\n',k)
rows=[('470','1426'),('471','1428'),('480','1434'),('482','1441'),('497`, `NC-GYM-CARD-WORLD-629`, `NC-GYM-CARD-WORLD-630','1452'),('501','1456'),('505','1442'),('1001','1458'),('1018','1459'),('1019','1460'),('1017','1461`, `NC-GYM-CARD-WORLD-1472'),('1011','1467'),('1021','1453')]
t=t[:k]+'''Design: `world-design.md` §25. The *day settings* are the eight settings of §25.1 there. A line above that says "where the rules version is 12 or higher", or the same of another version from 2 on, holds for 17 as well, and so does one that lists 17. A line above that speaks of version 12 alone, or whose list ends at 12, does not. Where it is about a matter that version 17 has too, one of the lines below speaks for 17:

| Line | Its counterpart at rules version 17 |
|---|---|
'''+''.join('| `NC-GYM-CARD-WORLD-%s` | `NC-GYM-CARD-WORLD-%s` |\n'%r for r in rows).rstrip('\n')+t[e:]
open(p,'w').write(t)
# --- version 17 lines
line(WS,L+'1421','standin-days` shall have the values that `world-design.md` §25.1 gives for it, among them rules version 17,','standin-days` shall have the values that `world-design.md` §25.1 gives for it, those of the settings of versions 7 to 12 included, among them rules version 17,')
line(WS,L+'1422','the default settings of `world-design.md` §2.4 to §2.8 where they have none,','the default settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1 and §20.1, `refunds_per_account` by the formula of §17.1, where they have none,')
line(WS,L+'1424','with 1, 2, 3, 4, 5 or 6 on parameters','with 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 or 12 on parameters')
line(WS,L+'1424','settings of `world-design.md` §2.4 to §2.8 that','settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1 and §20.1 that')
line(WS,L+'1426','have a setting outside the accepted values of `world-design.md` §25.1 or','have a stand-in setting or a day setting outside the values that `world-design.md` §2.8 and, where it differs, §25.1 accept, or')
line(WS,L+'1427','with the settings that its `V6` for 6 has','with the settings that its `V12` for 12 has')
line(WS,L+'1428','in which one day setting, `standin_day_count` or `outage_max_s` has the least or the greatest value that `world-design.md` §25.1 accepts,','in which one stand-in setting or day setting has the least or the greatest value that `world-design.md` §2.8 and, where it differs, §25.1 accept,')
line(WS,L+'1430','mutated with every kind of rules version 17 once under mutation seed 1,','mutated under mutation seed 1 with each of the kinds 1 to 64 and 164 to 173 once,')
line(WS,L+'1431','one has rules version 6 and the other','one has rules version 12 and the other')
line(WS,L+'1432','set_rules_version(6)','set_rules_version(12)')
line(WS,L+'1438','`world::generate` shall write the late answers after all other messages of that timestamp,','`world::generate` shall write the late answers after all other messages of that timestamp, a `CREDENTIAL` included,')
line(WS,L+'1439',"and with the request's amount and all its payload bytes.","with the request's amount and its payload bytes 0 to 19, and with 0 in `secondary_value` and in the payload bytes 20 to 63.")
line(WS,L+'1452','the lines of a version 6 manifest and the thirteen lines','the lines of a version 12 manifest and the thirteen lines')
line(WS,L+'1452','at the places given there, as decimal integers.','directly after the lines given there, before the lines of versions 7 to 12 that have the same place, as decimal integers.')
line(WS,L+'1453','from `seed` to `advice_lost_permille`','from `seed` to `number_misuse_permille`')
line(WS,L+'1456','has a setting outside the accepted values of `world-design.md` §25.1 or','has a stand-in setting or a day setting outside the values that `world-design.md` §2.8 and, where it differs, §25.1 accept, or')
line(WS,L+'1458',"for a data record exactly when it has a status other than `0x01`, a layout other than `0xA0`, a `category_code` that is neither one of 1 to 7 nor 17, a non-zero `secondary_value`, or a non-zero payload byte that the rules leaf lists as zero for its kind at version 17.",
 "for a `LATE_ANSWER` exactly when it has a status other than `0x01`, a layout other than `0xA0`, a non-zero `secondary_value` or a non-zero byte among its payload bytes 20 to 63, and for every other data record exactly when it would at rules version 12.")
line(WS,L+'1459','is not one of the messages that `NC-GYM-CARD-WORLD-508` allows at version 6 and not exactly one `LATE_ANSWER`, or its legs differ in timestamp, amount or payload,','is neither one that keeps property W9 at rules version 12 nor exactly one `LATE_ANSWER`,')
line(WS,L+'1460','as `NC-GYM-CARD-WORLD-509` says for version 6, with 17 beside 1 to 7 as a known `category_code` and with `LATE_ANSWER` by `approval_slot` between `ADVICE` and END_OF_STREAM in the order.','as at rules version 12, with 17 as a further known `category_code` and with `LATE_ANSWER` by `approval_slot` between `CREDENTIAL` and END_OF_STREAM in the order.')
line(WS,L+'1461','`world::check` shall count the data records with `category_code` 17 by themselves, compare their number with `records_late_answer`, and count no data record with a `category_code` of 1 to 7 or 17 in `records_other`.','`world::check` shall count a data record with `category_code` 17 as `records_late_answer`, and every other record as at rules version 12.')
line(WS,L+'1464','another amount or another payload, or','another amount or another value in one of the payload bytes 0 to 19, or')
line(WS,L+'1465','shall report every property W1 to W37 that the stream breaks','shall report every property of those that `NC-GYM-CARD-WORLD-109` names for 17 that the stream breaks')
line(WS,L+'1467','shall return for rules version 17 the kinds 1 to 173, those of the table in `world-design.md` §8.3 and then those of the table in §25.6 there, in the order of the tables.','shall return for rules version 17 the kinds that it returns for rules version 12 and after them the kinds 164 to 173 of the table in `world-design.md` §25.6, in table order.')
line(WS,L+'1472','shall count the records of the edited stream as `NC-GYM-CARD-WORLD-535` says for version 6, with a `category_code` of 17 by itself and not in `records_other`.','shall count a data record with `category_code` 17 as `records_late_answer`, and every other record as at rules version 12.')
for i in ('1481','1482'): line(WS,L+i,'its amount, its payload and a timestamp','its amount, its payload bytes 0 to 19 and a timestamp')
# --- design, the parts before 25
sub(W,('**Eleven rules versions.**','**Twelve rules versions.**'),
('version 10, in which a request says how the card was presented and can be forged, and version 12, in which it can carry a token or a virtual card number (`rules-design.md` §1). No version has the number 11.','version 10, in which a request says how the card was presented and can be forged, version 12, in which it can carry a token or a virtual card number, and version 17, in which an issuer\'s answer that comes late is a record (`rules-design.md` §1). No version has the number 11 or one of 13 to 16.'),
('the set `presented` a version 10 world and the set `credentialed` a version 12 world.','the set `presented` a version 10 world, the set `credentialed` a version 12 world and the set `standin-days` a version 17 world.'),
('version 10 stream, version 12 stream | A stream','version 10 stream, version 12 stream, version 17 stream | A stream'),
('; 10, 12 or 17; 12. *Version 1 parameters* to *version 12 parameters*','; 10, 12 or 17; 12 or 17; 17. *Version 1 parameters* to *version 17 parameters*'),
('forged ones among them (§18.2).\n\nA year that changes its version has no set of its own. It is one of these sets with an epoch beside it (§4.10).\n\n- `standin-days`','forged ones among them (§18.2).\n- `credentialed`: `presented` as a version 12 world, with tokens and virtual cards (§20.2).\n- `standin-days`'),
('with silences of up to five days and late answers (§25.1).\n','with silences of up to five days and late answers (§25.1).\n\nA year that changes its version has no set of its own. It is one of these sets with an epoch beside it (§4.10).\n'),
('and 28 and 29, of version 12 worlds only, in §20.3; their tables','28 and 29, of version 12 worlds only, in §20.3, and 38, of version 17 worlds only, in §25.2; their tables'),
('| 10 | Issue or end of a number (§20.3) | account, class, the issue first |\n','| 10 | Issue or end of a number (§20.3) | account, class, the issue first |\n| 13 | Late answer (§25.3) | approval slot id |\n'),
('A later record kind takes a new rank between the issues and ends of numbers and END_OF_STREAM.','No record has the rank 11 or 12. A later record kind takes a new rank before END_OF_STREAM.'),
('(§18.4), and a version 12 manifest eleven more (§20.4).','(§18.4), a version 12 manifest eleven more (§20.4), and a version 17 manifest thirteen more (§25.4).'),
('- a line of the version 12 additions (§20.4) when `rules_version` is not 12, and the lack of one when it is;','- a line of the version 12 additions (§20.4) when `rules_version` is neither 12 nor 17, and the lack of one when it is one of them;\n- a line of the version 17 additions (§25.4) when `rules_version` is not 17, and the lack of one when it is;'),
('**Version 12 additions.** Eleven lines more, in §20.4.','**Version 12 additions.** Eleven lines more, in §20.4.\n\n**Version 17 additions.** Thirteen lines more, in §25.4.'),
('with `rules_version` 12 also 5 to 8, 11 and 12 (`NC','with `rules_version` 12 also 5 to 8, 11 and 12, with `rules_version` 17 also 5 to 8, 11, 12 and 17 (`NC'),
('for version 12 §20.5; for version 5','for version 12 §20.5, for version 17 §25.5; for version 5'),
('W17 to W21, W23 to W28 and W31 pass over it.','W17 to W21, W23 to W28, W31 and W37 pass over it.'),
('| W31 | In a version 12 stream the numbers are those of §20.5 |','| W31 | In a version 12 stream the numbers are those of §20.5 |\n| W37 | In a version 17 stream the late answers are those of §25.5 |') if False else ('and version 12 the kinds 116 to 124, which are in §20.6.','version 12 the kinds 116 to 124, which are in §20.6, and version 17 the kinds 164 to 173, which are in §25.6.'),
('12 at versions 9 and 10, 13 at version 12), 65,535','12 at versions 9 and 10, 13 at version 12, 18 at version 17), 65,535'),
('`V2` to `V10` and `V12` with the default settings for 2 to 10, 12 and 17 (for 9, 10, 12 and 17 see §17.6, §18.7 and §20.7)','`V2` to `V10`, `V12` and `V17` with the default settings for 2 to 10, 12 and 17 (for 9, 10, 12 and 17 see §17.6, §18.7, §20.7 and §25.1)'),
('MUTATION_KINDS: [&str; 114]','MUTATION_KINDS: [&str; 124]'),
('one of version 12 without those of §20.1, or one','one of version 12 or 17 without those of §20.1, one of version 17 without those of §25.1, or one'),
('and the version 12 additions exactly when it is 12 (`NC-GYM-CARD-WORLD-1020`).','the version 12 additions exactly when it is 12 or 17 (`NC-GYM-CARD-WORLD-1020`), and the version 17 additions exactly when it is 17.'),
('those of version 12 among them, have these ten settings','those of versions 12 and 17 among them, have these ten settings'),
('A version 12 manifest has `rules_version = 12`, the lines of version 10,','A version 12 manifest has `rules_version` 12 or 17, the lines of version 10,'),
('so that a well-formed one has 128 lines.','so that a well-formed one of version 12 has 128 lines.'),
('The reader refuses the eleven at another version, their absence at version 12, and','The reader refuses the eleven at another version, their absence at versions 12 and 17, and'),
('and `to_bytes` writes them at version 12 alone (`NC-GYM-CARD-WORLD-1020`)','and `to_bytes` writes them at versions 12 and 17 alone (`NC-GYM-CARD-WORLD-1020`)'),
('impl Rules { /// The settings of §20.1, at version 12.','impl Rules { /// The settings of §20.1, at versions 12 and 17.'),
)

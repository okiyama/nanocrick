import re,sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
W,WS='world/world-design.md','world/world-specs.md'; L='WORLD-'
sub(W,('**Twelve rules versions.**','**Thirteen rules versions.**'),
 ('version number, and version 17, in which','version number, version 17, in which') if False else ('a virtual card number, and version 17, in which an issuer\'s answer that comes late is a record (','a virtual card number, version 17, in which an issuer\'s answer that comes late is a record, and version 20, in which a request without proof meets limits of its entry method (') ,
 ('No version has the number 11 or one of 13 to 16.','No version has the number 11, one of 13 to 16, 18 or 19.'),
 ('the set `credentialed` a version 12 world and the set `standin-days` a version 17 world.','the set `credentialed` a version 12 world, the set `standin-days` a version 17 world and the set `limited` a version 20 world.'),
 ('"version 3" to "version 12" likewise;','"version 3" to "version 17" likewise;'),
 ('version 12 stream, version 17 stream | A stream','version 12 stream, version 17 stream, version 20 stream | A stream'),
 ('12, 17 or 20; 17. *Version 1 parameters* to *version 17 parameters*','12, 17 or 20; 17 or 20; 20. *Version 1 parameters* to *version 20 parameters*'),
 ('silences of up to five days and late answers (§25.1).\n','silences of up to five days and late answers (§25.1).\n- `limited`: `credentialed` as a version 20 world, with thieves and with limits by entry method (§28.2).\n'),
 ('of version 12 worlds only, in §20.3, and 38, of version 17 worlds only, in §25.2;','of version 12 worlds only, in §20.3, 38, of version 17 worlds only, in §25.2, and 40 and 41, of version 20 worlds only, in §28.3;'),
 ('a version 12 manifest eleven more (§20.4), and a version 17 manifest thirteen more (§25.4).','a version 12 manifest eleven more (§20.4), a version 17 manifest thirteen more (§25.4), and a version 20 manifest eleven more (§28.4).'),
 ('- a line of the version 17 additions (§25.4) when `rules_version` is not 17, and the lack of one when it is;','- a line of the version 17 additions (§25.4) when `rules_version` is neither 17 nor 20, and the lack of one when it is one of them;\n- a line of the version 20 additions (§28.4) when `rules_version` is not 20, and the lack of one when it is;'),
 ('| W31 | In a version 12 or version 20 stream','| W31 | In a version 12 stream'),
 ('with `rules_version` 17 also 5 to 8, 11, 12, 17 and 20 (','with `rules_version` 17 or 20 also 5 to 8, 11, 12 and 17 ('),
 (', and version 10 the kinds 95 to 105, in §18.6, and version 20 the kinds 188 to 193, which are in §28.6.',', and version 10 the kinds 95 to 105, in §18.6.') ,
 ('which are in §20.6, and version 17 the kinds 164 to 173, which are in §25.6.','which are in §20.6, version 17 the kinds 164 to 173, which are in §25.6, and version 20 the kinds 188 to 193, which are in §28.6.'),
 ('from 10 on those of the presentation (§18.7) from 12 on those of the credentials (§20.7) and at 20 those of the entry limits (§28.7), and no other version can.','from 10 on those of the presentation (§18.7), from 12 on those of the credentials (§20.7), from 17 on those of the days of stand-in (§25.6) and from 20 on those of the entry limits (§28.7), and no other version can.'),
 ('`V12` and `V17` with the default settings for 2 to 10, 12, 17 and 20 (for 9, 10, 12, 17 and 20 see §17.6, §18.7, §20.7 and §25.1), `V20` for 20, `Unknown`','`V12`, `V17` and `V20` with the default settings for 2 to 10, 12, 17 and 20 (for 9, 10, 12, 17 and 20 see §17.6, §18.7, §20.7, §25.1 and §28.7), `Unknown`'),
 ('Those of §15.5, §16.5, §17.5, §18.6, §20.6 and §25.6 are among them. The numbers 106 to 115 and 125 to 163 name no kind.','Those of §15.5, §16.5, §17.5, §18.6, §20.6, §25.6 and §28.6 are among them. The numbers 106 to 115, 125 to 163 and 174 to 187 name no kind.'),
 ('A version 12 manifest has `rules_version` 12, 17 or 20, the lines of version 10,','A version 12 manifest has the lines of version 10') if False else ('its absence','its absence') if False else ('| W3, W15 | The known kinds are those of version 12, 17 and 20;','| W3, W15 | The known kinds are those of version 12 and 17;'),
 ('and exist at version 17 alone (`NC-GYM-CARD-WORLD-1468`)','and exist at versions 17 and 20 alone (`NC-GYM-CARD-WORLD-1468`)'),
 ('The reader refuses the thirteen at another version (`NC-GYM-CARD-WORLD-1454`), and at version 17 their absence','The reader refuses the thirteen at another version than 17 and 20 (`NC-GYM-CARD-WORLD-1454`), and at these their absence'),
 ('`check` judges no W37 below version 17 (`NC-GYM-CARD-WORLD-1466`), and at version 17 reports','`check` judges no W37 below version 17 (`NC-GYM-CARD-WORLD-1466`), and from version 17 on reports'),
 ('beside those of version 12, and no other parameters have one (`NC-GYM-CARD-WORLD-1425`)','beside those of version 12, and only version 20 parameters have them too (`NC-GYM-CARD-WORLD-1425`)'),
 ('impl Rules { /// The settings of §25.1, at version 17.','impl Rules { /// The settings of §25.1, at versions 17 and 20.'),
 ('The lines that version 7 puts directly after `advice_delay_max_s` and','The five run parameters of version 20 stand directly behind the six (§28.4). The lines that version 7 puts directly after `advice_delay_max_s` and'),
)
# 25 -> what it means at 20
# --- section 28
sub(W,('A version 20 world is a version 12 world in which some cards\' numbers are stolen and used, and the run has limits for it (`../rules/entry-limits-design.md`). Everything above that this document says of version 12 holds for it, with what this section adds or changes.',
 'A version 20 world is a version 17 world in which some cards\' numbers are stolen and used, and the run has limits for it (`../rules/entry-limits-design.md`). Everything above that this document says of version 17 holds for it, late answers, reports of refusals and the losses of both included, with what this section adds or changes.'),
 ('| Limit of a reusable virtual card, as a multiple of a single-use one\'s |\n','| Limit of a reusable virtual card, as a multiple of a single-use one\'s |\n'),
 ('and least of all behind the number of thefts. `set_rules_version` adds the defaults when it makes version 20','and least of all behind the number of thefts. `set_rules_version` adds the defaults, those of the older sections too where they lack, when it makes version 20'),
 ('It has 4,127 records with 1,682 requests, 198 of them by thieves; 191 requests get code 11.',
  'The settings of §15.1, §16.1 and §17.1 are those of `credentialed`, those of §25.1 have their defaults. So it has late answers and reports of refusals. Counted without them, with the stand-in limits of version 12, it has 4,127 records with 1,682 requests, 198 of them by thieves, and 191 requests get code 11. The late answers and the reports come on top, and an answer of the issuer that differs after one of them moves the counts of the clearings; the oracle has the last word on every count of this section.'),
 ('byte for byte (`NC-GYM-CARD-WORLD-1683`).\n\nThe digests','byte for byte (`NC-GYM-CARD-WORLD-1683`).\n\nThe digests') if False else ('the ingress is that of the version 12 world, byte for byte','the ingress is that of the version 17 world, byte for byte'),
 ('With these it draws its answer time and its clearing like any purchase,','With these it draws its answer time, what is lost after it (§25.2) and its clearing like any purchase,'),
 ('A version 20 manifest has `rules_version = 20`, the lines of version 12, and eleven more. The five run parameters stand directly after `standin_day_count`,','A version 20 manifest has `rules_version = 20`, the lines of version 17, and eleven more, so that a well-formed one has 152 lines. The five run parameters stand directly after `standin_day_count`, before the six lines that version 17 puts there,'),
 ('W1 to W31 hold for a version 20 stream as for one of version 12, and none is added.','The properties hold for a version 20 stream as for one of version 17, W37 included, and none is added.'),
 ('Version 20 has the 84 kinds of version 12 and six more','Version 20 has the kinds of version 17 and six more'),
 ('/* V1 to V6, V10, V12, Unknown */','/* V1 to V10, V12, V17, Unknown */'))
s=open(subs.D+W).read(); k=s.index('## 28. Rules Version 20'); t=s[k:]
i=t.index('    V20('); print(t[i:t.index('\n',i)+1]); 
open(subs.D+W,'w').write(s)
# interface: the parts of V17
m=re.search(r'\n    V17\([^\n]*',s); print(m and m[0]); m=re.search(r'\n    V12\([^\n]*',s); print(m and m[0])
print('bad',subs.bad)

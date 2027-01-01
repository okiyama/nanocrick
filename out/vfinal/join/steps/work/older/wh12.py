import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
W='NC-GYM-CARD-WORLD-'; s='world/world-specs.md'; d='world/world-design.md'
for i in ('805','806','807','808','836'): line(s,'WORLD-'+i,'is 9, 10 or 12,','is 9 or 10,')
line(s,'WORLD-005','§15.1, §16.1 or §17.1 or §18.1','§15.1, §16.1, §17.1, §18.1 or §20.1')
line(s,'WORLD-304','for any number above 10 and for 0 an','for any number that is none of 1 to 10 and 12 an')
line(s,'WORLD-109','is 5, 6, 7, 8, 9 or 10, W21 where it is 6, 7, 8, 9 or 10, in place of W14, W23 and W24 where it is 7, 8, 9 or 10, W25 where it is 8, 9 or 10, W26 and W27 where it is 9 or 10, and W28 where it is 10,','is 5, 6, 7, 8, 9, 10 or 12, W21 where it is 6, 7, 8, 9, 10 or 12, in place of W14, W23 and W24 where it is 7, 8, 9, 10 or 12, W25 where it is 8, 9, 10 or 12, W26 and W27 where it is 9, 10 or 12, W28 where it is 10 or 12, and W31 where it is 12,')
line(s,'WORLD-164','12 at versions 9 and 10)','12 at versions 9 and 10, 13 at version 12)')
S11='§2.4 to §2.8, §15.1, §16.1, §17.1 and §18.1'
line(s,'WORLD-981','§2.4 to §2.8 and §18.1 there where they have none',S11+' there, `refunds_per_account` by the formula of §17.1, where they have none')
line(s,'WORLD-983','1, 2, 3, 4, 5, 6 or 10 on','1, 2, 3, 4, 5, 6, 7, 8, 9 or 10 on')
line(s,'WORLD-983','§2.4 to §2.8 and §18.1',S11)
line(s,'WORLD-999','directly after the line `records_advice`','directly after the line `records_refund`')
line(s,'WORLD-997','that of the set mutated with every kind of rules version 12 once under mutation seed 1','that of the set mutated under mutation seed 1 with each of the kinds 1 to 64, 95 to 105 and 116 to 124 once')
line(s,'WORLD-1024','judge the properties W11, W13, W14, W20 and W21 as at rules version 10, pass over a `CREDENTIAL` for W13, W14, W20 and W21,','judge the properties W11, W13, W20, W21 and W23 to W28 as at rules version 10, pass over a `CREDENTIAL` for all of them but W11,')
sub(s,(f"""| `{W}508` | `{W}1018` |
| `{W}510`, `{W}535` | `{W}1017` |
| `{W}509` | `{W}1019` |
| `{W}511` | `{W}1024` |
""",f"""| `{W}805` | `{W}1018` |
| `{W}807`, `{W}835` | `{W}1017` |
| `{W}806` | `{W}1019` |
| `{W}808`, `{W}836` | `{W}1024` |
| `{W}815` | `{W}164` |
"""),
('A line above that says "where the rules version is 6", or the same of a manifest, a base or a stream, and holds for 10, holds for 12 as well. These lines are the exceptions:',
 'A line above that says "where the rules version is 10 or higher", or the same of another version from 2 on, holds for 12 as well, and so does one that lists 12. A line above that speaks of version 10 alone, or of 9 and 10, does not. Where it is about a matter that version 12 has too, one of the lines below speaks for 12:'))
# ---- design
sub(d,
("version 9 stream, version 10 stream | A stream","version 9 stream, version 10 stream, version 12 stream | A stream"),
("8, 9, 10 or 12; 9, 10 or 12; 10. *Version 1 parameters* to *version 10 parameters*","8, 9, 10 or 12; 9, 10 or 12; 10 or 12; 12. *Version 1 parameters* to *version 12 parameters*"),
("22 to 24, of version 10 worlds only, in §18.3; their tables","22 to 24, of version 10 worlds only, in §18.3, and 28 and 29, of version 12 worlds only, in §20.3; their tables"),
("and a version 10 manifest thirteen more (§18.4), and one of version 12 eleven more than that (§20.4).","a version 10 manifest thirteen more (§18.4), and a version 12 manifest eleven more (§20.4)."),
("- a line of the version 10 additions (§18.4) when `rules_version` is not 10, and the lack of one when it is, and a `requests_forged_claimed` above `requests_forged`;","- a line of the version 10 additions (§18.4) when `rules_version` is neither 10 nor 12, and the lack of one when it is one of them, and a `requests_forged_claimed` above `requests_forged`;\n- a line of the version 12 additions (§20.4) when `rules_version` is not 12, and the lack of one when it is;"),
("with `rules_version` 9 or 10 also 5 to 8 and 11 (","with `rules_version` 9 or 10 also 5 to 8 and 11, with `rules_version` 12 also 5 to 8, 11 and 12 ("),
("for versions 9 and 10 §17.4 and §18.5; for version 5","for versions 9 and 10 §17.4 and §18.5, for version 12 §20.5; for version 5"),
("other than 1, 2, 3, 4, 5, 6, 7, 8, 9 and 10 is judged by the kinds","other than 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 and 12 is judged by the kinds"),
("W17 to W21 and W23 to W28 pass over it.","W17 to W21, W23 to W28 and W31 pass over it."),
("9 at versions 7 and 8, 12 at versions 9, 10 and 12), 65,535","9 at versions 7 and 8, 12 at versions 9 and 10, 13 at version 12), 65,535"),
("from 9 on those of refunds (§17.6) and at 10 those of the presentation (§18.7), and no other version can.","from 9 on those of refunds (§17.6), from 10 on those of the presentation (§18.7) and at 12 those of the credentials (§20.7), and no other version can."),
("§15.1, §16.1, §17.1 or §18.1 that the rules version does not have.","§15.1, §16.1, §17.1, §18.1 or §20.1 that the rules version does not have."),
("the first 94 those of 9. Those of §15.5, §16.5, §17.5 and §18.6 are among them.","the first 94 those of 9, the first 105 those of 10. Those of §15.5, §16.5, §17.5, §18.6 and §20.6 are among them. The numbers 106 to 115 name no kind."),
("pub const MUTATION_KINDS: [&str; 105];","pub const MUTATION_KINDS: [&str; 114];"),
("the first 94 for 9, all for 10, none for another value.","the first 94 for 9, the first 105 for 10, all for 12, none for another value."),
("`V2` to `V10` with the default settings for 2 to 10 (for 9 and 10 see §17.6 and §18.7), `V12` for 12,","`V2` to `V10` and `V12` with the default settings for 2 to 10 and 12 (for 9, 10 and 12 see §17.6, §18.7 and §20.7),"),
("A `Manifest` of version 2 to 10 without payment settings, one of version 3 to 10 without fee amounts, one of version 4 to 10 without the settings of §2.6, one of version 5 to 10 without those of §2.7, one of version 6 to 10 without those of §2.8, one of version 7 to 10 without those of §15.1, one of version 8, 9 or 10 without those of §16.1, one of version 9 or 10 without those of §17.1, one of version 10 without those of §18.1, or","A `Manifest` of version 2 to 10 or 12 without payment settings, one of version 3 to 10 or 12 without fee amounts, one of version 4 to 10 or 12 without the settings of §2.6, one of version 5 to 10 or 12 without those of §2.7, one of version 6 to 10 or 12 without those of §2.8, one of version 7 to 10 or 12 without those of §15.1, one of version 8, 9, 10 or 12 without those of §16.1, one of version 9, 10 or 12 without those of §17.1, one of version 10 or 12 without those of §18.1, one of version 12 without those of §20.1, or"),
("(`NC-GYM-CARD-WORLD-803`), and the version 10 additions exactly when it is 10 (`NC-GYM-CARD-WORLD-890`).","(`NC-GYM-CARD-WORLD-803`), the version 10 additions exactly when it is 10 or 12 (`NC-GYM-CARD-WORLD-890`), and the version 12 additions exactly when it is 12 (`NC-GYM-CARD-WORLD-1020`)."),
("A later record kind takes a new rank between refund and END_OF_STREAM.","A later record kind takes a new rank between the issues and ends of numbers and END_OF_STREAM."),
("their absence at version 10 (`NC-GYM-CARD-WORLD-887`)","their absence at versions 10 and 12 (`NC-GYM-CARD-WORLD-887`)"),
("Version 10 parameters have these ten settings beside","Version 10 parameters, those of version 12 among them, have these ten settings beside"),
("A version 10 manifest has `rules_version = 10`, the 57 lines of versions 2 to 9, and thirteen more, so that a well-formed one has 117 lines.","A version 10 manifest has `rules_version` 10 or 12, the 57 lines of versions 2 to 9, and thirteen more, so that a well-formed one of version 10 has 117 lines."),
("Version 9 parameters, those of version 10 among them,","Version 9 parameters, those of versions 10 and 12 among them,"),
# §20
("A version 12 world is a version 10 world in which most accounts have tokens or a virtual card, and requests carry their numbers (`../rules/tokens-design.md`). Everything above that this document says of version 10 holds for it, with","A version 12 world is a version 10 world in which most accounts have tokens or a virtual card, and requests carry their numbers (`../rules/tokens-design.md`). Everything above that this document says of version 10 holds for it, silences, parts, reversals, interest, refunds and forgeries included, with"),
("Version 12 parameters have these seven *credential settings* beside those of §18.1, and","Version 12 parameters have these seven *credential settings* beside those of §2.4 to §2.8, §15.1, §16.1, §17.1 and §18.1, and"),
("numbers; 47 numbers are issued","numbers; 47 numbers are issued") if 0 else ("47 numbers are issued and 14 ended by a record.","47 numbers are issued and 14 ended by a record. From `presented` it has the settings of versions 7 to 9 with which nothing is cleared in parts, taken back or refunded and no account pays interest, so that no named set has a number beside one of the four."),
("Clearings and advices carry no number.","Clearings, reversals, advices and refunds carry no number."),
("The digests of `credentialed`, and of `credentialed` mutated with every kind once, are pinned","The digests of `credentialed`, and of `credentialed` mutated with each of the kinds 1 to 64, 95 to 105 and 116 to 124 once, are pinned"),
("A version 12 manifest has `rules_version = 12`, the lines of version 10, and eleven more. The","A version 12 manifest has `rules_version = 12`, the lines of version 10, and eleven more, so that a well-formed one has 128 lines. The"),
("stands directly after `records_advice`. Three counts stand directly after `requests_forged_claimed`","stands directly after `records_refund`. Three counts stand directly after `requests_forged_claimed`"),
("W1 to W28 hold for a version 12 stream, with these readings:","The properties of a version 10 stream hold for one of version 12, with these readings:"),
("which is an AUTH slot; W13, W14, W20 and W21 pass over the record","which is an AUTH slot; W13, W20, W21 and W23 to W28 pass over the record"),
("- W15 has one rank more, the eighth, for a `CREDENTIAL`,","- W15 has one rank more, the tenth, for a `CREDENTIAL`,"),
("Version 12 has the 75 kinds of version 10 and nine more (`NC-GYM-CARD-WORLD-1011`)","Version 12 has the 105 kinds of version 10 and nine more, 114 in all (`NC-GYM-CARD-WORLD-1011`)"),
("pub enum Rules { /* V1 to V6, V10, Unknown */ V12(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams, CredentialParams) }","pub enum Rules { /* V1 to V10, Unknown */ V12(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams) }"),
)
print('bad',bad)

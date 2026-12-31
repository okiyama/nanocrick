# ---- rules-design
rep('rd', '`front-of-path-design.md` (rules version 10, how a card was presented)\n', '`front-of-path-design.md` (rules version 10, how a card was presented), `tokens-design.md` (rules version 12, tokens and virtual card numbers)\n')
after('rd', 'one more response code, and one byte more of an approval |\n', '| 12 | version 10 and `tokens-design.md` §2 to §6: numbers that stand for the account on the authorization legs, the `CREDENTIAL` record that issues and ends them, the fields it needs, their test by the network and by the issuer, two more response codes, and their end when their last month is over |\n')
rep('rd', 'and "version 10" every run with `R >= 10`. A number', '"version 10" every run with `R >= 10`, and "version 12" every run with `R >= 12`. A number')
after('rd', 'All of its rules are in `front-of-path-design.md`.\n', '\nVersion 12 gives an account up to two tokens and one virtual card beside its card, each with a number of its own. A number is checked against the account that the record names; it never takes the account\'s place. All of its rules are in `tokens-design.md`.\n')
after('rd', 'the network\'s message about an approval it gave for the issuer; no published message was read for it |\n', '| 12 | `CREDENTIAL` (version 12) | AUTH | the limit of a virtual card, else 99,999,999 | the issuer\'s own event |\n')
after('rd', '**Payload of `ADVICE`** (version 6). That of a `CLEARING`, below.\n', '\n**Payload of `CREDENTIAL`** (version 12). Action, kind, last good month and merchant (`tokens-design.md` §3.2).\n')
rep('rd', 'or, in version 5, 6, or, in version 6, 7.', 'or, in version 5, 6, or, in version 6, 7, or, in version 12, 12.')
rep('rd', 'for a `LIMIT_SET` `1 <= primary_value <= 65,535`, and `secondary_value = 0`.', 'for a `LIMIT_SET` `1 <= primary_value <= 65,535`, and `secondary_value = 0`. In version 12 an authorization leg may carry one of the numbers of its account there, and a `CREDENTIAL` has to (`tokens-design.md` §3).')
rep('rd', '| `48..64` | settlement | nothing |', '| `48..64` | settlement; on AUTH in version 12 network and issuer, at intake (`tokens-design.md` §4.1) | nothing |')
rep('rd', 'gets code 8, `DECLINED_PRESENTATION` (`front-of-path-design.md` §5.1).\n', 'gets code 8, `DECLINED_PRESENTATION` (`front-of-path-design.md` §5.1).\n\nIn version 12 a number is tested directly after the route: a token by the network, whether or not the issuer is late, and a virtual card by the issuer. One that is not good gets code 9, `DECLINED_CREDENTIAL`. The merchant and the amount of a virtual card are tested after the request limit and before the credit, and a refusal is code 10, `DECLINED_CONTROL` (`tokens-design.md` §5.2).\n')
rep('rd', 'Codes 9 to 14 are reserved, below version 10 code 8 is too,', 'Codes 8 and 11 to 14 are reserved, below version 12 codes 9 and 10 are too,')
rep('rd', 'In version 10 code 8 is a decline as well, and no stream produces 9 to 14.', 'In version 12 codes 9 and 10 are declines as well, and no stream produces 8 or 11 to 14.')
rep('rd', 'and in version 10 the byte of `front-of-path-design.md` §5.3.\n', 'in version 10 the byte of `front-of-path-design.md` §5.3, and in version 12 those that `tokens-design.md` §4.2 and §5.4 name. A settlement step of version 12 also ends numbers (`tokens-design.md` §4.3).\n')
after('rd', 'In a run with `R <= 9` they are neither evaluated nor named.\n', '- **VT1 to VT7** belong to version 12 and are stated in `tokens-design.md` §8, with what version 12 changes in V13 and VS5. In a run with `R <= 11` they are neither evaluated nor named.\n')
after('rd', 'and a refused request has no clearing and no advice (`front-of-path-design.md` §9).\n', '- **Numbers.** In version 12 each number is issued at most once and ended at most once, after its issue, and both legs of a request carry the same number (`tokens-design.md` §10).\n')
rep('rd', 'those of version 10 in `front-of-path-examples.md`.', 'those of version 10 in `front-of-path-examples.md`, those of version 12 in `tokens-examples.md`.')
rep('rd', ' in `front-of-path-design.md` §12.', ' in `front-of-path-design.md` §12, those of tokens and virtual card numbers HR-T1 to HR-T15 in `tokens-design.md` §13.')
rep('rd', '6 `LIMIT_SET`, 7 `ADVICE` |', '6 `LIMIT_SET`, 7 `ADVICE`, in version 12 also 12 `CREDENTIAL` |')
rep('rd', '| First digit of card numbers, when the area of tokens and virtual card numbers brings them | 9 |', '| First digit of the numbers of version 12 (`tokens-design.md` §2) | 9 |')
rep('rd', '10, with these and the presentation of the card |', '10, with these and the presentation of the card; 12, with these and tokens and virtual card numbers |')
l = next(l for l in T['rd'].split('\n') if l.startswith('| Tokens and virtual card numbers | AUTH `48..64`'))
rep('rd', l, '| Card numbers, resolved in front of the intake; an account that changes its number | payload `32..64` of the authorization legs. AUTH `48..64` and `secondary_value` are used by version 12 (`tokens-design.md` §4.1), which leaves both of these to later areas (§12 there) |')
after('rd', 'Its lines are in `front-of-path-specs.md` |\n', '| `TOKEN` | `tokens-design.md`: the numbers, the `CREDENTIAL` record, `AUTH.token_1` to `AUTH.card_word`, when a number is good, the refusal by the network and by the issuer, the money of a virtual card, the end with the last month, codes 9 and 10, VT1 to VT7 and the version 12 forms of V13 and VS5. Its lines are in `tokens-specs.md` |\n')
after('rd', '- `front-of-path-design.md`: how a card was presented, and the refusal of a request that does not prove itself\n', '- `tokens-design.md`: tokens and virtual card numbers, and the refusal of a number where it is not good\n')

# ---- front-of-path-design: bit 7 of `presentation` belongs to nobody yet
rep('fd', 'It is kept for one fact of a later version: that the request used a virtual card number in place of the card\'s own.', 'It is kept for one fact of a later version. A number of version 12 does not use it: the approval does not say under which number it was given (`tokens-design.md` §9).')
rep('fd', '| Tokens and virtual card numbers | `secondary_value`, already in the message; bit 7 of `presentation` | the end of the rule that `secondary_value` is zero, and its own slots |', '| Tokens and virtual card numbers | `secondary_value`, already in the message | the end of the rule that `secondary_value` is zero, and AUTH `48..64` (`tokens-design.md`) |\n| Limits by the way a card was presented | bit 7 of `presentation` | its own rule |')

# ---- rules-specs, stand-in-specs, front-of-path-specs
rep('rs', 'every other line that holds at version 6 holds at version 10 as well.\n', 'every other line that holds at version 6 holds at version 10 as well.\n\n**Rules version 12.** The lines of what version 12 adds, tokens and virtual card numbers, are in `tokens-specs.md`. A line here, in `stand-in-specs.md` or in `front-of-path-specs.md` that ends at `R` = 11 has a counterpart there; every other line that holds at version 10 holds at version 12 as well.\n')
rep('rs', 'and an `ADVICE` (`category_code` 7, which exists where `R` is 6 or higher) as', 'an `ADVICE` (`category_code` 7, which exists where `R` is 6 or higher) and a `CREDENTIAL` (`category_code` 12, which exists where `R` is 12 or higher) as', 'WIRE-020**')
rep('rs', 'If a data record (`status_flag = 0x01`) passes', 'Where the run parameter `R` is 11 or lower, if a data record (`status_flag = 0x01`) passes', 'WIRE-074**')
rep('rs', 'and its bytes 32 to 38 where it is 6 or higher;', 'its bytes 32 to 38 where it is 6 or higher and its bytes 48 to 63 where it is 12 or higher;', 'INV-013**')
rep('ss', 'has its counterpart for version 10 in `front-of-path-specs.md`.', 'has its counterpart for version 10 in `front-of-path-specs.md`, and one that says "is 6 to 11" that for version 12 in `tokens-specs.md`.')
for n in ('018', '026', '029', '034', '072'):
    rep('ss', '`R` is 6 or higher', '`R` is 6 to 11', 'STANDIN-%s**' % n)
rep('fs', 'and a line that cites such a line means the counterpart where `R` is 10 or higher.', 'and a line that cites such a line means the counterpart where `R` is 10 or higher. A line here that says "is 10 or 11" has its counterpart for version 12 in `tokens-specs.md`.')
for n in ('043', '051'):
    rep('fs', '`R` is 10 or higher', '`R` is 10 or 11', 'FRONT-%s**' % n)

# ---- engine
rep('es', '`card.network` shall declare', 'Where `R` is 11 or lower, `card.network` shall declare', 'OPS-004**')
rep('es', '`card.issuer` shall declare', 'Where `R` is 11 or lower, `card.issuer` shall declare', 'OPS-005**')
rep('es', 'The slot bytes `card.issuer` writes', 'Where `R` is 11 or lower, the slot bytes `card.issuer` writes', 'OPS-025**')
rep('es', '`card.issuer` shall leave bytes', 'Where `R` is 11 or lower, `card.issuer` shall leave bytes', 'OPS-026**')
for n in ('OPS-080', 'OPS-083', 'OPS-084', 'OPS-085', 'OPS-088', 'TICK-039', 'TICK-043', 'TICK-045'):
    rep('es', 'Where `R` is 6 or higher', 'Where `R` is 6 to 11', n + '**')
for n in ('OPS-101', 'OPS-120', 'TICK-046'):
    rep('es', 'Where `R` is 10 or higher', 'Where `R` is 10 or 11', n + '**')
rep('es', 'A line that names no value of `R` holds for all seven.', 'A line that names no value of `R` holds for all eight.')
T['es'] = T['es'].rstrip('\n') + '\n\n' + part('engine12.specs').strip('\n') + '\n'
after('ed', 'What §2 to §5 say of `R = 6` holds at 10 too, with that difference.\n', '\nA run of version 12 is as one of version 10, but for what §12 says: `card.network` and `card.issuer` own eight bytes more each, a record kind issues and ends numbers, and settlement ends those whose last month is over.\n')
rep('ed', '| 1 | `card.network` | `32..40` | `0x0000_00FF_0000_0000` | byte 1 | `PASS` |', '| 1 | `card.network` | `32..40`; at `R >= 12` also `48..56` | `0x0000_00FF_0000_0000`; at `R >= 12` `0x00FF_00FF_0000_0000` | byte 1 | `PASS` |')
rep('ed', '| `card.issuer` | `0..32` | `0x0000_0000_FFFF_FFFF` | none | `EMIT`, `DROP` |', '| `card.issuer` | `0..32`; at `R >= 12` also `56..64` | `0x0000_0000_FFFF_FFFF`; at `R >= 12` `0xFF00_0000_FFFF_FFFF` | none | `EMIT`, `DROP` |')
rep('ed', 'Bytes `48..64` belong to no operator: they are settlement\'s in APPROVAL and LEDGER and held in AUTH.', 'At `R <= 11` bytes `48..64` belong to no operator: they are settlement\'s in APPROVAL and LEDGER and reserved in AUTH. At `R >= 12` the network and the issuer own eight of them each, for AUTH alone, and lines and a test hold them to that (§12.1).')
rep('ed', 'What they answer for 10 is in §11.4.', 'What they answer for 10 is in §11.4, and for 12 in §12.6.')
T['ed'] = T['ed'].rstrip('\n') + '\n\n' + part('engine12.md').strip('\n') + '\n'

# ---- world
rep('wd', '5, 6, 10 or 12; 6, 10 or 12; 10.', '5, 6, 10 or 12; 6, 10 or 12; 10 or 12; 12.') if '5, 6, 10 or 12; 6, 10 or 12; 10.' in T['wd'] else None
rep('wd', '**Seven rules versions.**', '**Eight rules versions.**')
rep('wd', ', and version 10, in which a request says', ', version 10, in which a request says')
rep('wd', 'was presented and can be forged (`rules-design.md` §1).', 'was presented and can be forged, and version 12, in which it can carry a token or a virtual card number (`rules-design.md` §1).')
rep('wd', 'and the set `presented` a version 10 world (§15.2).', 'the set `presented` a version 10 world (§15.2) and the set `credentialed` a version 12 world (§16.2).')
rep('wd', 'they mean version 10 too, with the changes that §15 names.', 'they mean version 10 too, with the changes that §15 names. What only version 12 has is in §16, which stands on §15 in the same way.')
rep('wd', '- a line of the version 10 additions (§15.4) when `rules_version` is not 10, and the lack of one when it is;\n', '- a line of the version 10 additions (§15.4) when `rules_version` is neither 10 nor 12, and the lack of one when it is;\n- a line of the version 12 additions (§16.4) when `rules_version` is not 12, and the lack of one when it is;\n')
after('wd', '**Version 10 additions.** Thirteen lines more, in §15.4.\n', '\n**Version 12 additions.** Eleven lines more, in §16.4.\n')
rep('wd', 'has thirteen lines more than one of version 6 (§15.4).', 'has thirteen lines more than one of version 6 (§15.4), and one of version 12 eleven more than that (§16.4).')
rep('wd', 'the first 64 those of 6.\npub const MUTATION_KINDS: [&str; 75];', 'the first 64 those of 6, the first 75 those of 10.\npub const MUTATION_KINDS: [&str; 84];')
rep('wd', 'the first 64 for 6, all for 10, none for another value.', 'the first 64 for 6, the first 75 for 10, all for 12, none for another value.')
rep('wd', 'The concerns 17 to 19 are those of version 10 (§15.3).', 'The concerns 17 to 19 are those of version 10 (§15.3), and 20 and 21 those of version 12 (§16.3).')
rep('wd', 'with `rules_version` 5 also 5, 6, 10 and 12, with `rules_version` 6, 10 or 12 also 5, 6 and 7', 'with `rules_version` 5 also 5 and 6, with `rules_version` 6 or 10 also 5, 6 and 7, with `rules_version` 12 also 5, 6, 7 and 12')
rep('wd', 'W15 and W17 to W22 pass over it.', 'W15 and W17 to W23 pass over it.')
rep('wd', '| W22 | In a version 10 stream the presentations are those of §15.5 |\n', '| W22 | In a version 10 stream the presentations are those of §15.5 |\n| W23 | In a version 12 stream the numbers are those of §16.5 |\n')
rep('wd', '8 at versions 6, 10 and 12), 65,535', '8 at versions 6 and 10, 13 at version 12), 65,535')
rep('wd', 'Version 10 adds the kinds 65 to 75, which are in §15.6.', 'Version 10 adds the kinds 65 to 75, which are in §15.6, and version 12 the kinds 76 to 84, which are in §16.6.')
rep('wd', 'and at 10 those of the presentation (§15.7), and no other version can.', 'from 10 on those of the presentation (§15.7) and at 12 those of the credentials (§16.7), and no other version can.')
rep('wd', '`V10` for 10, `Unknown`', '`V10` for 10, `V12` for 12, `Unknown`')
rep('wd', '/// The settings of §15.1, at version 10.', '/// The settings of §15.1, at versions 10 and 12.')
rep('wd', 'They are drawn from in version 10 worlds only,', 'They are drawn from in worlds of version 10 or higher only,')
rep('wd', '`to_bytes` writes them at version 10 alone (`NC-GYM-CARD-WORLD-575`).', '`to_bytes` writes them at versions 10 and 12 alone (`NC-GYM-CARD-WORLD-575`).')
rep('wd', 'or a setting of §2.4 to §2.8 or §15.1 that the rules version does not have.', 'or a setting of §2.4 to §2.8, §15.1 or §16.1 that the rules version does not have.')
rep('wd', 'one of version 10 without those of §15.1,', 'one of version 10 or 12 without those of §15.1, one of version 12 without those of §16.1,')
rep('wd', 'and the version 10 additions exactly when it is 10 (`NC-GYM-CARD-WORLD-575`).', 'the version 10 additions exactly when it is 10 or 12 (`NC-GYM-CARD-WORLD-575`), and the version 12 additions exactly when it is 12 (`NC-GYM-CARD-WORLD-641`).')
rep('wd', 'One property is added, and no other stream is judged by it (`NC-GYM-CARD-WORLD-580`):', 'One property is added, and no stream of a lower version is judged by it (`NC-GYM-CARD-WORLD-580`):')
T['wd'] = T['wd'].rstrip('\n') + '\n\n' + part('world16.md').strip('\n') + '\n'

rep('ws', '`category_code` 7 that rules versions 6 and 10 define,', '`category_code` 7 that rules versions 6, 10 and 12 define,') if '`category_code` 7 that rules versions 6 and 10 define,' in T['ws'] else None
rep('ws', 'A line that names no rules version holds for 1, 2, 3, 4, 5, 6, 10 and 12, but where the part for version 10 names it as an exception.', 'A line that names no rules version holds for 1, 2, 3, 4, 5, 6, 10 and 12, but where the part for version 10 or that for version 12 names it as an exception.')
rep('ws', 'is 5, 6, 10 or 12 W21 where it is 6, 10 or 12 and W22 where it is 10, that', 'is 5, 6, 10 or 12, W21 where it is 6, 10 or 12, W22 where it is 10 or 12 and W23 where it is 12, that', 'WORLD-109**')
rep('ws', '8 at versions 6, 10 and 12) and 65,535', '8 at versions 6 and 10, 13 at version 12) and 65,535', 'WORLD-164**')
rep('ws', '§2.7, §2.8 or §15.1 the broken bound stands', '§2.7, §2.8, §15.1 or §16.1 the broken bound stands', 'WORLD-005**')
rep('ws', 'of another rules version than 10, an unknown one', 'of another rules version than 10 and 12, an unknown one', 'WORLD-539**')
for n in ('540', '541', '542', '573'):
    rep('ws', 'of rules version 10 ', 'of rules version 10 or 12 ', 'WORLD-%s**' % n)
for n in ('569', '570'):
    rep('ws', 'Where the rules version is 10,', 'Where the rules version is 10 or 12,', 'WORLD-%s**' % n)
rep('ws', 'whose `rules_version` is not 10 has', 'whose `rules_version` is neither 10 nor 12 has', 'WORLD-571**')
rep('ws', 'whose `rules_version` is 10 lacks', 'whose `rules_version` is 10 or 12 lacks', 'WORLD-572**')
rep('ws', 'when the rules version is 10, and none', 'when the rules version is 10 or 12, and none', 'WORLD-575**')
for n in ('577', '578', '579'):
    rep('ws', 'rules version is 10, if', 'rules version is 10 or 12, if', 'WORLD-%s**' % n)
rep('ws', 'rules version is not 10, `world::check`', 'rules version is neither 10 nor 12, `world::check`', 'WORLD-580**')
rep('ws', 'of a rules version 10 base', 'of a rules version 10 or 12 base', 'WORLD-583**')
T['ws'] = T['ws'].rstrip('\n') + '\n\n' + part('world16.specs').strip('\n') + '\n'

# ---- proof
rep('pd', '`--rules-version 1|2|3|4|5|6|10` chooses', '`--rules-version 1|2|3|4|5|6|10|12` chooses')
rep('pd', 'and only version 10 the ten of the presentation (§17.1);', 'only versions 10 and 12 the ten of the presentation (§17.1), and only version 12 the seven of the credentials (§18.1);')
rep('pd', 'or those of the presentation, which it knows for version 10 only.', 'those of the presentation, which it knows from version 10 on, or those of the credentials, which it knows for version 12 only.')
rep('pd', 'The ten settings of `../world/world-design.md` §15.1 have flags from `--online-permille` to `--forged-claim-permille`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1377`). The rules version 7, 8 or 9 is refused', 'The ten settings of `../world/world-design.md` §15.1 have flags from `--online-permille` to `--forged-claim-permille`, which are usage errors at every version below 10 (`NC-GYM-CARD-PROOF-1377`). The rules version 7, 8, 9 or 11 is refused')
rep('pd', '\n## References\n', '\n' + part('proof18.md').strip('\n') + '\n\n## References\n')
rep('ps', 'rules version of the manifest is 10 or higher', 'rules version of the manifest is 10 or 11', 'PROOF-1417**')
T['ps'] = T['ps'].rstrip('\n') + '\n\n' + part('proof18.specs').strip('\n') + '\n'

# ---- card-year-design
rep('cy', '| Card or wallet | simplified (version 10) | an account is its number;', '| Card or wallet | simplified (versions 10 and 12) | an account is its slot;')
rep('cy', 'and a swiped, typed or stored number is only claimed; no wallet and no token (tokens) |', 'and a swiped, typed or stored number is only claimed; in version 12 an account can have two tokens and a virtual card, whose numbers are checked against the account that the record names and never replaced by it; no wallet program and no token service exists |')
rep('cy', 'which the network tests when the issuer is late;', 'which the network tests when the issuer is late; in version 12 also a virtual card with money left at a merchant it allows, while the network refuses a token out of its place;')
rep('cy', '| 9 | Tokens and virtual card numbers | Card numbers, tokens, controls | Tokens outside their domain or expired; bad check digits; a mapping created just before a kill |', '| 9 | Tokens and virtual card numbers | Numbers beside the card, their issue and end, controls | Tokens out of their place or past their month; bad check digits; a virtual card spent twice, or past its limit; a kill between an issue, a use and a second use |')
after('cy', 'is believed, and no attack can find him. A year is run under version 10 as a whole.\n', '\nArea 9 is rules version 12 and stands on version 10 (`rules/tokens-design.md`, `decisions/tokens-and-virtual-cards.md`). Its numbers hide nothing: every record names the account, and a number beside it is right or wrong for that account. What is tested is who refuses a number, and that an approval takes its amount from a virtual card once. Resolving a number to an account in front of the engine is a later matter. A year is run under version 12 as a whole.\n')
rep('wd', 'version 6 stream, version 10 stream |', 'version 6 stream, version 10 stream, version 12 stream |')
rep('wd', '*Version 1 parameters* to *version 10 parameters* are', '*Version 1 parameters* to *version 12 parameters* are')
after('wd', '| 7 | Advice | approval slot id |\n', '| 8 | Issue or end of a number (§16.3) | account, class, the issue first |\n')
# ---- lists that lack a comma or an "and"
rep('rs', '5 or higher) an `ADVICE`', '5 or higher), an `ADVICE`', 'WIRE-020**')
rep('rs', '5 or higher its bytes 32 to 38 where it is 6 or higher and its bytes 48 to 63', '5 or higher, its bytes 32 to 38 where it is 6 or higher, and its bytes 48 to 63', 'INV-013**')
rep('rd', 'names in version 4 `mid-year-rule-design.md` §6 in version 5 and', 'names in version 4, `mid-year-rule-design.md` §6 in version 5 and')
rep('wd', '(`NC-GYM-CARD-WORLD-378`) 13 in version 5', '(`NC-GYM-CARD-WORLD-378`), 13 in version 5')
rep('wd', "(`NC-GYM-CARD-WORLD-414`) and 14 to 16", "(`NC-GYM-CARD-WORLD-414`), and 14 to 16")
rep('wd', "hold's life from 5 on those of the limits from 6 on those of stand-in from 10 on those of the presentation (§15.7) and at 12", "hold's life, from 5 on those of the limits, from 6 on those of stand-in, from 10 on those of the presentation (§15.7), and at 12")
rep('ed', '| 2, at `R >= 5` 3 |', '| 2; at `R >= 5` 3 |')
rep('pd', 'none of 1, 2, 3, 4 and 5', 'none of 1, 2, 3, 4, 5, 6, 10 and 12')
# ---- engine section 3: what no operator owns stands together
s_ = " At `R >= 12` the network and the issuer own eight of them each, for AUTH alone, and lines and a test hold them to that (§12.1)."
rep('ed', s_, '')
rep('ed', 'Ownership verification therefore reports any operator that writes there. Bytes `0..32` of a LEDGER', 'Ownership verification therefore reports any operator that writes to such bytes.' + s_ + ' Bytes `0..32` of a LEDGER')

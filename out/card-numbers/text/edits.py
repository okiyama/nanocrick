# ---- rules-design
rep('rd', '`tokens-design.md` (rules version 12, tokens and virtual card numbers)\n', '`tokens-design.md` (rules version 12, tokens and virtual card numbers), `card-numbers-design.md` (rules version 21, card numbers resolved in front of the engine)\n')
after('rd', 'two more response codes, and their end when their last month is over |\n', '| 21 | version 12 and `card-numbers-design.md` §3 to §6: drawn numbers, one for the card itself too, requests that name a number and no account, the list that leads from the one to the other, and its file |\n')
rep('rd', 'and "version 12" every run with `R >= 12`.', '"version 12" every run with `R >= 12`, and "version 21" every run with `R >= 21`.')
after('rd', 'All of its rules are in `tokens-design.md`.\n', '\nVersion 21 takes the account out of a request. The request carries a number, and a list that the stream has built up says whose it is, before any other rule looks at the record. What §3 to §8 say of an authorization leg they then say of the leg with the account written in (`card-numbers-design.md` §5). Requests alone are resolved: every other record names its account as before.\n')
rep('rd', 'and a `CREDENTIAL` has to (`tokens-design.md` §3).', 'and a `CREDENTIAL` has to (`tokens-design.md` §3). In version 21 an `ACCOUNT_OPEN` and every authorization leg have to as well (`card-numbers-design.md` §3, §5).')
rep('rd', 'and bytes 46 to 47 (`dlq_reason`). The CRC is not recomputed.', 'and bytes 46 to 47 (`dlq_reason`). The CRC is not recomputed. In version 21 the dead letter of an authorization leg repeats the resolved record (`card-numbers-design.md` §5.3).')
rep('rd', 'and `record_crc32` recomputed over the changed record.', 'and `record_crc32` recomputed over the changed record. In version 21 the leg is the resolved one, which names the account (`card-numbers-design.md` §5.3).')
after('rd', 'In a run with `R <= 11` they are neither evaluated nor named.\n', '- **VN1 to VN6** belong to version 21 and are stated in `card-numbers-design.md` §8. They need the list\'s file beside the table. In a run with `R <= 20` they are neither evaluated nor named.\n')
rep('rd', 'and both legs of a request carry the same number (`tokens-design.md` §10).\n', 'and both legs of a request carry the same number (`tokens-design.md` §10). In version 21 every account is opened with a number, no number is given twice, and a request may carry one that nobody has (`card-numbers-design.md` §10).\n')
rep('rd', 'those of version 12 in `tokens-examples.md`.', 'those of version 12 in `tokens-examples.md`, those of version 21 in `card-numbers-examples.md`.')
rep('rd', 'HR-T1 to HR-T15 in `tokens-design.md` §13.', 'HR-T1 to HR-T15 in `tokens-design.md` §13, those of card numbers HR-N1 to HR-N8 in `card-numbers-design.md` §15.')
rep('rd', '| First digit of the numbers of version 12 (`tokens-design.md` §2) | 9 |', '| First digit of the numbers of versions 12 and 21 (`tokens-design.md` §2) | 9 |')
rep('rd', '12, with these and tokens and virtual card numbers |', '12, with these and tokens and virtual card numbers; 21, with these and card numbers resolved in front of the engine |')
rep('rd', '| Card numbers, resolved in front of the intake; an account that changes its number | payload `32..64` of the authorization legs. AUTH `48..64` and `secondary_value` are used by version 12 (`tokens-design.md` §4.1), which leaves both of these to later areas (§12 there) |', '| An account that changes its number | payload `32..64` of the authorization legs. AUTH `48..64` and `secondary_value` are used by version 12 (`tokens-design.md` §4.1), and version 21 never replaces a number (`card-numbers-design.md` §14) |')
after('rd', 'Its lines are in `tokens-specs.md` |\n', '| `NUMBER` | `card-numbers-design.md`: the drawn number, creation, the list, the resolved record, the file and its restart, VN1 to VN6. Its lines are in `card-numbers-specs.md` |\n')
after('rd', '- `tokens-design.md`: tokens and virtual card numbers, and the refusal of a number where it is not good\n', '- `card-numbers-design.md`: requests that name a card number, and the list that finds the account\n')

# ---- rules-specs, tokens-specs
after('rs', 'every other line that holds at version 10 holds at version 12 as well.\n', '\n**Rules version 21.** The lines of what version 21 adds, card numbers resolved in front of the engine, are in `card-numbers-specs.md`. Every other line that holds at version 12 holds at version 21 as well, on the *resolved record* defined there wherever it speaks of an authorization leg.\n')
rep('rs', 'When a data record passes every host check, has bit 0', 'When a data record passes every host check, has, where the run parameter `R` is 21 or higher, a `category_code` other than 1, has bit 0', 'WIRE-083**')
rep('ts', 'These are the lines of rules version 12.', 'These are the lines of rules version 12. A line here that says "is 12 to 20" has its counterpart for version 21 in `card-numbers-specs.md`, and there every line that speaks of an authorization leg speaks of the resolved record.')
for n in ('005', '007', '008', '009', '010', '013', '045'):
    rep('ts', '`R` is 12 or higher', '`R` is 12 to 20', 'TOKEN-%s**' % n)
rep('ts', 'A number names the account that `account_slot` names already; no line here replaces one by the other.', 'A number names the account that `account_slot` names already; no line here replaces one by the other. Where `R` is 21 or higher that is done before these lines apply (`card-numbers-specs.md`).')

# ---- tokens-design
rep('td', '**What a number is here.** Every request names', '**What a number is here.** Below version 21 every request names')
rep('td', 'It does not model that a merchant is kept from knowing the card.\n', 'It does not model that a merchant is kept from knowing the card. In version 21 a request names a number alone and the number says nothing of its account; `card-numbers-design.md` has what then changes in §2, §3.1 and §9 here.\n')
rep('td', 'The number is computed from the account and never stored. Whoever sees one can compute the others.\n', 'The number is computed from the account and never stored. Whoever sees one can compute the others. In version 21 the eight digits `A…` are drawn, and neither is true any more (`card-numbers-design.md` §3).\n')
rep('td', 'Here it closes when numbers are resolved in front of the engine (§12).', 'In version 21 it does not exist here either: the card\'s own number has digits of its own (`card-numbers-design.md` §7).')
l = next(l for l in T['td'].split('\n') if l.startswith('| Card numbers resolved in front of the engine |'))
rep('td', l, '| Card numbers resolved in front of the engine | Version 21 (`card-numbers-design.md`). A number no longer contains its account, `FRONT-012` covers it as it is, and the first point of §9 goes away. The form test of §3.1 compares with the issuer and the class alone, and the list decides the rest |')

# ---- engine
rep('es', 'A line that names no value of `R` holds for all eight.', 'A line that names no value of `R` holds for all nine.')
for n in ('126', '130', '134'):
    rep('es', 'Where `R` is 12 or higher', 'Where `R` is 12 to 20', 'OPS-%s**' % n)
rep('es', 'The source that `assemble` puts', 'Where `R` is 20 or lower, the source that `assemble` puts', 'SETTLE-078**')
T['es'] = T['es'].rstrip('\n') + '\n\n' + part('engine13.specs').strip('\n') + '\n'
rep('ed', 'Any other memory is scratch that a restart may lose.', 'Any other memory is scratch that a restart may lose. Version 21 has one exception, the list of card numbers, and a savepoint counts it as it counts the sinks (§13.1).')
rep('ed', 'inside a wrapper that notes the approval slots its records address (§4.1) |', 'inside a wrapper that notes the approval slots its records address (§4.1); at `R >= 21` the resolver of §13 stands between the two |')
after('ed', 'a record kind issues and ends numbers, and settlement ends those whose last month is over.\n', '\nA run of version 21 is as one of version 12, but for what §13 says: a second wrapper around the source gives each request its account, and keeps the list it needs in a file of its own. The operators and settlement are those of version 12, but for the form that `card.edge` asks of a number.\n')
after('ed', '| `egress.bin`, `dlq.bin` | the sinks |\n', '| `numbers.bin` | at `R >= 21`, the list of card numbers (§13.4) |\n')
rep('ed', '- A file that a run writes, `lock` and the six of step 7, must', '- A file that a run writes, `lock`, the six of step 7 and at `R >= 21` `numbers.bin`, must')
rep('ed', 'A file operation that fails at any step for another reason', 'At `R >= 21` the steps 7, 8 and 9 look at `numbers.bin` as well (§13.4).\n\nA file operation that fails at any step for another reason')
rep('ed', 'On a fresh start the engine cuts both sinks to zero, whatever they held.', 'On a fresh start the engine cuts both sinks to zero, whatever they held, and at `R >= 21` the resolver does the same with `numbers.bin` (§13.3).')
after('ed', '| `CARD-E-SINK-MISSING` | 65 | A sink file is gone whose records a valid image counts |\n', '| `CARD-E-NUMBERS` | 65 | At `R >= 21`, `numbers.bin` is not the list that a valid image counts (§13.5) |\n')
rep('ed', 'What they answer for 10 is in §11.4, and for 12 in §12.6.', 'What they answer for 10 is in §11.4, for 12 in §12.6, and for 21 in §13.6.')
T['ed'] = T['ed'].rstrip('\n') + '\n\n' + part('engine13.md').strip('\n') + '\n'

# ---- world
rep('wd', '**Eight rules versions.**', '**Nine rules versions.**')
rep('wd', ', and version 12, in which it can carry a token or a virtual card number (`rules-design.md` §1).', ', version 12, in which it can carry a token or a virtual card number, and version 21, in which it names a number and no account (`rules-design.md` §1).')
rep('wd', 'the set `presented` a version 10 world (§15.2) and the set `credentialed` a version 12 world (§16.2).', 'the set `presented` a version 10 world (§15.2), the set `credentialed` a version 12 world (§16.2) and the set `resolved` a version 21 world (§17.2).')
rep('wd', 'What only version 12 has is in §16, which stands on §15 in the same way.', 'What only version 12 has is in §16, which stands on §15 in the same way, and what only version 21 has in §17, which stands on §16.')
rep('wd', '*Version 1 parameters* to *version 12 parameters* are', '*Version 1 parameters* to *version 21 parameters* are')
rep('wd', ', and 20 and 21 those of version 12 (§16.3).', ', 20 and 21 those of version 12 (§16.3), and 22 and 23 those of version 21 (§17.3).')
rep('wd', 'They are drawn from in version 12 worlds only,', 'They are drawn from in worlds of version 12 or higher only,')
rep('wd', 'and one of version 12 eleven more than that (§16.4).', 'one of version 12 eleven more than that (§16.4), and one of version 21 two more again (§17.4).')
rep('wd', '- a line of the version 12 additions (§16.4) when `rules_version` is not 12, and the lack of one when it is;\n', '- a line of the version 12 additions (§16.4) when `rules_version` is neither 12 nor 21, and the lack of one when it is;\n- a line of the version 21 additions (§17.4) when `rules_version` is not 21, and the lack of one when it is;\n')
after('wd', '**Version 12 additions.** Eleven lines more, in §16.4.\n', '\n**Version 21 additions.** Two lines more, in §17.4.\n')
after('wd', '| W23 | In a version 12 stream the numbers are those of §16.5 |\n', '| W24 | In a version 21 stream each number is given to one account, and no request names one (§17.5) |\n')
rep('wd', 'with `rules_version` 12 also 5, 6, 7 and 12', 'with `rules_version` 12 or 21 also 5, 6, 7 and 12')
rep('wd', ', and version 12 the kinds 76 to 84, which are in §16.6.', ', version 12 the kinds 76 to 84, which are in §16.6, and version 21 the kinds 85 to 93, which are in §17.6.')
rep('wd', '13 at version 12), 65,535', '13 at versions 12 and 21), 65,535')
rep('wd', 'and at 12 those of the credentials (§16.7), and no other version can.', 'from 12 on those of the credentials (§16.7) and at 21 the one of §17.7, and no other version can.')
rep('wd', '`V12` for 12, `Unknown`', '`V12` for 12, `V21` for 21, `Unknown`')
rep('wd', 'pub const MUTATION_KINDS: [&str; 84];', 'pub const MUTATION_KINDS: [&str; 93];')
rep('wd', 'the first 75 for 10, all for 12, none for another value.', 'the first 75 for 10, the first 84 for 12, all for 21, none for another value.')
rep('wd', 'one of version 12 without those of §16.1,', 'one of version 12 or 21 without those of §16.1, one of version 21 without that of §17.1,')
rep('wd', 'and the version 12 additions exactly when it is 12 (`NC-GYM-CARD-WORLD-641`).', 'the version 12 additions exactly when it is 12 or 21 (`NC-GYM-CARD-WORLD-641`), and the version 21 additions exactly when it is 21 (`NC-GYM-CARD-WORLD-665`).')
rep('wd', 'The reader refuses the eleven at another version, their absence at version 12, and values outside §16.1', 'The reader refuses the eleven below version 12, their absence at 12 and 21, and values outside §16.1')
rep('wd', '`to_bytes` writes them at version 12 alone (`NC-GYM-CARD-WORLD-641`)', '`to_bytes` writes them at versions 12 and 21 alone (`NC-GYM-CARD-WORLD-641`)')
rep('wd', '/// The settings of §16.1, at version 12.', '/// The settings of §16.1, at versions 12 and 21.')
T['wd'] = T['wd'].rstrip('\n') + '\n\n' + part('world17.md').strip('\n') + '\n'

rep('ws', 'where the part for version 10 or that for version 12 names it as an exception.', 'where the part for version 10, that for version 12 or that for version 21 names it as an exception.')
rep('ws', '§2.8, §15.1 or §16.1 the broken bound stands', '§2.8, §15.1, §16.1 or §17.1 the broken bound stands', 'WORLD-005**')
rep('ws', ' and W23 where it is 12, that', ', W23 where it is 12 or 21 and W24 where it is 21, that', 'WORLD-109**')
rep('ws', '13 at version 12) and 65,535', '13 at versions 12 and 21) and 65,535', 'WORLD-164**')
rep('ws', 'of another rules version than 12, an unknown one', 'of another rules version than 12 and 21, an unknown one', 'WORLD-605**')
rep('ws', 'If parameters of rules version 12 have', 'If parameters of rules version 12 or 21 have', 'WORLD-606**')
rep('ws', 'of a rules version 12 base', 'of a rules version 12 or 21 base', 'WORLD-617**')
for n in ('619', '620'):
    rep('ws', 'Where the rules version is 12,', 'Where the rules version is 12 or 21,', 'WORLD-%s**' % n)
rep('ws', 'whose `rules_version` is not 12 has', 'whose `rules_version` is neither 12 nor 21 has', 'WORLD-621**')
rep('ws', 'whose `rules_version` is 12 lacks one, or one of rules version 12 has', 'whose `rules_version` is 12 or 21 lacks one, or one of rules version 12 or 21 has', 'WORLD-621**')
rep('ws', 'when the rules version is 12, and none', 'when the rules version is 12 or 21, and none', 'WORLD-641**')
for n in ('638', '640'):
    rep('ws', 'rules version is 12, `world::check`', 'rules version is 12 or 21, `world::check`', 'WORLD-%s**' % n)
rep('ws', 'rules version is 12, `world::check`', 'rules version is 12 or 21, `world::check`', 'WORLD-623**')
rep('ws', 'and where it is not 12 never.', 'and where it is neither 12 nor 21 never.', 'WORLD-623**')
rep('ws', 'has rules version 12, `world::mutate`', 'has rules version 12 or 21, `world::mutate`', 'WORLD-643**')
T['ws'] = T['ws'].rstrip('\n') + '\n\n' + part('world17.specs').strip('\n') + '\n'

# ---- proof
rep('pd', '`--rules-version 1|2|3|4|5|6|10|12` chooses', '`--rules-version 1|2|3|4|5|6|10|12|21` chooses')
rep('pd', ', and only version 12 the seven of the credentials (§18.1);', ', only versions 12 and 21 the seven of the credentials (§18.1), and only version 21 the one of §19.1;')
rep('pd', 'or those of the credentials, which it knows for version 12 only.', 'those of the credentials, which it knows from version 12 on, or the two of version 21.')
rep('pd', 'which are usage errors at every other version (`NC-GYM-CARD-PROOF-1435`).', 'which are usage errors at every version below 12 (`NC-GYM-CARD-PROOF-1435`).')
rep('pd', '| — | A token hides the card\'s number | **False**. Every leg names', '| — | A token hides the card\'s number | **False** below version 21 (§19.7). Every leg names')
rep('pd', '| — | The controls of a virtual card bind whoever knows its number | **False**. A request', '| — | The controls of a virtual card bind whoever knows its number | **False** below version 21. A request')
rep('pd', '\n## References\n', '\n' + part('proof19.md').replace('@@MUTANTS@@', part('mutants.md').strip('\n')).strip('\n') + '\n\n## References\n')
rep('ps', 'have a rules version other than 12, whatever', 'have a rules version other than 12 and 21, whatever', 'PROOF-1435**')
rep('ps', 'The kill schedule shall map', 'Where the rules version of the manifest is 20 or lower, the kill schedule shall map', 'PROOF-083**')
rep('ps', 'When a `restore` kill is planned, its index', 'Where the rules version of the manifest is 20 or lower, when a `restore` kill is planned, its index', 'PROOF-088**')
T['ps'] = T['ps'].rstrip('\n') + '\n\n' + part('proof19.specs').strip('\n') + '\n'

# ---- card-year-design
rep('cy', 'whose numbers are checked against the account that the record names and never replaced by it;', 'whose numbers are checked against the account that the record names; in version 21 a request names a number and no account, and the card year finds the account by it;')
rep('cy', 'Its numbers hide nothing: every record names', 'Its numbers hide nothing: every record of a version 12 year names')
rep('cy', 'Resolving a number to an account in front of the engine is a later matter. A year is run under version 12 as a whole.\n', 'A year is run under version 12 as a whole.\n\nRules version 21 stands on version 12 and takes the account out of the request (`rules/card-numbers-design.md`, `decisions/card-numbers.md`). The numbers are drawn, the stream says once whose each one is, and a wrapper around the source finds the account before the engine takes a slot. The list it keeps is the first state beside the slot table. What is tested is that a kill leaves the two in step: a number that was given after the last commit is unknown again, and one that was given before it is not.\n')

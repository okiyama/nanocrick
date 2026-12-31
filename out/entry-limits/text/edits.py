def bound(f, prefix, n, lo):                                # "R is lo or higher" -> "R is lo to 19"
    rep(f, '`R` is %d or higher' % lo, '`R` is %d to 19' % lo, '%s-%s**' % (prefix, n))
# ---- rules-design
rep('rd', '`tokens-design.md` (rules version 12, tokens and virtual card numbers)', '`tokens-design.md` (rules version 12, tokens and virtual card numbers), `entry-limits-design.md` (rules version 20, limits by entry method, and giving back to a virtual card)')
after('rd', 'two more response codes, and their end when their last month is over |\n', '| 20 | version 12 and `entry-limits-design.md` §2 to §5: a ceiling and points for requests that prove nothing, one more response code, one byte more of an account and one bit more of an approval, a bound on the numbers that a request without a proof may carry, and an amount left on a virtual card that follows the use of its approvals |\n')
rep('rd', 'and "version 12" every run with `R >= 12`. A number', '"version 12" every run with `R >= 12`, and "version 20" every run with `R >= 20`. A number')
after('rd', 'it never takes the account\'s place. All of its rules are in `tokens-design.md`.\n', '\nVersion 20 bounds what a request that proves nothing can take, by its entry method and by points for each cycle, and gives a virtual card back what an approval did not use. A request without a proof that leaps over sixteen numbers changes nothing, so §5.2 and §5.3 hold for the others. All of its rules are in `entry-limits-design.md`.\n')
rep('rd', '| 39 | u8 | reserved (network) | — | |', '| 39 | u8 | `entry_points` | I, S | version 20: points that requests without proof have used since the last cycle close (`entry-limits-design.md` §2.2) |')
after('rd', 'and a refusal is code 10, `DECLINED_CONTROL` (`tokens-design.md` §5.2).\n', '\nIn version 20 the network tests a request in time that is only claimed against a ceiling and against the points of the cycle. The refusal is code 11, `DECLINED_ENTRY`, and stands behind the request limit and before the controls of a virtual card (`entry-limits-design.md` §4).\n')
rep('rd', 'Codes 11 to 14 are reserved, below version 12', 'Codes 12 to 14 are reserved, below version 20 code 11 is too, below version 12')
rep('rd', 'below version 12 codes 9 and 10 are too, below version 10 code 8,', 'below version 12 codes 9 and 10, below version 10 code 8,')
rep('rd', 'and no stream produces 11 to 14.', 'and no stream produces 11 to 14. In version 20 code 11 is a decline as well, and no stream produces 12 to 14.')
rep('rd', 'also ends numbers (`tokens-design.md` §4.3).\n', 'also ends numbers (`tokens-design.md` §4.3), and one of version 20 sets `entry_points` and `card_left` (`entry-limits-design.md` §2.3 and §5.2).\n')
after('rd', 'with what version 12 changes in V13, VS5, VF2 and VF4. In a run with `R <= 11` they are neither evaluated nor named.\n', '- **VE1 to VE9** belong to version 20 and are stated in `entry-limits-design.md` §8, with what version 20 changes in V13, VF1, VF3, VT1, VT3 and VT6. In a run with `R <= 19` they are neither evaluated nor named.\n')
rep('rd', 'those of version 12 in `tokens-examples.md`.', 'those of version 12 in `tokens-examples.md`, those of version 20 in `entry-limits-examples.md`.')
rep('rd', 'HR-T1 to HR-T15 in `tokens-design.md` §13.', 'HR-T1 to HR-T15 in `tokens-design.md` §13, those of the limits by entry method HR-E1 to HR-E12 in `entry-limits-design.md` §13.')
rep('rd', '12, with these and tokens and virtual card numbers |', '12, with these and tokens and virtual card numbers; 20, with these and limits by entry method |')
after('rd', 'Its lines are in `tokens-specs.md` |\n', '| `ENTRY` | `entry-limits-design.md`: the ceilings and the points, the entry test and its place, code 11, `AUTH.entry_points`, the mark on an approval, the amount that a virtual card gets back, numbers out of reach, VE1 to VE9 and the version 20 forms of V13, VF1, VF3, VT1, VT3 and VT6. Its lines are in `entry-limits-specs.md` |\n')
after('rd', '- `tokens-design.md`: tokens and virtual card numbers, and the refusal of a number where it is not good\n', '- `entry-limits-design.md`: limits by entry method, and what a virtual card gets back\n')
rep('rd', 'the four of stand-in as in `stand-in-design.md` §2 |', 'the four of stand-in as in `stand-in-design.md` §2; the five of the entry limits as in `entry-limits-design.md` §2.1 |')

# ---- front-of-path-design, tokens-design
rep('fd', 'Bit 7 is the one bit that is left. It is kept for one fact of a later version. A number of version 12 does not use it: the approval does not say under which number it was given (`tokens-design.md` §9).', 'Bit 7 is 0 up to version 19. From version 20 on it says that the approval was made with the virtual card (`entry-limits-design.md` §5.1).')
rep('fd', '| Limits by the way a card was presented | bit 7 of `presentation` | its own rule |\n', '')
rep('fd', '| Limits by entry method | the mode on each request, in the message under the key; `op_scratch[0]` for the operators | its limits, the bytes that count against them, and a place in the order of §5.1 |', '| Limits by entry method | the mode on each request, in the message under the key; `op_scratch[0]` for the operators; bit 7 of `presentation` | its limits, the byte that counts against them, and a place in the order of §5.1 (`entry-limits-design.md`) |')
rep('fd', 'and bit 7 is 0 | every barrier |', 'and bit 7 is 0 below version 20 | every barrier |')
rep('td', '"Version 12" as a mark means every run with `R >= 12`. Below it none of this exists.', '"Version 12" as a mark means every run with `R >= 12`. Below it none of this exists. Version 20 changes three things of it: one test more in the order of §5.2, the amounts of §5.4 that come back, and VT1, VT3 and VT6 of §8 (`entry-limits-design.md`).')
rep('td', 'To give an amount back, the approval would have to say which number it came under, and no approval has that.', 'To give an amount back, the approval would have to say which number it came under, and no approval has that below version 20.')
rep('td', '| Reversal and parts | An approval does not say which number it came under, and a clearing carries none. A reversal gives a virtual card nothing back (§5.4) unless that area writes the number, or its class, on the approval |', '| Reversal and parts | An approval does not say which number it came under, and a clearing carries none. A reversal gives a virtual card nothing back (§5.4) below version 20, whose approvals say that they are the virtual card\'s |')
rep('td', '| Limits by entry method | Its counters are the issuer\'s and know no number. Where it gives amounts back to the account within a cycle, `card_left` does not follow. For `card_left` to come back it would have to hold less than nothing for a while, since a reversal can come after a later approval; it is unsigned here |', '| Limits by entry method | `card_left` becomes a signed number, since a charge can come after a later approval, and the end of the rule that it only falls (`entry-limits-design.md` §5) |')

# ---- specs of the rules
after('rs', 'every other line that holds at version 10 holds at version 12 as well.\n', '\n**Rules version 20.** The lines of what version 20 adds, limits by entry method and what a virtual card gets back, are in `entry-limits-specs.md`. A line in `stand-in-specs.md`, `front-of-path-specs.md` or `tokens-specs.md` that ends at `R` = 19 has a counterpart there; every other line that holds at version 12 holds at version 20 as well.\n')
rep('rs', 'its bytes 32 to 38 where it is 6 or higher and its bytes 48 to 63 where it is 12 or higher;', 'its bytes 32 to 38 where it is 6 or higher, its byte 39 where it is 20 or higher and its bytes 48 to 63 where it is 12 or higher;', 'INV-013**')
rep('ss', 'and one that says "is 6 to 11" that for version 12 in `tokens-specs.md`.', 'one that says "is 6 to 11" that for version 12 in `tokens-specs.md`, and one that says "is 6 to 19" that for version 20 in `entry-limits-specs.md`.')
bound('ss', 'STANDIN', '052', 6)
# a request out of reach (ENTRY-058) is what these four lines speak of too, as worded
rep('rs', 'finds `n − window_base >= 16` (`AUTH.window_base` (`u16` at byte 2) of the slot it addresses), the card year', 'finds `n − window_base >= 16` (`AUTH.window_base` (`u16` at byte 2) of the slot it addresses), and `NC-GYM-CARD-RULES-ENTRY-058` does not apply to it, the card year', 'AUTH-010**')
rep('ms', 'on every accepted `AUTH_DECIDE` record, with', 'on every accepted `AUTH_DECIDE` record to which `NC-GYM-CARD-RULES-ENTRY-058` does not apply, with', 'LIMIT-020**')
rep('ms', 'with the accepted `AUTH_DECIDE` records of the account that stand', 'with the accepted `AUTH_DECIDE` records of the account to which `NC-GYM-CARD-RULES-ENTRY-058` does not apply that stand', 'LIMIT-047**')
rep('ss', 'to which `STANDIN-051` does not apply is accepted', 'to which neither `STANDIN-051` nor `NC-GYM-CARD-RULES-ENTRY-058` applies is accepted', 'STANDIN-042**')
rep('fs', 'A line here that says "is 10 or 11" has its counterpart for version 12 in `tokens-specs.md`.', 'A line here that says "is 10 or 11" has its counterpart for version 12 in `tokens-specs.md`, and one that says "is 10 to 19" that for version 20 in `entry-limits-specs.md`.')
for n in ('040', '046', '048'):
    bound('fs', 'FRONT', n, 10)
rep('ts', 'These are the lines of rules version 12.', 'These are the lines of rules version 12. A line here that says "is 12 to 19" has its counterpart for version 20 in `entry-limits-specs.md`.')
for n in ('011', '023', '037', '038', '047', '053', '057', '059', '060', '061', '062', '063', '066', '068', '071', '073', '077'):
    bound('ts', 'TOKEN', n, 12)

# ---- engine
rep('es', 'A line that names no value of `R` holds for all eight.', 'A line that names no value of `R` holds for all nine.')
bound('es', 'TICK', '042', 6)
rep('es', '`card.network` shall return `PASS` for every record it receives.', 'Where `R` is 19 or lower, `card.network` shall return `PASS` for every record it receives.', 'OPS-013**')
rep('es', 'carries an issuer other than the one that holds the account it names (`rules-design.md` §2.4), then', 'carries an issuer other than the one that holds the account it names (`rules-design.md` §2.4), and `NC-GYM-CARD-ENGINE-OPS-149` does not drop it, then', 'OPS-011**')
rep('es', 'for request number 65,535 that is not below `network_next`, it shall', 'for request number 65,535 that is not below `network_next` and that `NC-GYM-CARD-ENGINE-OPS-149` does not drop, it shall', 'OPS-087**')
rep('ed', '`0x0000_00FF_0000_0000`; at `R >= 12` `0x00FF_00FF_0000_0000` | byte 1 | `PASS` |', '`0x0000_00FF_0000_0000`; at `R >= 12` `0x00FF_00FF_0000_0000` | byte 1 | `PASS`; at `R >= 20` also `DROP` (§13.1) |')
rep('ed', 'it ends here because `card.network` always passes a record on.', 'it ends here because `card.network` always passes a `PAYMENT` on.')
for n in ('109', '112'):
    bound('es', 'OPS', n, 10)
for n in ('129', '130', '131'):
    bound('es', 'OPS', n, 12)
bound('es', 'TICK', '047', 12)
T['es'] = T['es'].rstrip('\n') + '\n\n' + part('engine13.specs').strip('\n') + '\n'
after('ed', 'and settlement ends those whose last month is over.\n', '\nA run of version 20 is as one of version 12, but for what §13 says: `card.network` makes one test more, and settlement sets one byte of the network\'s and gives amounts back to a virtual card.\n')
rep('ed', 'What they answer for 10 is in §11.4, and for 12 in §12.6.', 'What they answer for 10 is in §11.4, for 12 in §12.6, and for 20 in §13.4.')
rep('ed', '`network_next` between them is the operator\'s alone (`NC-GYM-CARD-ENGINE-TICK-042`), so the reset is two writes and not one of eight bytes.', '`network_next` between them is the operator\'s alone (`NC-GYM-CARD-ENGINE-TICK-042`), so the reset is two writes and not one of eight bytes. Byte 39 behind them is the operator\'s alone up to version 19 (§13.3).')
T['ed'] = T['ed'].rstrip('\n') + '\n\n' + part('engine13.md').strip('\n') + '\n'

# ---- world
rep('wd', '**Eight rules versions.**', '**Nine rules versions.**')
rep('wd', 'and can be forged, and version 12, in which it can carry a token or a virtual card number (`rules-design.md` §1).', 'and can be forged, version 12, in which it can carry a token or a virtual card number, and version 20, in which one that proves nothing has limits (`rules-design.md` §1).')
rep('wd', 'the set `presented` a version 10 world (§15.2) and the set `credentialed` a version 12 world (§16.2).', 'the set `presented` a version 10 world (§15.2), the set `credentialed` a version 12 world (§16.2) and the set `limited` a version 20 world (§17.2).')
rep('wd', 'which stands on §15 in the same way.', 'which stands on §15 in the same way, and what only version 20 has in §17, which stands on §16.')
rep('wd', 'version 10 stream, version 12 stream |', 'version 10 stream, version 12 stream, version 20 stream |')
rep('wd', '; 10, 12 or 20; 12. *Version 1 parameters* to *version 12 parameters* are', '; 10, 12 or 20; 12 or 20; 20. *Version 1 parameters* to *version 20 parameters* are')
rep('wd', '(§16.4) when `rules_version` is not 12, and the lack of one when it is;\n', '(§16.4) when `rules_version` is neither 12 nor 20, and the lack of one when it is;\n- a line of the version 20 additions (§17.4) when `rules_version` is not 20, and the lack of one when it is;\n')
after('wd', '**Version 12 additions.** Eleven lines more, in §16.4.\n', '\n**Version 20 additions.** Eleven lines more, in §17.4.\n')
rep('wd', 'and one of version 12 eleven more than that (§16.4).', 'one of version 12 eleven more than that (§16.4), and one of version 20 again eleven more (§17.4).')
rep('wd', 'the first 64 those of 6, the first 75 those of 10.\npub const MUTATION_KINDS: [&str; 84];', 'the first 64 those of 6, the first 75 those of 10, the first 84 those of 12.\npub const MUTATION_KINDS: [&str; 90];')
rep('wd', 'the first 75 for 10, all for 12, none for another value.', 'the first 75 for 10, the first 84 for 12, all for 20, none for another value.')
rep('wd', 'and 20 and 21 those of version 12 (§16.3).', 'and 20 and 21 those of version 12 (§16.3), and 22 and 23 those of version 20 (§17.3).')
rep('wd', 'with `rules_version` 12 also 5, 6, 7 and 12', 'with `rules_version` 12 or 20 also 5, 6, 7 and 12')
rep('wd', '| W23 | In a version 12 stream the numbers are those of §16.5 |', '| W23 | In a version 12 or version 20 stream the numbers are those of §16.5 |')
rep('wd', '8 at versions 6 and 10, 13 at version 12), 65,535', '8 at versions 6 and 10, 13 at versions 12 and 20), 65,535')
rep('wd', 'and version 12 the kinds 76 to 84, which are in §16.6.', 'and version 12 the kinds 76 to 84, which are in §16.6, and version 20 the kinds 85 to 90, which are in §17.6.')
rep('wd', 'and at 12 those of the credentials (§16.7), and no other version can.', 'from 12 on those of the credentials (§16.7) and at 20 those of the entry limits (§17.7), and no other version can.')
rep('wd', '`V12` for 12, `Unknown`', '`V12` for 12, `V20` for 20, `Unknown`')
rep('wd', '/// The settings of §16.1, at version 12.', '/// The settings of §16.1, at versions 12 and 20.')
rep('wd', 'They are drawn from in version 12 worlds only,', 'They are drawn from in worlds of version 12 or higher only,')
rep('wd', 'for the reusable kinds 4 and 6.', 'for the reusable kinds 4 and 6; at version 20 the factor is a setting (§17.1).')
rep('wd', 'and `to_bytes` writes them at version 12 alone (`NC-GYM-CARD-WORLD-641`).', 'and `to_bytes` writes them at versions 12 and 20 alone (`NC-GYM-CARD-WORLD-641`).')
rep('wd', 'or a setting of §2.4 to §2.8, §15.1 or §16.1 that the rules version does not have.', 'or a setting of §2.4 to §2.8, §15.1, §16.1 or §17.1 that the rules version does not have.')
rep('wd', 'one of version 12 without those of §16.1,', 'one of version 12 or 20 without those of §16.1, one of version 20 without those of §17.1,')
rep('wd', 'and the version 12 additions exactly when it is 12 (`NC-GYM-CARD-WORLD-641`).', 'the version 12 additions exactly when it is 12 or 20 (`NC-GYM-CARD-WORLD-641`), and the version 20 additions exactly when it is 20 (`NC-GYM-CARD-WORLD-671`).')
rep('wd', 'One property is added, and no other stream is judged by it (`NC-GYM-CARD-WORLD-623`):', 'One property is added, and no stream of a lower version is judged by it (`NC-GYM-CARD-WORLD-623`):')
T['wd'] = T['wd'].rstrip('\n') + '\n\n' + part('world17.md').strip('\n') + '\n'

rep('ws', 'but where the part for version 10 or that for version 12 names it as an exception.', 'but where the part for version 10, that for version 12 or that for version 20 names it as an exception.')
rep('ws', 'and W23 where it is 12, that', 'and W23 where it is 12 or 20, that', 'WORLD-109**')
rep('ws', '13 at version 12) and 65,535', '13 at versions 12 and 20) and 65,535', 'WORLD-164**')
rep('ws', '§2.8, §15.1 or §16.1 the broken bound stands', '§2.8, §15.1, §16.1 or §17.1 the broken bound stands', 'WORLD-005**')
rep('ws', 'of another rules version than 12, an unknown one', 'of another rules version than 12 and 20, an unknown one', 'WORLD-605**')
for n in ('606', '607'):
    rep('ws', 'parameters of rules version 12 have', 'parameters of rules version 12 or 20 have', 'WORLD-%s**' % n)
rep('ws', 'of a rules version 12 base', 'of a rules version 12 or 20 base', 'WORLD-617**')
for n in ('619', '620'):
    rep('ws', 'Where the rules version is 12,', 'Where the rules version is 12 or 20,', 'WORLD-%s**' % n)
rep('ws', 'whose `rules_version` is not 12 has', 'whose `rules_version` is neither 12 nor 20 has', 'WORLD-621**')
rep('ws', 'one whose `rules_version` is 12 lacks one, or one of rules version 12 has', 'one whose `rules_version` is 12 or 20 lacks one, or one of rules version 12 or 20 has', 'WORLD-621**')
rep('ws', 'when the rules version is 12, and none', 'when the rules version is 12 or 20, and none', 'WORLD-641**')
for n in ('638', '622', '639', '640', '623'):
    rep('ws', 'rules version is 12,', 'rules version is 12 or 20,', 'WORLD-%s**' % n)
rep('ws', 'and where it is not 12 never.', 'and where it is neither 12 nor 20 never.', 'WORLD-623**')
rep('ws', 'Where the base stream has rules version 12,', 'Where the base stream has rules version 12 or 20,', 'WORLD-643**')
T['ws'] = T['ws'].rstrip('\n') + '\n\n' + part('world17.specs').strip('\n') + '\n'

# ---- proof
rep('pd', '`--rules-version 1|2|3|4|5|6|10|12` chooses', '`--rules-version 1|2|3|4|5|6|10|12|20` chooses')
rep('pd', 'and only version 12 the seven of the credentials (§18.1);', 'only versions 12 and 20 the seven of the credentials (§18.1), and only version 20 the ten of the entry limits (§19.1);')
rep('pd', 'or those of the credentials, which it knows for version 12 only.', 'those of the credentials, which it knows from version 12 on, or those of the entry limits, which it knows for version 20 only.')
rep('pd', 'have flags from `--wallet-permille` to `--number-misuse-permille`, which are usage errors at every other version (`NC-GYM-CARD-PROOF-1435`).', 'have flags from `--wallet-permille` to `--number-misuse-permille`, which are usage errors at every version below 12 (`NC-GYM-CARD-PROOF-1435`).')
rep('ps', 'have a rules version other than 12, whatever', 'have a rules version other than 12 and 20, whatever', 'PROOF-1435**')
rep('ps', 'rules version of the manifest is 12 or higher', 'rules version of the manifest is 12 to 19', 'PROOF-1470**')
rep('pd', '\n## References\n', '\n' + part('proof19.md').strip('\n') + '\n\n## References\n')
T['ps'] = T['ps'].rstrip('\n') + '\n\n' + part('proof19.specs').strip('\n') + '\n'

# ---- card-year-design
rep('cy', 'simplified (versions 10, 12 and 20) | an account is its slot;', 'simplified (versions 10 and 12) | an account is its slot;')
rep('cy', 'while the network refuses a token out of its place;', 'while the network refuses a token out of its place; in version 20 also, for a request that proves nothing, a ceiling by the way the card was read and points for each cycle;')
after('cy', 'A year is run under version 12 as a whole.\n', '\nRules version 20 completes areas 9 and 10 and stands on version 12 (`rules/entry-limits-design.md`, `decisions/entry-limits.md`). It bounds what a stolen number can take in a cycle, at the price that a stranger can lock the cardholder out of every purchase that proves nothing, it bounds the numbers that such a purchase may carry, since one with the last number took the account out of service (a stranger still can, with one for every sixteen numbers), and it gives a virtual card back what an approval did not use. Every amount in it is this house\'s own. Its attack is that each limit refuses what nothing else would have refused, that points survive a kill and are paid once, and that an amount comes back once. A year is run under version 20 as a whole.\n')

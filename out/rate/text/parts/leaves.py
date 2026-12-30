part = lambda n: open(os.path.join(PARTS, n), encoding='utf-8').read()

# ---- engine
rep('ed', '**Versions 5, 7, 8 and `RV`** have no run parameter of their own', '**Versions 5, 7 and 8** have no run parameter of their own')
after('ed', 'Limits, parts and reversals come as records.\n', '\n**`RV`**, the version of `../rules/second-rate-design.md` (its §1 has the number), has the run parameter `OFFERS`, which travels as §13.4 says.\n')
rep('ed', 'pub const RULES_VERSIONS: [u32; 6] = [1, 2, 3, 4, 5, 7];', 'pub const RULES_VERSIONS: [u32; 8] = [1, 2, 3, 4, 5, 7, 8, RULES_VERSION_OFFERS]; // the last: §13.3')
rep('ed', '`LATE_FEE_REPEAT`, `HOLD_DAYS`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only and the term at `R >= 4` only.', '`LATE_FEE_REPEAT`, `HOLD_DAYS`, `OFFERS`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only, the term at `R >= 4` only and `OFFERS` at `R >= RV` only.')
T['ed'] = T['ed'].rstrip('\n') + '\n\n' + part('engine13.md').rstrip('\n') + '\n'
rep('es', 'A line that names no value of `R` holds for all seven.', '`RV` is the number of the version of `../rules/second-rate-design.md` §1, and `OFFERS` its run parameter, which is not 1 at every lower version. A line that names no value of `R` holds for all eight.')
for n in ('OPS-091', 'TICK-044', 'TICK-045'):
    rep('es', 'Where `R` is 8 or higher,', 'Where `R` is 8 or higher and `OFFERS` is not 1,', f'ENGINE-{n}**')
T['es'] = T['es'].rstrip('\n') + '\n\n' + part('engine13.specs')

# ---- world: the regular expression has taken the lists; here what names version 8 alone, and what joins
S7 = lambda n: f'CARD-WORLD-{n}**'
base_line = lambda f, key: next(l for l in old[f].split('\n') if key in l)
for n in (468, 509, 511, 512, 513, 514, 515, 548):   # these have counterparts of their own in section 17
    lines = T['ws'].split('\n')
    at = next(i for i, l in enumerate(lines) if S7(n) in l)
    lines[at] = base_line('ws', S7(n))
    T['ws'] = '\n'.join(lines)
for n, a, b in (
        (558, 'another rules version than 8,', 'another rules version than 8 and `RV`,'),
        (559, 'parameters of rules version 8 have', 'parameters of rules version 8 or `RV` have'),
        (560, 'parameters of rules version 8 have', 'parameters of rules version 8 or `RV` have'),
        (561, 'parameters of rules version 8 with', 'parameters of rules version 8 or `RV` with'),
        (584, 'Where the rules version is 8,', 'Where the rules version is 8 or `RV`,'),
        (585, 'is not 8 has', 'is neither 8 nor `RV` has'),
        (586, '`rules_version` is 8 lacks', '`rules_version` is 8 or `RV` lacks'),
        (587, 'of rules version 8 has', 'of rules version 8 or `RV` has'),
        (589, 'when the rules version is 8,', 'when the rules version is 8 or `RV`,'),
        (590, "rules version is 8,", "rules version is 8 or `RV`,"),
        (591, "rules version is 8,", "rules version is 8 or `RV`,"),
        (592, "rules version is not 8,", "rules version is neither 8 nor `RV`,"),
        (596, 'of a rules version 8 base', 'of a rules version 8 or `RV` base'),
        (109, 'and W23 where it is 8, that', 'W23 where it is 8 or `RV`, and W24 where it is `RV`, that'),
        ('007', 'If the parameters of `world::generate` give', 'Where `offers_per_account` is not 1, if the parameters of `world::generate` give'),
        (100, "The card year's manifest shall carry", "Where `offers_per_account` is not 1, the card year's manifest shall carry")):
    rep('ws', a, b, S7(n))
for f in ('ws', 'wd'):
    for a, b in ((r'§15\.1 or §16\.1', '§15.1, §16.1 or §17.1'),):
        T[f] = re.sub(a, b, T[f])
T['wd'] = re.sub(r'neither 7 nor 8\b', 'none of 7, 8 and `RV`', T['wd'])
for n in (127, 506, 521):
    rep('ws', 'neither 7 nor 8', 'none of 7, 8 and `RV`', S7(n))
rep('ws', '\n## Parameters and refusals\n', '\n`RV` is the number of the rules version of `../rules/second-rate-design.md` §1. `offers_per_account` is a setting of that version alone (`world-design.md` §17.1); at every other version it counts as not 1.\n\n## Parameters and refusals\n')
T['ws'] = T['ws'].rstrip('\n') + '\n\n' + part('world17.specs').rstrip('\n') + '\n'
rep('wd', ', version 7 stream, version 8 stream | A stream', ', version 7 stream, version 8 stream, stream of `RV` | A stream')
rep('wd', '; 7, 8 or `RV`; 8. *Version 1', '; 7, 8 or `RV`; 8 or `RV`; `RV`, the number of the version with a second rate (§17). *Version 1')
rep('wd', 'when `rules_version` is not 8, and the lack of one when it is;\n', 'when `rules_version` is neither 8 nor `RV`, and the lack of one when it is;\n- a line of the additions of §17.3 when `rules_version` is not `RV`, and the lack of one when it is;\n')
rep('wd', 'with 7 also 8 (', 'with 7, 8 or `RV` also 8, with `RV` also 16 (')
rep('wd', 'Parameters whose `slot_count` exceeds `2^32 − 1` are refused (§2.3).', 'With `offers_per_account = 1` there are `A · (1 + C)` slots more (§17.3). Parameters whose `slot_count` exceeds `2^32 − 1` are refused (§2.3).')
rep('wd', 'Version 7 adds the reversals (§15.6).', 'Version 7 adds the reversals (§15.6), and `RV` with offers one record for each and `A · (1 + C)` slots (§17).')
T['wd'] = T['wd'].rstrip('\n') + '\n\n' + part('world17.md').rstrip('\n') + '\n'

# ---- proof
P7 = lambda n: f'CARD-PROOF-{n}**'
rep('ps', 'another rules version than 8,', 'another rules version than 8 and `RV`,', P7(1375))
for n in (1377, 1378, 1395, 1396, 1398):
    rep('ps', 'Where the rules version of the manifest is 8 or higher,', 'Where the rules version of the manifest is 8 or higher and `offers_per_account` is not 1,', P7(n))
T['pd'] = T['pd'].replace('1|2|3|4|5|7|8', '1|2|3|4|5|7|8|RV')
rep('pd', '\n## References\n', '\n' + part('proof19.md').rstrip('\n') + '\n\n## References\n')
first = '\n## 1. Commands, run directory, digest and the checks of `run`\n'
rep('ps', first, '\n`RV` is the number of the rules version of `../rules/second-rate-design.md` §1. `offers_per_account` is a line of the manifest of that version alone (`../world/world-design.md` §17.1); at every other version it counts as not 1.\n' + first)
T['ps'] = T['ps'].rstrip('\n') + '\n\n' + part('proof19.specs').rstrip('\n') + '\n'
rep('pd', 'An account has one rate, so there is nothing to order. No text of a run', 'An account without an offer has one rate, so there is nothing to order. What a run with offers claims is in §19.5. No text of a run without them')
rep('wd', '**Seven rules versions.**', '**Eight rules versions.**')
rep('wd', 'and version 8, in which a balance that is not paid in full bears interest (`rules-design.md` §1).', 'version 8, in which a balance that is not paid in full bears interest, and `RV`, in which an account can have an offer with a balance and a rate of its own (`rules-design.md` §1).')
rep('wd', 'the set `parts` a version 7 world and the set `interest` a version 8 world.', 'the set `parts` a version 7 world, the set `interest` a version 8 world and the set `offers` a world of `RV`.')
after('wd', '- `interest`: a small version 8 world of fourteen months, with a rate for each account (§16.1).\n', '- `offers`: a small world of `RV` of ten months, in which most accounts have an offer (§17.1).\n')

# ---- the design of interest: what it says of one rate holds for runs without offers
rep('id', '**1026.53 is not exercised.** It orders', '**1026.53 is not exercised** in a run without offers (`second-rate-design.md` has those with them, at the version that its §1 numbers). It orders')
rep('id', 'no run of version 8 can show that 1026.53 is kept or broken', 'no such run can show that 1026.53 is kept or broken')
a = next(l for l in T['id'].split('\n') if l.startswith('- **A second rate** needs'))
rep('id', a, '- **A second rate** has a balance, a sum and a grace period of its own, and divides each payment in the order of 1026.53(a): `second-rate-design.md`. The place at which the order matters even with one rate is the cycle in which grace is lost: ' + a[a.index('payments since the cut'):])

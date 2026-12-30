# Edits of the engine, world and proof leaves; run by ../shared_edits.py.
low = lambda v: (f'Where `R` is {v} or higher,', f'Where `R` is {v} or higher and lower than `PV`,')
base_line = lambda f, key: next(l for l in old[f].split('\n') if key in l)

# ---- engine
eng, eng_s, eng_ids = expand.expand('engine13')
E = lambda n: f'ENGINE-{n}**'
for v, ns in ((2, ('OPS-039', 'OPS-041', 'OPS-045', 'OPS-046', 'OPS-047', 'OPS-048', 'OPS-049', 'TICK-020', 'TICK-021')),
              (3, ('OPS-051', 'OPS-052', 'OPS-053', 'OPS-054', 'TICK-026', 'TICK-029', 'TICK-030')), (8, ('OPS-091', 'TICK-044', 'TICK-045'))):
    for n in ns:
        rep('es', *low(v), E(n))
rep('es', 'A line that names no value of `R` holds for all seven.', '`PV` is the number of the version of `../rules/payments-design.md` §1. A line that names no value of `R` holds for all eight.')
end('es', eng_s)
rep('ed', '**Versions 5, 7, 8 and `PV`** have no run parameter of their own', '**Versions 5, 7 and 8** have no run parameter of their own')
after('ed', 'Limits, parts and reversals come as records.\n', '\n**`PV`**, the version of `../rules/payments-design.md` (its §1 has the number), has the run parameter `PLACES`, which travels as §13.4 says.\n')
rep('ed', 'pub const RULES_VERSIONS: [u32; 6] = [1, 2, 3, 4, 5, 7];', 'pub const RULES_VERSIONS: [u32; 8] = [1, 2, 3, 4, 5, 7, 8, RULES_VERSION_PLACES]; // the last: §13.3')
rep('ed', '`LATE_FEE_REPEAT`, `HOLD_DAYS`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only and the term at `R >= 4` only.', '`LATE_FEE_REPEAT`, `HOLD_DAYS`, `PLACES`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only, the term at `R >= 4` only and `PLACES` at `R >= PV` only.')
rep('ed', 'At `R >= 2` it also takes payments in.', 'At `R >= 2`, up to the version before `PV` (§13.1), it also takes payments in.')
rep('ed', '`R = 4` adds no byte: an expiry', 'What version 8 adds is in §12, what `PV` adds in §13.2. `R = 4` adds no byte: an expiry')
end('ed', eng)

# ---- world: the regular expression has taken the lists; here the lines with a counterpart of their own, and what names version 8 alone
wor, wor_s, wor_ids = expand.expand('world17')
S7 = lambda n: f'CARD-WORLD-{int(n):03}**'
for n in (281, 468, 509, 511, 512, 513, 514, 515, 548):
    lines = T['ws'].split('\n')
    at = next(i for i, l in enumerate(lines) if S7(n) in l)
    lines[at] = base_line('ws', S7(n))
    T['ws'] = '\n'.join(lines)
for n, a, b in (
        (7, 'If the parameters of `world::generate` give', 'Where the rules version is lower than `PV`, if the parameters of `world::generate` give'),
        (100, "The card year's manifest shall carry", "Where the rules version is lower than `PV`, the card year's manifest shall carry"),
        (109, 'and W23 where it is 8, that', 'W23 where it is 8 or `PV`, and W24 where it is `PV`, that'),
        (165, '(LEDGER for a `PAYMENT`)', '(LEDGER for a `PAYMENT` of a rules version below `PV`)'),
        (270, 'with `domain_id = ledger(a)`,', 'with `domain_id = ledger(a)` where the rules version is lower than `PV`,'),
        (295, 'set its `domain_id` to `ledger(b)`,', 'set its `domain_id` to `ledger(b)` where the rules version is lower than `PV`,'),
        (301, 'in ascending order, and in the CRC.', 'in ascending order, at rules version `PV` in `domain_id`, and in the CRC.'),
        (558, 'another rules version than 8,', 'another rules version than 8 and `PV`,'),
        (559, 'parameters of rules version 8 have', 'parameters of rules version 8 or `PV` have'),
        (560, 'parameters of rules version 8 have', 'parameters of rules version 8 or `PV` have'),
        (561, 'parameters of rules version 8 with', 'parameters of rules version 8 or `PV` with'),
        (584, 'Where the rules version is 8,', 'Where the rules version is 8 or `PV`,'),
        (585, 'is not 8 has', 'is neither 8 nor `PV` has'),
        (586, '`rules_version` is 8 lacks', '`rules_version` is 8 or `PV` lacks'),
        (587, 'of rules version 8 has', 'of rules version 8 or `PV` has'),
        (589, 'when the rules version is 8,', 'when the rules version is 8 or `PV`,'),
        (591, 'rules version is 8,', 'rules version is 8 or `PV`,'),
        (592, 'rules version is not 8,', 'rules version is neither 8 nor `PV`,'),
        (596, 'of a rules version 8 base', 'of a rules version 8 or `PV` base')):
    rep('ws', a, b, S7(n))
for f in ('ws', 'wd'):
    T[f] = re.sub(r'§15\.1 or §16\.1', '§15.1, §16.1 or §17.1', T[f])
T['wd'] = re.sub(r'neither 7 nor 8\b', 'none of 7, 8 and `PV`', T['wd'])
for n in (127, 506, 521):
    rep('ws', 'neither 7 nor 8', 'none of 7, 8 and `PV`', S7(n))
rep('ws', '\n## Parameters and refusals\n', '\n`PV` is the number of the rules version of `../rules/payments-design.md` §1.\n\n## Parameters and refusals\n')
end('ws', wor_s)
rep('wd', ', version 7 stream, version 8 stream | A stream', ', version 7 stream, version 8 stream, stream of `PV` | A stream')
rep('wd', '; 7, 8 or `PV`; 8. *Version 1', '; 7, 8 or `PV`; 8 or `PV`; `PV`, the number of the version with a place for each payment (§17). *Version 1')
rep('wd', 'when `rules_version` is not 8, and the lack of one when it is;\n', 'when `rules_version` is neither 8 nor `PV`, and the lack of one when it is;\n- a line of the additions of §17.3 when `rules_version` is not `PV`, and the lack of one when it is;\n')
rep('wd', 'with 7 also 8 (', 'with 7, 8 or `PV` also 8, with `PV` also 20 (')
rep('wd', 'Parameters whose `slot_count` exceeds `2^32 − 1` are refused (§2.3).', 'At `PV` there are `A · (payment_places + 25)` slots more (§17.3). Parameters whose `slot_count` exceeds `2^32 − 1` are refused (§2.3).')
rep('wd', 'Version 7 adds the reversals (§15.6).', 'Version 7 adds the reversals (§15.6), and `PV` the returns and `A · (payment_places + 25)` slots (§17).')
rep('wd', 'Each payment is one `PAYMENT` leg addressed to `ledger(a)`,', 'Each payment is one `PAYMENT` leg addressed to `ledger(a)`, at `PV` to the place of its number (§17.2),')
rep('wd', '**Seven rules versions.**', '**Eight rules versions.**')
rep('wd', 'and version 8, in which a balance that is not paid in full bears interest (`rules-design.md` §1).', 'version 8, in which a balance that is not paid in full bears interest, and `PV`, in which each payment has a slot and can come back (`rules-design.md` §1).')
rep('wd', 'the set `parts` a version 7 world and the set `interest` a version 8 world.', 'the set `parts` a version 7 world, the set `interest` a version 8 world and the set `returns` a world of `PV`.')
after('wd', '- `interest`: a small version 8 world of fourteen months, with a rate for each account (§16.1).\n', '- `returns`: a small world of `PV` of fourteen months, in which two payments of five come back (§17.1).\n')
end('wd', wor)

# ---- proof
P7 = lambda n: f'CARD-PROOF-{n:03}**'
V = 'Where the rules version of the manifest is '
for v, ns in ((2, (583, 587, 588, 589, 591)), (3, (1056, 1171, 1174, 1177))):
    for n in ns:
        rep('ps', f'{V}{v} or higher,', f'{V}{v} or higher and lower than `PV`,', P7(n))
rep('ps', 'it shall evaluate the invariants V19 and V20 of the rules leaf.', 'it shall evaluate the invariants V19 and, where that version is lower than `PV`, V20 of the rules leaf.', P7(586))
rep('ps', 'V14, V15 and V16 of the rules leaf', 'V14, where the rules version of the manifest is lower than `PV`, V15 and V16 of the rules leaf', P7(175))
for n in (176, 182):
    rep('ps', 'it shall report V14, V15', 'it shall report V14, where the rules version of the manifest is lower than `PV`, V15', P7(n))
rep('ps', 'another rules version than 8,', 'another rules version than 8 and `PV`,', P7(1375))
rep('ps', 'in the form given in `proof-design.md` §18.1,', 'in the form given in `proof-design.md` §18.1, at `PV` with the additions of §19.1 there,', P7(1377))
rep('ps', 'it shall evaluate VI1, VI2, VI3 and VI4', 'it shall evaluate VI1 and VI2, where that version is lower than `PV`, VI3 and VI4', P7(1395))
for n in (1396, 1398):
    rep('ps', f'{V}8 or higher,', f'{V}8 or higher and lower than `PV`,', P7(n))
T['pd'] = T['pd'].replace('1|2|3|4|5|7|8', '1|2|3|4|5|7|8|PV')
first = '\n## 1. Commands, run directory, digest and the checks of `run`\n'
rep('ps', first, '\n`PV` is the number of the rules version of `../rules/payments-design.md` §1.\n' + first)
sys.path.insert(0, HERE)
import tables  # noqa: E402
pro, pro_s, pro_ids = expand.expand('proof19', tables.fill())
rep('pd', '\n## References\n', '\n' + pro.rstrip('\n') + '\n\n## References\n')
end('ps', pro_s)

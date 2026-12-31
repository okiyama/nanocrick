"""Makes the shared-file edits of rules version 10. Every shared file is read from the base commit and written into the worktree, so
the script can be run again; `python3 shared_edits.py list` prints each requirement line changed, before and after."""
import re
import subprocess
import sys
import os
W = '/home/julian/Projects/nanocrick-fop-text'
BASE = '11759274'
CY = 'docs/intent/gym/card-year/'
PARTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'parts')
part = lambda n: open(os.path.join(PARTS, n), encoding='utf-8').read()
FILES = {k: CY + v for k, v in {
    'rd': 'rules/rules-design.md', 'rs': 'rules/rules-specs.md', 'ss': 'rules/stand-in-specs.md', 'ed': 'engine/engine-design.md',
    'es': 'engine/engine-specs.md', 'sd': 'rules/stand-in-design.md', 'wd': 'world/world-design.md', 'ws': 'world/world-specs.md', 'pd': 'proof/proof-design.md',
    'ps': 'proof/proof-specs.md', 'cy': 'card-year-design.md'}.items()}
old = {k: subprocess.run(['git', '-C', W, 'show', BASE + ':' + p], capture_output=True, check=True).stdout.decode() for k, p in FILES.items()}
T = dict(old)


def rep(f, a, b, within=None, count=1):
    """Replaces a by b, which stands `count` times in the file, or in the one line that holds `within`."""
    if within is None:
        assert T[f].count(a) == count, (f, T[f].count(a), a[:90])
        T[f] = T[f].replace(a, b)
        return
    lines = T[f].split('\n')
    at = [i for i, l in enumerate(lines) if within in l]
    assert len(at) == 1, (f, within, len(at))
    assert lines[at[0]].count(a) == count, (f, within, a[:90], lines[at[0]].count(a))
    lines[at[0]] = lines[at[0]].replace(a, b)
    T[f] = '\n'.join(lines)


def after(f, anchor, text):
    rep(f, anchor, anchor + text)


# ---- lists of versions
SKIP = re.compile(r'\(§9\.8\)|\*\*Versions 5 and 6\.\*\*|Equality of versions 5 and 6|`category_code` 5 and 6|PROOF-13(6[0-9]|7[0-9])\*\*|RULES-STMT-|has `rules_version` 1; 2')
for f in ('rd', 'rs', 'ed', 'es', 'wd', 'ws', 'pd', 'ps', 'cy'):
    out = []
    for l in T[f].split('\n'):
        if not SKIP.search(l):
            l = re.sub(r'((?:\d, )*5),? (and|or) 6\b(?!\d|,\d)', r'\1, 6 \2 10', l)
            l = l.replace('neither 5 nor 6', 'neither 5, 6 nor 10')
        out.append(l)
    T[f] = '\n'.join(out)

# ---- rules-design
rep('rd', '`stand-in-design.md` (rules version 6, the network answers for a late issuer)\n', '`stand-in-design.md` (rules version 6, the network answers for a late issuer), `front-of-path-design.md` (rules version 10, how a card was presented)\n')
after('rd', 'and the reset of the network\'s counters when a day is closed |\n', '| 10 | version 6 and `front-of-path-design.md` §2 to §5: how the card was presented on the authorization legs, a keyed value on those that prove something, the refusal of a leg that ought to prove itself and does not, before anything reads the account, and one byte more of an approval |\n')
rep('rd', 'and "version 6" every run with `R >= 6`.', '"version 6" every run with `R >= 6`, and "version 10" every run with `R >= 10`. A number that the table leaves out is no version, and a run that names it is refused.')
after('rd', 'and tells the issuer afterwards by an advice. All of its rules are in `stand-in-design.md`.\n', '\nVersion 10 lets a request say how the card was presented, and refuses one that ought to prove itself and does not. All of its rules are in `front-of-path-design.md`.\n')
rep('rd', 'and the stream has no `ADVICE` (`stand-in-design.md` §1).', 'and the stream has no `ADVICE` (`stand-in-design.md` §1). One with `R = 6` and one with `R = 10` need streams that differ, since each refuses the authorization legs of the other. When no leg is refused for its presentation, they differ in `APPROVAL.presentation` alone (`front-of-path-design.md` §10).')
rep('rd', 'a `u32` `answer_ms` at 16 and 44 zero bytes from 20 (`stand-in-design.md` §3) |', 'a `u32` `answer_ms` at 16 and 44 zero bytes from 20 (`stand-in-design.md` §3); in version 10, on the same two, the presentation at 20 to 31 and 32 zero bytes from 32 (`front-of-path-design.md` §2) |')
rep('rd', '10. Every payload byte §3.2 lists as zero is zero.\n', '10. Every payload byte §3.2 lists as zero is zero. In version 10 the presentation of an authorization leg has the form of `front-of-path-design.md` §2.\n11. In version 10 an authorization leg proves or claims what its presentation asks for; one that is refused by `front-of-path-design.md` §3 fails here, after every other check.\n')
rep('rd', '| 1 | u8 | reserved | — | |\n| 2 | u16 | `mcc` | I | from `AUTH_RECORD` |', '| 1 | u8 | `presentation` | I | version 10: how the card was presented and what that proved, from `AUTH_RECORD` (`front-of-path-design.md` §5.3) |\n| 2 | u16 | `mcc` | I | from `AUTH_RECORD` |')
rep('rd', "gets the network's answer instead (`stand-in-design.md` §5.1).\n", "gets the network's answer instead (`stand-in-design.md` §5.1).\n\nIn version 10 a request that is refused for its presentation comes to none of these tests. It is a dead letter and has no response code (`front-of-path-design.md` §5.1).\n")
rep('rd', 'and those that `stand-in-design.md` §5 names in version 6.\n', 'those that `stand-in-design.md` §5 names in version 6, and in version 10 the byte of `front-of-path-design.md` §5.3.\n', count=1)
after('rd', 'In a run with `R <= 5` they are neither evaluated nor named.\n', '- **VF1 to VF4** belong to version 10 and are stated in `front-of-path-design.md` §7, with what version 10 changes in V13. In a run with `R <= 9` they are neither evaluated nor named.\n')
after('rd', 'is not advised (`stand-in-design.md` §11).\n', '- **Presentations.** In version 10 both legs of a request carry the same presentation, none is malformed, and a refused request has no clearing and no advice. Both legs of a refused request are dead letters, the only ones that a well-formed stream has (`front-of-path-design.md` §9).\n')
rep('rd', 'those of version 6 in `stand-in-examples.md`.', 'those of version 6 in `stand-in-examples.md`, those of version 10 in `front-of-path-examples.md`.')
rep('rd', 'those of stand-in HR-S1 to HR-S16 in `stand-in-design.md` §13.', 'those of stand-in HR-S1 to HR-S16 in `stand-in-design.md` §13, those of the presentation HR-F1 to HR-F%d in `front-of-path-design.md` §12.' % max(map(int, re.findall(r'\| HR-F(\d+) \|', open(W + '/' + CY + 'rules/front-of-path-design.md').read()))))
rep('rd', '5, with these and the request limit; 6, with these and stand-in |', '5, with these and the request limit; 6, with these and stand-in; 10, with these and the presentation of the card |')
rep('rd', '| APPROVAL `1`, `24..32`, `51`; state', '| APPROVAL `24..32`, `51`; state')
rep('rd', '| AUTH `48..64`; `secondary_value` and payload `32..64` of the authorization legs. Card numbers begin with 9 (HR-23) |', '| AUTH `48..64`; `secondary_value` and payload `32..64` of the authorization legs, and in version 10 bit 7 of `APPROVAL.presentation`. The evidence value of version 10 covers `secondary_value` and not the payload from 32 on (`front-of-path-design.md` §11). Card numbers begin with 9 (HR-23) |')
after('rd', 'V10, V11, V16, V17 and V28. Its lines are in `stand-in-specs.md` |\n', '| `FRONT` | `front-of-path-design.md`: the presentation on the authorization legs, the evidence value and its key, what a leg proves, the refusal of a leg before anything reads the account, `APPROVAL.presentation`, VF1 to VF4 and the version 10 form of V13. Its lines are in `front-of-path-specs.md` |\n')
after('rd', '- `stand-in-design.md`: the answer of the network for a late issuer, and the advice\n', '- `front-of-path-design.md`: how a card was presented, and the refusal of a request that does not prove itself\n')

# ---- stand-in-design
after('sd', 'Models, streams and test vectors: `gym/card-year/third-model/stand-in/`\n', '\nExtended by: `front-of-path-design.md` (rules version 10, how a card was presented). At version 10 everything here holds for the requests that reach the network and the issuer, and one that is refused for its presentation reaches neither. Where a sentence differs at version 10, it says so.\n')
rep('sd', 'Payload `20..64` is zero.\n', 'Payload `20..64` is zero below version 10, which has the presentation of the card in `20..32` (`front-of-path-design.md` §2).\n')
rep('sd', 'The first row that applies gives the response code:\n', 'The first row that applies gives the response code. At version 10 a request that ought to prove itself and does not is a dead letter before any of these rows, whoever would have answered (`front-of-path-design.md` §5.1):\n')
rep('sd', 'The card year has none of these data and checks none.', 'Below version 10 the card year has none of these data and checks none. From version 10 on it checks one value of its own in their place, for a late request as for one in time (`front-of-path-design.md` §13).')

# ---- rules-specs
rep('rs', 'every other line that holds at version 5 holds at version 6 as well.\n', 'every other line that holds at version 5 holds at version 6 as well.\n\n**Rules version 10.** The lines of what version 10 adds, how a card was presented, are in `front-of-path-specs.md`. A line here or in `stand-in-specs.md` that says "where `R` is 9 or lower" or "where `R` is 6 to 9" and is untrue at 10 has a counterpart there; every other line that holds at version 6 holds at version 10 as well.\n')
rep('rs', 'The card year shall lay out an APPROVAL slot', 'Where the run parameter `R` is 9 or lower, the card year shall lay out an APPROVAL slot', 'WIRE-106**')
rep('rs', 'and zero in the payload bytes that must be zero, the card year shall accept it', 'zero in the payload bytes that must be zero and, where the run parameter `R` is 10 or higher, for codes 2 and 3 a presentation that neither one of `FRONT-006` to `FRONT-010` nor `FRONT-025` rejects, the card year shall accept it', 'WIRE-083**')
rep('rs', '1, 24 to 47 and 51 of every APPROVAL slot;', '1, 24 to 47 and 51 of every APPROVAL slot, its byte 1 excepted where `R` is 10 or higher;', 'INV-013**')

# ---- stand-in-specs
rep('ss', 'and a line that cites such a line means the counterpart where `R` is 6 or higher.\n', 'and a line that cites such a line means the counterpart where `R` is 6 or higher. A line here that says "is 6 to 9" has its counterpart for version 10 in `front-of-path-specs.md`.\n')
for n in ('011', '012', '057', '086'):
    rep('ss', '`R` is 6 or higher', '`R` is 6 to 9', 'STANDIN-%s**' % n)

rep('ss', 'when a late `AUTH_DECIDE` record of the account with', 'when an accepted late `AUTH_DECIDE` record of the account with', 'STANDIN-078**')

# ---- engine
rep('es', '`card.edge` shall declare', 'Where `R` is 9 or lower, `card.edge` shall declare', 'OPS-003**')
rep('es', '`card.edge` shall leave every byte', 'Where `R` is 9 or lower, `card.edge` shall leave every byte', 'OPS-008**')
rep('es', '`card.edge`, `card.network` and `card.issuer` shall leave', 'Where `R` is 9 or lower, `card.edge`, `card.network` and `card.issuer` shall leave', 'OPS-028**')
for n in ('079', '096'):
    rep('es', 'Where `R` is 6 or higher', 'Where `R` is 6 to 9', 'OPS-%s**' % n)
rep('es', 'A line that names no value of `R` holds for all six.', 'A line that names no value of `R` holds for all seven.')
T['es'] = T['es'].rstrip('\n') + '\n\n' + part('engine11.specs').strip('\n') + '\n'
after('ed', 'It needs nothing of the engine that version 5 does not.\n', '\nThe table ends at version 6. A run of version 10 is as in its last column, but for what §11 says: `card.edge` finds out what an authorization leg proves, rejects one that is refused and owns a scratch byte for the others, and `card.issuer` fills one byte more of an approval. What §2 to §5 say of `R = 6` holds at 10 too, with that difference.\n')
rep('ed', '| 0 | `card.edge` | none | `0x0000_0000_0000_0000` | none | `REJECT`, `PASS` |', '| 0 | `card.edge` | none | `0x0000_0000_0000_0000` | none; at `R >= 10` byte 0 | `REJECT`, `PASS` |')
rep('ed', 'It reads the record and the run constants, never a slot, and writes nothing.', 'It reads the record and the run constants, never a slot, and at `R <= 9` it writes nothing; at `R >= 10` it writes one scratch byte, on an authorization leg that passes (§11.1).')
rep('ed', 'gives `Some(RecordKind::Payment)` for versions 2 to 6 and', 'gives `Some(RecordKind::Payment)` for versions 2 to 6 and 10 and')
rep('ed', '`Some(RecordKind::Advice)` for version 6 alone.', '`Some(RecordKind::Advice)` for versions 6 and 10 alone.')
rep('ed', 'for any number but 2 to 6 LEDGER', 'for any number but 2 to 6 and 10 LEDGER')
rep('ed', 'For the other kinds of slots they answer for 5 as for 4.', 'For the other kinds of slots they answer for 5 as for 4. What they answer for 10 is in §11.4.')
T['ed'] = T['ed'].rstrip('\n') + '\n\n' + part('engine11.md').strip('\n') + '\n'

# ---- world
rep('wd', 'version 5 stream, version 6 stream |', 'version 5 stream, version 6 stream, version 10 stream |')
rep('wd', '1; 2, 3, 4, 5 or 6; 3, 4, 5 or 6; 4, 5 or 6; 5 or 6; 6. *Version 1 parameters* to *version 6 parameters* are', '1; 2, 3, 4, 5, 6 or 10; 3, 4, 5, 6 or 10; 4, 5, 6 or 10; 5, 6 or 10; 6 or 10; 10. *Version 1 parameters* to *version 10 parameters* are')
rep('wd', '**Six rules versions.**', '**Seven rules versions.**')
rep('wd', 'tells it afterwards by an advice (`rules-design.md` §1).', 'tells it afterwards by an advice, and version 10, in which a request says how the card was presented and can be forged (`rules-design.md` §1).')
rep('wd', 'the set `limits` a version 5 world and the set `standin` a version 6 world.', 'the set `limits` a version 5 world, the set `standin` a version 6 world and the set `presented` a version 10 world (§15.2). What only version 10 has is in §15, and where the sections before it speak of version 6 they mean version 10 too, with the changes that §15 names.')
rep('wd', '- a line of the version 6 additions when `rules_version` is not 6, and the lack of one when it is;\n', '- a line of the version 6 additions when `rules_version` is neither 6 nor 10, and the lack of one when it is;\n- a line of the version 10 additions (§15.4) when `rules_version` is not 10, and the lack of one when it is;\n')
rep('wd', '**Version 6 additions.** A version 6 manifest has `rules_version = 6`,', '**Version 6 additions.** A version 6 manifest has `rules_version` 6 or 10,')
rep('wd', '(`NC-GYM-CARD-WORLD-505`). No line says how many requests were late.\n', '(`NC-GYM-CARD-WORLD-505`). No line says how many requests were late.\n\n**Version 10 additions.** Thirteen lines more, in §15.4.\n')
rep('wd', 'has the lines of §6.2 between `ingress_sha256` and `identity`.\n', 'has the lines of §6.2 between `ingress_sha256` and `identity`. A version 10 manifest has thirteen lines more than one of version 6 (§15.4).\n')
rep('wd', 'the first 53 those of 5.\npub const MUTATION_KINDS: [&str; 64];', 'the first 53 those of 5, the first 64 those of 6.\npub const MUTATION_KINDS: [&str; 75];')
rep('wd', 'the first 53 for 5, all for 6, none for another value.', 'the first 53 for 5, the first 64 for 6, all for 10, none for another value.')
rep('wd', '14 to 16 in version 6 worlds only.', '14 to 16 in version 6 worlds only. The concerns 17 to 19 are those of version 10 (§15.3).')
rep('wd', 'with `rules_version` 6 also 5, 6 and 7 (', 'with `rules_version` 6 or 10 also 5, 6 and 7 (')
rep('wd', 'W11, W13, W14, W15 and W17 to W21 pass over it.', 'W11, W13, W14, W15 and W17 to W22 pass over it.')
rep('wd', 'is the only one for it |\n', 'is the only one for it |\n| W22 | In a version 10 stream the presentations are those of §15.5 |\n')
rep('wd', 'At another version there is no W21 (', 'At a version other than 6 and 10 there is no W21 (')
rep('wd', '7 at version 5, 8 at version 6), 65,535', '7 at version 5, 8 at versions 6 and 10), 65,535')
rep('wd', '"Any message" includes openings,', 'Version 10 adds the kinds 65 to 75, which are in §15.6.\n\n"Any message" includes openings,')
rep('wd', '| Clearing positions, or the front of the path, whichever comes first | Acquirers, with each merchant bound to one | A merchant presented by another acquirer |', '| Clearing positions | Acquirers, with each merchant bound to one | A merchant presented by another acquirer |')
rep('wd', 'and at 6 those of stand-in, and no other version can.', 'from 6 on those of stand-in and at 10 those of the presentation (§15.7), and no other version can.')
rep('wd', '`V2` to `V6` with the default settings for 2 to 6, `Unknown`', '`V2` to `V6` with the default settings for 2 to 6, `V10` for 10, `Unknown`')
rep('wd', '/// The payment settings, at versions 2 to 6.', '/// The payment settings, at versions 2 to 6 and 10.')
rep('wd', '/// The fee amounts, at versions 3 to 6.', '/// The fee amounts, at versions 3 to 6 and 10.')
rep('wd', '/// The settings of §2.6, at versions 4 to 6.', '/// The settings of §2.6, at versions 4 to 6 and 10.')
rep('wd', '/// The settings of §2.8, at version 6.', '/// The settings of §2.8, at versions 6 and 10.')
rep('wd', 'at rules versions 2 to 6 only and are 0 at version 1.', 'at rules versions 2 to 6 and 10 only and are 0 at version 1.')
rep('wd', 'has one at versions 4 to 6 only and is 0 below them.', 'has one at versions 4 to 6 and 10 only and is 0 below them.')
rep('wd', '`advices_beyond_range` have one at version 6 only and are 0 below it.', '`advices_beyond_range` have one at versions 6 and 10 only and are 0 below them.')
rep('wd', 'Asked at rules versions 2 to 6 only.', 'Asked at rules versions 2 to 6 and 10 only.')
rep('wd', 'or a setting of §2.4 to §2.8 that the rules version does not have.', 'or a setting of §2.4 to §2.8 or §15.1 that the rules version does not have.')
rep('wd', 'A `Manifest` of version 2 to 6 without payment settings, one of version 3 to 6 without fee amounts, one of version 4 to 6 without the settings of §2.6, one of version 5, 6 or 10 without those of §2.7, one of version 6 without those of §2.8,', 'A `Manifest` of version 2 or higher without payment settings, one of version 3 or higher without fee amounts, one of version 4 or higher without the settings of §2.6, one of version 5, 6 or 10 without those of §2.7, one of version 6 or 10 without those of §2.8, one of version 10 without those of §15.1,')
rep('wd', 'and the version 6 additions exactly when it is 6 (`NC-GYM-CARD-WORLD-503`).', 'the version 6 additions exactly when it is 6 or 10 (`NC-GYM-CARD-WORLD-503`), and the version 10 additions exactly when it is 10 (`NC-GYM-CARD-WORLD-575`).')
T['wd'] = T['wd'].rstrip('\n') + '\n\n' + part('world15.md').strip('\n') + '\n'

rep('ws', '`category_code` 5 that rules versions 2 to 6 define.', '`category_code` 5 that rules versions 2 to 6 and 10 define.')
rep('ws', '`category_code` 7 that rules version 6 defines,', '`category_code` 7 that rules versions 6 and 10 define,')
rep('ws', 'which only parameters of rules versions 3 to 5 have.', 'which only parameters of rules version 3 or higher have.')
rep('ws', 'which only parameters of rules versions 4 and 5 have.', 'which only parameters of rules version 4 or higher have.')
rep('ws', 'which only parameters of rules version 5 have.', 'which only parameters of rules version 5 or higher have.')
rep('ws', 'A line that names no rules version holds for 1, 2, 3, 4 and 5.', 'A line that names no rules version holds for 1, 2, 3, 4, 5, 6 and 10, but where the part for version 10 names it as an exception.')
rep('ws', 'and W21 where it is 6, that the stream breaks', 'W21 where it is 6 or 10 and W22 where it is 10, that the stream breaks', 'WORLD-109**')
rep('ws', '8 at version 6) and 65,535', '8 at versions 6 and 10) and 65,535', 'WORLD-164**')
rep('ws', 'of another rules version than 6, an unknown one', 'of another rules version than 6 and 10, an unknown one', 'WORLD-469**')
rep('ws', 'whose `rules_version` is not 6 has', 'whose `rules_version` is neither 6 nor 10 has', 'WORLD-499**')
rep('ws', 'whose `rules_version` is 6 lacks', 'whose `rules_version` is 6 or 10 lacks', 'WORLD-500**')
rep('ws', 'when the rules version is 6, and none', 'when the rules version is 6 or 10, and none', 'WORLD-503**')
rep('ws', 'rules version is not 6, `world::check`', 'rules version is neither 6 nor 10, `world::check`', 'WORLD-515**')
T['ws'] = T['ws'].rstrip('\n') + '\n\n' + part('world15.specs').strip('\n') + '\n'

rep('ws', 'and for any number above 6 and for 0 an `Unknown`', 'and for any number that is none of 1 to 6 and 10 an `Unknown`', 'WORLD-304**')
rep('ws', '§2.7 or §2.8 the broken bound stands', '§2.7, §2.8 or §15.1 the broken bound stands', 'WORLD-005**')
rep('ws', 'dead-letters a record', 'dead-letters a record other than an authorization leg that `NC-GYM-CARD-WORLD-552` writes', count=4)
rep('wd', '- If the model dead-letters any record of a well-formed stream, `generate_with`,', '- If the model dead-letters any record of a well-formed stream but a leg that the generator has made to be refused (§15.7), `generate_with`,')
rep('wd', 'The seam lets a test hand in a model that dead-letters a record, which no correct pair of generator and oracle ever does.', 'The seam lets a test hand in a model that dead-letters a record of its own choice, which no correct pair of generator and oracle ever does.')
# ---- proof
rep('ps', 'as egress records, and 0 dead letters.', 'as egress records, and as dead letters 0 or, where the rules version is 10 or higher, twice the difference of its `requests_forged` and its `requests_forged_claimed`.', 'PROOF-050**')
rep('pd', '`--rules-version 1|2|3|4|5|6` chooses', '`--rules-version 1|2|3|4|5|6|10` chooses')
rep('pd', 'and only version 6 the ten of stand-in, from `--standin-timer-ms` to `--advice-delay-max-s`;', 'only version 6 and higher the ten of stand-in, from `--standin-timer-ms` to `--advice-delay-max-s`, and only version 10 the ten of the presentation (§17.1);')
rep('pd', 'or those of stand-in, which it knows for version 6 only.', 'those of stand-in, which it knows from version 6 on, or those of the presentation, which it knows for version 10 only.')
rep('pd', '| As P2(a), once the rules define stand-in |\n', '| As P2(a), once the rules define stand-in |\n| P7 | What the evidence value of rules version 10 costs | Three programs over one course of events (§17.6) |\n')
rep('pd', '\n## References\n', '\n' + part('proof17.md').strip('\n') + '\n\n## References\n')
T['ps'] = T['ps'].rstrip('\n') + '\n\n' + part('proof17.specs').strip('\n') + '\n'

# ---- card-year-design
rep('cy', '| Card or wallet | absent (tokens) | an account is its number |', '| Card or wallet | simplified (version 10) | an account is its number; a chip, a contactless card or a confirmed checkout proves itself by a keyed value made in this house, and a swiped, typed or stored number is only claimed; no wallet and no token (tokens) |')
rep('cy', '| Terminal or online checkout | absent (front of the path) | a purchase is an event of the generator |', '| Terminal or online checkout | simplified (version 10) | the generator plays what came of a presentation: how the card was read, whether an online authentication succeeded, and what a forger sends; no terminal, page or protocol exists |')
rep('cy', '| Issuer: decision | built | open account, correct route, amount within open-to-buy;', '| Issuer: decision | built | open account, correct route, amount within open-to-buy; in version 10 a request that ought to prove itself and does not is rejected before the issuer or the network sees it;')
rep('cy', '| 10 | Front of the path | How the card was read, checkout, acquirers | Malformed and contradictory entry data |', '| 10 | Front of the path | How the card was read, checkout, and a request that can be forged | Forged, contradictory and malformed presentations, to an issuer in time and to one that is late, which must leave the account as if they had not come; two legs that tell two stories; a kill between them |')
rep('cy', 'Acquirers, and with them clearing and settlement positions, land with the first area that needs a second party, at the latest with area 10. Their attack is that positions sum to zero at every barrier. Stand-in does not need them: it adds only the issuer\'s latency and silence.', 'Acquirers are no part of area 10. They land with clearing and settlement positions, in an area of their own, whose attack is that positions sum to zero at every barrier. Neither stand-in nor the front of the path needs them: the first adds the issuer\'s latency and silence, the second what a request proves, and no rule of either asks who sent the request to the network.')
after('cy', 'so no attack of the card year says anything about that defect.\n', '\nArea 10 is rules version 10 and stands on version 6 (`rules/front-of-path-design.md`, `decisions/front-of-path.md`). In it a request can be forged for the first time, and be refused for that. A refused request is a dead letter and costs the account nothing, so whoever has no key cannot lock the cardholder out with it. The keyed value it checks is made in this house and protects nothing. A forger who only claims, by a swiped or typed number, is believed. No attack can find him, and he can lock an account out. A year is run under version 10 as a whole.\n')
rep('cy', '| **When acquirers arrive** | With the first area that needs a second party | With stand-in | Stand-in is between network and issuer. An acquirer there would be a label without a rule. |', '| **When acquirers arrive** | With clearing and settlement positions, in an area of their own | With stand-in; with the front of the path | Stand-in is between network and issuer, and the front of the path between card and issuer. An acquirer in either would be a label without a rule. |')
SRC = '''| 1 | HMAC: Keyed-Hashing for Message Authentication (IETF) | RFC 2104, February 1997 | https://www.rfc-editor.org/rfc/rfc2104 | opened and verified | area 10, the evidence value |
| 1 | Identifiers and Test Vectors for HMAC-SHA-256 and others (IETF) | RFC 4231, December 2005 | https://www.rfc-editor.org/rfc/rfc4231 | opened and verified | area 10, the check of both programs' keyed hash |
| 1 | US Secure Hash Algorithms (IETF) | RFC 6234, May 2011, which restates FIPS 180-4 | https://www.rfc-editor.org/rfc/rfc6234 | opened and verified, for SHA-256; FIPS 180-4 itself not opened | area 10, the oracle's own hash |
| 1 | Secure Payment Confirmation (W3C) | Candidate Recommendation Draft, 30 November 2026 | https://www.w3.org/TR/2026/CRD-secure-payment-confirmation-20261130/ | opened and verified, for its §9.1 | area 10, what an online confirmation binds |
'''
rep('cy', '| 2 | Transaction Processing Rules (Mastercard) |', SRC + '| 2 | Transaction Processing Rules (Mastercard) |')
rep('cy', 'read as a summary of the global text | areas 4 and 5;', 'read as a summary of the global text; rules 2.2, with its regional parts, 2.21, 5.1.2 and 5.3 and Appendix C read as text | areas 4, 5 and 10;')
rep('cy', 'no document retrieved and no SHA-256 obtained, but for the Mastercard rules, whose rules 2.2.2 and 2.3 were read on 2026-12-30 in the whole document,', 'no document retrieved and no SHA-256 obtained, but for the three RFCs and the W3C draft on payment confirmation, opened on 2026-12-30, and for the Mastercard rules, of which those graded as read as text were read on 2026-12-30 in the whole document,')

for k, p in FILES.items():
    with open(os.path.join(W, p), 'w', encoding='utf-8') as f:
        f.write(T[k])
if 'list' in sys.argv:
    line = re.compile(r'^- \[(.)\] \*\*(NC-GYM-CARD-[A-Z]+-(?:[A-Z]+-)?\d+)\*\* — (.*)$', re.M)
    for k in FILES:
        a, b = ({m[1]: (m[0], m[2]) for m in line.findall(t)} for t in (old[k], T[k]))
        assert not set(a) - set(b)
        for n in a:
            if a[n] != b[n]:
                assert a[n][0] == b[n][0], n
                print('%s [%s]\n  - %s\n  + %s' % (n, a[n][0], a[n][1], b[n][1]))
print('written')

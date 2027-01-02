"""fix7b.py CLONE: B-119 names five streams; the choice about points in the decisions of the acquirers design. After fix7.py and breaks8.py."""
import sys, pathlib, textwrap
C = pathlib.Path(sys.argv[1])
def rep(p, old, new):
    s = p.read_text(encoding='utf-8')
    assert s.count(old) == 1, (p.name, s.count(old), old[:70])
    p.write_text(s.replace(old, new), encoding='utf-8')
def field(name, text):
    return '\n'.join(textwrap.wrap('- %s: %s' % (name, text), 118, subsequent_indent='  ', break_long_words=False, break_on_hyphens=False))
b = C / 'gym/card-year/BREAKS.md'
s = b.read_text(encoding='utf-8')
i = s.index('## B-119 '); j = s.index('## B-120 ')
new = '## B-119 Five mutated streams are to have kinds of mutation for which their sets have no target\n\n' + '\n'.join([
    field('Class', 'rules text'),
    field('Status', 'open (named; the fixtures do not exist)'),
    field('Claim', '`hostile-disputes`, `hostile-credits`, `hostile-returns`, `hostile-offers` and `hostile-openings` are one `mutate` request with every kind of their version (NC-GYM-CARD-PROOF-1769, NC-GYM-CARD-PROOF-1970, NC-GYM-CARD-PROOF-2051, NC-GYM-CARD-PROOF-2131, NC-GYM-CARD-PROOF-2257, NC-GYM-CARD-WORLD-954, NC-GYM-CARD-WORLD-1160, NC-GYM-CARD-WORLD-1257, NC-GYM-CARD-WORLD-1534)'),
    field('Found by', 'inspection, when `hostile-acquirers` was written, for the last three; a fresh reading at `495191fe` for `hostile-disputes` and `hostile-credits`'),
    field('Reproduce', '§8.1 of `docs/intent/gym/card-year/world/world-design.md`, which refuses a request for a kind without a target, beside §26.1 there, by which the set `openings` has no dispute, no refund and no offer; beside §19.1, by which `disputes` is `interest` with disputes, and §16.5, by which `interest` has no late request and no advice; and beside §22.1, by which `credits` is `refunds` with nothing that versions 10 to 13 add, and §17.5, by which `refunds` has no late request and no advice'),
    field('What happened', 'expected, a stream. By the text observed, a refusal: in `disputes` and in `credits` the kinds 54 to 61 and 63 have no target, and in `credits` neither have the kinds about disputes and numbers. Nothing was run, since no program has these versions. 0 cents'),
    field('Root cause', 'the sets leave out what other sets try, and the lines name all kinds'),
    field('Fix', 'none. NC-GYM-CARD-PROOF-2318 names the kinds of `acquirers` one by one, NC-GYM-CARD-PROOF-1612 leaves out 54 to 61 and 63 for `refunds`, and the five sets need the same'),
    field('Guard', 'none')]) + '\n\n'
b.write_text(s[:i] + new + s[j:], encoding='utf-8')
rep(C / 'docs/intent/gym/card-year/rules/acquirers-design.md',
    "| **The mark of a refund** | Byte 2 of its slot |",
    "| **A request through the wrong bank and the points of version 20** | It uses none: it is not routed, and only a routed request is put to the entry test (`ENTRY-013`, example BQ6 of `versions-together-examples.md`) | It uses points like a request from the right bank | Nothing can be approved through the wrong bank, so nothing is there to limit. Counted, such a request takes points from the cardholder's own purchases: with `ENTRY_POINTS = 3`, after one keyed request of 10,000 through the wrong bank the same request from the right bank gets code 11, and 10,000 that the cardholder wants to spend are refused. |\n"
    "| **The mark of a refund** | Byte 2 of its slot |")
print('ok')

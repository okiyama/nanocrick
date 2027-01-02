"""fix9.py CLONE: WORLD-109 names W39; B-146; the entries B-117, B-118 and B-120 to B-123 name the commit that corrected them. After fix7b.py."""
import sys, pathlib, textwrap
C = pathlib.Path(sys.argv[1])
def rep(p, old, new, n=1):
    s = p.read_text(encoding='utf-8')
    assert s.count(old) == n, (p.name, s.count(old), old[:70])
    p.write_text(s.replace(old, new), encoding='utf-8')
rep(C / 'docs/intent/gym/card-year/world/world-specs.md', "W37 where it is 17, 18, 19, 20 or 21, and W40 where it is 21, that the stream breaks, not only the first.",
    "W37 where it is 17, 18, 19, 20 or 21, W39 where it is 19, 20 or 21, and W40 where it is 21, that the stream breaks, not only the first.")
b = C / 'gym/card-year/BREAKS.md'
rep(b, '- Status: mitigated (corrected with version 19; ', '- Status: mitigated (corrected with version 19, `495191fe`; ', 6)
def field(name, text):
    return '\n'.join(textwrap.wrap('- %s: %s' % (name, text), 118, subsequent_indent='  ', break_long_words=False, break_on_hyphens=False))
MARK = '## Surviving mutants\n'
s = b.read_text(encoding='utf-8')
assert s.count(MARK) == 1 and '## B-146' not in s and '## B-145 ' in s
new = '## B-146 The line by which every broken property is reported lacked the property of the banks\n\n' + '\n'.join([
    field('Class', 'rules text'),
    field('Status', 'mitigated (corrected with this entry; documents only)'),
    field('Claim', '`world::check` reports every property that a stream breaks, not only the first, W39 among them from version 19 on (NC-GYM-CARD-WORLD-1594)'),
    field('Found by', 'a script over both parents of the merge `495191fe` (`lost8.py` and `names8.py` of call 44): names that the text of version 19 had put into an old line and that the merged line does not hold; nothing was run'),
    field('Reproduce', 'in a clone at `76e6a964`: NC-GYM-CARD-WORLD-109 names W20 to W38 and W40, each with its versions, and not W39; at `9c187223` it ends "and W39 where it is 19"'),
    field('What happened', 'expected, W39 in the list. Observed, a list without it, so that a checker built from the line may stop at another property of a stream that also has a wrong bank, and the column "Breaks" of kinds 179, 181 and 185, which name W39 beside another property, is not held by it. 0 cents'),
    field('Root cause', 'the merge kept the list of the line, which has fifteen versions more than the text had, and the one property that the text added went with the text\'s list'),
    field('Fix', 'NC-GYM-CARD-WORLD-109 names W39 where the rules version is 19, 20 or 21'),
    field('Guard', 'none')]) + '\n\n'
b.write_text(s.replace(MARK, new + MARK), encoding='utf-8')
print('ok')

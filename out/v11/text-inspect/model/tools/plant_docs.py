"""Errors planted in the pages of version 7, one at a time, in the copy named first; says which of the author's scripts notices.
python3 plant_docs.py COPY   (COPY holds docs/ and gym/)"""
import os, subprocess, sys
root = sys.argv[1]
R = os.path.join(root, 'docs/intent/gym/card-year')
S = os.path.join(root, 'gym/card-year/third-model/approval-parts')
X, D, L = 'rules/approval-parts-examples.md', 'rules/approval-parts-design.md', 'rules/approval-parts-specs.md'
W, P, E = 'world/world-design.md', 'proof/proof-design.md', 'engine/engine-specs.md'
P_ = [
 # the examples page: inputs, outcomes, values, sentences
 (X, 'P6: a time of a part 23:30 -> 22:30', '| 8 Jan 23:30 | `CLEARING`', '| 8 Jan 22:30 | `CLEARING`'),
 (X, 'X1: part 32 -> 31 with more 1', '| `CLEARING`, `part` 32, `more` 1: slot 7, 12,000 |', '| `CLEARING`, `part` 31, `more` 1: slot 7, 12,000 |'),
 (X, 'X1: reason 11 -> 10', '`more` 2: slot 7, 12,000 | dead-lettered, reason 11', '`more` 2: slot 7, 12,000 | dead-lettered, reason 10'),
 (X, 'X1: category_code 9 -> 8, a good reversal', '`REVERSAL`, `category_code` 9:', '`REVERSAL`, `category_code` 8:'),
 (X, 'X4: 2,047 accepted -> refused', '| 7 | 2,047 | 7 | accepted |', '| 7 | 2,047 | 7 | refused |'),
 (X, 'X6: the word of the state, OPEN -> CLEARED beside 1', '| 3 Jan 00:00 | 7 | 1 | 0 | 0 | 0 | 1 `OPEN`', '| 3 Jan 00:00 | 7 | 1 | 0 | 0 | 0 | 1 `CLEARED`'),
 (X, 'P6 sentence: carries no flag -> carries a flag', 'so it carries no flag, and', 'so it carries a flag, and'),
 (X, 'P3 sentence: rises by 1 -> rises by 2', 'The count of purchases rises by 1, where', 'The count of purchases rises by 2, where'),
 (X, 'P7 sentence: No reversal is needed -> A reversal is needed', 'No reversal is needed.', 'A reversal is needed.'),
 (X, 'X1 sentence: seven records -> six records', 'None of the seven records', 'None of the six records'),
 (X, 'X6 sentence: which version writes the first dead letter', 'the first dead letter is written by version 4, the second by version 5', 'the first dead letter is written by version 5, the second by version 4'),
 (X, 'intro: flags 2 and 4 change places', '1 `NO_APPROVAL`, 2 `OVER_CLEARED` and 4 `AFTER_END`', '1 `NO_APPROVAL`, 2 `AFTER_END` and 4 `OVER_CLEARED`'),
 (X, 'intro: cycle day 28 -> 27', 'cycle day 28', 'cycle day 27'),
 # design
 (D, 'design 7: hold falls -> only when final', 'When it is 0 the approval ends: `CLEARED` when `posted` is not 0, else `REVERSED`', 'When it is 0 the approval ends: `REVERSED` when `posted` is not 0, else `CLEARED`'),
 (D, 'design 6: greater -> smaller', '`reversed_amount` becomes the greater of', '`reversed_amount` becomes the smaller of'),
 (D, 'design 5: bit 3 and bit 4 change places', 'bit 3: a final part was taken; bit 4: a second final part was taken', 'bit 4: a final part was taken; bit 3: a second final part was taken'),
 (D, 'design 9: P4 727,200 -> 727,300', '| 727,200 |', '| 727,300 |'),
 (D, 'design 8: V8 <= -> <', '`hold + posted <= request_amount`', '`hold + posted < request_amount`'),
 # requirement lines
 (L, 'LIFE-086: unchanged -> set to now', 'the card year shall leave its `state` and its `APPROVAL.settled_s` (`u32` at byte 60) unchanged, also when the step posts a part to it', 'the card year shall leave its `state` unchanged and set its `APPROVAL.settled_s` (`u32` at byte 60) to `now`, also when the step posts a part to it'),
 (L, 'LIFE-058: 3,199,999,968 -> 3,099,999,968', '`0 ..= 3,199,999,968`', '`0 ..= 3,099,999,968`'),
 (L, 'LIFE-078: 1 -> the number of parts', 'shall add 1 to `LEDGER.cycle_purchase_count` (`u16` at byte 26) of its account, however many parts `d` contains', 'shall add the number of parts that `d` contains to `LEDGER.cycle_purchase_count` (`u16` at byte 26) of its account'),
 (L, 'LIFE-104: bit 4 at least 2 -> at least 3', '`c` is at least 2', '`c` is at least 3'),
 (L, 'LIFE-074: whole -> less the reversed total', 'whatever its `APPROVAL.reversed_amount` (`u32` at byte 28).', 'less its `APPROVAL.reversed_amount` (`u32` at byte 28).'),
]
def run(*a):
    r = subprocess.run([sys.executable, *a], cwd=S, capture_output=True, text=True, timeout=200)
    return r.returncode
print('clean', run('parts_check.py', 'examples'), run('parts_prose.py'))
none = 0
for f, name, old, new in P_:
    p = os.path.join(R, f); t = open(p, encoding='utf-8').read()
    if t.count(old) < 1:
        print('NOT FOUND', name); continue
    open(p, 'w', encoding='utf-8').write(t.replace(old, new, 1))
    try:
        a, b = run('parts_check.py', 'examples'), run('parts_prose.py')
    finally:
        open(p, 'w', encoding='utf-8').write(t)
    none += not (a or b)
    print(('noticed by ' + ' and '.join(n for n, c in (('examples', a), ('prose', b)) if c)) if a or b else 'NOTHING', '|', name, flush=True)
print(len(P_), 'planted,', none, 'noticed by nothing')

"""Call 43, second pass over the texts, after text.py and examples.py: the two sentences of credit-balance-design.md that name CD29 and CD30.
python3 text2.py <worktree>; each edit exactly once."""
import sys
p = sys.argv[1] + '/docs/intent/gym/card-year/rules/credit-balance-design.md'
s = open(p, encoding='utf-8').read()
for old, new in (
    ("When it goes, `refunded` stays 60,000 (CD12 of `versions-together-examples.md`).",
     "When it goes, `refunded` stays 60,000 (CD12 of `versions-together-examples.md`). What a dispute has had returned is the most that any refund returned of it, not what the last one did: after a refund that returned all of a claim and a part that is posted later, a second refund leaves more than the claim, and `refunded` still stays what the first made it (CD29)."),
    ("The take-back puts on the rest. 60,000 claimed, refunded, found wrong and taken back leave 0 owed (CD7).",
     "The take-back puts on the rest, and the rest is what the room of the account is compared with (`PAYOUT-104`, CD30). 60,000 claimed, refunded, found wrong and taken back leave 0 owed (CD7)."),
):
    assert s.count(old) == 1, old
    s = s.replace(old, new)
open(p, 'w', encoding='utf-8').write(s)
print('1 file')

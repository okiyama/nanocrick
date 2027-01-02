"""step 19: B-117 to B-122.  usage: breaks.py CLONE"""
import re,sys,textwrap
p=sys.argv[1]+'/gym/card-year/BREAKS.md'; t=open(p,encoding='utf-8').read()
S='''## B-117 Two lists of record kinds had a kind that does not exist

- Class: rules text
- Status: mitigated (corrected with version 19; documents only)
- Claim: NC-GYM-CARD-RULES-STANDIN-105 and §8.3 of `docs/intent/gym/card-year/world/world-design.md` list the values of `category_code` that the rules define
- Found by: inspection of the lists that version 19 touches
- Reproduce: `git show edda259c:docs/intent/gym/card-year/rules/stand-in-complete-specs.md | grep STANDIN-105`, and the same of `edda259c^1`
- What happened: expected, 17 and 20 at the end. Observed, "17, 18 and 20": no record has the kind 18. No model reads the lists, and no cent depends on them
- Root cause: the merge `edda259c` put 18 into every list of rules versions, and these two are lists of record kinds
- Fix: both lists without 18
- Guard: none

## B-118 A manifest line of version 14 kept a formula that later versions replace

- Class: rules text
- Status: mitigated (corrected with version 19; documents only)
- Claim: the manifest reader refuses another `slot_count` than that of the rules version (NC-GYM-CARD-WORLD-1220)
- Found by: inspection of the lines that state `slot_count`
- Reproduce: in a clone at `7d935085`: NC-GYM-CARD-WORLD-1220 beside NC-GYM-CARD-WORLD-1250, which has another formula from version 15 on
- What happened: expected, one value of `slot_count` for a manifest of version 15 or higher. Observed, two, so that every such manifest was to be refused by one line or the other. The manifest checks in Python go by the later line. 0 cents
- Root cause: the line said "14 or higher" when 14 was the highest version, and version 15 added its own line beside it
- Fix: the line speaks of version 14 alone
- Guard: none

## B-119 Three mutated streams are to have kinds of mutation for which their sets have no target

- Class: rules text
- Status: open (named; the fixtures do not exist)
- Claim: `hostile-returns`, `hostile-offers` and `hostile-openings` are one `mutate` request with every kind of their version (NC-GYM-CARD-PROOF-2051, NC-GYM-CARD-PROOF-2131, NC-GYM-CARD-PROOF-2257, NC-GYM-CARD-WORLD-1257, NC-GYM-CARD-WORLD-1534)
- Found by: inspection, when `hostile-acquirers` was written
- Reproduce: §8.1 of `docs/intent/gym/card-year/world/world-design.md`, which refuses a request for a kind without a target, beside §26.1 there, by which the set `openings` has no dispute, no refund and no offer
- What happened: expected, a stream. By the text observed, a refusal. Nothing was run, since no program has these versions. 0 cents
- Root cause: the sets leave out what other sets try, and the lines name all kinds
- Fix: none. NC-GYM-CARD-PROOF-2318 names the kinds of `acquirers` one by one, and the three sets need the same
- Guard: none

## B-120 The bounds of two parameters of version 18 stood in no list of settings

- Class: rules text
- Status: mitigated (corrected with version 19; documents only)
- Claim: a parameter outside its bounds is named in the error, and a manifest with one is refused (NC-GYM-CARD-WORLD-005, NC-GYM-CARD-WORLD-216), and a change to a higher rules version gives the settings of all versions below it (NC-GYM-CARD-WORLD-1671, NC-GYM-CARD-WORLD-1771)
- Found by: inspection of the lists of sections that version 19 touches
- Reproduce: in a clone at `7d935085` these lines and three lists in `docs/intent/gym/card-year/world/world-design.md` go from §25.1 to §28.1, and §26.1 there has the bounds of `opening_permille` and `opening_edge_permille`
- What happened: expected, §26.1 in each list. Observed, none has it, so that parameters of version 20 or 21 made from lower ones were to have no opening settings. Nothing was run. 0 cents
- Root cause: the merge of version 18 gave the sections numbers and did not add them to these lists
- Fix: the lists have §26.1, and §27.1 for version 19
- Guard: none

## B-121 Two rows about what is not attacked left out a version whose stream the allocation test runs

- Class: rules text
- Status: mitigated (corrected with version 19; documents only)
- Claim: §13 of `docs/intent/gym/card-year/proof/proof-design.md` names the rules versions of the streams of the allocation test
- Found by: inspection of the lists that version 19 touches
- Reproduce: in a clone at `7d935085`: the rows about the late fee and about holds at their end, beside NC-GYM-CARD-PROOF-2294
- What happened: expected, version 18 in the list, since the test also runs `openings`. Observed, "1, 2, 5 to 16, 20 and 21". 0 cents
- Root cause: version 18 was joined below 20 and 21, and the two rows were not read again
- Fix: both rows say "1, 2, 5 to 16 and 18 to 21"
- Guard: none

## B-122 Two lines ask for two things when parameters of version 21 are set to version 21

- Class: rules text
- Status: mitigated (corrected with version 19; documents only)
- Claim: setting the version that parameters have already changes nothing (NC-GYM-CARD-WORLD-1772)
- Found by: inspection of the lists that version 19 touches
- Reproduce: in a clone at `7d935085`: NC-GYM-CARD-WORLD-1773 names 21 among the versions for which `early_number_permille` is removed
- What happened: expected, no change. Observed, by one line no change and by the other parameters of version 21 without its own setting. 0 cents
- Root cause: a list of all known versions was put where the list of the lower ones belongs
- Fix: NC-GYM-CARD-WORLD-1773 ends at 20
- Guard: none

## B-123 Joined model B counted a refunded purchase of an offer as new again when one step closed two cycles

- Class: harness
- Status: mitigated (corrected with version 19; a joined model in Python, which no Rust test runs)
- Claim: for a cycle without interest `LEDGER.interest_sum` grows by the purchases outside the offer less what is fresh, and what is fresh is one figure for the whole step (NC-GYM-CARD-RULES-OFFER-055)
- Found by: `joined_acquirers.py 5000 10000`, both joined models on the same records; seed 12834, version 21
- Reproduce: in a clone at `7d935085`, in `gym/card-year/third-model/joined`: `python3 joined_rate.py runs 1 3208 16`; the same at versions 18 and 21. Six records are enough: an account, an offer, a TICK at day 31, a purchase of 200.00 in the offer, its refund, a TICK at day 63
- What happened: expected, `LEDGER.interest_sum` 0 after the step, as model A has it. Observed in model B, 20,000 cent-days, one day of the purchase: 13 cents at 24% if the cycle came to be charged; it is not in this stream, 0 cents
- Root cause: `two_days` worked out anew each day how much of the purchase is fresh, from the refunds of the cycle that runs on that day. After the second close the refund belonged to an older cycle and no longer counted
- Fix: the figure comes from the refunds of the cycle in which the step began, as it does for an account without an offer
- Guard: the two commands above give no difference; no check list runs these seeds by itself

'''
out='\n'.join('\n'.join(textwrap.wrap(l,118,subsequent_indent='  ',break_long_words=False,break_on_hyphens=False)) if l.startswith('- ') else l for l in S.split('\n'))
ok='B-117' not in t and '## B-116 ' in t and t.count('\n## Surviving mutants')==1
if ok: open(p,'w',encoding='utf-8').write(t.replace('\n## Surviving mutants','\n'+out.rstrip('\n')+'\n\n## Surviving mutants'))
print('breaks bad',0 if ok else 1)

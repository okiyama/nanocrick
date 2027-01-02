"""breaks8.py CLONE: the entries B-139 to B-145 of gym/card-year/BREAKS.md (call 44, Part 2), wrapped as the file is."""
import sys, pathlib, textwrap
p = pathlib.Path(sys.argv[1]) / 'gym/card-year/BREAKS.md'
s = p.read_text(encoding='utf-8')
MARK = '## Surviving mutants\n'
assert s.count(MARK) == 1 and '## B-139' not in s and '## B-138 ' in s
READ = 'a fresh reading of the merge `495191fe`, with both of its parents beside it; nothing was run'
E = [
 ('B-139', 'Two engine lines asked at version 19 for what version 19 replaces in a refund', 'mitigated (corrected with this entry; documents only)',
  'a program built from the engine lines handles a `REFUND` of version 19 as the rules do (NC-GYM-CARD-RULES-ACQUIRER-028, NC-GYM-CARD-ENGINE-OPS-391, NC-GYM-CARD-ENGINE-OPS-393)',
  READ,
  'in a clone at `76e6a964`: NC-GYM-CARD-ENGINE-OPS-151 and NC-GYM-CARD-ENGINE-OPS-153 begin "Where `R` is 9 or higher"; at `9c187223`, the text of version 19, both say "9 to 18"',
  'expected, one answer to a refund at version 19. Observed, two: NC-GYM-CARD-ENGINE-OPS-151 rejects a refund that has a byte other than 0 in payload bytes 16 to 63, and every refund of version 19 has its bank in 36 and 37, while NC-GYM-CARD-ENGINE-OPS-391 passes it; NC-GYM-CARD-ENGINE-OPS-153 changes the slot exactly as at version 9 and so leaves byte 2, which NC-GYM-CARD-ENGINE-OPS-393 writes. A program built from the first refuses every refund: for a refund of 4,000 the cardholder misses 4,000. No model reads the engine lines; 0 cents in both joined models',
  'the merge kept the words of the line where the text had bounded them, and the checks of old lines try the rules lines alone',
  'both lines hold where `R` is 9 to 18',
  'none'),
 ('B-140', 'Two world lines wanted zero in the bytes that carry the bank', 'mitigated (corrected with this entry; documents only)',
  'the generator writes the bank into every charge and reversal of version 19 (NC-GYM-CARD-WORLD-1578), and a reversal with a byte that is not zero is one dead letter (NC-GYM-CARD-WORLD-673)',
  READ,
  'in a clone at `76e6a964`: NC-GYM-CARD-WORLD-609 ends "and all others 0", and NC-GYM-CARD-WORLD-667 names no version; at `9c187223` the first excepts bytes 36 and 37 from version 19 on and the second holds for a base of version 18 or lower',
  'expected, bank `1 + (merchant mod Q)` in payload bytes 36 and 37 of a `CLEARING` and a `REVERSAL`, and kind 78 aimed at a byte that has to be zero. Observed, NC-GYM-CARD-WORLD-609 asks for 0 there, so that every charge would be a dead letter for its bank, and NC-GYM-CARD-WORLD-667 can set byte 36 or 37, which makes a reversal from another bank that takes effect (NC-GYM-CARD-RULES-ACQUIRER-027) and no dead letter. The sister lines NC-GYM-CARD-WORLD-774 and NC-GYM-CARD-WORLD-826 had the words. 0 cents',
  'the merge kept the words of the line where the text had added a clause and a bound',
  'NC-GYM-CARD-WORLD-609 excepts bytes 36 and 37 where the rules version is 19 or higher; NC-GYM-CARD-WORLD-667 holds for a base of rules version 18 or lower, and NC-GYM-CARD-WORLD-1599 has the higher ones',
  'none'),
 ('B-141', 'Three places laid out or judged bytes as if no record and no approval carried a bank', 'mitigated (corrected with this entry; documents only)',
  'bytes 40 and 41 of an APPROVAL slot are `acquirer` from version 19 on (NC-GYM-CARD-RULES-ACQUIRER-020), and payload bytes 36 and 37 of five kinds of record are the bank (NC-GYM-CARD-RULES-ACQUIRER-009)',
  'a fresh reading at `495191fe`; neither parent of the merge had the words, so no comparison with them shows it; nothing was run',
  'in a clone at `76e6a964`: NC-GYM-CARD-RULES-FRONT-039 calls bytes 36 to 43 of an APPROVAL slot reserved where `R` is 13 or higher; NC-GYM-CARD-WORLD-869 asks for zero in payload bytes `18..64` of charges, reversals, advices and refunds where the rules version is 10 or higher; `docs/intent/gym/card-year/engine/engine-design.md` §23.4 has no word on `reserved_is_zero()`, which §11.4 lets look at bytes 18 to 63 of a charge and 16 to 63 of a reversal',
  'expected, the two bytes named wherever bytes are laid out or looked at for zero. Observed, three places without them; NC-GYM-CARD-RULES-REFUND-022 and NC-GYM-CARD-WORLD-774 beside them had the clause. 0 cents',
  'the three were written for version 10 and version 7, which the text of version 19 did not stand on, and the join added no clause',
  'NC-GYM-CARD-RULES-FRONT-039 names 40 to 41 as the field of NC-GYM-CARD-RULES-ACQUIRER-020; NC-GYM-CARD-WORLD-869 excepts bytes 36 and 37; §23.4 of the engine design has a bullet *Payload*',
  'none'),
 ('B-142', 'The list of versions at which the command refuses more than 2,047 requests for an account lacked three', 'mitigated (corrected with this entry; documents only)',
  '`card-year generate` and `card-year run` refuse an `approvals_per_account` above 2,047 at every rules version from 7 on (NC-GYM-CARD-WORLD-597)',
  READ,
  'in a clone at `76e6a964`: NC-GYM-CARD-PROOF-1454 lists 7 to 12, 14, 15, 17, 20 and 21; NC-GYM-CARD-PROOF-1884 has 13; no line has 16, 18 or 19. At `9c187223` the line had 19',
  'expected, every version from 7 to 21 in one of the two lines. Observed, 16, 18 and 19 in neither. The refusal itself is not in doubt, since NC-GYM-CARD-WORLD-597 has all fifteen. 0 cents',
  'the merge kept the list of the line, and the steps of versions 16 and 18 had not put their numbers in',
  'NC-GYM-CARD-PROOF-1454 lists 16, 18 and 19 too',
  'none'),
 ('B-143', 'An engine line for the answer of the network held at version 19 beside the line that replaces it', 'mitigated (corrected with this entry; documents only)',
  'a request through the wrong bank is not routed and gets code 4 (NC-GYM-CARD-RULES-ACQUIRER-024, NC-GYM-CARD-ENGINE-OPS-392)',
  'a script over both parents of the merge `495191fe` (`lost8.py` of call 44), then reading the chain of lines that follow NC-GYM-CARD-ENGINE-OPS-010; nothing was run',
  'in a clone at `76e6a964`: NC-GYM-CARD-ENGINE-OPS-354 holds where `R` is 17 to 19 for every `AUTH_DECIDE` leg that carries the issuer of its account, whatever its bank',
  'expected, `op_scratch[1]` 2 for a leg from the wrong bank, as for one with another issuer (NC-GYM-CARD-ENGINE-OPS-011). Observed, NC-GYM-CARD-ENGINE-OPS-354 gives such a leg 1, 3, 4 or 6 at version 19, so that a program built from it lets the issuer decide: a request of 10,000 through the wrong bank is approved where code 4 is right. The text of version 19 had bounded the first line of the chain at 18; on the line that one had ended at 5, and the bound belonged on the last. No model reads the engine lines; 0 cents in both joined models',
  'the line was written "17 to 19" before version 19 was on the line, and the merge did not read it against the new one',
  'NC-GYM-CARD-ENGINE-OPS-354 holds at version 19 for a leg that comes from the right bank',
  'none'),
 ('B-144', 'An edit that gives a request another merchant does not say what becomes of its bank', 'open (named; the reading that leaves the bank is written, and neither text decides)',
  'a stream with one edit breaks the properties that the column "Breaks" names for its kind, and no other',
  'a fresh reading at `495191fe`; nothing was run',
  '`docs/intent/gym/card-year/world/world-design.md` §18.6, kind 100, beside §27.3, property W39: with `acquirers = 3` a proven request at merchant 77 (bank 3) becomes one at merchant 78 (bank 1)',
  'expected, a row that says whether the stream breaks W39. Observed at `76e6a964`, none: NC-GYM-CARD-WORLD-905 names the merchant and the category alone, NC-GYM-CARD-WORLD-1598 lets the banks differ from version 18, and kind 182 names the bank where it follows. If the bank stays, the two legs name bank 3 and break W39; if it follows, they name bank 1. Both legs are dead letters for their evidence either way, so no slot differs. 0 cents',
  'kind 100 is of version 10 and the text of version 19 did not stand on it',
  'none that decides. NC-GYM-CARD-WORLD-905 leaves payload bytes 36 and 37, the row names W39 from version 19 on, and §13, item 4, of the world design holds both readings',
  'none'),
 ('B-145', 'Three sentences that version 19 made stale: a free byte, a table cut in two, a list of run parameters', 'mitigated (corrected with this entry; documents only)',
  'byte 2 of a REFUND slot is `wrong_bank` from version 19 on (NC-GYM-CARD-RULES-ACQUIRER-021), and `Q` comes from the manifest alone like every run parameter',
  READ,
  'in a clone at `76e6a964`: `docs/intent/gym/card-year/rules/credit-balance-design.md` §5 says that bytes 2 to 3 of a REFUND slot stay free; the table of `docs/intent/gym/card-year/rules/acquirers-design.md` §11 has an empty line after its fourth row; NC-GYM-CARD-ENGINE-RUN-004 lists the run parameters without `Q`, which the text of version 19 had put in',
  'expected, byte 2 named, one table, `Q` in the list. Observed, none of the three. NC-GYM-CARD-ENGINE-RUN-004 also lacks `PLACES` and `OFFERS` of versions 15 and 16, which this entry leaves. 0 cents',
  'sentences about areas that did not exist when they were written, and a list that the merge took from the line',
  'the sentence names byte 2; the table is one; NC-GYM-CARD-ENGINE-RUN-004 lists `Q`',
  'none'),
]
def field(name, text):
    return '\n'.join(textwrap.wrap('- %s: %s' % (name, text), 118, subsequent_indent='  ', break_long_words=False, break_on_hyphens=False))
out = ''
for n, title, status, claim, found, repro, what, cause, fix, guard in E:
    out += '## %s %s\n\n' % (n, title) + '\n'.join([field('Class', 'rules text'), field('Status', status), field('Claim', claim), field('Found by', found),
        field('Reproduce', repro), field('What happened', what), field('Root cause', cause), field('Fix', fix), field('Guard', guard)]) + '\n\n'
p.write_text(s.replace(MARK, out + MARK), encoding='utf-8')
print('ok', len(E))

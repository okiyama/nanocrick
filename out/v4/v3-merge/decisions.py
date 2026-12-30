# Decisions by hand for specs_merge.py. Every other line follows from the two sides by the three-way rule.
P = 'NC-GYM-CARD-PROOF-'
def _open(numbers, why):
    for n in numbers.split(): MARK[P + n] = (' ', why)

_open('575 577 646', 'the flag --rules-version does not know 4')
_open('004', 'no test makes the name of a directory of version 4; no command makes a stream of it')
_open('579 580 1052 1053 1170', 'the line names version 4, and no test asks for report statements over a run of it')
_open('582 583 584 585 1055', 'the line names version 4, and no test asks for the text or the digest of a run of it')
_open('174 586 587 588 589 590 591 644 1056 1171 1174', 'the line names version 4, and the checker does not follow it')
_open('1068 1177', 'the line names version 4, and no test of compare runs a stream of it')
_open('1067', 'the line names version 4, and its test runs version 3 alone')

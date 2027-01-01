# What the code made different from the plan's lists.
# Say "version 3 (or 4) or higher"; their tests stop at version 4, and the set `limits` has the default amounts and term.
HOLD |= num('PROOF-1067 PROOF-1068 PROOF-1177 PROOF-1234')
# Runs over two fixed streams of version 1, where the checker evaluates as before.
REOPEN -= num('PROOF-197')
# How a table must look, "in any stream": only the checker evaluates them, so nothing does at version 5.
REOPEN |= num('RULES-INV-001 RULES-INV-005..010 RULES-INV-012 RULES-INV-014..017 RULES-INV-029')

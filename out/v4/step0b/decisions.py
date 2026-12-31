# Lines that version 3 closed and that stay open here. Every other line follows from the two sides by the three-way rule.
P = 'NC-GYM-CARD-RULES-'
def _open(ids, why):
    for i in ids.split(): MARK[P + i] = (' ', why)

_open('WIRE-013 WIRE-143', 'the line names version 4, and no test asks for it there through the commands')
_open('STMT-063 STMT-064 STMT-103', 'the line covers version 4, and no test asks for report statements over a run of it')
_open('INV-002 INV-003 INV-004 INV-013 INV-030 INV-031 INV-032 INV-033 INV-034 INV-036 INV-037', 'the line covers version 4, and no test evaluates it on a table of it')
_open('INV-019 INV-020 INV-021', 'the line covers version 4, and the checker evaluates nothing there')

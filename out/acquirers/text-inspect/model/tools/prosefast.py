"""The five comparisons of the author's acquirers_prose.py on the text as it stands, without its own run of raised numbers."""
import sys,os; sys.path.insert(0,os.getcwd()); sys.dont_write_bytecode=True
import acquirers_prose as p
from acquirers_prose import *
secs=['## '+s for s in ex.sections()]
found={'equations':[e for t in (EXAMPLES,DESIGN,DECISION) for e in equations(t)],'numbers':[(s[3:8],loose(s)) for s in secs if loose(s)],'mutants':mutants(PROOF),'images':images(PROOF),'names':names(DESIGN,EXAMPLES,DECISION,SPECS,PROOF)}
print({k:v for k,v in found.items() if v}); sys.exit(any(found.values()))

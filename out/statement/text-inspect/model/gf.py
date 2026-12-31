import sys; sys.dont_write_bytecode = True; sys.path.insert(0, '.')
from exact_rule import *
measure(80, first=0, gaps=True); measure(80, first=0, forget=True); measure(120, Model22, first=0)

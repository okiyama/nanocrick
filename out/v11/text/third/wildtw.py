"""Twins on the wild streams: any order of numbers and times, two TICKs a day, days without one."""
import sys; sys.dont_write_bytecode=True
import exact as X, disputes_check as C
from disputes_a import END
A=X.A; A.Model.open=X.old_open; A.takes_over=X.old_take; A.extent=X.old_extent
f=lambda s:(lambda p,r:(p,r+[END()]))(*X.drawn(s,False))
C.streams.overlap=f; C.streams.again=f; C.streams.story=f
C.twins(int(sys.argv[1]),int(sys.argv[2]))

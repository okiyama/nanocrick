"""Images with a wrong flag on a cut statement, which the table of proof-design 18.4 lacks, judged by the author's invariants.   plant_flags_v8.py DIR"""
import sys
sys.path.insert(0, sys.argv[1]); sys.dont_write_bytecode = True
import interest_check as c
c.PLANTED[:] = [
 ('E1', '3 Feb', None, False, {(5, 'flags'): 2}, 'VI2'),
 ('E5', '3 Feb', None, False, {(6, 'flags'): 0}, 'VI2'),
 ('E5', '3 Feb', None, False, {(6, 'flags'): 0, (3, 'grace'): 0}, 'VI2'),
 ('E3', '3 Feb', None, False, {(6, 'flags'): 1}, 'VI2'),
 ('E3', '3 Feb', None, False, {(6, 'flags'): 1, (3, 'grace'): 0}, 'VI2'),
 ('E2', '3 Feb', None, False, {(6, 'flags'): 2, (3, 'grace'): 1}, None),
 ('E12', '3 Mar', None, False, {(7, 'flags'): 2, (3, 'grace'): 1}, 'VI2'),
 ('E2', '20 Jan', None, False, {(3, 'grace'): 2}, 'VI2')]
c.planted()

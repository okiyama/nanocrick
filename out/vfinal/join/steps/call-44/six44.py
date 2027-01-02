"""Call 44: the six further runs that ret44 ends `wrong` under the wider reading (beside the eight of WRONG8.md), on the copies FLOOR and BEGUN of wrong8_variant.py.
python3 six44.py ; JOINED set, PYTHONPATH with ../call-43, through light.sh."""
import sys
sys.dont_write_bytecode = True
import ret44
from ret44 import joined_a
from wrong8_variant import FLOOR, BEGUN, BOTH
for seed, R, fee in ((4416618, 15, 0), (4418553, 15, 3000), (4418746, 15, 3000), (4418929, 15, 3000), (4431491, 19, 0), (4431588, 19, 0)):
    par, recs, _ = ret44.draw(seed, R, fee)
    got = [(name, *ret44.judge(par, recs, make)[:2]) for name, make in (('built', joined_a.Model), ('FLOOR', FLOOR), ('BEGUN', BEGUN), ('BOTH', BOTH))]
    print('seed %d version %d fee %d | %s' % (seed, R, fee, ' | '.join('%s %s %d' % g for g in got)), flush=True)

#!/bin/bash
# plants5d.sh : the plants of the digests held in tests/proof-matrix/expiry.rs, in the clone of plants5.py.
T='cargo test -p nc-gym-card --test proof-matrix -- held_here'
for p in '' LAST-HOLD NO-MARK SEED-2 ''; do echo "plant '$p'"; PLANT=$p $T 2>&1 | grep -E '^test |failed: |left:|right:|^thread'; done

#!/bin/bash
# focus3.sh : the tests of the expiry cases, and those that count every case.
r=0
cargo test -p nc-gym-card --lib --no-fail-fast -- proof::compare::payments:: an_image_that_no_invariant || r=1
cargo test -p nc-gym-card --test proof-compare --no-fail-fast -- expiry versions_3_and_4 l1_ f8_runs p0_runs charges_p0 fast_tier || r=1
exit $r

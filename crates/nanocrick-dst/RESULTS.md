# nanocrick-dst results

A log of measured property-suite runs (sim-design §9). Each line is appended by
`NC_SIM_CASES=<n> NC_SIM_RESULTS=1 cargo test -p nanocrick-dst --release --test sim property_suite`:
cases, `NC_SIM_SEED`, faults injected by kind, bit flips detected, failed cases, platform, wall time.
Requirements never quote these numbers.

1000 cases, seed 42, faults 866 crash / 450 torn / 152 flip / 0 stall, detected 152/152, mismatches 0, WSL2, 19.5 s
1000 cases, seed 42, faults 840 crash / 437 torn / 149 flip / 0 stall, detected 149/149, mismatches 0, native Linux, 8.7 s

#!/bin/bash
cd /tmp/claude-1000/s/932045526554/scratchpad/oti-HjCSRN; date; cat /proc/loadavg
for d in fault/s1r3 fault/s1r4 fault/s2r3 fault/s2r4; do timeout 300 clone/target/debug/card-year run --dir $d --check-invariants; echo "run rc=$?"; timeout 60 clone/target/debug/card-year export $d --out $d/export.bin; echo "export rc=$?"; timeout 60 clone/target/debug/card-year report statements $d; done; date

#!/bin/bash
# one turn under the lock: own cases, README commands of version 4, RESULTS digests
W=/tmp/claude-1000/s/932045526554/scratchpad/v4-whole; S=/home/julian/Projects/nanocrick-notes/out/v4/whole/scripts; B=$W/repo/target/release/card-year
s() { journalctl -k | grep -c 'PM: suspend'; }
cd $W/runs; echo "start $(date -Is) suspends $(s) load $(cut -d' ' -f1-3 /proc/loadavg)"
$B generate --world expiry --dir tmpl >/dev/null; echo "tmpl $?"
python3 $S/mycases.py make tmpl/ingress.manifest mine
for c in a2 a4 a3660 b c; do echo "## $c"; $B run --dir mine/$c --check-invariants --keep-images all >mine/$c.out 2>&1; echo "run $?"; grep -E '^(rules|states|flags|digest|stream|fees)' mine/$c.out; tail -2 mine/$c.out
 $B check mine/$c > mine/$c.check 2>&1; echo "check $?"; grep violations mine/$c.check; $B compare mine/$c --epochs all 2>&1; echo "compare $?"; done
python3 $S/mycases.py judge mine
echo "## README"; $B run --world expiry --dir demo; echo "exit $?"; $B report decisions demo --account 0 | head -3
$B run --world expiry --kill-seed 7 --dir demok | tail -1
$B generate --fixture hostile-expiry-clearing_after_expiry --dir late; $B run --dir late; $B report decisions late --account 1 | grep AFTER_END; $B compare late --epochs all
$B run --hold-days 3 --dir no1; echo "exit $?"; $B run --world fees --uncleared-permille 1 --dir no2; echo "exit $?"
$B run --rules-version 4 --dir jan | tail -1; $B compare jan --epochs all | head -3
for m in expiry; do $B report summary demo >/dev/null; echo "summary $?"; done
/usr/bin/time -f '%es' $B run --world year --rules-version 4 --dir year4; /usr/bin/time -f '%es' $B compare year4 --epochs all | cut -c1-200; $B check year4 | tail -3
$B run --world year --dir year2 | tail -1; $B run --world year --rules-version 3 --dir year3 | tail -1
echo "end $(date -Is) suspends $(s) load $(cut -d' ' -f1-3 /proc/loadavg)"

#!/bin/bash
# run-built.sh WORKTREE LOG [FILTER...] : runs the oracle's test programs as they are built, without
# asking cargo (which would build the tree again). Run it through slot.sh. Prints one line per program.
cd "$1" || exit 2; log=$2; shift 2
{ echo "head $(git rev-parse --short HEAD)"; git status --short; tail -1 ~/projects/clock.log; } > "$log"
bad=0
for exe in $(ls -t target/debug/deps | grep -E '^(nc_gym_card_oracle|approval_life|approval_life_streams|intake|intake_legs|intake_with_settlement|invariants|late_fee|overtaken|payments|payments_with_settlement|request_limit|request_limit_streams|request_limit_vectors|settle|standin|standin_lines)-[0-9a-f]{16}$' | awk -F- '!seen[$1]++'); do
  echo "== $exe" >> "$log"
  (cd gym/card-year/oracle && "$OLDPWD/target/debug/deps/$exe" "$@") >> "$log" 2>&1 || bad=$((bad+1))
  echo "$exe: $(grep '^test result' "$log" | tail -1)"
done
echo "programs that failed: $bad" | tee -a "$log"

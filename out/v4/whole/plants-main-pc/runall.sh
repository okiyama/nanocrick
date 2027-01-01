#!/bin/bash
# One plant per turn, one after another (they share target/debug/card-year). BASE and the L plants run proof-core: machine alone.
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH"
while pgrep -f "^python3 plants.py build" >/dev/null; do sleep 2; done
for n in $(python3 - <<'P'
import re
t = open('plants.py').read()
names = re.findall(r"^ '([BPOCKWL]\d-[A-Z0-9-]+)'", t, re.M)
print(*sorted(names, key=lambda n: 'BCPKOWL'.index(n[0])), 'BASE')
P
); do
  case $n in L*|BASE) w="flock $HOME/projects/turnstile.lock flock $HOME/projects/machine.lock";; *) w="$HOME/projects/slot.sh";; esac
  $w timeout 1h python3 plants.py run "$n" || echo "$n RUNNER exit $?"
done
echo ALL DONE

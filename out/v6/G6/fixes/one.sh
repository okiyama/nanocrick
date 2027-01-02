#!/bin/bash
# one.sh CLONE BIN OUT LABEL PLANT: the five world programs of BIN whole, with INSPECT_PLANT=PLANT ("-": none). Log OUT/LABEL-PLANT.log,
# one line in OUT/results.tsv: label, plant, tests run, passed, failed, red tests. For one shared slot of ~/projects/slot.sh.
. "$(dirname "$0")/../inspect/env.sh"
bin=$2; out=$3; label=$4; plant=$5; cd "$1/gym/card-year" || exit 2
log="$out/$label-$plant.log"; { echo "$label $plant, clock $(tail -1 ~/projects/clock.log)"; } > "$log"
[ "$plant" = - ] && unset INSPECT_PLANT || export INSPECT_PLANT=$plant
for prog in nc_gym_card world_params world_check world_gen world_mutate; do
  only=(); [ $prog = nc_gym_card ] && only=(world::)
  echo "== $prog" >> "$log"; timeout 400 "$bin/$prog" "${only[@]}" >> "$log" 2>&1; echo "== exit $?" >> "$log"
done
red=$(awk '/^== [a-z]/{g=$2} /^test .* FAILED$/{printf "%s:%s ", g, $2}' "$log")
printf '%s\t%s\t%s\t%s\t%s\n' "$label" "$plant" "$(grep -c '^test .* \.\.\. ok$' "$log")" "$(echo $red | wc -w)" "$red" >> "$out/results.tsv"

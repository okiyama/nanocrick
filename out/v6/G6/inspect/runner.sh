#!/bin/bash
# runner.sh CLONE WORK SECONDS MODE: for every plant of plants-lines.txt without a result in WORK/MODE.tsv, runs with
# INSPECT_PLANT set the tests that cite its lines (MODE named; the map is the lane's plants-map.tsv, read from @spec comments)
# or the five world programs whole (MODE whole, for the plants listed in WORK/whole.list), and stops after SECONDS.
# To be run through ~/projects/slot.sh, again until it prints "all done".
here=$(cd "$(dirname "$0")" && pwd); clone=$1; work=$2; end=$(($(cut -d. -f1 /proc/uptime) + $3)); mode=$4
map=$here/../plants-map.tsv; mkdir -p "$work"; touch "$work/$mode.tsv"
cd "$clone/gym/card-year" || exit 1
bin() { ls -t "$clone"/target/debug/deps/$1-* | grep -v '\.d$' | head -1; }
if [ "$mode" = named ]; then list=$(cut -d' ' -f1 "$here/plants-lines.txt"); else list=$(cat "$work/whole.list"); fi
for plant in $list; do
  cut -f1 "$work/$mode.tsv" | grep -qx -- "$plant" && continue
  [ "$(cut -d. -f1 /proc/uptime)" -ge "$end" ] && { echo "stopped before $plant"; exit 3; }
  log="$work/$mode-$plant.log"; : > "$log"
  for prog in lib world_params world_check world_gen world_mutate; do
    b=$prog; [ "$prog" = lib ] && b=nc_gym_card
    if [ "$mode" = named ]; then
      ids=$(grep "^$plant " "$here/plants-lines.txt" | cut -d' ' -f2-)
      mapfile -t tests < <(for i in $ids; do awk -F'\t' -v i="$i" -v p="$prog" '$1==i&&$2==p{print $3}' "$map"; done | sort -u)
      [ ${#tests[@]} = 0 ] && continue
      echo "== $prog" >> "$log"
      INSPECT_PLANT=$plant timeout 300 "$(bin $b)" --exact "${tests[@]}" >> "$log" 2>&1; echo "== exit $?" >> "$log"
    else
      echo "== $prog" >> "$log"
      if [ "$prog" = lib ]; then INSPECT_PLANT=$plant timeout 400 "$(bin $b)" world:: >> "$log" 2>&1; else INSPECT_PLANT=$plant timeout 400 "$(bin $b)" >> "$log" 2>&1; fi
      echo "== exit $?" >> "$log"
    fi
  done
  red=$(awk '/^== [a-z]/{g=$2} /^test .* \.\.\. FAILED$/{printf "%s:%s ", g, $2}' "$log")
  ran=$(grep -c '^test .* \.\.\. ' "$log")
  printf '%s\t%s\t%s\t%s\n' "$plant" "$ran" "$(echo $red | wc -w)" "$red" >> "$work/$mode.tsv"
done
echo "all done: $(wc -l < "$work/$mode.tsv") plants"

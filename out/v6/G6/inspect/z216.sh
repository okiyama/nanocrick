#!/bin/bash
# z216.sh CLONE WORK SECONDS: every test program of nc-gym-card of the plants build with INSPECT_PLANT=Z216 (oracle_params passes
# zero for the four stand-in parameters), one program after another, skipping those that have a result; to be run through slot.sh
# again until it prints "all done".
clone=$1; work=$2; end=$(($(cut -d. -f1 /proc/uptime) + $3)); mkdir -p "$work"; touch "$work/z216.tsv"
cd "$clone/gym/card-year" || exit 1
# The programs that ask the oracle through `predict` first.
first='nc_gym_card stand_in proof_check proof_core proof_compare'
all=$(grep -oE 'target/debug/deps/[a-z0-9_]+-[0-9a-f]{16}' "$clone/../logs/build-plants3.log" | sort -u)
for exe in $(for f in $first; do echo "$all" | grep "/$f-"; done; echo "$all" | grep -vE "/(nc_gym_card|stand_in|proof_check|proof_core|proof_compare)-"); do
  name=$(basename "$exe" | sed 's/-[0-9a-f]*$//'); [ "$name" = inspect ] && continue
  cut -f1 "$work/z216.tsv" | grep -qx -- "$name" && continue
  [ "$(cut -d. -f1 /proc/uptime)" -ge "$end" ] && { echo "stopped before $name"; exit 3; }
  INSPECT_PLANT=Z216 timeout 380 "$clone/$exe" > "$work/z216-$name.log" 2>&1; x=$?
  printf '%s\t%s\t%s\t%s\n' "$name" "$x" "$(grep '^test result' "$work/z216-$name.log" | cut -c1-70)" "$(awk '/^test .* \.\.\. FAILED$/{printf "%s ", $2}' "$work/z216-$name.log")" >> "$work/z216.tsv"
done
echo "all done: $(wc -l < "$work/z216.tsv") programs"

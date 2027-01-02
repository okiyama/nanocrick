#!/bin/bash
# plants.sh BIN WORK SECONDS [PLANT...]: runs, for every plant without a result yet, the tests that cite its line, with the
# defect switched on by G6_PLANT, and stops after SECONDS. BIN holds the five test programs built from the branch with
# plants.patch applied; WORK keeps red.tsv (plant, program, test, message) and silent.tsv.
# Run it through ~/projects/slot.sh, again and again until it says "all done".
here=$(cd "$(dirname "$0")" && pwd); bin=$1; work=$2; end=$(($(cut -d. -f1 /proc/uptime) + $3)); shift 3
mkdir -p "$work"; touch "$work/red.tsv" "$work/silent.tsv"
cd "$CARD_YEAR" || exit 1
for plant in ${@:-$(cat "$here/plants-list.txt")}; do
  cut -f1 "$work/red.tsv" "$work/silent.tsv" | grep -qx -- "$plant" && continue
  [ "$(cut -d. -f1 /proc/uptime)" -ge "$end" ] && { echo "stopped before $plant"; exit 3; }
  id=${plant:0:3}; log="$work/$plant.log"; : > "$log"
  for prog in $(awk -v i="$id" '$1==i{print $2}' "$here/plants-map.tsv" | sort -u); do
    b=$prog; [ "$prog" = lib ] && b=nc_gym_card
    mapfile -t tests < <(awk -v i="$id" -v p="$prog" '$1==i&&$2==p{print $3}' "$here/plants-map.tsv")
    echo "== $prog" >> "$log"
    G6_PLANT=$plant timeout 200 "$bin/$b" --exact "${tests[@]}" >> "$log" 2>&1
  done
  awk -v p="$plant" '/^== /{g=$2} /^test .* FAILED$/{f[g" "$2]=1} /panicked at/{n=$2; gsub(/\x27/,"",n); getline m; if(!(g" "n in s)){s[g" "n]=m}} END{for(k in f){split(k,a," "); printf "%s\t%s\t%s\t%s\n",p,a[1],a[2],substr(s[k],1,160)}}' "$log" > "$work/one"
  if [ -s "$work/one" ]; then cat "$work/one" >> "$work/red.tsv"; else printf '%s\t%s\n' "$plant" "$(grep -c '^test ' "$log") tests passed" >> "$work/silent.tsv"; fi
done
echo "all done: $(cut -f1 "$work/red.tsv" | sort -u | wc -l) red, $(wc -l < "$work/silent.tsv") silent"

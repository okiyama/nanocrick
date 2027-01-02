#!/bin/bash
# gen_marks.sh : writes MARKS.txt from logs/plants.txt and logs/plants/NAME.log.
# One row for each line that a plant names: id | reds | tests (the first four) | the first message | plant.
# A plant that no test saw is written as SILENT, and its lines stay open.
cd "$(dirname "$0")" || exit 2
out=MARKS.txt
{
  echo "# O6, rules version 6 in the oracle: lines handed over, each with the tests that go red under its plant."
  echo "# $(sed -n 1p logs/plants.txt), $(grep -c . logs/plants.txt) lines in logs/plants.txt; the plants are plants.sh, their logs logs/plants/."
  echo "# id | program | proved again (a line that names no version) | reds | tests that go red (first four) | message of the first | plant"
} > $out
rows() { # NAME -> ids
  local name=$1 prefix ids
  prefix=${name%%-*}; ids=${name#*-}; ids=${ids%%-[a-z]*}
  for id in ${ids//_/ }; do
    case $id in PROOF*|STANDIN*) echo "$id" ;; *) echo "$prefix-$id" ;; esac
  done
}
extra() { # lines that share the plant of another line
  case $1 in
    STANDIN-042-max) echo STANDIN-073 ;;
    STANDIN-040-count) echo STANDIN-074 ;;
    STANDIN-068-sum) echo STANDIN-075 ;;
  esac
}
grep -E '^(STANDIN|PROOF)-' logs/plants.txt | while IFS= read -r line; do
  name=${line%%:*}; rest=${line#*: }; reds=${rest%% red:*}; tests=${rest#*red: }
  first=$(echo $tests | cut -d' ' -f1-4)
  message=$(awk '/panicked at/ {getline; print; exit}' "logs/plants/$name.log" | cut -c1-160)
  diffline=$(grep '^[<>]' "logs/plant-diffs/$name.diff" 2>/dev/null | grep '^>' | head -1 | sed 's/^> *//' | cut -c1-110)
  for id in $(rows "$name") $(extra "$name"); do
    if [ "$reds" = 0 ]; then echo "$id | oracle | no | SILENT | - | - | $name";
    else echo "$id | oracle | no | $reds | $first | $message | $name: $diffline"; fi
  done
done | sort -t'|' -k1,1 >> $out
echo "$(grep -vc '^#' $out) rows, $(grep -c SILENT $out) silent"

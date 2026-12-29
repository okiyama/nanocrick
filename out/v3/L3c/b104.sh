#!/usr/bin/env bash
# b104.sh <card-year binary> <new directory>: a manifest of version 1's or 2's lines that says rules_version = 3
bin=$1; root=$2; mkdir -p "$root"
for f in short payments; do
  d=$root/$f; "$bin" generate --fixture $f --dir "$d" >/dev/null || exit 1
  m=$d/ingress.manifest
  sed -i -e 's/^rules_version = .*/rules_version = 3/' -e '/^identity = /d' "$m"
  echo "identity = $(sha256sum <"$m" | cut -d' ' -f1)" >>"$m"
  for c in "run --dir $d" "compare $d" "check $d" "report summary $d" "check-stream $d"; do
    out=$("$bin" $c 2>"$root/err"); e=$?
    echo "$f: card-year ${c/$d/D} -> exit $e | $(printf %s "$out" | tail -1) | $(tail -1 "$root/err")"
  done
done

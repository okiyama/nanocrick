S=/tmp/claude-1000/s/932045526554/scratchpad/v3merge.zzfGdg; D=$S/e2e2; mkdir "$D" || exit 9; cd "$D"
B=$S/target-ex/card-year
say() { echo; echo "\$ card-year $*"; $B "$@" > last 2>&1; e=$?; if [ $(wc -l < last) -gt 60 ]; then head -45 last; echo "... $(wc -l < last) lines, the last:"; tail -6 last; else cut -c1-300 last; fi; echo "exit $e"; }
$S/target-ex/make_v4 "$D" | tail -3
sha256sum expiry/ingress.bin hostile-expiry/ingress.bin
say generate --fixture fees --dir fees
say generate --fixture hostile-fees --dir hostile-fees
for s in fees hostile-fees expiry hostile-expiry; do
  echo; echo "== $s"
  say check-stream $s
  say run --dir $s --keep-images all
  say compare $s
  say compare $s --epochs all
  say check $s
  say report summary $s
done
for s in fees expiry; do
  echo; echo "== $s, other commands"
  mkdir inv-$s kill-$s; cp $s/ingress.* inv-$s; cp $s/ingress.* kill-$s
  say run --dir inv-$s --check-invariants
  say run --dir kill-$s --check-invariants --kill-seed 7 --kills 5
  say report statements $s
  cp last $s.statements
  say report decisions $s
  cp last $s.decisions; echo "lines with ?: $(grep -c '?' last)"
done
echo; echo "== suites"
say attack oracle
say attack invariants

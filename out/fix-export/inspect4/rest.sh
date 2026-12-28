W=/home/julian/Projects/nanocrick-fix-export-inspect; O=$W/target/insp; R=$O/myplants-result.txt
b() { echo $W/$(grep -ao "target/debug/[^ )]*/$1-[0-9a-f]*" $O/pl/build.log | tail -1); }
cd $W/gym/card-year
run() { NC_PLANT=$1 timeout 300 $(b $2) $3 > $O/pl/$1.$2.log 2>&1; c=$?; bad="$bad [$2 $c: $(grep -aE '^test .* \.\.\. FAILED' $O/pl/$1.$2.log | sed 's/^test //; s/ \.\.\. FAILED//' | sort | tr '\n' ' ')]"; }
for p in none-ok later-ok unfinished-ok unfinished-any read-once six-tries twice-ok length-ignored kept-any-epoch abort-on-memory short-ok line-any; do bad=; run $p proof_core files::; run $p proof_core pipeline::; run $p proof_check; echo "$p:$bad" >> $R; done
T=$(b proof_core); N=export_knows_a_directory_again_at_another_path
{ echo "--- here"; $T $N 2>&1
echo "--- PATH without unshare"; PATH=/nonexistent $T $N 2>&1
echo "--- unshare there, mount missing"; mkdir -p $O/bin; for x in unshare sh; do ln -sf $(command -v $x) $O/bin/$x; done; PATH=$O/bin $T $N 2>&1
echo "--- namespaces refused"; unshare --user --map-root-user sh -c 'echo 0 > /proc/sys/user/max_user_namespaces && exec "$@"' sh $T $N 2>&1
echo "--- refused, stderr closed off (2>/dev/null)"; PATH=/nonexistent $T $N 2>/dev/null
echo "--- refused, with a defect planted (by miss-images)"; NC_PLANT=miss-images PATH=/nonexistent $T $N 2>&1
echo "--- allowed, same defect"; NC_PLANT=miss-images $T $N 2>&1 | grep -a "^test \|panicked\|unavailable"; } > $O/mount.txt 2>&1
echo rest-done >> $R

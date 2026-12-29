# Usage: hand.sh BIN NEWDIR: which names hold which command when a FIFO stands there.
B=$1; S=$2; [ -e "$S" ] && exit 1; mkdir -p "$S"; cd "$S" || exit 1; sha256sum "$B"
"$B" run --fixture short --dir d --keep-images 2 > run.log 2>&1; echo "run $?"
for f in epochs.tsv sp.a sp.b egress.bin dlq.bin images/epoch-2.img ingress.bin ingress.manifest; do
  for c in "export D" "export D --epoch 2" "check D" "report summary D" "compare D" "compare D --epochs all"; do
    rm -rf w; cp -a d w; rm w/$f; mkfifo w/$f
    timeout 5 "$B" ${c//D/w} > o.txt 2> e.txt; r=$?; echo "$f | $c | $r | $(tail -1 e.txt | cut -c1-140)"
  done
done

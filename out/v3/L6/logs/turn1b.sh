#!/bin/bash
# The reader's commands, release build of the worktree.
S=/tmp/claude-1000/s/932045526554/scratchpad/l6
cd /home/julian/Projects/nanocrick-v3; export PATH="$HOME/.cargo/bin:$PATH" CARGO_BUILD_JOBS=4
# The test of V14 to V16 and V21 was repaired after the first baseline: its baseline and its plants again.
D=$S/plant/target/debug/build/nc-gym-card
cd $S/plant/gym/card-year
$D/ac06d0fdb075af93/out/proof_check-ac06d0fdb075af93 late_fees:: --test-threads=6 > $S/base-late-fees.log 2>&1; echo "late_fees baseline exit $? $(grep '^test result' $S/base-late-fees.log)"
$D/07edaa324d216c44/out/proof_errors-07edaa324d216c44 defects::success defects::only_a_call real::a_command_without > $S/base-errors-2.log 2>&1; echo "errors baseline exit $? $(grep '^test result' $S/base-errors-2.log)"
cd /home/julian/Projects/nanocrick-v3
nice -n 5 python3 $S/runplants.py $(cat $S/again) >> $S/plants.out 2>&1; echo "plants again exit $?"
O=$S/reader; rm -rf $O; mkdir -p $O; T=target/card-year; rm -rf $T/demo $T/demo-payments $T/demo-fees $T/year $T/year-3 $T/jan-3 $T/hf
n=0
c() { n=$((n+1)); local f; f=$(printf "%s/%02d.txt" $O $n); echo "\$ card-year $*" > $f; local t=$(date +%s.%N); timeout 1500 $S/bins/card-year "$@" >> $f 2>&1; local x=$?; echo "[exit $x, $(echo "$(date +%s.%N) - $t" | bc) s, load $(cut -d' ' -f1 /proc/loadavg)]" >> $f; }
c run --dir $T/demo
c run --kill-seed 7 --dir $T/demo
c check $T/demo
c compare $T/demo --epochs all
c report statements $T/demo --account 7
c report decisions $T/demo --account 7
c run --world payments --dir $T/demo-payments
c run --world payments --kill-seed 7 --dir $T/demo-payments
c run --world fees --dir $T/demo-fees
c run --world fees --kill-seed 7 --dir $T/demo-fees
c check $T/demo-fees
c compare $T/demo-fees --epochs all
c report statements $T/demo-fees
c report statements $T/demo-fees --account $(python3 $S/pick.py $O/13.txt)
c report summary $T/demo-fees
c report statements $T/demo-payments
c generate --fixture hostile-fees --dir $T/hf
c run --dir $T/hf
c check $T/hf
c compare $T/hf --epochs all
c run --rules-version 3 --dir $T/jan-3
c run --rules-version 3 --late-fee-first 2500 --late-fee-repeat 3500 --dir $T/jan-3-other
c run --world payments --rules-version 3 --late-fee-first 0 --late-fee-repeat 0 --dir $T/pay-3-0
c run --world payments --late-fee-first 5 --dir $T/refused
c run --world year --dir $T/year
c run --world year --rules-version 3 --dir $T/year-3
c check $T/year-3
c report summary $T/year-3
c compare $T/year-3
c run --world year --rules-version 3 --kill-seed 7 --dir $T/year-3
cargo run --release -q -p nc-gym-card --bin card-year -- check $T/demo-fees > $O/by-cargo.txt 2>&1; echo "[exit $?]" >> $O/by-cargo.txt
echo "reader done $(date -Is) load $(cut -d' ' -f1-3 /proc/loadavg)"
nice -n 5 python3 $S/runplants.py doc rest >> $S/plants.out 2>&1; echo "documents again exit $?"

S=/tmp/claude-1000/s/932045526554/scratchpad/join; cd $S; rm -rf pairs; git clone -q --no-checkout /home/julian/Projects/nanocrick pairs; cd pairs; git config user.name x; git config user.email x@x.invalid; git config merge.conflictStyle diff3
git fetch -q ../trial 'refs/heads/join/*:refs/heads/join/*'
for k in before after; do [ $k = before ] && P=origin/cc || P=join
git checkout -q -B a-$k origin/cc/v6-text; bash ../step.sh $PWD $P/v7-text $k-6+7 6,7; bash ../step.sh $PWD $P/v8-text $k-6+7+8 6,7,8
git checkout -q -B b-$k origin/cc/v6-text; bash ../step.sh $PWD $P/fop-text $k-6+10 6,10; bash ../step.sh $PWD $P/v12-text $k-6+10+12 6,10,12; done

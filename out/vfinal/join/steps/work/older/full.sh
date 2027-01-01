S=/tmp/claude-1000/s/932045526554/scratchpad/join; cd $S; bash all3.sh > all4.log 2>&1
rm -rf ph line; git clone -q trial ph; (cd ph; git config user.name x; git config user.email x@x.invalid); bash placeholders.sh > ph.log 2>&1
git clone -q --no-checkout trial line; cd line; git config user.name x; git config user.email x@x.invalid; git config merge.conflictStyle diff3
git checkout -q -b line origin/join/v6-text; L=1,2,3,4,5,6
for p in year-change-text:6 v7-text:7 v8-text:8 v9-text:9 fop-text:10 v11-text:11 v12-text:12 v13-text:13 v14-text:14 pay-text:15 rate-text:16 standin2-text:17 openings-text:18 acq-text:19 entry-text:20 numbers-text:21 statement-text:22 changes-text:24; do b=${p%:*}; v=${p#*:}; [ $v = 6 ] || L=$L,$v; bash ../step.sh $PWD origin/join/$b line-$v-$b $L; git branch step-$v-$b; done > ../line2.log 2>&1

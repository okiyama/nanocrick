S=/tmp/claude-1000/s/932045526554/scratchpad/join; cd $S; rm -rf two; git clone -q --no-checkout trial two; cd two; git config user.name x; git config user.email x@x.invalid; git config merge.conflictStyle diff3
git fetch -q ../line 'refs/heads/step-*:refs/heads/step-*'
git checkout -q -b front step-6-year-change-text
bash ../step.sh $PWD origin/join/v12-text F-v12 6,10,12; bash ../step.sh $PWD origin/join/standin2-text F-17 6,10,12,17; bash ../step.sh $PWD origin/join/entry-text F-20 6,10,12,17,20; bash ../step.sh $PWD origin/join/numbers-text F-21 6,10,12,17,20,21
git checkout -q -b money step-9-v9-text; L=1,2,3,4,5,6,7,8,9
for p in v11-text:11 v13-text:13 v14-text:14 pay-text:15 rate-text:16 openings-text:18 acq-text:19 statement-text:22 changes-text:24; do L=$L,${p#*:}; bash ../step.sh $PWD origin/join/${p%:*} M-${p#*:} $L; done
bash ../step.sh $PWD front MF 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,24

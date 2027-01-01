S=/tmp/claude-1000/s/932045526554/scratchpad/join; cd $S/two; A=1,2,3,4,5,6,7,8,9,10
git checkout -q -b front10 step-10-fop-text; L=$A
for p in v12-text:12 standin2-text:17 entry-text:20 numbers-text:21; do L=$L,${p#*:}; bash ../step.sh $PWD origin/join/${p%:*} f-${p#*:} $L; done
git checkout -q -b money10 step-10-fop-text; L=$A
for p in v11-text:11 v13-text:13 v14-text:14 pay-text:15 rate-text:16 openings-text:18 acq-text:19 statement-text:22 changes-text:24; do L=$L,${p#*:}; bash ../step.sh $PWD origin/join/${p%:*} m-${p#*:} $L; done
bash ../step.sh $PWD front10 mf 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,24

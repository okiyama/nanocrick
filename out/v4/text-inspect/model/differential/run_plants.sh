W=/tmp/claude-1000/s/932045526554/scratchpad/insp-l3a.0hiY; cd $W/x/gym/card-year/oracle
date; for d in $W/bins/*/; do : > $d/log; for t in $d*; do case $t in */runner|*/name|*/log|*/*.bin) ;; *) "$t" >> $d/log 2>&1;; esac; done
  mkdir -p $d/w; ln -sf $W/small/in.bin $d/w/in.bin; ln -sf $W/small/names.json $d/w/names.json; $d/runner $d/w/in.bin $d/w/out.bin || echo runner failed $d; done; 
# versions 1 and 2, and the whole set, on the oracle before the change
[ -x $W/old_runner ] && $W/old_runner $W/v12/in.bin $W/v12/old.bin && $W/bins/00/runner $W/v12/in.bin $W/v12/new.bin; date

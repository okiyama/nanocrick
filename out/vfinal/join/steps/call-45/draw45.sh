#!/bin/bash
# The draw of call 45: every row of the table in REPORT.md, one after the other, each in eight pieces through light.sh.
# draw45.sh [PREFIX]: the outputs are $O/PREFIX-<row>-<piece>.txt, the sums $O/PREFIX-<row>.sum.  JOINED as in par45.sh.
cd "$(dirname "$0")" || exit 1
P=${1:-draw}
C="R4.G.F X.G.F R1.G.F R2.G.F R3.G.F W.G.F R4 R4.G R4.F R4.GO.F"
row(){ ./par45.sh $P-$1 $2 $3 $4 $5 $6 ${PIECES:-6} $C; }
row ret-15-0     ret   4500000 4000 15 0
row ret-15-fee   ret   4510000 4000 15 3000
row tight-15-0   tight 4600000 3000 15 0
row tight-15-fee tight 4610000 2000 15 3000
row ret-16-0     ret   4520000 1000 16 0
row ret-17-0     ret   4521000 1200 17 0
row ret-17-fee   ret   4523000  600 17 3000
row ret-18-0     ret   4524000 1200 18 0
row ret-18-fee   ret   4526000  600 18 3000
row ret-19-0     ret   4527000 1000 19 0
row ret-20-0     ret   4528000 1200 20 0
row ret-20-fee   ret   4530000  600 20 3000
row ret-21-0     ret   4531000 1000 21 0
row ret-21-fee   ret   4532000  400 21 3000
row tight-17-0   tight 4620000  500 17 0
row tight-18-0   tight 4621000  500 18 0
row tight-20-0   tight 4622000  500 20 0
echo "draw45 $P finished $(date)"

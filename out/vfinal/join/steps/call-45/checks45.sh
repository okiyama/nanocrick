#!/bin/bash
# The check lists of out/vfinal/join/STATE.md section 6 on a tree of call 45 (from call-44/checks44.sh). L=TREE checks45.sh GROUP [BASE [FIRST LAST]]; one line per check in $O/LIST-<group>
L=${L:-$HOME/projects/nanocrick-line}; export JOINED=$L/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
J=$HOME/projects/nanocrick-notes/out/vfinal/join; O=${O:-$HOME/projects/cy-scratch/call45.Tv4Z/out/checks}; mkdir -p $O; cd $L/gym/card-year/third-model || exit 1; G=$1; BASE=${2:-5cd61a91}
r(){ n=$1; shift; s=$(date +%s); python3 "$@" > $O/c-$n.txt 2>&1; echo "$n exit $? $(( $(date +%s) - s )) s: $(tail -1 $O/c-$n.txt|cut -c1-220)" >> $O/LIST-$G; }
case $G in
short)
r joined $J/joined_check.py $L --landed 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21 --read
WORK=$(dirname $L) CLONE=$(basename $L) BASE=$BASE r lines $J/tools/lines_check.py bounds
WORK=$(dirname $L) CLONE=$(basename $L) BASE=$BASE r sections $J/tools/sections_check.py
r cases joined/joined_check.py cases; r hand joined/joined_hand.py; r beside joined/joined_check.py beside; r raised joined/joined_check.py raised; r kills joined/joined_kills.py lives 6; r lane joined/joined_rate.py lane
r rows joined/joined_rows.py
r cb-ex credit-balance/credit_check.py examples; r cb-planted credit-balance/credit_check.py planted; r cb-vec credit-balance/credit_check.py vectors; r cb-dropped credit-balance/credit_check.py dropped; r cb-payer credit-balance/credit_check.py payer; r cb-prose credit-balance/credit_prose.py; r cb-cmp credit-balance/credit_check.py compare 300 4410000
r dis-ex disputes/disputes_check.py examples; r dis-ref disputes/disputes_refunds.py; r pay-ex payments/pay_check.py examples; r op-ex openings/openings_check.py examples; r rate-ex second-rate/rate_check.py examples; r acq-ex acquirers/acquirers_check.py examples
for p in */*_prose.py; do r prose-$(basename $p _prose.py) $p; done
r cd-lines stand-in-complete/complete_docs.py lines; r ch-lines year-change/change_docs.py lines; r en-lines entry-limits/entry_docs.py lines; r fr-lines front-of-path/front_docs.py lines; r num-lines card-numbers/numbers_docs.py lines; r si-lines stand-in/standin_docs.py lines; r tok-lines tokens/tokens_docs.py lines; r kinds-lines approval-kinds/kinds_lines.py
r least joined/joined_least.py; r vec joined/joined_vectors.py check
;;
long)
r examples joined/joined_check.py examples; r compare joined/joined_check.py compare; r open joined/joined_openings.py 200; r openb joined/joined_openings.py below 200
r cd-facts stand-in-complete/complete_docs.py facts; r ch-facts year-change/change_docs.py facts; r en-facts entry-limits/entry_docs.py facts; r fr-facts front-of-path/front_docs.py facts; r num-facts card-numbers/numbers_docs.py facts; r si-facts stand-in/standin_docs.py facts; r tok-facts tokens/tokens_docs.py facts
r raisedrows joined/joined_rows.py raised; r cb-raised credit-balance/credit_check.py raised; r cb-mis credit-balance/credit_check.py misreadings; r pay-mis payments/pay_check.py misreadings
r oldlines18 $J/steps/checks/old_lines_v18.py $L; r oldlines19 $J/steps/checks/old_lines_v19.py $L
;;
pay)
for R in 14 15 17 20 21; do r payouts-$R joined/joined_payouts.py 200 0 $R; done; r without joined/joined_payouts.py without 1000 0 15
r rate16 joined/joined_rate.py runs 200 0 16; r rate21 joined/joined_rate.py runs 200 0 21; r acq800 joined/joined_acquirers.py 800
;;
acq)
r acq-cmp acquirers/acquirers_check.py compare 400; r acq-beside acquirers/acquirers_check.py beside 300; for m in misreadings raised dropped planted clauses vectors; do r acq-$m acquirers/acquirers_check.py $m; done; r acq-prose2 acquirers/acquirers_prose.py
r acq-world acquirers/acquirers_world.py; r acq-judged acquirers/acquirers_world.py judged
r op-planted openings/openings_check.py planted; r op-compare openings/openings_check.py compare 200; r op-attacks openings/openings_world.py attacks
;;
later) r later joined/joined_check.py later;;
world) r world joined/joined_world.py; r acqbelow joined/joined_acquirers.py below 200;;
misA) r misA joined/joined_misread.py A $3 $4;;
misB) r misB joined/joined_misread.py B;;
esac; echo "end $G" >> $O/LIST-$G

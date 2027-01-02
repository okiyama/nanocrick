#!/bin/bash
# The check lists of STATE.md section 6 and of the call 42 report section 7 on the worktree of Part 2 of call 44, in its clone, one after another in one light slot.
# checks43.sh short|long|slow|later|world|mis1|mis2|misB (slow is later and world in one) ; one line for each check in $O/LIST-<group>
L=$HOME/projects/cy-scratch/part2.Mq5V/c; export JOINED=$L/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
J=$HOME/projects/nanocrick-notes/out/vfinal/join; O=$HOME/projects/cy-scratch/part2.Mq5V/out; cd $L/gym/card-year/third-model || exit 1; G=$1
r(){ n=$1; shift; s=$(date +%s); python3 "$@" > $O/c-$n.txt 2>&1; echo "$n exit $? $(( $(date +%s) - s )) s: $(tail -1 $O/c-$n.txt|cut -c1-220)" >> $O/LIST-$G; }
case $G in
short)
r joined $J/joined_check.py $L --landed 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21 --read
WORK=$HOME/projects/cy-scratch/part2.Mq5V CLONE=c BASE=76e6a964 r lines $J/tools/lines_check.py bounds
WORK=$HOME/projects/cy-scratch/part2.Mq5V CLONE=c BASE=76e6a964 r sections $J/tools/sections_check.py
r cases joined/joined_check.py cases; r hand joined/joined_hand.py; r beside joined/joined_check.py beside; r raised joined/joined_check.py raised; r kills joined/joined_kills.py lives 6; r lane joined/joined_rate.py lane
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
slow) r later joined/joined_check.py later; r world joined/joined_world.py; r acqbelow joined/joined_acquirers.py below 200;;
later) r later joined/joined_check.py later;;
world) r world joined/joined_world.py; r acqbelow joined/joined_acquirers.py below 200;;
acq) r rows joined/joined_rows.py; r acq-cmp acquirers/acquirers_check.py compare 400; r acq-beside acquirers/acquirers_check.py beside 300; r acq-raised acquirers/acquirers_check.py raised; r acq-dropped acquirers/acquirers_check.py dropped; r acq-planted acquirers/acquirers_check.py planted; r acq-clauses acquirers/acquirers_check.py clauses; r acq-vec acquirers/acquirers_check.py vectors; r acq-world acquirers/acquirers_world.py; r acq-judged acquirers/acquirers_world.py judged; r acq-attacks acquirers/acquirers_world.py attacks; r acq800 joined/joined_acquirers.py 800; r acq-mis acquirers/acquirers_check.py misreadings;;
misA) r misA joined/joined_misread.py A 152 153;;
misB) r misB joined/joined_misread.py B;;
esac; echo "end $G" >> $O/LIST-$G

#!/bin/bash
# the check lists of the author's section 7 at 7d935085, one after another in one slot: q2.sh short|long
L=$HOME/projects/cy-scratch/reader42.wfUr/line; export JOINED=$L/gym/card-year/third-model/joined PYTHONDONTWRITEBYTECODE=1
J=$HOME/projects/nanocrick-notes/out/vfinal/join; O=$HOME/projects/cy-scratch/reader42.wfUr/out; mkdir -p $O; cd $L/gym/card-year/third-model || exit 1; G=$1
r(){ n=$1; shift; s=$(cut -d' ' -f1 /proc/uptime); python3 "$@" > $O/c-$n.txt 2>&1; echo "$n exit $? $(echo "$(cut -d' ' -f1 /proc/uptime)-$s"|bc) s: $(tail -1 $O/c-$n.txt|cut -c1-200)" >> $O/LIST-$G; }
if [ $1 = short ]; then
r joined $J/joined_check.py $L --landed 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,20,21 --read
r cases joined/joined_check.py cases; r hand joined/joined_hand.py; r beside joined/joined_check.py beside; r raised joined/joined_check.py raised; r kills joined/joined_kills.py lives 6; r lane joined/joined_rate.py lane
r cb-ex credit-balance/credit_check.py examples; r cb-planted credit-balance/credit_check.py planted; r cb-vec credit-balance/credit_check.py vectors; r cb-dropped credit-balance/credit_check.py dropped; r cb-payer credit-balance/credit_check.py payer; r cb-prose credit-balance/credit_prose.py; r cb-cmp credit-balance/credit_check.py compare 300 770000
r dis-ex disputes/disputes_check.py examples; r dis-ref disputes/disputes_refunds.py; r pay-ex payments/pay_check.py examples; r op-ex openings/openings_check.py examples
for p in disputes/disputes interest/interest approval-kinds/kinds openings/openings approval-parts/parts payments/pay second-rate/rate refunds/refunds; do r prose-$(basename $p) ${p}_prose.py; done
r cd-lines stand-in-complete/complete_docs.py lines; r ch-lines year-change/change_docs.py lines; r en-lines entry-limits/entry_docs.py lines; r fr-lines front-of-path/front_docs.py lines; r num-lines card-numbers/numbers_docs.py lines; r si-lines stand-in/standin_docs.py lines; r tok-lines tokens/tokens_docs.py lines; r kinds-lines approval-kinds/kinds_lines.py
r examples joined/joined_check.py examples; r compare joined/joined_check.py compare; r vec joined/joined_vectors.py check; r least joined/joined_least.py; r open joined/joined_openings.py 200; r rate16 joined/joined_rate.py runs 200 0 16
else
r cd-facts stand-in-complete/complete_docs.py facts; r ch-facts year-change/change_docs.py facts; r en-facts entry-limits/entry_docs.py facts; r fr-facts front-of-path/front_docs.py facts; r num-facts card-numbers/numbers_docs.py facts; r si-facts stand-in/standin_docs.py facts; r tok-facts tokens/tokens_docs.py facts
r raisedrows joined/joined_rows.py raised; r cb-raised credit-balance/credit_check.py raised; r openb joined/joined_openings.py below 200; r rate21 joined/joined_rate.py runs 200 0 21
r misB joined/joined_misread.py B; r misA joined/joined_misread.py A 95; r oldlines $J/steps/checks/old_lines_v18.py $L; r later joined/joined_check.py later; r world joined/joined_world.py; r cb-mis credit-balance/credit_check.py misreadings
fi; echo "end $1" >> $O/LIST-$G

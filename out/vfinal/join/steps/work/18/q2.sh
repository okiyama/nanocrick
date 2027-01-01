cd /tmp/claude-1000/s/932045526554/scratchpad/join
while ! grep -q "^end" reports/18-docs/A1 2>/dev/null; do sleep 3; done
CL=wfix RP=fix-docs bash w16/run.sh F "f-credit-cmp credit-balance/credit_check.py compare 200" "f-pay-cmp payments/pay_check.py compare 200" "f-dis-runs disputes/disputes_refunds.py runs 200" "f-dis-ex disputes/disputes_check.py examples" "f-credit-vec credit-balance/credit_check.py vectors" "f-pay-vec payments/pay_check.py vectors"

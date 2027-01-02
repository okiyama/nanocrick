"""Brings out/vfinal/join/STATE.md up to call 43.  python3 state43.py <STATE.md> <head>; once."""
import sys
p, head = sys.argv[1], sys.argv[2]
s = open(p, encoding='utf-8').read()


def rep(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:70])
    s = s.replace(old, new)


rep("Head of `cc/line`: **`495191fe`**. On it: versions 1 to 21, and the year change. **Next: step 22.**",
    "Head of `cc/line`: **`%s`**. On it: versions 1 to 21, the year change, and the corrections of call 43. **Next: step 22.**" % head)
rep("| `495191fe` | step 19, the banks on the merchants' side; B-117 to B-123 | `steps/19.md` | **no** |\n",
    "| `495191fe` | step 19, the banks on the merchants' side; B-117 to B-123 | `steps/19.md` | a reader was reading it on 1 January (`reader19`); his page was not there when call 43 ended |\n"
    "| `%s` | call 43: what the reader of call 42 found (take-backs played again, a claim from before a returned payment, lines that call 42 made false), eight examples (CD24 to CD30, PB21), B-124 to B-138 | `steps/call-43/REPORT.md` | **no** |\n" % head)
rep("What was checked at the head, and what not: `steps/19.md`, \"Checks\" and \"Not verified\".",
    "What was checked at the head, and what not: `steps/call-43/REPORT.md`, sections 7 and 8; for step 19 itself `steps/19.md`, \"Checks\" and \"Not verified\". `versions-together-examples.md` has 114 examples (`joined_rows.py` asserts the count).")
rep("The next free number is **B-124**.", "The next free number is **B-139**.")
rep("- `payments-design.md` §19 item 5 (call 41): whether `DISP-092` reads the days from 15 on. 4 of 104 drawn endings change, by up to 117,110 cent-days, against the cardholder.",
    "- `payments-design.md` §19 item 5 (call 41): whether `DISP-092` reads the days from 15 on. 4 of 104 drawn endings change, by up to 117,110 cent-days, against the cardholder. "
    "Since call 43 the item has the other direction too (B-136): 171 and 45 cents for the account with the return.\n"
    "- **Open from call 43** (`steps/call-43/REPORT.md`, sections 5 and 9): the condition of `PAY-201` as ruled is wrong where two payments come back in two steps, 467 cents against the issuer (B-135, `payments-design.md` §19 item 7); "
    "a refund that costs a dispute more than its own amount, 50,000 against the cardholder (B-138, `credit-balance-design.md` §17 item 13); the named limits CD20, CD26, CD27 (item 11) and CD28 (item 7), B-124, B-126, B-131.")
open(p, 'w', encoding='utf-8').write(s)
print('ok')

import re
F='docs/intent/gym/card-year/rules/stand-in-complete-examples.md'; s=open(F).read()
i=s.index('### S81.'); j=s.index('### S82.'); t=s[i:j]
old="Account 1 is never opened, but 50,000 was paid to it, so `0 − (−50,000) = 50,000` is left there. The late answer is still a no: an account that is not open has no late yes, whatever is left on it.\n"
assert t.count(old)==1
t=t.replace(old,"Account 1 is never opened, but 50,000 was paid to it on 1 January, 69 days before. That money is no longer held (`payments-design.md` §9.2), so `0 − (−50,000) = 50,000` is left there. The late answer is still a no: an account that is not open has no late yes, whatever is left on it.\n\nParameters that differ: `DAYS = 80`. So there are three statements for each account, and the APPROVAL slots begin with 11 and 31.\n")
a,b=t.split('| 1 Jan 08:10 |')
b=b.replace('1 Jan ','10 Mar ').replace('APPROVAL 7:','APPROVAL 11:').replace('APPROVAL 27:','APPROVAL 31:')
s=s[:i]+a+'| 1 Jan 08:10 |'+b+s[j:]
k="S43 to S45 and S66 are about version 5,"
assert s.count(k)==1
s=s.replace(k,"""**What version 15 adds.** A payment stands in the place of its number, and bytes 32 to 39 of LEDGER hold interest that returned payments added, 0 here. `payments_window`, `payments_owed` and `payment_next` are not there, so the rows of S63, S64 and S72 that state them state nothing at version 17. In their place:

| Example | When | State at version 17 |
|---|---|---|

"""+k)
open(F,'w').write(s)
f='gym/card-year/third-model/stand-in/standin_examples.py'; s=open(f).read(); s=s.replace("dict(Dec=12, Jan=1, Feb=2)[mo]","dict(Dec=12, Jan=1, Feb=2, Mar=3)[mo]"); open(f,'w').write(s)

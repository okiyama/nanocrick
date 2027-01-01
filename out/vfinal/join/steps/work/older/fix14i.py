import sys; sys.path.insert(0,'..')
from ed import *
R='rules/rules-design.md'; W='world/world-design.md'
txt(R,'"version 13" every run with `R >= 13`, "version 17"','"version 13" every run with `R >= 13`, "version 14" every run with `R >= 14`, "version 17"')
txt(R,"and in version 11 the DISPUTE slots after these.","in version 11 the DISPUTE slots after these, and in version 14 `A × Y` PAYOUT slots after those (`credit-balance-design.md` §3).")
txt(R,"`disputes-design.md` §5 to §10 in version 11 and `approval-kinds-design.md` §7 in version 13.","`disputes-design.md` §5 to §10 in version 11, `approval-kinds-design.md` §7 in version 13 and `credit-balance-design.md` §7 in version 14.")
txt(R,"and in version 13 those that `approval-kinds-design.md` §6 names.","in version 13 those that `approval-kinds-design.md` §6 names, and in version 14 those that `credit-balance-design.md` §6 names.")
txt(W,"one of version 13, 14, 17, 20 or 21 without those of §21.1, one of version 17, 20 or 21","one of version 13, 14, 17, 20 or 21 without those of §21.1, one of version 14, 17, 20 or 21 without those of §22.1, one of version 17, 20 or 21")
txt(W,"W32, of streams of version 13 and higher only, in §21.4, W37","W32, of streams of version 13 and higher only, in §21.4, W33 and W34, of streams of version 14 and higher only, in §22.4, W37")
sub('WORLD-109',"W32 where it is 13, 14, 17, 20 or 21, W37","W32 where it is 13, 14, 17, 20 or 21, W33 and W34 where it is 14, 17, 20 or 21, W37")
sub('PAYOUT-116',"shall have 64 zero bytes, or `PAYOUT.state`","shall have 64 zero bytes, or: `PAYOUT.state`")
save()

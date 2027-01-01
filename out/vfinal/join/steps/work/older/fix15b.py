import sys; sys.path.insert(0,'..')
from ed import *
RD='rules/rules-design.md'; ED='engine/engine-design.md'; W='world/world-design.md'; PD='proof/proof-design.md'
t=txt
t('card-year-design.md',"Seven choices strain the project design","Eight choices strain the project design")
# engine design
L="[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 17, 20, 21]"
T[D+ED]=T[D+ED].replace("[u32; 17] = "+L,"[u32; 18] = "+L)
t(ED,"// 15, 16, 18 and 19 name no version","// 16, 18 and 19 name no version")
t(ED,"`STANDIN_DAY_COUNT`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only,","`STANDIN_DAY_COUNT`, `PLACES`, `RUN_TAG`, `slot_count`, the two amounts at `R >= 3` only,")
t(ED,"the four of stand-in at `R >= 6` only;","the four of stand-in at `R >= 6` only and `PLACES` at `R >= 15` only;")
E='engine/engine-specs.md'
t(E,"A line that names no value of `R` holds for all seventeen.","Rules version 15 is that of `../rules/payments-design.md`. A line that names no value of `R` holds for all eighteen.")
# proof design
t(PD,"(§24.1), only version 17 and higher the eight","(§24.1), only version 15 and higher the seven of places and returns, from `--payment-places` to `--return-duplicate-permille` (§25.1), only version 17 and higher the eight")
# rules specs headers
sub('LIMIT-048',"`R` is 5,","`R` is 5,")
# rules design
t(RD,"(rules version 14, the payout of a credit balance and the take-back of a refund), `stand-in-complete-design.md`","(rules version 14, the payout of a credit balance and the take-back of a refund), `payments-design.md` (rules version 15, a place for each payment, and payments that come back), `stand-in-complete-design.md`")
t(RD,"from version 9 on the money that a merchant sends back, and from version 11 on disputes between a cardholder and the issuer.","from version 9 on the money that a merchant sends back, from version 11 on disputes between a cardholder and the issuer, and from version 15 on the return of a payment.")
t(RD,"\"version 14\" every run with `R >= 14`, \"version 17\"","\"version 14\" every run with `R >= 14`, \"version 15\" every run with `R >= 15`, \"version 17\"")
t(RD,"A number that the table leaves out is no version, and a run that names it is refused.","What a section says of the window of payment numbers, §5.6 above all, ends before version 15, and each such place says so. A number that the table leaves out is no version, and a run that names it is refused.")
t(RD,"from version 14 on `1 + A × (2 + C + N + F + D + Y)`, computed","in version 14 `1 + A × (2 + C + N + F + D + Y)`, from version 15 on more by `A × (PLACES + 25)`, computed")
t(RD,"or, in version 14, 14 or 15, or, in version 17, 17.","or, in version 14, 14 or 15, or, in version 15, 20, or, in version 17, 17.")
t(RD,"and `credit-balance-design.md` §7 in version 14. A leg","`credit-balance-design.md` §7 in version 14 and `payments-design.md` §6 in version 15. A leg")
t(RD,"and in version 14 those that `credit-balance-design.md` §6 names.","in version 14 those that `credit-balance-design.md` §6 names, and in version 15 those that `payments-design.md` §5 names.")
t(RD,"those of version 14 in `credit-balance-examples.md`, those","those of version 14 in `credit-balance-examples.md`, those of version 15 in `payments-examples.md`, those")
t(RD,"those of the limits by entry method HR-E1","those of payments that come back HR-Y1 to HR-Y10 in `payments-design.md` §15, those of the limits by entry method HR-E1")
t(RD,"and `PAYOUT_CYCLES` 0 or 2 to 255 |","and `PAYOUT_CYCLES` 0 or 2 to 255; in version 15 `PLACES` `2 × C + 51` to 65,535 |")
t(RD,"15 `REFUND_TAKE_BACK`, in version 17 also","15 `REFUND_TAKE_BACK`, in version 15 also 20 `PAYMENT_RETURN`, in version 17 also")
t(RD,"the take-back of a refund; 17, with these and stand-in completed;","the take-back of a refund; 15, with these, a place for each payment and the return of one; 17, with these and stand-in completed;")
t(RD,"(`disputes-design.md` §10); never above","(`disputes-design.md` §10), and in version 15 with the interest that returned payments have added in the cycle (`payments-design.md` §8); never above")
# world design
t(W,"**Seventeen rules versions.**","**Eighteen rules versions.**")
t(W,"and a merchant can take a refund back, version 17,","and a merchant can take a refund back, version 15, in which each payment has a slot and can come back, version 17,")
t(W,"No version has one of the numbers 15, 16, 18 and 19.","No version has one of the numbers 16, 18 and 19.")
T[D+W]=T[D+W].replace("§22.1, §25.1","§22.1, §23.1, §25.1")
t(W,"(`NC-GYM-CARD-WORLD-798`). Parameters","(`NC-GYM-CARD-WORLD-798`), and a version 15 world `A · (payment_places + 25)` slots more behind all others (§23.3). Parameters")
t(W,"with `rules_version` 14 also 5 to 12, 14 and 15, with `rules_version` 17, 20 or 21 also 5 to 12, 14, 15 and 17","with `rules_version` 14 also 5 to 12, 14 and 15, with `rules_version` 15 also 5 to 12, 14, 15 and 20, with `rules_version` 17, 20 or 21 also 5 to 12, 14, 15, 17 and 20")
t(W,"for version 14 §22.4, for version 17 §25.5;","for version 14 §22.4, for version 15 §23.4, for version 17 §25.5;")
t(W,"the take-backs and the PAYOUT slots (§22.6).","the take-backs and the PAYOUT slots (§22.6), version 15 the returns and `A · (payment_places + 25)` slots (§23).")
t(W,"one of version 14, 15, 17, 20 or 21 without those of §22.1, one","one of version 14, 15, 17, 20 or 21 without those of §22.1, one of version 15, 17, 20 or 21 without those of §23.1, one")
t(W,"the version 13 additions exactly when it is 13, 14, 15, 17, 20 or 21, the version 17","the version 13 additions exactly when it is 13, 14, 15, 17, 20 or 21, the version 14 additions exactly when it is 14, 15, 17, 20 or 21, the version 15 additions exactly when it is 15, 17, 20 or 21, the version 17")
S='world/world-specs.md'
T[D+S]=T[D+S].replace("§22.1, §25.1","§22.1, §23.1, §25.1")
sub('WORLD-216',"§21.1, §25.1,","§21.1, §22.1, §23.1, §25.1,")
sub('WORLD-109',"W33 and W34 where it is 14, 15, 17, 20 or 21, W37","W33 and W34 where it is 14, 15, 17, 20 or 21, W35 where it is 15, 17, 20 or 21, W37")
# rules specs elsewhere
t('rules/interest-specs.md',"`INTEREST-014` ends at 16; its counterpart is `STANDIN-114` in `stand-in-complete-specs.md`.","`INTEREST-014` ends at 16; its counterpart is `STANDIN-114` in `stand-in-complete-specs.md`. A line here that ends at 14 has its counterpart in `payments-specs.md`, or in the files that it names.")
sub('INTEREST-063',"the amounts of `INTEREST-058` and `INTEREST-059` as","the amounts of `INTEREST-058` and `INTEREST-059`, where `R` is 15 or higher those of `PAY-081` and `PAY-082`, as")
sub('STANDIN-096',"that exists at `R = 14` other","that exists at `R = 15` other","that `PAYOUT-004` gives","that `PAY-001` gives")
sub('STANDIN-100',"except that `R` is 14 in one","except that `R` is 15 in one")
C='rules/stand-in-complete-design.md'
t(C,"slots at versions 14 and 17,","slots at versions 15 and 17,"); t(C,"100 versions 14 and 17,","100 versions 15 and 17,")
t(C,"176 VS13, 14, 15, 177 VS14,","176 VS13, 14, 177 VS14,")
for f in ('rules/card-numbers-design.md','rules/entry-limits-design.md'): t(f,"No version has one of the numbers 15, 16, 18 and 19,","No version has one of the numbers 16, 18 and 19,")
sub('DISP-166',"evaluate none of V19, V20, V24, V25, VI2, VI3, VI5, DV4 and DV5 for","evaluate none of V19, V20, V24, V25, VI2, VI3, VI5, DV4 and DV5, nor where `R` is 15 or higher of VY5, VY7 and VY9, for")
save()

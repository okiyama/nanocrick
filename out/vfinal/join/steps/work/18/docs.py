"""Step 18: lists of versions, then world, engine and proof leaves.  usage: docs.py CLONE"""
import re,sys,subprocess,os
H=os.path.dirname(os.path.abspath(__file__)); subprocess.run([sys.executable,H+'/lists18.py',sys.argv[1]],check=True)
C=sys.argv[1]+'/docs/intent/gym/card-year/'; bad=0
rd=lambda f: open(C+f,encoding='utf-8').read()
def wr(f,t): open(C+f,'w',encoding='utf-8').write(t)
def ed(f,*p,within=None):
    global bad
    t=rd(f); a0,b0=0,len(t)
    if within: a0=t.index('\n'+within)+1; b0=t.find('\n## ',a0); b0=len(t) if b0<0 else b0
    s=t[a0:b0]
    for a,b,*n in p:
        if s.count(a)!=(n[0] if n else 1): bad+=1; print('!!',f,within and within[:20],s.count(a),a[:130]); continue
        s=s.replace(a,b)
    wr(f,t[:a0]+s+t[b0:])
def rx(f,within,*p):
    """every match replaced; at least one"""
    global bad
    t=rd(f); a0,b0=0,len(t)
    if within: a0=t.index('\n'+within)+1; b0=t.find('\n## ',a0); b0=len(t) if b0<0 else b0
    s=t[a0:b0]
    for a,b in p:
        s,n=re.subn(a,b,s)
        if not n: bad+=1; print('!! none',f,a)
    wr(f,t[:a0]+s+t[b0:])
# version 20 stands on version 18
pair=(r'([Vv])ersions 17, 18 and 20',r'\1ersions 18 and 20')
rx('rules/entry-limits-specs.md',None,(r'`R = 17`',r'`R = 18`'),(r'Version 20 stands on version 17\.',r'Version 20 stands on version 18.'),(r'ends below 17',r'ends below 18'))
ed('rules/entry-limits-specs.md',('beside the invariants that `STANDIN-170` names for `R = 18`','beside the invariants that `OPEN-021` names for `R = 18`'))
rx('rules/entry-limits-design.md',None,pair)
ed('rules/entry-limits-design.md',('Stands on: `stand-in-complete-design.md` (rules version 17),','Stands on: `account-openings-design.md` (rules version 18), `stand-in-complete-design.md` (rules version 17),'),('Beside those of version 17. "The ingress"','Beside those of version 18. "The ingress"'),
 ('takes the parameters of version 17 and the five of §2.1. No version has one of the numbers 18 and 19,','takes the parameters of version 18 and the five of §2.1. No version has the number 19,'))
ed('decisions/entry-limits.md',('on top of version 17.','on top of version 18.'))
W20='## 28. Rules Version 20'
rx('world/world-design.md',W20,(r'(?<=is a )version 17 world',r'version 18 world'),(r'(?<=says of )version 17\b',r'version 18'),(r'(?<=that of the )version 17 world',r'version 18 world'),(r'(?<=the lines of )version 17\b',r'version 18'),(r'(?<=as for one of )version 17\b',r'version 18'),(r'(?<=the kinds of )version 17\b',r'version 18'),(r'\b201 lines',r'205 lines'),
 (r'and the five run parameters at 0 the ingress',r'and the five run parameters at 0 the ingress'),(r'`refund_duplicate_permille` and `payment_return_permille`, which are 0',r'`refund_duplicate_permille`, `payment_return_permille` and `opening_permille`, which are 0'),(r'those of §21\.1, §22\.1, §23\.1 and §25\.1 have',r'those of §21.1, §22.1, §23.1, §25.1 and §26.1 have'))
W21='## 29. Rules Version 21'
rx('world/world-design.md',W21,(r'\b203 lines',r'207 lines'),(r'has the 179 kinds of version 20',r'has the 183 kinds of version 20'),(r'`refund_duplicate_permille` and `payment_return_permille`, which are 0',r'`refund_duplicate_permille`, `payment_return_permille` and `opening_permille`, which are 0'),(r'those of §21\.1, §22\.1, §23\.1 and §25\.1 have',r'those of §21.1, §22.1, §23.1, §25.1 and §26.1 have'))
ed('world/world-design.md',('MUTATION_KINDS: [&str; 188]','MUTATION_KINDS: [&str; 192]'),('In place of W8','In place of W8') if False else ('No other data record of an account','No other data record of an account') if False else ('| W8 | In a stream of `rules_version` 1 to 17, before','| W8 | In a stream of `rules_version` 1 to 17, before'))
S='## Rules version 20'
rx('world/world-specs.md',S,(r'15, 16 or 17 alone',r'15, 16, 17 or 18 alone'),(r'15, 16 or 17 on parameters',r'15, 16, 17 or 18 on parameters'),(r'`V17` for 17',r'`V18` for 18'),(r'set_rules_version\(17\)',r'set_rules_version(18)'),(r'returns for rules version 17\b',r'returns for rules version 18'),(r'§24\.1 and §25\.1',r'§24.1, §25.1 and §26.1'),(r'(the default offer settings of §24\.1 there but for `offers_per_account = 0`),',r'\1, the default opening settings of §26.1 there but for `opening_permille = 0`,'))
P20='## 30. Rules Version 20'
rx('proof/proof-design.md',P20,(r'version-17 stream',r'version-18 stream'),(r'that of version 17\b',r'that of version 18'),(r'(?<=the six that )version 17',r'version 18'),pair,(r'(?<=is a run of )version 17\b',r'version 18'),(r'what version 17 gives',r'what version 18 gives'),(r'(?<=comparisons with )version 17\b',r'version 18'),(r'as at version 17\b',r'as at version 18'),(r'(?<=parameters of )version 17\b',r'version 18'),(r'(?<=comparison with )version 17\b',r'version 18'))
rx('proof/proof-specs.md',S,(r'at rules version 17\b',r'at rules version 18'))
E20='## 24. Rules Version 20'
rx('engine/engine-design.md',E20,(r'(?<=operators of )version 17\b',r'version 18'),(r'`R = 17` \(§21\)',r'`R = 18` (§22)'),(r'RecordKind::all\(17\)',r'RecordKind::all(18)'),(r'(?<=Those of )version 17\b',r'version 18'))
rx('engine/engine-specs.md',S,(r'`R` = 17\b',r'`R` = 18'),(r'return for 17\b',r'return for 18'),(r'at 12, 13 and 17\b',r'at 12, 13, 17 and 18'),(r'at 20 as at 17\b',r'at 20 as at 18'))
# world 26
W='## 26. Rules Version 18'
ed('world/world-design.md',
 ('A version 18 world is a version 7 world in which some of the accounts open during the range (`../rules/account-openings-design.md`). Everything above holds for it as it does for version 7, with what this section adds. This leaf refuses the numbers 8 to 17 like any other unknown one.','A version 18 world is a version 17 world in which some of the accounts open during the range (`../rules/account-openings-design.md`). Everything above holds for it as it does for version 17, with what this section adds.'),
 ('Version 18 parameters have these two settings beside those of version 7, and no other parameters have one (`NC-GYM-CARD-WORLD-1505`).','Version 18 parameters have these two settings beside those of version 17, those of versions 20 and 21 have them too, and no other parameters have one (`NC-GYM-CARD-WORLD-1505`).'),
 ('The bounds of the part settings and of `approvals_per_account` are those of §15.1.','All other bounds are those of version 17.'),
 ('**The set `openings`** is `parts` (§15.1) with `rules_version = 18` and these changes (`NC-GYM-CARD-WORLD-1501`): `accounts = 48`, `opening_permille = 800` and `opening_edge_permille = 700`.','**The set `openings`** is `parts` (§15.1) with `rules_version = 18` and these changes (`NC-GYM-CARD-WORLD-1501`): `accounts = 48`, `opening_permille = 800` and `opening_edge_permille = 700`. Nothing that versions 8 to 17 add happens in it: `rate_bands` (1, 0, 0); 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles`, `offers_per_account`, `late_answer_lost_permille`, `advice_lost_permille` and each share of §16.1 to §24.1; every request reads the chip; the defaults for the rest.'),
 ('**What the account does before it opens is not written.**','**What the cardholder buys before the account opens is not written.**'),
 ('A limit (§4.7) that is drawn for a time before the opening comes at the millisecond of the opening, after it (`NC-GYM-CARD-WORLD-1512`).','Without the purchase there is no clearing, reversal, merchant refund or dispute of it either. Everything else that is drawn for a time before the opening comes at the millisecond of the opening, after it and in the order of the times drawn (`NC-GYM-CARD-WORLD-1512`): a limit (§4.7), the issue and the end of a number (§20.3), an offer (§24.2), and a refund that names no purchase (§17.2).'),
 ('so accounts, attempts, merchants, amounts and limits are those of the version 7 world (`NC-GYM-CARD-WORLD-1515`)','so accounts, attempts, merchants, amounts and limits are those of the version 17 world (`NC-GYM-CARD-WORLD-1515`)'),
 ('With `opening_permille = 0` the ingress has the bytes of the version 7 world (`NC-GYM-CARD-WORLD-1514`).','With `opening_permille = 0` the ingress has the bytes of the version 17 world (`NC-GYM-CARD-WORLD-1514`).'),
 ('A version 18 manifest has `rules_version = 18`, the 30 lines of versions 2 to 7, and four more (`NC-GYM-CARD-WORLD-1516`).','A version 18 manifest has `rules_version = 18`, the lines of version 17 and four more, so that a well-formed one has 194 lines (`NC-GYM-CARD-WORLD-1516`).'),
 ('The reader refuses the four at another version (`NC-GYM-CARD-WORLD-1518`), their absence at version 18 (`NC-GYM-CARD-WORLD-1519`),','The reader refuses the four at another version than 18, 20 and 21 (`NC-GYM-CARD-WORLD-1518`), at these their absence (`NC-GYM-CARD-WORLD-1519`),'),
 ('`to_bytes` writes them at version 18 alone (`NC-GYM-CARD-WORLD-1521`).','`to_bytes` writes them at versions 18, 20 and 21 alone (`NC-GYM-CARD-WORLD-1521`).'),
 ('W1 to W7, W9 to W13 and W15 to W24 hold for a version 18 stream as for one of version 7. In place of W8 (`NC-GYM-CARD-WORLD-1535`) stands a property that no other stream is judged by (`NC-GYM-CARD-WORLD-1539`):','The properties of a version 17 stream but W8 hold for one of version 18. In place of W8 (`NC-GYM-CARD-WORLD-1535`) stands a property that only the streams of versions 20 and 21 are judged by too (`NC-GYM-CARD-WORLD-1539`):'),
 ('No request, clearing, payment, limit or reversal of an account stands before its opening (`NC-GYM-CARD-WORLD-1536`)','No other data record of an account stands before its opening (`NC-GYM-CARD-WORLD-1536`)'),
 ('- **The account of a leg** is for W38 the one whose AUTH slot its `account_slot` names, and for a limit the one its `domain_id` names. A leg that names no AUTH slot is left to W11.','- **The account of a leg** is for W38 the one whose AUTH slot its `account_slot` names, for a limit or a `CREDENTIAL` the one its `domain_id` names, and for a request of version 21 the one that the resolver finds. A leg that names no account is left to W11, and one that finds none to W40.'),
 ('Version 18 has the 68 kinds of version 7 and four more (`NC-GYM-CARD-WORLD-1540`)','Version 18 has the 173 kinds of version 17 and four more, 177 in all (`NC-GYM-CARD-WORLD-1540`)'),
 ('In the column "Breaks" of §8.3, W38 stands at version 18 where W8 stands. `limit_before_opening` promises W20 and W38 alone there,','In the column "Breaks" of the tables before this one, W38 stands from version 18 on where W8 stands. `limit_before_opening` promises W20 and W38 alone there,'),
 ('pub enum Rules { /* V1 to V5, V7, Unknown */ V18(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, OpeningParams) }','pub enum Rules { /* V1 to V17, Unknown */ V18(/* those of V17, */ OpeningParams) }'),
 ('impl Rules { /// The settings of §26.1, at version 18.','impl Rules { /// The settings of §26.1, at versions 18, 20 and 21.'),
 ('pub const MUTATION_KINDS: [&str; 72];\n',''),
 ('`Rules::parts` answers at version 18 as at version 7. `Rules::of(18)` has the default settings of every section from §2.4 to §2.7, of §15.1 and of §26.1 (`NC-GYM-CARD-WORLD-1552`), and `lines` ends with the two of §26.3 (`NC-GYM-CARD-WORLD-1553`).','`Rules::of(18)` has what `Rules::of(17)` has and the defaults of §26.1 (`NC-GYM-CARD-WORLD-1552`), and `lines` has the two of §26.3 at their place (`NC-GYM-CARD-WORLD-1553`).'),
 ('| **A limit before the opening** | Set at the opening | Left out | The issuer who sets a limit for an account that does not exist yet sets it when it opens. |','| **A limit, a number or an offer before the opening** | Comes with the opening | Left out | The issuer who gives an account these before it exists gives them when it opens. A number left out would leave requests that name it without one. |'),
 within=W)
V='## Rules version 18: accounts'; L='NC-GYM-CARD-WORLD-'
A17=', '.join(map(str,range(1,17)))+' or 17'
SET='the default settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §24.1 and §25.1'
ed('world/world-specs.md',
 ('shall have the values that `world-design.md` §26.1 gives for it, among them rules version 18,','shall have the values that `world-design.md` §26.1 gives for it, among them rules version 18, 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles` and `offers_per_account`,'),
 ('is called on parameters without opening settings, it shall','is called on parameters of a lower rules version, it shall'),
 ('give them the default settings of `world-design.md` §2.4 to §2.7 and §15.1 where they have none,','give them '+SET+' where they have none, `refunds_per_account` by the formula of §17.1,'),
 ('When `WorldParams::set_rules_version` is called with 1, 2, 3, 4, 5 or 7 on','When `WorldParams::set_rules_version` is called with '+A17+' on'),
 ('remove the opening settings and those settings of `world-design.md` §2.4 to §2.7 and §15.1 that','remove the opening settings and those settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §24.1 and §25.1 that'),
 ('on parameters of another rules version than 18, an unknown one included,','on parameters of another rules version than 18, 20 and 21, an unknown one included,'),
 ('If parameters of rules version 18 have an','If parameters of rules version 18, 20 or 21 have an'),
 ('with the settings that its `V7` for 7 has','with the settings that its `V17` for 17 has'),
 ('if a purchase attempt is timed before the `ACCOUNT_OPEN` of its account, then `world::generate` shall write no record for it and give','if a purchase attempt or an attempt of a thief is timed before the `ACCOUNT_OPEN` of its account, then `world::generate` shall write no record for it, none that would follow from it, and give'),
 ('when the time drawn for the limit of an account lies before the account\'s `ACCOUNT_OPEN`, `world::generate` shall stamp the `LIMIT_SET` with the timestamp of the `ACCOUNT_OPEN`.','when the time drawn for a `LIMIT_SET`, a `CREDENTIAL`, a `RATE_OFFER` or a `REFUND` that names no request lies before the `ACCOUNT_OPEN` of its account, `world::generate` shall stamp the record with the timestamp of the `ACCOUNT_OPEN` and write it after that, those of one account in the order of the times drawn.'),
 ('that `WorldParams::set_rules_version(7)` makes of them.','that `WorldParams::set_rules_version(17)` makes of them.'),
 ('one has rules version 7 and the other rules version 18','one has rules version 17 and the other rules version 18'),
 ('Where the rules version is 18, the card year\'s manifest writer shall','Where the rules version is 18 or higher, the card year\'s manifest writer shall'),
 ('Where the rules version is 18, the manifest written by','Where the rules version is 18 or higher, the manifest written by'),
 ('If a manifest whose `rules_version` is not 18 has','If a manifest whose `rules_version` is none of 18, 20 and 21 has'),
 ('If a manifest whose `rules_version` is 18 lacks','If a manifest whose `rules_version` is 18, 20 or 21 lacks'),
 ('If a manifest of rules version 18 has an opening setting','If a manifest of rules version 18, 20 or 21 has an opening setting'),
 ('when the rules version is 18, and none of them when','when the rules version is 18, 20 or 21, and none of them when'),
 ('shall return at rules version 18 the lines from `seed` to `opening_edge_permille`, as','shall return at rules versions 18, 20 and 21 the lines of the two opening settings at the place that `NC-GYM-CARD-WORLD-1516` gives them, as'),
 ('Where the manifest\'s rules version is 18, `world::check` shall not report property W8.','Where the manifest\'s rules version is 18 or higher, `world::check` shall not report property W8.'),
 ('Where the manifest\'s rules version is 18, if an account has','Where the manifest\'s rules version is 18 or higher, if an account has'),
 ('If, in a stream of rules version 18, a `PAYMENT` leg','If, in a stream of rules version 18 or higher, a `PAYMENT` leg'),
 ('Where the manifest\'s rules version is 18, if `accounts_opened_later`','Where the manifest\'s rules version is 18 or higher, if `accounts_opened_later`'),
 ('Where the manifest\'s rules version is not 18, `world::check` shall not report property W38.','Where the manifest\'s rules version is 17 or lower, `world::check` shall not report property W38.'),
 ('the kinds that it returns for rules version 7 and after them','the kinds that it returns for rules version 17 and after them'),
 ('Where the base stream has rules version 18, when `world::mutate` has applied one of the kinds 1 to 53 alone,','Where the base stream has rules version 18 or higher, when `world::mutate` has applied one of the kinds 1 to 53 alone,'),
 ('of a rules version 18 base unchanged','of a base of rules version 18, 20 or 21 unchanged'),
 within=V)
ed('world/world-specs.md',('`world::check` shall report every property W1 to W19 of `world-design.md` §7,','`world::check` shall report every property W1 to W19 of `world-design.md` §7, W8 where the manifest\'s rules version is 17 or lower and W38 in its place where it is 18, 20 or 21,'))
# engine
ed('engine/engine-design.md',
 ('They change intake in one place, two bytes that an opening writes, and settlement in two, one field that it writes and one condition more at a cycle close.','They change intake in one place, two bytes that an opening writes, and settlement in three: one field that it writes, one condition more at a cycle close, and the days on which an account counts as open.'),
 ('and the four operators are those of version 7. `run_constants` refuses the numbers between the two (`NC-GYM-CARD-ENGINE-RUN-274`).','and the four operators are those of version 17.'),
 ('what they do at `R = 7`, but for','what they do at `R = 17`, but for'),
 ('a step does two things that it does not do at version 7:','a step does three things that it does not do at version 17:'),
 ('| At each closed day `d` | It closes a cycle only of accounts whose opening day lies before `d` (`NC-GYM-CARD-ENGINE-TICK-232`) |','| At each closed day `d` | It closes a cycle only of accounts whose opening day lies before `d` (`NC-GYM-CARD-ENGINE-TICK-232`) |\n| At the same day | It takes an account whose opening day lies after `d` as not open: nothing is added to a daily sum, and HISTORY gets what a closed account gets (`NC-GYM-CARD-ENGINE-TICK-238`) |'),
 ('Everything else it writes is what it writes at version 7 (','Everything else it writes is what it writes at version 17 ('),
 ('A step at version 7 reads every AUTH','A step at version 17 reads every AUTH'),
 ('know the new fields of LEDGER and AUTH, and LEDGER `28..30` and AUTH `48..64` stay reserved there','know the new fields of LEDGER and AUTH, and every other byte as at version 17'),
 ('the constants are those of version 7. `RecordKind::all(18)` equals `RecordKind::all(7)`.','the constants are those of version 17. `RecordKind::all(18)` equals `RecordKind::all(17)`.'),
 ('The bound on `N` is that of version 7 (`NC-GYM-CARD-ENGINE-RUN-271`, `NC-GYM-CARD-ENGINE-RUN-272`). No run parameter is added.','Those of version 17, with the same bounds. No run parameter is added.'),
 within='## 22. Rules Version 18')
ed('engine/engine-specs.md',
 ('that they write at `R` = 7 for the same record','that they write at `R` = 17 for the same record'),
 ('for `R >= 5` and for `R >= 18`.','for `R >= 5` to `R >= 18`.'),
 ('the same approvals as at `R` = 7 for','the same approvals as at `R` = 17 for'),
 ('of width 2 and `28..30` among the reserved ranges, for AUTH with the field `stated_day` at offset 46 of width 2 and `48..64` among the reserved ranges,','of width 2, for AUTH with the field `stated_day` at offset 46 of width 2,'),
 ('of slot as at rules version 7.','of slot as at rules version 17.'),
 ('\n### Which slots a step visits','- [ ] **NC-GYM-CARD-ENGINE-TICK-238** — Where `R` is 18 or higher, when the runtime calls `Settlement` with an effective TICK that closes days, `Settlement` shall leave on each of these days in the daily sums and in the HISTORY slots what `NC-GYM-CARD-RULES-OPEN-033` gives for an account whose opening day lies after that day.\n\n### Which slots a step visits'),
 within=V)
# proof
ed('proof/proof-design.md',
 ('What this document says of a version-7 stream','What this document says of a version-17 stream'),(' Every command refuses the numbers 8 to 17 like any other unknown one.',''),
 ('which are usage errors at every other version (`NC-GYM-CARD-PROOF-2252`)','which are usage errors at every version but 18, 20 and 21 (`NC-GYM-CARD-PROOF-2252`)'),
 ('- `run` prints what it prints at version 7.','- `run` prints what it prints at version 17.'),
 ('one of the four kinds that version 7 does not have','one of the four kinds that version 17 does not have'),
 ('the comparison of versions 7 and 18 (§28.3)','the comparison of versions 17 and 18 (§28.3)'),
 ('F1, F3, F5 and C15 run at rules version 7 and P3','F1, F3, F5 and C15 run at rules version 17 and P3'),
 ('with the bounds of version 7 (','with the bounds of version 17 ('),
 ('state what version 7 does when','state what version 17 does when'),('of a version 7 run. A program that closes no such cycle at version 7 fails them, because streams of version 7 keep','of a version 17 run. A program that closes no such cycle at version 17 fails them, because streams of version 17 keep'),
 ('**Versions 7 and 18.**','**Versions 17 and 18.**'),
 ('The invariants of version 7 hold','The invariants of version 17 hold'),
 ('| C5, epoch 13 | — | slot 3, reserved byte 28 |','| C5, epoch 13 | — | slot 3, reserved byte 60 |'),
 ('| V13 | version 7 stores an opening day |','| V13 | version 17 stores an opening day |'),('| V13 | version 7 keeps the day of the message |','| V13 | version 17 keeps the day of the message |'),
 ('| The opening day stands at byte 28 | C1 |','| The opening day stands at byte 28, over `block_first` | C1 |\n| A day before the opening day bears interest | OA1 of `../rules/versions-together-examples.md` |'),
 ('| Version 7 stores and reads the days | F1 |','| Version 17 stores and reads the days | F1 |'),
 ('| **The fault of version 7** |','| **The fault of version 17** |'),('if both were changed at version 7.','if both were changed at version 17.'),
 ('One for each of the 72 kinds','One for each of the 177 kinds'),
 ('**The fault of the earlier versions is a case.**','**Interest, estimates, returns, payouts, offers and disputes.** The examples OA1 to OA6 of `../rules/versions-together-examples.md` are cases of `attack oracle` as well, run and judged as openings cases and counted apart from the 44 (`NC-GYM-CARD-PROOF-2296`). No example of `account-openings-examples.md` has a rate above 0.\n\n**The fault of the earlier versions is a case.**'),
 within='## 28. Rules Version 18')
ed('proof/proof-specs.md',
 ('have another rules version than 18, whatever stream','have another rules version than 18, 20 and 21, whatever stream'),
 ('for each of the settings of `world-design.md` §2.5 to §2.7, §15.1 and §26.1 that','for each of the settings of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §24.1, §25.1 and §26.1 that'),
 ('`card-year run --apply-rules 7 --stop-at-epoch 10`','`card-year run --apply-rules 17 --stop-at-epoch 10`'),
 ('values that it accepts for `R = 7`','values that it accepts for `R = 17`'),
 ('the records of `parts` at rules version 7 and at rules version 18,','the records of `parts` at rules version 17 and at rules version 18,'),
 ('the invariant checker shall evaluate V1 to V30, VL1 to VL5 and VP1 to VP8 in the form of rules version 7, with','the invariant checker shall evaluate every invariant that it evaluates at rules version 17, in the form that it has there, with'),
 ('\n### The invariants','- [ ] **NC-GYM-CARD-PROOF-2296** — When `card-year attack oracle` runs, at every scale, it shall run each of the examples OA1 to OA6 of `versions-together-examples.md` as `NC-GYM-CARD-PROOF-2269` and `NC-GYM-CARD-PROOF-2270` state for an openings stream, and fail if it ran another number than 6.\n\n### The invariants'),
 within='## Accounts opened during the year (rules version 18)')
print('bad',bad)
# lines of version 17 and sentences that count the versions
ed('engine/engine-specs.md',
 ('**NC-GYM-CARD-ENGINE-OPS-360** — Where `R` is 17 or higher, `card.limit` shall write for every record with a `category_code` other than 17 the slot bytes','**NC-GYM-CARD-ENGINE-OPS-360** — Where `R` is 17 or higher, `card.limit` shall write for every record with a `category_code` other than 17, and where `R` is 18 or higher other than 1, the slot bytes'),
 ('**NC-GYM-CARD-ENGINE-TICK-221** — Where `R` is 17 to 19, when','**NC-GYM-CARD-ENGINE-TICK-221** — Where `R` is 17, when'),
 ('**NC-GYM-CARD-ENGINE-TICK-223** — Where `R` is 17 to 19, `Settlement`','**NC-GYM-CARD-ENGINE-TICK-223** — Where `R` is 17, `Settlement`'),
 ('**NC-GYM-CARD-ENGINE-TICK-224** — Where `R` is 17 to 19, when','**NC-GYM-CARD-ENGINE-TICK-224** — Where `R` is 17, when'),
 ('- [ ] **NC-GYM-CARD-ENGINE-TICK-238**','''- [ ] **NC-GYM-CARD-ENGINE-TICK-239** — Where `R` is 18 or 19, when the runtime calls `Settlement` with an effective TICK, `Settlement` shall leave the slot table exactly as the documents that `NC-GYM-CARD-ENGINE-TICK-221` names for `R` = 17 and `../rules/account-openings-design.md` §5 and §12 prescribe, the last going before the others, for the TICK's `timestamp_ns` and the run constants; for a `Settlement` made by `assemble`, where since its last effective TICK only the operators, on records of its source, have changed the table.
- [ ] **NC-GYM-CARD-ENGINE-TICK-238**'''))
ed('world/world-design.md',('**Nineteen rules versions.**','**Twenty rules versions.**'),('comes late is a record, version 20,','comes late is a record, version 18, in which an account can open on any day of the year, version 20,'),
 ('No version has the number 18 or 19.','No version has the number 19.'),('the set `standin-days` a version 17 world, the set `limited`','the set `standin-days` a version 17 world, the set `openings` a version 18 world, the set `limited`'))
ed('engine/engine-specs.md',('`NC-GYM-CARD-ENGINE-TICK-223`, `NC-GYM-CARD-ENGINE-TICK-224` | `NC-GYM-CARD-ENGINE-TICK-271` |','`NC-GYM-CARD-ENGINE-TICK-223`, `NC-GYM-CARD-ENGINE-TICK-224`, `NC-GYM-CARD-ENGINE-TICK-239` | `NC-GYM-CARD-ENGINE-TICK-271` |'))
ed('engine/engine-design.md',('RULES_VERSIONS: [u32; 19]','RULES_VERSIONS: [u32; 20]',3),('// 18 and 19 name no version','// 19 names no version'))
ed('rules/card-numbers-design.md',('No version has one of the numbers 18 and 19, and a manifest that names one is refused, as is one that names 22.','No version has the number 19, and a manifest that names it is refused, as is one that names 22.'))
print('bad',bad)

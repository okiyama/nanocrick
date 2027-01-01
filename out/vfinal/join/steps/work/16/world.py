import re
W='/tmp/claude-1000/s/932045526554/scratchpad/join/line16/docs/intent/gym/card-year/world/'
load=lambda f: open(W+f,encoding='utf-8').read()
d,s=load('world-design.md'),load('world-specs.md')
m=re.search(r'\n## 24\. The Version with a Second Rate.*\Z',d,re.S); sec=m[0].rstrip('\n'); d=d[:m.start()].rstrip('\n')+'\n'
def sub(a,b,n=1):
    global sec
    assert sec.count(a)==n,('§24',sec.count(a),a[:100]); sec=sec.replace(a,b)
def des(a,b,n=1):
    global d
    assert d.count(a)==n,('design',d.count(a),a[:100]); d=d.replace(a,b)
sub('## 24. The Version with a Second Rate\n\nA world of version 16 is a version 8 world in which some accounts get an offer (`../rules/second-rate-design.md`). Everything above holds for it as it does for version 8, with what this section adds.',
 '## 24. Rules Version 16\n\nA world of version 16 is a version 15 world in which some accounts get an offer (`../rules/second-rate-design.md`). Everything above holds for it as it does for version 15, with what this section adds.')
sub('Parameters of version 16 have these settings beside those of §2.4 to §2.7, §15.1 and §16.1, and no other parameters have one','Parameters of version 16, those of versions 17, 20 and 21 among them, have these settings beside those of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1 and §23.1, and no other parameters have one')
sub("**The set `offers`** is `interest` (§16.1) at this version, with","**The set `offers`** is `interest` (§16.1) at this version, without stand-in, refunds, disputes, credentials, estimates, payouts and returns: 0 for `refunds_per_account`, `disputes_per_account`, `payout_cycles`, `payment_return_permille` and each share of §2.8, §17.1 and §19.1 to §22.1, every request reading the chip, and the defaults for the rest; with")
sub(', and the other settings above at their defaults (',' (')
sub('- **One settlement step a day**','- **Two balances alone.** What refunds and take-backs do beside an offer is in the worked examples RO1 to RO8 of `../rules/versions-together-examples.md` and in the streams of the proof leaf.\n- **One settlement step a day**')
sub('No purchase attempt, limit, rate or payment behaviour changes with these settings (`NC-GYM-CARD-WORLD-1351`). With `offers_per_account = 0` the ingress has the bytes of the version 8 world (`NC-GYM-CARD-WORLD-1350`).',
 'No purchase attempt, limit, rate or payment behaviour changes with these settings (`NC-GYM-CARD-WORLD-1351`). With `offers_per_account = 0` the ingress has the bytes of the version 15 world (`NC-GYM-CARD-WORLD-1350`).\n\n**No dispute and no return beside an offer.** The rules have no lines for an account with both (`../rules/second-rate-design.md` §12). So an account that gets an offer disputes nothing (`NC-GYM-CARD-WORLD-1401`), and none of its payments comes back (`NC-GYM-CARD-WORLD-1402`). Its draws are taken and count as no hit, so no other account changes.')
sub('the lines of version 8, and one parameter line for each name of §24.1, in the order of that table, directly after `full_cent_permille` (','the lines of version 15 and thirteen more, so that a well-formed one has 177 lines. Twelve are one parameter line for each name of §24.1, in the order of that table, directly after `payment_again_days_max` (')
sub('It has one further count, `records_rate_offer`, after `records_reversal` (','One is a count, `records_rate_offer`, after `records_payment_return` (')
sub('`to_bytes` writes these lines at version 16 alone (','`to_bytes` writes these lines at versions 16, 17, 20 and 21 alone (')
sub('The properties of a version 8 stream hold for one of this version.','The properties of a version 15 stream hold for one of this version.')
sub('which stands behind the reversals of its instant, in account order (','which stands directly behind the returns in the order of W15, in account order (')
sub('which no other stream is judged by (','by which no stream of a lower version is judged (')
sub('### 24.5 Mutation kinds\n\nVersion 16 has the 72 kinds of version 8 and five more (','That an account with an offer has no dispute and no return is a property of generated streams alone. No W speaks of it, and a checker of the rules leaf names what it cannot judge (`NC-GYM-CARD-RULES-OFFER-134`).\n\n### 24.5 Mutation kinds\n\nVersion 16 has the 158 kinds of version 15 and five more, 163 in all (')
sub('For the kinds 1 to 83 an offer','For the kinds of the versions before an offer')
sub('/* those of version 8 */ Offers(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, InterestParams, OfferParams) }','/* those of version 15 */ V16(/* those of V15 */ OfferParams) }')
sub('/// The settings of §24.1, at the version that has them.','/// The settings of §24.1, at versions 16, 17, 20 and 21.')
sub('impl WorldParams { pub fn offers() -> Self; }\npub const MUTATION_KINDS: [&str; 77];\n','impl WorldParams { pub fn offers() -> Self; }\n')
sub('`Rules::of(16)` has the default settings of every section from §2.4 to §2.7, of §15.1, §16.1 and §24.1 (','`Rules::of(16)` has the settings of `Rules::of(15)` and the defaults of §24.1 (')
sub('| **One set** |','| **Disputes and returns beside an offer** | Kept away by the generator | Left in, and skipped by the checker; the offer withheld from an account that disputes | A stream described as well formed must have one right table. Withholding the offer would ask for the claims before the offers are drawn. |\n| **One set** |')
i=d.index('\n## 25. Stand-In Completed'); d=d[:i].rstrip('\n')+'\n'+sec+'\n'+d[i:]
left=[x for x in re.findall(r'[^\n]*version 8[^\n]*',sec)]; print('left §24:',[x[:160] for x in left])
des('pub const MUTATION_KINDS: [&str; 183];','pub const MUTATION_KINDS: [&str; 188];')
des('the first 158 those of 15, the first 168 those of 17, the first 174 those of 20.','the first 158 those of 15, the first 163 those of 16, the first 173 those of 17, the first 179 those of 20.')
des('§22.5, §23.5, §25.6, §28.6 and §29.6 are among them. The numbers 159 to 163 and 174 to 187 name no kind.','§22.5, §23.5, §24.5, §25.6, §28.6 and §29.6 are among them. The numbers 174 to 187 name no kind.')
des('the first 158 for 15, the first 168 for 17, the first 174 for 20,','the first 158 for 15, the first 163 for 16, the first 173 for 17, the first 179 for 20,')
des('the kinds of version 17 and six more','the kinds of version 17 and six more')
des('Version 21 has the 174 kinds of version 20','Version 21 has the 179 kinds of version 20')
des('and version 15 ten more (§23.5);','version 15 ten more (§23.5), and version 16 five more (§24.5);')
des('a version 15 manifest seven more (§23.3), a version 17','a version 15 manifest seven more (§23.3), a version 16 manifest thirteen more (§24.3), a version 17')
des('in §23.4, W37,','in §23.4, W36, of streams of version 16 and higher only, in §24.4, W37,')
des('the version 15 additions exactly when it is 15, 16, 17, 20 or 21, the version 17','the version 15 additions exactly when it is 15, 16, 17, 20 or 21, the version 16 additions exactly when it is 16, 17, 20 or 21, the version 17')
des('the lines of version 15 and thirteen more, so that a well-formed one has 177 lines (','the lines of version 16 and thirteen more, so that a well-formed one has 190 lines (')
des('so that a well-formed one has 188 lines.','so that a well-formed one has 201 lines.'); des('so that a well-formed one has 190 lines (`NC-GYM-CARD-WORLD-1791`)','so that a well-formed one has 203 lines (`NC-GYM-CARD-WORLD-1791`)')
des('A version 17 world is a version 15 world with','A version 17 world is a version 16 world with')
des('What this document says of version 15 parameters,','What this document says of version 16 parameters,')
des('*day settings* beside those of version 15,','*day settings* beside those of version 16,')
des('Kinds 164 to 173 come after those of version 15 (','Kinds 164 to 173 come after those of version 16 (')
# specs
m=re.search(r'\n## The version with a second rate\n.*?(?=\n## |\Z)',s,re.S); ss=m[0].rstrip('\n'); s=s[:m.start()].rstrip('\n')+'\n'+s[m.end():]
ss=ss.replace('## The version with a second rate','## Rules version 16: a second rate',1)
i=s.index('\n## Stand-in completed (rules version 17)'); s=s[:i].rstrip('\n')+'\n'+ss+'\n'+s[i:]
ids=[]
def line(i,*pairs):
    global s
    m=re.search(rf'(?m)^- \[.\] \*\*NC-GYM-CARD-WORLD-{i}\*\* .*$',s); t=m[0]; ids.append(i)
    for a,b in pairs:
        assert t.count(a)==1,(i,t.count(a),a); t=t.replace(a,b)
    s=s[:m.start()]+t+s[m.end():]
def after(i,*new):
    global s
    m=re.search(rf'(?m)^- \[.\] \*\*NC-GYM-CARD-WORLD-{i}\*\* .*$',s); s=s[:m.end()]+''.join('\n- [ ] **NC-GYM-CARD-WORLD-%s** — %s'%x for x in new)+s[m.end():]
L='16, 17, 20 or 21'; is16=('is 16','is '+L)
a='`offers_per_account` is a setting of that version alone (`world-design.md` §24.1); at every other version it counts as not 1.'; assert s.count(a)==1
s=s.replace(a,'`offers_per_account` is a setting of versions 16, 17, 20 and 21 (`world-design.md` §24.1); at every other version it counts as not 1.')
S='§2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1 and §23.1'
line(1341,('`offers_per_account = 1`,','`payment_return_permille = 0`, `offers_per_account = 1`,'))
line(1342,('§2.4 to §2.7, §15.1 and §16.1',S))
line(1343,('with 1, 2, 3, 4, 5, 7 or 8 on','with a number from 1 to 15 on'),('§2.4 to §2.7, §15.1 and §16.1',S))
line(1344,('than 16,','than 16, 17, 20 and 21,'))
for n in (1345,1396,1346): line(n,('of rules version 16 ' if n!=1346 else 'of rules version 16 in','of rules version '+L+(' ' if n!=1346 else ' in')))
line(1392,('for version 16 an `Offers` with the settings that its `V8` for 8 has','for 16 a `V16` with the settings that its `V15` for 15 has'))
line(1393,('of rules version 16 with `offers_per_account` 1 give a `slot_count = 1 + accounts × (2 + C + approvals_per_account) + accounts × (1 + C)`, computed','of rules version '+L+' with `offers_per_account` 1 give a `slot_count` of `NC-GYM-CARD-RULES-OFFER-008`, computed'))
line(1350,('set_rules_version(8)','set_rules_version(15)')); line(1351,('has rules version 8 and','has rules version 15 and'))
line(1352,('is 16,','is 16,'),('the rules version 16, the late fee amounts, the `hold_days` and the `offers_per_account`','beside what it gives it at rules version 15 the `offers_per_account`'))
line(1353,('every kind of rules version 16 once','each of the kinds 1 to 64 and 159 to 163 once'))
line(1367,is16,('`full_cent_permille`.','`payment_again_days_max`, before those of `NC-GYM-CARD-WORLD-884`.'))
line(1368,is16,('directly after the line `records_reversal`,','directly after the line `records_payment_return`, before those of `NC-GYM-CARD-WORLD-956`,'))
line(1369,('is not 16 has','is none of 16, 17, 20 and 21 has')); line(1370,('is 16 lacks','is '+L+' lacks'))
line(1371,('as `1 + accounts × (2 + statements_per_account + approvals_per_account) + accounts × (1 + statements_per_account)`','as that of `NC-GYM-CARD-RULES-OFFER-008`'))
line(1394,('is 16, and','is '+L+', and'))
V=('at rules version 8','at rules version 15')
line(1372,V); line(1387,V); line(1389,V); line(1397,V)
line(1388,V,('as a number after `REVERSAL` and before END_OF_STREAM','as a number directly after `PAYMENT_RETURN`'))
line(1390,('W11, W13 and W20 to W36','W11, W13 and W17 to W36'),('none of 1 to 6, 8 and 16','none of 1 to 12, 14, 15, 16 and 20'))
line(1391,is16); line(1373,is16); line(1374,('is not 16,','is none of 16, 17, 20 and 21,'))
line(1375,('the kinds 1 to 83 that it returns for rules version 8','the kinds that it returns for rules version 15'))
line(1399,('has rules version 16,','has rules version '+L+','))
line(1383,('of a rules version 16 base','of a rules version '+L+' base'))
after(1349,(1401,'Where `offers_per_account` is 1, `world::generate` shall take every draw that decides whether to write a `DISPUTE_CLAIM` for an account for which it makes a `RATE_OFFER` as one that is no hit.'),
           (1402,'Where `offers_per_account` is 1, `world::generate` shall take the first draw of `NC-GYM-CARD-WORLD-1252` for every payment of an account for which it makes a `RATE_OFFER` as one that is no hit.'))
# those of versions 15, 17, 20 and 21 beside it
line(1272,('is 15, 16, 17, 20 or 21, the','is 15, 16, 17, 20 or 21 and `offers_per_account` is not 1, the'))
line(1250,('of rules version 15 give','of rules version 15, 16, 17, 20 or 21 with an `offers_per_account` other than 1 give'))
line(1309,('when the first draw of `NC-GYM-CARD-WORLD-1252` for a payment is a hit,','when the first draw of `NC-GYM-CARD-WORLD-1252` for a payment is a hit, and not taken as none by `NC-GYM-CARD-WORLD-1402`,'))
line(1313,('whose first draw was a hit and','whose first draw was a hit, not taken as none by `NC-GYM-CARD-WORLD-1402`, and'))
line(1421,('of versions 7 to 15 included','of versions 7 to 16 included, with `offers_per_account = 0`'))
for n,a in ((1422,'§20.1 and §21.1, `refunds'),(1671,'§21.1 and §25.1 there'),(1771,'§21.1, §25.1 and §28.1 there')):
    line(n,(a,{1422:'§20.1, §21.1, §22.1, §23.1 and §24.1, `refunds',1671:'§21.1, §22.1, §23.1, §24.1 and §25.1 there',1771:'§21.1, §22.1, §23.1, §24.1, §25.1 and §28.1 there'}[n]))
line(1424,('10, 11, 12 or 13 on','10, 11, 12, 13, 14, 15 or 16 on'),('§20.1 and §21.1 that','§20.1, §21.1, §22.1, §23.1 and §24.1 that'))
line(1673,('§22.1, §23.1 and §25.1 that','§22.1, §23.1, §24.1 and §25.1 that'))
line(1431,('has rules version 15 and','has rules version 16 and'))
line(1452,('of a version 15 manifest','of a version 16 manifest'))
for n in (1458,1459,1460,1461,1467,1472): line(n,('rules version 15','rules version 16'))
for n in (1677,1778): line(n,('there but for `payment_return_permille = 0`,','there but for `payment_return_permille = 0`, the default offer settings of §24.1 there but for `offers_per_account = 0`,'))
line(1427,('its `V13` for 13 has','its `V16` for 16 has'))
for v,tail in (('V17','DayParams'),('V20','DayParams, EntryParams')): des('KindParams, PayoutParams, %s),\n'%tail,'KindParams, PayoutParams, ReturnParams, OfferParams, %s),\n'%tail)
k=d.index('    V17(PaymentParams'); base=re.search(r'    V14\((.*?)\),\n',d)[1]
d=d[:k]+'    V15(%s, ReturnParams),\n    V16(%s, ReturnParams, OfferParams),\n'%(base,base)+d[k:]
des('`V2` to `V13`, `V17`, `V20` and `V21` with','`V2` to `V17`, `V20` and `V21` with')
assert len(re.findall(r'(?m)^- \[.\] \*\*NC-GYM-CARD-WORLD-140[12]',s))==2
open(W+'world-design.md','w',encoding='utf-8').write(d); open(W+'world-specs.md','w',encoding='utf-8').write(s)

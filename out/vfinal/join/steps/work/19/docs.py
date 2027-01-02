"""step 19: the engine, world and proof leaves; the lists of versions; sections of 19 rebased from version 9 to version 18"""
import subprocess,os
exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'ed19.py')).read())
H=os.path.dirname(os.path.abspath(__file__)); W=os.path.dirname(H)
subprocess.run([sys.executable,H+'/lists19.py',sys.argv[1]],check=True)
def theirs(f,a,b=None):
    t=subprocess.run(['git','-C',W+'/t19','show','9c187223:docs/intent/gym/card-year/'+f],capture_output=True,text=True,check=True).stdout
    i=t.index('\n'+a)+1; j=t.index('\n'+b,i)+1 if b else len(t)
    return t[i:j].rstrip('\n')+'\n'
def reb(s,*p):
    for a,b,*n in p:
        if s.count(a)!=(n[0] if n else 1): miss('rebase',s.count(a),a[:140]); continue
        s=s.replace(a,b)
    return s
def put(f,before,s):
    t=rd(f)
    if t.count('\n'+before)!=1: return miss(f,'anchor',before)
    i=t.index('\n'+before)+1; wr(f,t[:i]+s+'\n'+t[i:])
ED,ES='engine/engine-design.md','engine/engine-specs.md'; WD,WS='world/world-design.md','world/world-specs.md'; PD,PS='proof/proof-design.md','proof/proof-specs.md'

# ---------- engine
s=theirs(ED,'## 23. Rules Version 19')
s=reb(s,
 ('The chain, the partitions, the masks and the scratch bytes are those of version 9, and nothing is asked of the engine. A manifest that names a version from 10 to 18 is refused.','The chain, the partitions, the masks and the scratch bytes are those of version 18, and nothing is asked of the engine.'),
 ('on `AUTH_DECIDE`, `op_scratch[1]` is 2 also when the leg comes from the wrong bank','on `AUTH_DECIDE`, `op_scratch[1]` is that of a leg with another issuer also when the leg comes from the wrong bank'),
 ('as at `R = 9` (`NC-GYM-CARD-ENGINE-OPS-394`)','as at `R = 18` (`NC-GYM-CARD-ENGINE-OPS-394`)'),
 ('It writes these bytes beside those of version 9 and no other','It writes these bytes beside those of version 18 and no other'),
 ('Where a refund is credited, its amount is booked to both sides the other way round. No other place writes a position.','Where a refund is credited, its amount is booked to both sides the other way round, and where it is taken back, the same amount as at the charge. No other place writes a position: a credit for a dispute, a payout and a payment that comes back move none.'),
 ('- **Two places book.**','- **Three places book.**'),
 ('so `RecordKind::all(19)` is `RecordKind::all(9)`. A leg with `acquirer` 0 has the bytes of version 9','so `RecordKind::all(19)` is `RecordKind::all(18)`. A leg with `acquirer` 0 has the bytes of version 18'),
 ('The table of version 19 has `I + Q + 1` slots more than that of version 9, so','The table of version 19 has `I + Q + 1` slots more than that of version 18, so'),
 ('The issuer already treats every value but 1 as "no route", so nothing changes there.','The issuer already refuses the value of another issuer as "no route", so nothing changes there.'),
 ('/* World, Auth, Ledger, Statement, Approval, Refund */ Party','/* as before */ Party'),
 )
put(ED,'## 24. Rules Version 20',s)
s=theirs(ES,'## Rules version 19')
s=reb(s,
 ('with the additions of `../rules/refunds-design.md` §4 and `../rules/acquirers-design.md` §4, a `CLEARING`','with the additions that the rules documents of the versions up to 19 make to it, `../rules/acquirers-design.md` §4 the last of them, a `CLEARING`'),
 ('`card.network` shall set `op_scratch[1]` to 1 when the leg comes from the right bank and to 2 when it comes from the wrong one.','`card.network` shall set `op_scratch[1]` as at `R` = 18 when the leg comes from the right bank, and when it comes from the wrong one to the value that it sets at `R` = 18 for the same leg with an issuer that does not hold the account.'),
 ('exactly as `../rules/refunds-design.md` §6 and `../rules/acquirers-design.md` §6.3 prescribe and return','exactly as at `R` = 18, with byte 2 written as `../rules/acquirers-design.md` §6.3 prescribes, and return'),
 ('that they return and write at `R` = 9 for the same slots','that they return and write at `R` = 18 for the same slots'),
 ('**NC-GYM-CARD-ENGINE-OPS-394** — Where `R` is 19 or higher','**NC-GYM-CARD-ENGINE-OPS-394** — Where `R` is 19'),
 ('shall leave the table that the order and the rules of `../rules/refunds-design.md` §7 and `../rules/acquirers-design.md` §7 give.','shall name the banks, and leave in the PARTY slots and in `APPROVAL.acquirer` (`u16` at byte 40), what `../rules/acquirers-design.md` §7 gives, and leave every other byte of the table as at `R` = 18 for the same table without the PARTY slots and with 0 in `APPROVAL.acquirer`, the same TICK and equal other run constants.'),
 ('**NC-GYM-CARD-ENGINE-TICK-251** — Where `R` is 19 or higher','**NC-GYM-CARD-ENGINE-TICK-251** — Where `R` is 19'),
 ('that `NC-GYM-CARD-ENGINE-TICK-092` names for `R` = 9, bytes `40..42`','that `NC-GYM-CARD-ENGINE-TICK-233` names, bytes `40..42`'),
 ('after the refusal of `refunds_per_account` and before that of the size of the table.','after every refusal that it makes at `R` = 18 but that of the size of the table, and before that one.'),
 ('for which `1 + A × (2 + C + N + F) + I + Q + 1` exceeds `2^32 − 1`, then it shall refuse them, also when `1 + A × (2 + C + N + F)` does not exceed it.','whose `slot_count` by `NC-GYM-CARD-RULES-ACQUIRER-007`, computed without overflow, exceeds `2^32 − 1`, then it shall refuse them with an error that names `slot_count`, also when the number of slots at `R` = 18 does not exceed it.'),
 ('for every code what it gives at version 9.','for every code what it gives at version 18.'),
 ('for each slot from `1 + A × (2 + C + N + F)` on the','for each slot from `PARTIES` on the'),
 ('for each slot below them what it gives at version 9, and','for each slot below them what it gives at version 18, and'),
 ('for APPROVAL as at version 9 with the field `acquirer` at offset 40, of width 2, added and the reserved ranges `1..2`, `36..40` and `42..48`, for REFUND as at version 9 with the field `wrong_bank` at offset 2, of width 1, added and the reserved ranges `1..2`, `3..4`, `20..48`, `51..52` and `60..64`, for PARTY','for APPROVAL as at version 18 with the field `acquirer` at offset 40, of width 2, taken out of the reserved ranges there, for REFUND as at version 18 with the field `wrong_bank` at offset 2, of width 1, taken out of them, for PARTY'),
 ('every other kind of slot as at version 9.','every other kind of slot as at version 18.'),
 ('that the builder gives at rules version 9.','that the builder gives at rules version 18.'),
 )
put(ES,'## Rules version 20',s)
line(ES,'TICK-239',('Where `R` is 18 or 19,','Where `R` is 18,'),pre='ENGINE-') if 'Where `R` is 18 or 19, when the runtime' in rd(ES) else None
line(ES,'RUN-462',('the rules version of `ingress.manifest` is 18 and `Options::apply_version`','the rules version of `ingress.manifest` is 18 and `Options::apply_version`'),pre='ENGINE-')
for i,n in (('OPS-421',1),('OPS-422',1),('OPS-423',1),('OPS-425',1),('OPS-427',1),('TICK-271',1),('RUN-493',2)):
    t=rd(ES); m=re.search(r'^- \[ \] \*\*NC-GYM-CARD-ENGINE-%s\*\*.*$'%i,t,re.M)
    if m[0].count('`R` = 18')!=n: miss(i,m[0].count('`R` = 18')); continue
    wr(ES,t[:m.start()]+m[0].replace('`R` = 18','`R` = 19')+t[m.end():])
line(ES,'RUN-491',('what they return for 18.','what they return for 19.'),pre='ENGINE-')
line(ES,'RUN-492',('every other byte at 20 as at 18.','every other byte at 20 as at 19.'),pre='ENGINE-')
t=rd(ED)
ed(ED,('pub const RULES_VERSIONS: [u32; 20] =','pub const RULES_VERSIONS: [u32; 21] =',t.count('pub const RULES_VERSIONS: [u32; 20] =')))
ed(ED,('has the operators of version 18, in the same order','has the operators of version 19, in the same order'),('as at `R = 18` (§22) |','as at `R = 19` (§23) |'),
 ('`RecordKind::all(20)` is `RecordKind::all(18)`','`RecordKind::all(20)` is `RecordKind::all(19)`'),('Those of version 18 and the five of','Those of version 19 and the five of'),within='## 24. Rules Version 20')

# ---------- world
s=theirs(WD,'## 27. Rules Version 19')
K='the kinds 1 to 53, 62, 64 to 94 and 178 to 187'
s=reb(s,
 ('A version 19 world is a version 9 world in','A version 19 world is a version 18 world in'),
 ('Everything above holds for it as it does for version 9, with','Everything above holds for it as it does for version 18, with'),
 ('Version 19 parameters have one setting beside those of version 9, and no other parameters have it','Version 19 parameters have one setting beside those of version 18, those of versions 20 and 21 have it too, and no other parameters have it'),
 ('`set_rules_version(19)` adds the default, and those of §2.4 to §2.7, §15.1 and §17.1 where they are missing','`set_rules_version(19)` adds the default, and those of the versions before where they are missing'),
 ('**The named set `acquirers`** is `refunds` (§17.1) with `rules_version = 19` and `acquirers = 3` (`NC-GYM-CARD-WORLD-1571`). It is a set of its own because `refunds` has pinned bytes.','**The named set `acquirers`** is `refunds` (§17.1) with `rules_version = 19` and `acquirers = 3` (`NC-GYM-CARD-WORLD-1571`). Nothing that versions 10 to 18 add happens in it: 0 for `disputes_per_account`, `payout_cycles`, `offers_per_account`, `late_answer_lost_permille`, `advice_lost_permille` and each share of §18.1 to §26.1; every request reads the chip; the defaults for the rest. It is a set of its own because `refunds` has pinned bytes.'),
 ('So the stream is that of version 9 with','So the stream is that of version 18 with'),
 ('Every record comes from the right bank, and every request has its record. The oracle therefore marks no refund, owes nothing to the unassigned bank and writes no dead letter','Every record comes from the right bank, and every request has its record. The oracle therefore marks no refund, owes nothing to the unassigned bank and refuses no charge for its bank'),
 ('and of the set mutated with every kind once, are pinned','and of the set mutated with '+K+' once each, are pinned'),
 ('the lines of version 9 and one more, directly after `refund_days_max`','the lines of version 18 and one more, directly after `opening_edge_permille`, so that a well-formed one has 195 lines'),
 ('`slot_count` is `1 + A × (2 + C + N + F) + I + Q + 1`','`slot_count` is that of version 18 and `I + Q + 1`'),
 ('`to_bytes` writes it at this version alone','`to_bytes` writes it at versions 19, 20 and 21 alone'),
 ('W1 to W13 and W15 to W27 hold for a version 19 stream as for one of version 9. For W3','The properties hold for a version 19 stream as for one of version 18. For W3'),
 ('One property is added, by which no other stream is judged','One property is added, by which only the streams of versions 20 and 21 are judged too'),
 ('W11, W13 and W20 to W39 pass over records of a kind that version 19 does not know','W39 passes over records of a kind that the version does not know'),
 ('Version 19 has the 79 kinds of version 9 and ten more (`NC-GYM-CARD-WORLD-1596`)','Version 19 has the 177 kinds of version 18 and ten more, 187 in all (`NC-GYM-CARD-WORLD-1596`)'),
 ('The kinds 1 to 94 make the streams that they make at version 9, but for the banks and the CRCs (`NC-GYM-CARD-WORLD-1598`). Three kinds draw slots and codes and depend on the size of the table or the version.','The kinds 1 to 177 make the streams that they make at version 18, but for the banks and the CRCs (`NC-GYM-CARD-WORLD-1598`). Those that draw a slot or a code, or address `slot_count`, depend on the size of the table or the version.'),
 ('No record is new, so §9 and §17.6 hold.','No record is new, so §9 and what the sections of the versions before add to it hold.'),
 ('pub enum Rules { /* V1 to V5, V7, V9, Unknown */ V19(PaymentParams, LateFeeParams, HoldParams, LimitParams, PartParams, RefundParams, AcquirerParams) }','pub enum Rules { /* V1 to V18, Unknown */ V19(/* those of V18, */ AcquirerParams) }'),
 ('/// The number of acquirers, at version 19.','/// The number of acquirers, at versions 19, 20 and 21.'),
 ('pub const MUTATION_KINDS: [&str; 89];\n',''),
 ('`Rules::parts` and `Rules::refunds` give the settings of version 19 as at version 9 (`NC-GYM-CARD-WORLD-1577`).','`Rules::of(19)` has what `Rules::of(18)` has and 3 acquirers (`NC-GYM-CARD-WORLD-1577`).'),
 ('**A new kind for a missing record (88)**','**A new kind for a missing record (186)**'),
 )
a='Their edits are `NC-GYM-CARD-WORLD-1601` to `NC-GYM-CARD-WORLD-1610`'
s=reb(s,(a,'The kinds 95 to 177 find in the set `acquirers` no target or few, since the set has nothing of what they edit. '+a))
put(WD,'## 28. Rules Version 20',s)
s=theirs(WS,'## Rules version 19')
s=reb(s,
 ('shall be the set `refunds` with `rules_version = 19` and `acquirers = 3`.','shall be the set `refunds` with `rules_version = 19`, `acquirers = 3` and for the settings that versions 10 to 18 add the values that `world-design.md` §27.1 gives.'),
 ('for each setting of `world-design.md` §2.4 to §2.7, §15.1 and §17.1 that they lacked the value that `set_rules_version(9)` gives it.','for each setting of `world-design.md` §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §19.1, §20.1, §21.1, §22.1, §23.1, §24.1, §25.1 and §26.1 that they lacked the value that `set_rules_version(18)` gives it.'),
 ('leave what the same call leaves of parameters of rules version 9 with the same other settings.','leave what the same call leaves of parameters of rules version 18 with the same other settings.'),
 ('a `V19` with the settings that its `V9` for 9 has and 3 acquirers, `Rules::parts` and `Rules::refunds` the part and the refund settings of a `V19`, and `Rules::acquirers` the number of acquirers of a `V19` and none for every other version.','a `V19` with the settings that its `V18` for 18 has and 3 acquirers, and `Rules::acquirers` the number of acquirers of a `V19`, a `V20` and a `V21` and none for every other version.'),
 ('that `WorldParams::set_rules_version(9)` makes of them','that `WorldParams::set_rules_version(18)` makes of them'),
 ('and an unassigned bank whose `position` is 0, with no dead letter written by the model.','and an unassigned bank whose `position` is 0, with no `CLEARING` from the wrong bank among the dead letters that the model writes.'),
 ('mutated with every kind of rules version 19 once under mutation seed 1','mutated with each of '+K+' once under mutation seed 1'),
 ('Where the rules version is 19, the card year\'s manifest writer shall write the line `acquirers`, as a decimal integer, directly after the line `refund_days_max`, and `WorldParams::lines` return the lines from `seed` to `acquirers` as this manifest holds them.','Where the rules version is 19 or higher, the card year\'s manifest writer shall write the line `acquirers`, as a decimal integer, directly after the line `opening_edge_permille`, and `WorldParams::lines` return it at this place among the lines of the parameters.'),
 ('`slot_count` shall be `1 + A × (2 + C + N + F) + I + Q + 1`, with `F` its `refunds_per_account`, `I` its `issuers` and `Q` its `acquirers`, any other value','`slot_count` shall be that of `NC-GYM-CARD-RULES-ACQUIRER-007`, with `C` the number of calendar months the date range touches, `I` its `issuers` and `Q` its `acquirers`, any other value'),
 ('when the rules version is 19, and not when it is any other number.','when the rules version is 19, 20 or 21, and not when it is any other number.'),
 ("Where the manifest's rules version is 19, `world::check` shall report property W3 for a data record exactly when it has a status other than `0x01`, a layout other than `0xA0`, a `category_code` that is neither 1 to 6 nor 8 nor 11, a non-zero `secondary_value`, a `part` above 31 or a `more` above 1 in a `CLEARING`, or a non-zero payload byte that `rules-design.md` §3.2, `../rules/approval-parts-design.md` §4, `../rules/refunds-design.md` §4 or `../rules/acquirers-design.md` §4 lists as zero.","Where the manifest's rules version is 19, `world::check` shall report property W3 for a data record exactly when it would at rules version 18 for the same record with 0 in payload bytes 36 and 37 where its `category_code` is 2, 3, 4, 8 or 11."),
 ("Where the manifest's rules version is 19, when the records of a stream are judged for the properties W11, W13 and W20 to W39, `world::check` shall pass over data records whose `category_code` is neither 1 to 6 nor 8 nor 11.","Where the manifest's rules version is 19 or higher, when the records of a stream are judged for property W39, `world::check` shall pass over data records whose `category_code` is none of 2, 3, 4, 8 and 11."),
 ('the kinds that it returns for rules version 9 and after them the kinds 178 to 187','the kinds that it returns for rules version 18 and after them the kinds 178 to 187'),
 ('that names none but the kinds 1 to 94, and none of `unknown_kind`, `wrong_slot_kind`, `slot_out_of_plan`, `reversal_payload_nonzero` and `refund_payload_nonzero`, over a base of rules version 9 and','that names none but the kinds 1 to 177, none of `unknown_kind`, `wrong_slot_kind`, `slot_out_of_plan`, `reversal_payload_nonzero` and `refund_payload_nonzero` and none that puts `slot_count` into a record, over a base of rules version 18 and'),
 ('set its `domain_id` to `1 + A × (2 + C + N + F) + below(I + Q + 1)`.','set its `domain_id` to `PARTIES + below(I + Q + 1)`, with the `PARTIES` of `NC-GYM-CARD-RULES-ACQUIRER-008`.'),
 )
put(WS,'## Rules version 20',s)
for i in ('005','216'): line(WS,i,('§25.1, §28.1 or §29.1','§25.1, §26.1, §27.1, §28.1 or §29.1'),pre='WORLD-')
for i,v in (('1250','PAY'),('1393','OFFER')):
    line(WS,i,('`slot_count` of `NC-GYM-CARD-RULES-%s-008`,'%v,'`slot_count` of `NC-GYM-CARD-RULES-%s-008`, at 19 and higher of `NC-GYM-CARD-RULES-ACQUIRER-007`,'%v),pre='WORLD-')
for i,v in (('1272','PAY'),('1371','OFFER')):
    line(WS,i,('as that of `NC-GYM-CARD-RULES-%s-008`.'%v,'as that of `NC-GYM-CARD-RULES-%s-008`, at rules version 19 and higher as that of `NC-GYM-CARD-RULES-ACQUIRER-007`.'%v),pre='WORLD-')
line(WS,'1220',('Where the rules version is 14 or higher,','Where the rules version is 14,'),pre='WORLD-')
t=rd(WS); i=t.index('**NC-GYM-CARD-WORLD-1671**'); 
line(WS,'1671',('§25.1 and §26.1 there','§25.1, §26.1 and §27.1 there'),pre='WORLD-')
line(WS,'1673',('§25.1 and §26.1 that','§25.1, §26.1 and §27.1 that'),pre='WORLD-')
line(WS,'1676',('that its `V18` for 18 has','that its `V19` for 19 has'),pre='WORLD-')
line(WS,'1683',('set_rules_version(18)','set_rules_version(19)'),pre='WORLD-')
line(WS,'1699',('that it returns for rules version 18','that it returns for rules version 19'),pre='WORLD-')
ed(WD,('A version 20 world is a version 18 world in','A version 20 world is a version 19 world in'),('that this document says of version 18 holds for it','that this document says of version 19 holds for it'),
 ('the lines of version 18, and eleven more, so that a well-formed one has 205 lines','the lines of version 19, and eleven more, so that a well-formed one has 206 lines'),
 ('The properties hold for a version 20 stream as for one of version 18, W37 included','The properties hold for a version 20 stream as for one of version 19, W37 included'),
 ('Version 20 has the kinds of version 18 and six more','Version 20 has the kinds of version 19 and six more'),
 ('that of the version 18 world','that of the version 19 world'),within='## 28. Rules Version 20')
ed(WD,('so that a well-formed one has 207 lines','so that a well-formed one has 208 lines'),('Version 21 has the 183 kinds of version 20 and nine more','Version 21 has the 193 kinds of version 20 and nine more'),within='## 29. Rules Version 21')
ed(WD,('pub const MUTATION_KINDS: [&str; 192];','pub const MUTATION_KINDS: [&str; 202];'),
 ('the first 177 those of 18, the first 183 those of 20.','the first 177 those of 18, the first 187 those of 19, the first 193 those of 20.'),
 (' The numbers 178 to 187 name no kind.',''),
 ('the first 177 for 18, the first 183 for 20, all for 21','the first 177 for 18, the first 187 for 19, the first 193 for 20, all for 21'),
 ('**Twenty rules versions.**','**Twenty-one rules versions.**'),
 ('in which an account can open on any day of the year, version 20','in which an account can open on any day of the year, version 19, in which every record that names a merchant names the merchant\'s bank, version 20'),
 (' No version has the number 19.',''))
# ---------- proof
t=rd(PD); i=t.index('\n## 29. Rules Version 19'); j=t.index('\n## References'); wr(PD,t[:i].rstrip('\n')+'\n'+t[j:])
s=theirs(PD,'## 29. Rules Version 19','## References')
h,mid=s.split('In each image below the values of one row are other ones',1); tab,rest=mid.split('Each clause of VQ1 to VQ8',1)
out=[]
for l in tab.split('\n'):
    c=l.split('|')
    if len(c)>8 and c[1].strip().startswith('RQ'):
        c[3]=re.sub(r'\d+',lambda m:str(int(m[0])+182) if int(m[0])>=25 else m[0],c[3])
        if 'reserved byte 1 ' in c[4]: c[4]=' reserved byte 40 '
        l='|'.join(c)
    out.append(l)
s=h+'In each image below the values of one row are other ones'+'\n'.join(out)+'Each clause of VQ1 to VQ8'+rest
s=reb(s,
 ('What this document says of a version-9 stream or image holds','What this document says of a version-18 stream or image holds'),
 (' Every command refuses the versions 10 to 18 like any other unknown number.',''),
 ('`report` prints what it prints at version 9.','`report` prints what it prints at version 18.'),
 ('with every mutation kind of version 19 (`mutation_kinds(19)`) applied once','with '+K+' applied once each'),
 ('with one of the ten kinds that version 9 does not have','with one of the ten kinds that version 18 does not have'),
 ('What `acquirers` has to hold is required by the world leaf.','The other kinds need something that the set does not have. What `acquirers` has to hold is required by the world leaf.'),
 ('the acquirer cases and the comparison of versions 9 and 19','the acquirer cases and the comparison of versions 18 and 19'),
 ('RQ35 runs at rules version 9, all','RQ35 runs at rules version 18, all'),
 ('**Versions 9 and 19.**','**Versions 18 and 19.**'),
 ("that states the example's `refunds_per_account` and `acquirers`.","that states the run parameters of the example, `acquirers` among them."),
 ('version 9 posts the charge that version 19 refuses','version 18 posts the charge that version 19 refuses'),
 ('Sinks and barriers are compared with the oracle, and slots 29 and 31 with','Sinks and barriers are compared with the oracle, and slots 211 and 213 with'),
 )
put(PD,'## 30. Rules Version 20',s)
s=theirs(PS,'## 24. Acquirers')
s=reb(s,
 ('## 24. Acquirers (rules version 19)','## Rules version 19: acquirers'),
 (' A line of this file about rules version 7 or higher, or 9 or higher, holds for the streams of rules version 19 too.',' A line above that says "7 or higher", or the same of another version, holds for the streams of rules version 19 too.'),
 ('that names every mutation kind the world leaf offers for rules version 19 with the count 1','that names each of '+K+' with the count 1'),
 ('and values that it accepts for `R = 9`, and `1 + A × (2 + C + N + F) + I + Q + 1` is at most `2^32 − 1`, it','and values that it accepts for `R = 18`, and the `slot_count` of `NC-GYM-CARD-RULES-ACQUIRER-007` is at most `2^32 − 1`, it'),
 ('and at rules version 9 with 0 in record bytes','and at rules version 18 with 0 in record bytes'),
 ('it shall require that no byte of the table has changed but the bytes 0, 2 and 4 to 19 of the REFUND slot the record addresses.','it shall require that no byte of the table has changed but byte 2 of the REFUND slot the record addresses and those bytes of it that the operator may change at rules version 18.'),
 ('slot 31 holds `position` 15,000 and slot 29 `position` 1,000','slot 213 holds `position` 15,000 and slot 211 `position` 1,000'),
 ('and slot 31 holds `last_net` 15,000','and slot 213 holds `last_net` 15,000'),
 ('a last table in which slot 31 has','a last table in which slot 213 has'),
 )
put(PS,'## Rules version 20',s)
ed(PD,('holds for one of version 20 as well, with what this section adds','holds for one of version 20 as well, with what this section adds')
 ,('What this document says of a version-18 stream','What this document says of a version-19 stream'),('A statement line is that of version 18.','A statement line is that of version 19.'),
 ('each of the six that version 18 does not have','each of the six that version 19 does not have'),
 ('is a run of version 18, the second','is a run of version 19, the second'),within='## 30. Rules Version 20')
ed(PD,('**Versions 18, 19 and 20.** Two','**Versions 19 and 20.** Two'),('the comparisons of versions 18, 19 and 20 (§30.3)','the comparisons of versions 19 and 20 (§30.3)'),
 ('and all others that of version 18 (`NC-GYM-CARD-PROOF-2427`)','and all others that of version 19 (`NC-GYM-CARD-PROOF-2427`)'))
B='with 3 acquirers and the right bank in each record that names a merchant'
line(PS,'2416',('at rules version 18, and the same records','at rules version 19, '+B+', and the same records'),pre='PROOF-')
line(PS,'2417',('at rules version 18, and the same records','at rules version 19, and the same records'),pre='PROOF-')
line(PS,'2418',('at rules version 18 and at','at rules version 19, '+B+', and at'),pre='PROOF-')
line(PS,'2427',('that it has at rules version 18','that it has at rules version 19'),pre='PROOF-')
ed(WD,('also 5 to 12, 14 to 19 and 20 (','also 5 to 12, 14 to 17 and 20 ('),('`V2` to `V17`, `V20` and `V21` with','`V2` to `V21` with'),('§21.6, §25.1, §28.7 and §29.7)','§21.6, §25.1, §26.6, §27.5, §28.7 and §29.7)'))
ed(ED,(' // 19 names no version',''))
E='rules/entry-limits-design.md'
ed(E,('**When versions 18, 19 and 20 agree.**','**When versions 19 and 20 agree.**'))
ed('rules/stand-in-complete-examples.md',('| `R = 25` | refused |\n| `R = 19` | refused |','| `R = 22` | refused |\n| `R = 25` | refused |'))
ed('rules/entry-limits-examples.md',('| `R = 19` | refused |\n| `R = 25` | refused |','| `R = 22` | refused |\n| `R = 0` | refused |'))
ed('rules/card-numbers-examples.md',('| `R = 19` | refused |','| `R = 0` | refused |'))
ed('rules/account-openings-examples.md',('| 19 | 4 | 7 | refused |','| 22 | 4 | 7 | refused |'),('The number 19 names no rules here.','The number 22 names no rules.'))
G='rules/rules-specs.md'
for i in 'STMT-033','STMT-034': line(G,i,('when the stream consists of, all records accepted, `ACCOUNT_OPEN`','when the stream consists of, all records accepted and, where the run parameter `R` is 19 or higher, every record that names a merchant from the right bank (`acquirers-specs.md`), `ACCOUNT_OPEN`'))
print('docs bad',BAD[0])

import re
exec(open('/tmp/claude-1000/s/932045526554/scratchpad/join/wh10.py').read().split("sub('world/world-specs.md'")[0])
L="NC-GYM-CARD-WORLD-"
def linesub(f,i,a,b):
    s=open(D+f,encoding='utf-8').read().split('\n')
    k=[n for n,l in enumerate(s) if f'**NC-GYM-CARD-{i}**' in l and l.startswith('- [')]
    assert len(k)==1,(i,k); assert s[k[0]].count(a)==1,(i,a); s[k[0]]=s[k[0]].replace(a,b)
    open(D+f,'w',encoding='utf-8').write('\n'.join(s))
linesub('world/world-specs.md','WORLD-884','after the line `advice_delay_max_s`','after the line `refund_days_max`')
s=open(D+'world/world-specs.md',encoding='utf-8').read()
s=re.sub(r"(\*\*NC-GYM-CARD-WORLD-892\*\* — ).*",r"\1Where the manifest's rules version is 10, what the payload bytes `20..32` of a request hold shall not make `world::check` report property W21, W23 or W24 for a leg that names the request.",s)
open(D+'world/world-specs.md','w',encoding='utf-8').write(s)
sub('world/world-design.md',
 ("**Nine rules versions.**","**Ten rules versions.**"),
 ("bears interest, and version 9, in which a merchant can send money back (`rules-design.md` §1)","bears interest, version 9, in which a merchant can send money back, and version 10, in which a request says how the card was presented and can be forged (`rules-design.md` §1)"),
 ("the set `interest` a version 8 world and the set `refunds` a version 9 world.","the set `interest` a version 8 world, the set `refunds` a version 9 world and the set `presented` a version 10 world."),
 ('and "version 3" to "version 8" likewise;','and "version 3" to "version 9" likewise;'),
 ("version 8 stream, version 9 stream |","version 8 stream, version 9 stream, version 10 stream |"),
 ("8, 9 or 10; 9. *Version 1 parameters* to *version 9 parameters*","8, 9 or 10; 9 or 10; 10. *Version 1 parameters* to *version 10 parameters*"),
 ("version 8 four more, after those (§16.5), and version 9 eleven more, after those (§17.5);","version 8 four more, after those (§16.5), version 9 eleven more, after those (§17.5), and version 10 eleven more, after those (§18.6);"),
 ("which every lower version refuses, and version 9 also those of §17.1, which every other version refuses.","which every lower version refuses, version 9 also those of §17.1, which every lower version refuses, and version 10 also those of §18.1, which every other version refuses."),
 ("in §16.2, and 21, of version 9 worlds only, in §17.2; their tables","in §16.2, 21, of version 9 worlds only, in §17.2, and 22 to 24, of version 10 worlds only, in §18.3; their tables"),
 ("a version 8 manifest three more (§16.3), and a version 9 manifest eleven more (§17.3).","a version 8 manifest three more (§16.3), a version 9 manifest eleven more (§17.3), and a version 10 manifest thirteen more (§18.4)."),
 (" A version 10 manifest has thirteen lines more than one of version 6 (§18.4).",""),
 ("§2.8, §15.1, §16.1 or §17.1 outside its accepted values, or a `slot_count`","§2.8, §15.1, §16.1, §17.1 or §18.1 outside its accepted values, or a `slot_count`"),
 ("- a line of the version 9 additions (§17.3) when `rules_version` is not 9, and the lack of one when it is, and a `refunds_most_per_account` above `refunds_per_account`;","- a line of the version 9 additions (§17.3) when `rules_version` is neither 9 nor 10, and the lack of one when it is one of them, and a `refunds_most_per_account` above `refunds_per_account`;\n- a line of the version 10 additions (§18.4) when `rules_version` is not 10, and the lack of one when it is, and a `requests_forged_claimed` above `requests_forged`;"),
 ("in §16.4, and W26 and W27, of version 9 streams only, in §17.4.","in §16.4, W26 and W27, of streams of version 9 and higher only, in §17.4, and W28, of version 10 streams only, in §18.5."),
 ("with `rules_version` 6 or 10 also 5, 6 and 7, with `rules_version` 7 or 8 also 5 to 8, with `rules_version` 9 also 5 to 8 and 11","with `rules_version` 6 also 5, 6 and 7, with `rules_version` 7 or 8 also 5 to 8, with `rules_version` 9 or 10 also 5 to 8 and 11"),
 ("for version 9 §17.4; for version 5 `","for versions 9 and 10 §17.4 and §18.5; for version 5 `"),
 ("W17 to W28 and W23 to W27 pass over it","W17 to W21 and W23 to W28 pass over it"),
 ("8 at version 6, 9 at versions 7 and 8, 12 at version 9), 65,535 | W3 |","8 at version 6, 9 at versions 7 and 8, 12 at versions 9 and 10), 65,535 | W3 |"),
 ("Version 8 adds the kinds 80 to 83, in §16.5, and version 9 the kinds 84 to 94, in §17.5.","Version 8 adds the kinds 80 to 83, in §16.5, version 9 the kinds 84 to 94, in §17.5, and version 10 the kinds 95 to 105, in §18.6."),
 ("from 6 on those of stand-in and at 10 those of the presentation (§18.7), from 7 on those of parts and reversals (§15.6), from 8 on those of interest (§16.6) and at 9 those of refunds (§17.6), and no other version can.","from 6 on those of stand-in, from 7 on those of parts and reversals (§15.6), from 8 on those of interest (§16.6), from 9 on those of refunds (§17.6) and at 10 those of the presentation (§18.7), and no other version can."),
 ("`V1` for 1, `V2` to `V9` with the default settings for 2 to 9 (for 9 see §17.6), `V10` for 10, `Unknown` for any other number.","`V1` for 1, `V2` to `V10` with the default settings for 2 to 10 (for 9 and 10 see §17.6), `Unknown` for any other number."),
 ("the first 83 those of 8. Those of §15.5, §16.5 and §17.5 follow.","the first 83 those of 8, the first 94 those of 9. Those of §15.5, §16.5, §17.5 and §18.6 are among them."),
 ("pub const MUTATION_KINDS: [&str; 94];","pub const MUTATION_KINDS: [&str; 105];"),
 ("the first 83 for 8, all for 9, none for another value.","the first 83 for 8, the first 94 for 9, all for 10, none for another value."),
 ("one of version 9 without those of §17.1, or one of another version","one of version 9 or 10 without those of §17.1, one of version 10 without those of §18.1, or one of another version"),
 (f"and the version 9 additions exactly when it is 9 (`{L}803`).",f"the version 9 additions exactly when it is 9 or 10 (`{L}803`), and the version 10 additions exactly when it is 10 (`{L}890`)."),
 ("Version 9 parameters have these seven settings beside","Version 9 parameters, those of version 10 among them, have these seven settings beside"),
 ("`set_rules_version` adds the defaults when it makes version 9 of parameters without them","`set_rules_version` adds the defaults when it makes version 9 or 10 of parameters without them"),
 ("The bound of 2,047 approvals holds as at versions 7 and 8.\n\n**Too","The bound of 2,047 approvals holds as at versions 7 and 8.\n\n**Too"),
 ("A version 9 manifest has `rules_version = 9`, the 46 lines","A version 9 manifest has `rules_version` 9 or 10, the 46 lines"),
 (f"their absence at version 9 (`{L}801`)",f"their absence at versions 9 and 10 (`{L}801`)"),
 (f"`to_bytes` writes them at version 9 alone (`{L}803`)",f"`to_bytes` writes them at versions 9 and 10 alone (`{L}803`)"),
 ("so that a well-formed one has 104 lines.","so that a well-formed one of version 9 has 104 lines."),
 ("impl Rules { /// The settings of §17.1, at version 9.","impl Rules { /// The settings of §17.1, at versions 9 and 10."),
 # §18
 ("A version 10 world is a version 6 world in which","A version 10 world is a version 9 world in which"),
 ("Everything above that this document says of version 6 holds for it, with","Everything above that this document says of version 9 holds for it, silences, parts, reversals, interest and refunds included, with"),
 ("beside those of §2.4 to §2.8, and no other parameters have one (`"+L+"854`)","beside those of §2.4 to §2.8, §15.1, §16.1 and §17.1, and no other parameters have one (`"+L+"854`)"),
 ("It is `standin` (§2.8) with `rules_version = 10` and these settings (`"+L+"859`): `online_permille","It is `standin` (§2.8) with `rules_version = 10`, the settings of §15.1, §16.1 and §17.1 at their defaults but for `split_permille = 0`, `reversal_permille = 0`, `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0` and `refund_permille = 0`, and these settings (`"+L+"859`): `online_permille"),
 ("The set is there so that each way to forge meets each situation of stand-in, limits and late fees.","The set is there so that each way to forge meets each situation of stand-in, limits and late fees.\n\n**What the set does not have.** No purchase in it is cleared in parts, taken back or refunded, and no account pays interest. So no stream that the generator makes for a named set has a presentation beside a part, a reversal, interest or a refund.\n\n"),
 ("With `forged_permille` and `authentication_failed_permille` at 0 the ingress is that of the version 6 world but for","With `forged_permille` and `authentication_failed_permille` at 0 the ingress is that of the version 9 world but for"),
 ("**A clearing or an advice** has the request's first 16 payload bytes and zeros from there on (`"+L+"869`).","**A clearing, a reversal, an advice or a refund** says nothing of the presentation: its payload is that of version 9 (`"+L+"869`)."),
 ("A version 10 manifest has `rules_version = 10`, the lines of versions 2 to 6, and thirteen more. The ten settings stand directly after `advice_delay_max_s`,","A version 10 manifest has `rules_version = 10`, the 57 lines of versions 2 to 9, and thirteen more, so that a well-formed one has 117 lines. The ten settings stand directly after `refund_days_max`,"),
 ("Three counts stand directly after `advices_beyond_range`","Three counts stand directly after `refunds_beyond_range`"),
 ("W1 to W21 hold for a version 10 stream with two readings. The payload bytes that W3 wants to be zero on an authorization leg are 22, 23 and 32 to 63 (`"+L+"891`). W14 compares a clearing with payload bytes 0 to 15 of its request and not with the presentation (`"+L+"892`).","The properties of a version 9 stream hold for one of version 10 with two readings. The payload bytes that W3 wants to be zero on an authorization leg are 22, 23 and 32 to 63 (`"+L+"891`). W21, W23 and W24 compare a leg with its request and not with the presentation there (`"+L+"892`)."),
 ("No clearing and no advice stands after such a leg with its `approval_slot`","No clearing, no reversal and no advice stands after such a leg with its `approval_slot`"),
 ("W28 is the one property for which `check` needs the key.","A refund that names a refused request breaks W27, since no clearing of the request stands before it.\n\nW28 is the one property for which `check` needs the key."),
 ("Version 10 has the 64 kinds of version 6 and eleven more (`"+L+"896`), which","Version 10 has the 94 kinds of version 9 and eleven more, 105 in all (`"+L+"896`), which"),
 ("The amount rises by one cent | none | W14 where it is cleared, W21 where it is advised, W28 |","The amount rises by one cent | none | W21 where it is advised, W28 |"),
 ("| none | W13 where that merchant has another category, W14 where it is cleared, W28 |","| none | W13 where that merchant has another category, W23 where it is cleared, W24 where a reversal names it, W27 where a refund names it, W28 |"),
 ("| none | W13 where another leg names the merchant, W14 where it is cleared |","| none | W13 where another leg names the merchant, W23 where it is cleared, W24 where a reversal names it, W27 where a refund names it |"),
 ("and `orphan_clearing` gives its clearing the first 16 payload bytes of the request (`"+L+"869`).","and `orphan_clearing` gives its clearing the first 16 payload bytes of the request, as at the versions from 6 on (`"+L+"538`).\n\nThe set `presented` has no purchase cleared in parts, no reversal, no refund and no rate other than 0. So `parts_exchanged` (69) and the kinds 72 to 79 and 83 to 94 have no target in it, and a request for one is refused (§8.1); the other 84 have one. The digest of §18.3 is taken over the kinds 1 to 64 and 95 to 105."),
 ("The digests of `presented`, and of `presented` mutated with every kind once, are pinned","The digests of `presented`, and of `presented` mutated with each of the kinds 1 to 64 and 95 to 105 once, are pinned"),
 ("`Rules::of(10)` has the default settings of every section from §2.4 to §2.8 and of §18.1","`Rules::of(10)` has the settings of `Rules::of(9)` (§17.6) and the default settings of §18.1"),
 ("`WorldParams::lines` has the ten settings after those of version 6","`WorldParams::lines` has the ten settings after those of version 9"),
 ("pub enum Rules { /* V1 to V6, Unknown */ V10(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams) }","pub enum Rules { /* V1 to V9, Unknown */ V10(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartsParams, InterestParams, RefundParams, FrontParams) }"),
 ("// the counts of a manifest, beside `advices_beyond_range`","// the counts of a manifest, beside `refunds_beyond_range`"),
)
print('bad',bad)

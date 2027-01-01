import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs,re
W='world/world-design.md'; X='world/world-specs.md'
sub(W,
('from 10 on those of the presentation (§18.7), from 12 on those of the credentials (§20.7) and at 21 the one of §29.7, from 17 on those of the days of stand-in (§25.6) and from 20 on those of the entry limits (§28.7), and no other','from 10 on those of the presentation (§18.7), from 12 on those of the credentials (§20.7), from 17 on those of the days of stand-in (§25.6), from 20 on those of the entry limits (§28.7) and at 21 the one of §29.7, and no other'),
('`V12`, `V17` and `V20` with the default settings for 2 to 10, 12, 17, 20 and 21 (for 9, 10, 12, 17, 20 and 21 see §17.6, §18.7, §20.7, §25.1 and §28.7), `V21` for 21,','`V12`, `V17`, `V20` and `V21` with the default settings for 2 to 10, 12, 17, 20 and 21 (for 9, 10, 12, 17, 20 and 21 see §17.6, §18.7, §20.7, §25.1, §28.7 and §29.7),'),
('§20.1, §25.1 or §28.1 that the rules version does not have','§20.1, §25.1, §28.1 or §29.1 that the rules version does not have'),
('the first 124 those of 17. Those of §15.5, §16.5, §17.5, §18.6, §20.6, §25.6 and §28.6 are among them.','the first 124 those of 17, the first 130 those of 20. Those of §15.5, §16.5, §17.5, §18.6, §20.6, §25.6, §28.6 and §29.6 are among them.'),
('and version 20 the kinds 188 to 193, which are in §28.6.','version 20 the kinds 188 to 193, which are in §28.6, and version 21 the kinds 194 to 202, which are in §29.6.'),
('and only version 20 parameters have them too (`NC-GYM-CARD-WORLD-1425`)','and only version 20 and version 21 parameters have them too (`NC-GYM-CARD-WORLD-1425`)'),
('A version 20 manifest has its five run parameters between','A manifest of version 20 or 21 has the five run parameters of version 20 between'),
('38, of version 17 and version 20 worlds only, in §25.2','38, of version 17 worlds and higher, in §25.2'),
('Version 20 parameters have five run parameters more, and five settings, the *theft settings*. No other parameters have one of the ten','Version 20 parameters have five run parameters more, and five settings, the *theft settings*. Version 21 parameters have them too, and no others have one of the ten'),
('removes the ten when it makes a lower version (`NC-GYM-CARD-WORLD-1673`)','removes the ten when it makes a lower version (`NC-GYM-CARD-WORLD-1673`)'),
('They are drawn from in version 20 worlds only, and all draws','They are drawn from in version 20 and version 21 worlds only, and all draws'),
('The five run parameters stand directly after `standin_day_count`, before the six lines that version 17 puts there, the five settings directly after `number_misuse_permille`, both in the order of §28.1 (`NC-GYM-CARD-WORLD-1686`). `requests_stolen`, the number of requests by thieves, stands directly after `requests_numbered` (`NC-GYM-CARD-WORLD-1687`). The reader refuses the eleven at another version, their absence at version 20, and values outside §28.1 (`NC-GYM-CARD-WORLD-1696`), and `to_bytes` writes them at version 20 alone',
 'The five run parameters stand directly after `standin_day_count`, before the six lines that version 17 puts there, the five settings directly after `number_misuse_permille`, both in the order of §28.1 (`NC-GYM-CARD-WORLD-1686`). `requests_stolen`, the number of requests by thieves, stands directly after `requests_numbered` (`NC-GYM-CARD-WORLD-1687`). A version 21 manifest has one line of its own at each of the last two places before these (§29.4). The reader refuses the eleven below version 20, their absence from there on, and values outside §28.1 (`NC-GYM-CARD-WORLD-1696`), and `to_bytes` writes them at the versions 20 and 21 alone'),
('impl Rules { /// The settings of §28.1, at version 20.','impl Rules { /// The settings of §28.1, at versions 20 and 21.'),
# section 29
('A version 21 world is a version 12 world in which every number','A version 21 world is a version 20 world in which every number'),
('Everything above that this document says of version 12 holds for it, with what','Everything above that this document says of version 20 holds for it, with what'),
('Version 21 parameters have one setting beside those of §20.1, and no other','Version 21 parameters have one setting beside those of §28.1, and no other'),
('`set_rules_version` adds the default when it makes version 21','`set_rules_version` adds the default, and those of the older sections where they lack, when it makes version 21'),
('The draws of version 12 make them: `number_misuse_permille`','The draws of §20.3 make them: `number_misuse_permille`'),
('It is `credentialed` (§20.2) with `rules_version = 21` and `early_number_permille = 300` (`NC-GYM-CARD-WORLD-1778`). It has 3,922',
 'It is `credentialed` (§20.2) with `rules_version = 21`, `early_number_permille = 300`, `stolen_permille = 0` and the five run parameters of §28.1 at 0 (`NC-GYM-CARD-WORLD-1778`). So it has no thieves and no limits by entry method, and what stands out in it is the list. The settings of §15.1, §16.1 and §17.1 are those of `credentialed`, those of §25.1 have their defaults, so it has late answers and reports of refusals. Counted without them, with the stand-in limits of version 12, it has 3,922'),
('the evidence value is made for the leg' if 0 else 'The evidence value is made for the leg as it is behind the resolver, by the rules of §18.3 and §20.3.','The evidence value is made for the leg as it is behind the resolver, by the rules of §18.3 and §20.3. A clearing, an advice or a late answer names the account and the approval that the request got there, in the slot fields and in the payload that it repeats.'),
('Nobody answers, so no advice and no clearing follows, and the purchase','Nobody answers, so no advice, no late answer and no clearing follows, and the purchase'),
('at 0 the stream has the records of the version 12 world with the same settings','at 0 the stream has the records of the version 20 world with the same settings'),
('A version 21 manifest has `rules_version = 21`, the lines of version 12, and two more (`NC-GYM-CARD-WORLD-1791`): `early_number_permille` directly after `number_misuse_permille`, and `requests_unresolved`, the requests that find no account, directly after `requests_numbered`.',
 'A version 21 manifest has `rules_version = 21`, the lines of version 20, and two more, so that a well-formed one has 154 lines (`NC-GYM-CARD-WORLD-1791`): `early_number_permille` directly after `number_misuse_permille`, before the five lines that version 20 puts there, and `requests_unresolved`, the requests that find no account, directly after `requests_numbered`, before `requests_stolen`.'),
('Four counts of the versions before have to say','Five counts of the versions before have to say'),
('Nobody can judge the value of another |','Nobody can judge the value of another |\n| `requests_stolen` | every request by a thief, whether or not its number is bound |'),
('W1 to W31 hold for a version 21 stream, with these readings','The properties of a version 20 stream hold for one of version 21, with these readings'),
('and allows none on the other kinds that carry none at version 12.','and allows none on the other kinds that carry none at version 20.'),
('- W11, W14, W15, W19, W21 and W28 read a leg behind the resolver, and pass over a request that finds no account. Clearings and advices name their account as before.','- W11, W14, W15, W19, W21, W23, W24, W27, W28 and W37 read a leg behind the resolver, and pass over a request that finds no account. Clearings, reversals, refunds, advices and late answers name their account and their approval as before.'),
('**What `check` does not see.** That a request carries a number which nobody has is part of a year. The manifest says how many there are, and not which.',
 '''**What `check` does not see.** That a request carries a number which nobody has is part of a year. The manifest says how many there are, and not which.

**A request out of reach.** At version 20 no request of a well-formed stream is out of reach (§28.5). Here one can be: sixteen or more requests of an account in a row that find no account, or are refused for their value, raise the numbers and not the account's count, and a claimed one behind them is dropped (`../rules/card-numbers-design.md` §5.3). The generator does not avoid it. It asks the oracle as for every request, and a request that is dropped is one that is not approved. In `resolved` no request is more than 10 numbers above the highest that the network has seen.'''),
('Version 21 has the 84 kinds of version 12 and nine more','Version 21 has the 130 kinds of version 20 and nine more'),
('Every one of the 75 kinds can be applied, and most hold as they are written:','Every one of the 75 kinds 1 to 64 and 95 to 105 can be applied, and most hold as they are written:'),
('**The kinds 1 to 105 at this version** (`NC-GYM-CARD-WORLD-1802`).','**The kinds 1 to 64 and 95 to 105 at this version** (`NC-GYM-CARD-WORLD-1802`).'),
('| 5, 14 to 20, 31, 53, 61, 65 to 75 |','| 5, 14 to 20, 31, 53, 61, 95 to 105 |'),
('| 65 to 75 | those of §18.6','| 95 to 105 | those of §18.6'),
('At version 12 this request named a foreign approval','Up to version 20 this request names a foreign approval'.replace('names','named')),
('whatever requests without an account stand nearby.','whatever requests without an account stand nearby. A claimed request is out of reach then and is dropped, as at version 20 (§28.6), so W10 breaks as before and the counts of the approvals and refusals change.'),
('`hostile-resolved` asks for each of the 93 kinds once, and finds a target for each (`NC-GYM-CARD-WORLD-1803`).',
 '''`hostile-resolved` asks for each of the kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 190 to 202 once, 107 in all, and finds a target for each (`NC-GYM-CARD-WORLD-1803`). The kinds 188 and 189 have none in a set without ceilings.

**The kinds 65 to 94, 164 to 173 and 188 to 193 at this version** (`NC-GYM-CARD-WORLD-1805`). A request among their targets is one that finds its account. An edit of a leg is made on the resolved leg, where "without a number" says "with the account's number of class 0" and a `secondary_value` of 0 becomes that number; then the fields that name the account become 0 and the request number again. A clearing, a reversal, a refund, an advice or a late answer names the account and the approval that the request gets behind the resolver. "Breaks" is as in §15.5, §16.5, §17.5, §25.6 and §28.6, with these additions:

| No. | What is added |
|---|---|
| 82 | W40, since the copy of the opening creates its number again |
| 190 | The copies carry the number of class 0, so all sixteen find the account |
| 193 | Where the account's number of class 3 is not bound, the record leg finds no account and is a dead letter with reason 11 |'''),
('| 76, 78 | It finds no account | W40 |','| 116, 118 | It finds no account | W40 |'),
('| 77 | It is by the card itself','| 117 | It is by the card itself'),('| 79 | Where the account does not hold','| 119 | Where the account does not hold'),
('| 80 | The record leg finds no account','| 120 | The record leg finds no account'),('| 81, 84 | Every later one','| 121, 124 | Every later one'),
('| 82 | As in §20.6 |','| 122 | As in §20.6 |'),('| 83 | The end settles the place','| 123 | The end settles the place'),
('pub enum Rules { /* V1 to V6, V10, V12, Unknown */ V21(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, FrontParams, CredentialParams, ResolvedParams) }',
 'pub enum Rules { /* V1 to V10, V12, V17, V20, Unknown */\n    V21(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams, DayParams, EntryParams, ResolvedParams) }'),
('and `WorldParams::lines` has the new one after those of version 12. The count is 0 below version 21.','and `WorldParams::lines` has the new one at its place among them. The count is 0 below version 21.'),
('| **Requests before their number** | One more setting | The draws of version 12 alone |','| **Requests before their number** | One more setting | The draws of §20.3 alone |'),
)
t=open(subs.D+W).read()
t=t.replace("**Version 20 additions.** Eleven lines more, in §28.4.","**Version 20 additions.** Eleven lines more, in §28.4.\n\n**Version 21 additions.** Two lines more, in §29.4.",1); open(subs.D+W,'w').write(t)
P='WORLD-'
line(X,P+'304','`V4` with','`V4` with')
line(X,P+'1674','another rules version than 20, an','another rules version than 20 and 21, an')
line(X,P+'1675','of rules version 20 have','of rules version 20 or 21 have'); line(X,P+'1682','of rules version 20 differ','of rules version 20, or two of rules version 21, differ')
line(X,P+'1684','of a rules version 20 base','of a rules version 20 or 21 base')
line(X,P+'1686','rules version is 20,','rules version is 20 or 21,'); line(X,P+'1687','rules version is 20,','rules version is 20 or 21,')
line(X,P+'1686','directly after the line `number_misuse_permille`,','directly after the line `number_misuse_permille`, at 21 behind the line of `NC-GYM-CARD-WORLD-1791` there,')
line(X,P+'1687','directly after the line `requests_numbered`,','directly after the line `requests_numbered`, at 21 behind the line of `NC-GYM-CARD-WORLD-1791` there,')
line(X,P+'1696','is not 20 has','is neither 20 nor 21 has'); line(X,P+'1696','is 20 lacks','is 20 or 21 lacks'); line(X,P+'1696','rules version 20 has','rules version 20 or 21 has')
line(X,P+'1697','when the rules version is 20,','when the rules version is 20 or 21,')
sub(X,('A line above that speaks of rules version 12, of a manifest, a base or a stream, holds for 21 as well. These lines are the exceptions:','A line above that says "where the rules version is 20 or higher", or the same of another version from 2 on, holds for 21 as well, and so does one that lists 21. One that speaks of version 12, 17 or 20 alone, or whose list ends at one of them, holds for 21 where it speaks of the generator, a manifest, a base or a stream and no line below says otherwise. "The twin" is that of `../rules/card-numbers-design.md` §7.1. These lines are the exceptions:'),
('| `NC-GYM-CARD-WORLD-1011` | `NC-GYM-CARD-WORLD-1796` |','| `NC-GYM-CARD-WORLD-1011`, `NC-GYM-CARD-WORLD-1467`, `NC-GYM-CARD-WORLD-1699` | `NC-GYM-CARD-WORLD-1796` |\n| `NC-GYM-CARD-WORLD-1683` | `NC-GYM-CARD-WORLD-1787` |\n| the lines of the mutation kinds 65 to 94, 164 to 173 and 188 to 193, for the targets, the edit and the properties | `NC-GYM-CARD-WORLD-1805` |'))
line(X,P+'1771','the default settings of §2.4 to §2.8, §18.1 and §20.1 there where','the default settings of §2.4 to §2.8, §15.1, §16.1, §17.1, §18.1, §20.1, §25.1 and §28.1 there, `refunds_per_account` by the formula of §17.1, where')
line(X,P+'1773','with 1, 2, 3, 4, 5, 6, 10 or 12 on','with 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17 or 20 on')
line(X,P+'1777','that its `V12` for 12 has','that its `V20` for 20 has')
line(X,P+'1777','the lines from `seed` to `early_number_permille`, as','the lines from `seed` to `reusable_limit_factor`, as')
line(X,P+'1778','except for rules version 21 and `early_number_permille = 300`','except for rules version 21, the default day settings of `world-design.md` §25.1, `entry_max_swiped`, `entry_max_keyed`, `entry_max_on_file`, `entry_max_online`, `entry_points` and `stolen_permille` 0, the other theft settings at their defaults, and `early_number_permille = 300`')
line(X,P+'1784','that of the class it has at rules version 12','that of the class it has at rules version 20')
line(X,P+'1786','write no clearing and no advice for it','write no clearing, no advice and no late answer for it')
line(X,P+'1787','`WorldParams::set_rules_version(12)`','`WorldParams::set_rules_version(20)`')
line(X,P+'1790','mutated with every kind of rules version 21 once','mutated with each kind of `NC-GYM-CARD-WORLD-1803` once')
line(X,P+'1791','directly after the line `number_misuse_permille` and','directly after the line `number_misuse_permille`, before those of `NC-GYM-CARD-WORLD-1686`, and')
line(X,P+'1791','directly after the line `requests_numbered`,','directly after the line `requests_numbered`, before that of `NC-GYM-CARD-WORLD-1687`,')
line(X,P+'1794','judge the properties W1 to W31 as at rules version 12','judge the properties as at rules version 20')
line(X,P+'1796','the kinds 1 to 124 that it returns for rules version 12','the kinds that it returns for rules version 20')
line(X,P+'1802','one of the mutation kinds 1 to 105,','one of the mutation kinds 1 to 64 and 95 to 105,')
line(X,P+'1803','and every mutation kind of rules version 21 with the count 1 under mutation seed 1, it shall find a target for each of the 93 kinds.','and each of the mutation kinds 1 to 64, 95 to 105, 116 to 124, 164 to 173 and 190 to 202 with the count 1 under mutation seed 1, it shall find a target for each of the 107 kinds.')
s=open(subs.D+X).read(); k=s.index('- [ ] **NC-GYM-CARD-WORLD-1803**')
s=s[:k]+'- [ ] **NC-GYM-CARD-WORLD-1805** — Where the base stream has rules version 21, when applying one of the mutation kinds 65 to 94, 164 to 173 and 188 to 193, `world::mutate` shall draw its target and make the edit as the lines for the kind state, with the readings that `world-design.md` §29.6 gives for these kinds, and write, where it applies one of them alone, a stream for which `world::check` reports every property that the section of the kind names, and W40 for kind 82.\n'+s[k:]
open(subs.D+X,'w').write(s)
print('bad',subs.bad)

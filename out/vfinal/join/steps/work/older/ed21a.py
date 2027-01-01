import sys; sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
import subs
R='rules/card-numbers-design.md'; T='rules/card-numbers-specs.md'
sub('rules/rules-design.md',('| 21 | version 12 and `card-numbers-design.md`','| 21 | version 20 and `card-numbers-design.md`'))
sub(R,
('Stands on: `tokens-design.md` (rules version 12) and the versions under it','Stands on: `entry-limits-design.md` (rules version 20) and the versions under it, most of all `tokens-design.md` (12)'),
('Version 21 contains the versions before it that stand in this tree.','Version 21 contains the versions before it.'),
('In version 12 there was one number to a place, and the question did not arise.','Up to version 20 there is one number to a place, and the question does not arise.'),
('All else is as at version 12. The request number is still said','All else is as at version 20. The request number is still said'),
('| is decided as at version 12 |','| is decided as at version 20, and dropped where it is out of reach (`entry-limits-design.md` §2.4) |'),
('It spends no request number either: the number `n` is still free. A request','It spends no request number either: the number `n` is still free, and `network_next` stays where it is. A request'),
('**A token that was never issued** was answered with 9 at version 12, and counted. At version 21 it is one of the numbers that nobody has. 9 now means: ended, or in the wrong place.',
 '''**A token that was never issued** is answered with 9 at the versions 12 to 20, and counted. At version 21 it is one of the numbers that nobody has. 9 now means: ended, or in the wrong place. So a sender without the key learns more by claiming than before: for a device wallet token that was issued he gets 9, and for one that nobody has he gets silence. He sees that the token exists. He still cannot use it.

**Sixteen in a row.** A request that finds no account, and one that is refused for its presentation, take a number of the stream and never reach `network_next`. When sixteen or more of them stand between two requests that the network sees, a later request without a proof is out of reach and is dropped, until one with a proof comes (`entry-limits-design.md` §2.4). It is the price that sixteen lost requests have there, and here they need not be lost on the way: sixteen tries with a number that is not issued yet do the same. The dead letters of the resolver and of `card.edge` count for nothing in it.'''),
('Every resolved record of version 21 has a *twin* in version 12: the','Every resolved record of version 21 has a *twin* in version 20: the'),
('It carries the number that version 12 computes for the account','It carries the number that version 20 computes for the account'),
('is what version 12 does with its twin','is what version 20 does with its twin'),
('Limits, stand-in, presentation, tokens, holds, cycles, interest and late fees read a record behind the resolver','Limits, stand-in over days, presentation, limits by entry method, tokens, holds, cycles, interest and late fees read a record behind the resolver'),
('Where version 12 says "carries no number"','Where the versions 12 to 20 say "carries no number"'),
('T35, where the two legs carry different numbers, has another end: at version 12 both named','T35, where the two legs carry different numbers, has another end: at the versions 12 to 20 both named'),
('V13, VT1 to VT7 and the rest hold unchanged.','V13, VT1 to VT7, VE1 to VE9 and the rest hold unchanged.'),
('Beside those of version 12. "The file"','Beside those of version 20. "The file"'),
('- **What still names the account.** Clearings, advices, payments, openings, issues and limits name it by slot.','- **What still names the account.** Clearings, reversals, refunds, advices, late answers, payments, openings, issues and limits name it by slot.'),
('Beside what version 12 asks:','Beside what version 20 asks:'),
('No line, example or invariant depends on any of this.','A stream may hold sixteen or more requests in a row that never reach `network_next` (§5.3), and the next one without a proof is then out of reach. That is no fault of the stream.\n\nNo line, example or invariant depends on any of this.'),
('A run with `R = 21` takes the parameters of version 12. The versions 7 to 9, 11 and 13 to 20 do not stand in this tree and are refused, as is 22.','A run with `R = 21` takes the parameters of version 20. No version has the number 11, 13 to 16, 18 or 19, and a manifest that names one is refused, as is one that names 22.'),
('is given the number that version 12 would compute','is given the number that version 20 would compute'),
('The runs to compare are the same year at version 12 and its twin at 21','The runs to compare are the same year at version 20 and its twin at 21'),
('| Limits by the way a card was presented | Its counters stand on the account\'s slot, and it reads resolved records |','| Limits by the way a card was presented | They are those of version 20 (`entry-limits-design.md`). Their counters stand on the account\'s slot, and they read resolved records |'),
('| Kinds of authorization, reversals | They still name the approval.','| Kinds of authorization | Clearings, reversals and late answers name the approval.'),
('*Rests on:* version 12, where the second issue changes nothing','*Rests on:* `tokens-design.md`, where the second issue changes nothing'),
('At version 12 a try with a token that was never issued counted against','At the versions 12 to 20 a try with a token that was never issued counts against'),
)
L='RULES-NUMBER-'
line(T,L+'001','accepts with `R = 12`','accepts with `R = 20`')
line(T,L+'002','refuses the other run parameters with `R = 12`','refuses the other run parameters with `R = 20`')
line(T,L+'003','at `R = 12`','at `R = 20`'); line(T,L+'004','is run with `R = 12`','is run with `R = 20`')
line(T,L+'028','as at `R = 12`','as at `R = 20`'); line(T,L+'048','dead-letters at `R = 12`','dead-letters at `R = 20`')
line(T,L+'044','`TOKEN-077`','`ENTRY-054`')
sub(T,('and `WIRE-…`, `AUTH-…`, `INV-…`, `FRONT-…`, `TOKEN-…` and `NUMBER-…` abbreviate','and `WIRE-…`, `AUTH-…`, `INV-…`, `FRONT-…`, `TOKEN-…`, `ENTRY-…` and `NUMBER-…` abbreviate'),
('in a line of `TOKEN`: of a leg','in a line of `TOKEN`, `STANDIN` or `ENTRY`: of a leg'),
('Every other line that holds at version 12 holds at version 21','Every other line that holds at version 20 holds at version 21'),
('| `NC-GYM-CARD-ENGINE-OPS-214`, `-218`, `-222` | `NC-GYM-CARD-ENGINE-OPS-451` to `-453` |','| `NC-GYM-CARD-ENGINE-OPS-222`, `-352` | `NC-GYM-CARD-ENGINE-OPS-453`, `-451` |'))
sub('rules/tokens-design.md',('About a device wallet token he learns nothing in any other way either, since every use of it that only claims gets 9.','About a device wallet token he learns nothing in any other way either up to version 20, since every use of it that only claims gets 9. From version 21 on a claim with one that nobody has gets no answer, so the 9 tells him that the token was issued (`card-numbers-design.md` §5.3).'))
E='rules/entry-limits-design.md'
sub(E,('with no chip, phone or confirmed purchase among those that arrive after them (E39).','with no chip, phone or confirmed purchase among those that arrive after them (E39). From version 21 on a request that finds no account, or is refused for its presentation, counts among the sixteen, though it was not lost (`card-numbers-design.md` §5.3).'),
('So does a request out of reach. No well-formed stream has one.','So does a request out of reach. No well-formed stream of version 20 has one.'),
('No request is out of reach, since the numbers of an account follow each other.','No request is out of reach, since the numbers of an account follow each other; at version 21 one can be (`card-numbers-design.md` §10).'),
('| 17, stand-in over days |','| 17, stand-in over days |'))
# engine
G='engine/engine-specs.md'; 
line(G,'ENGINE-OPS-352','Where `R` is 17 or higher,','Where `R` is 17 to 20,')
line(G,'ENGINE-OPS-451','exactly when it returns `REJECT` at `R` = 12','exactly when it returns `REJECT` at `R` = 20'); line(G,'ENGINE-OPS-451','exactly when it does at `R` = 12','exactly when it does at `R` = 20')
line(G,'ENGINE-OPS-452','it shall write the slot bytes and the scratch byte that it writes at `R` = 12 for the twin of the record.','it shall write the slot bytes and the scratch byte, and return the verdict, that it does at `R` = 20 for the twin of the record.')
line(G,'ENGINE-OPS-453','at `R` = 12','at `R` = 20')
line(G,'ENGINE-RUN-511','with `R` = 12','with `R` = 20'); line(G,'ENGINE-RUN-512','give at 12','give at 20')
sub(G,('| `NC-GYM-CARD-ENGINE-OPS-214` | `NC-GYM-CARD-ENGINE-OPS-451` |\n| `NC-GYM-CARD-ENGINE-OPS-218` | `NC-GYM-CARD-ENGINE-OPS-452` |\n','| `NC-GYM-CARD-ENGINE-OPS-352` | `NC-GYM-CARD-ENGINE-OPS-451` |\n'))
H='engine/engine-design.md'
sub(H,('A run of version 21 has the operators, masks, scratch bytes and settlement of version 12.','A run of version 21 has the operators, masks, scratch bytes and settlement of version 20.'),
('is what they do at version 12 with its twin','is what they do at version 20 with its twin'),
('pub const RULES_VERSIONS: [u32; 9] = [1, 2, 3, 4, 5, 6, 10, 12, 21];','pub const RULES_VERSIONS: [u32; 14] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 17, 20, 21];'),
('/* 13.2, 13.3 */','/* 25.2, 25.3 */'),
('The parameters are those of version 12 (','The parameters are those of version 20 ('))
print('bad',subs.bad)

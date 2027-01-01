import sys
sys.path.insert(0,'/tmp/claude-1000/s/932045526554/scratchpad/join')
from subs import *
W='world/world-design.md'
sub(W,
('means `rules_version` 2 or a higher one that this program knows, and "version 3" to "version 10" likewise;','means `rules_version` 2 or a higher one that this program knows, and "version 3" to "version 12" likewise;'),
('| W31 | In a version 12 stream the numbers are those of §20.5 |','| W31 | In a version 12 stream the numbers are those of §20.5 |\n| W37 | In a version 17 stream the late answers are those of §25.5 |'),
('and W28, of version 10 streams only, in §18.5. W14','W28, of version 10 streams only, in §18.5, W31, of version 12 streams only, in §20.5, and W37, of version 17 streams only, in §25.5. W14'),
('FrontParams, CredentialParams),\n    Unknown','FrontParams, CredentialParams),\n    V17(PaymentParams, LateFeeParams, HoldParams, LimitParams, StandinParams, PartParams, InterestParams, RefundParams, FrontParams, CredentialParams, DayParams),\n    Unknown'),
("A version 17 world is a version 6 world with longer silences, with the issuer's late answers, with reports of refusals, and with a loss of some of both. What this document says of version 6 parameters, streams, manifests and mutations holds for version 17 as well, except as this section says.",
 "A version 17 world is a version 12 world with longer silences, with the issuer's late answers, with reports of refusals, and with a loss of some of both. What this document says of version 12 parameters, streams, manifests and mutations holds for version 17 as well, parts, reversals, interest, refunds, forgeries and numbers included, except as this section says."),
('Version 17 parameters have these eight settings beside those of version 6, and','Version 17 parameters have these eight *day settings* beside those of version 12, and'),
('In the interface the settings are the type `Rules::V17` (`NC-GYM-CARD-WORLD-1427`).','In the interface they are the last part, `DayParams`, of `Rules::V17` (§11, `NC-GYM-CARD-WORLD-1427`).'),
('`late_answer_lost_permille = 100` and `advice_lost_permille = 30`. It has','`late_answer_lost_permille = 100` and `advice_lost_permille = 30`. Nothing that versions 7 to 12 add happens in it: `split_permille = 0`, `reversal_permille = 0`, `rate_bands` (1, 0, 0), `full_lapse_permille = 0`, `full_cent_permille = 0`, `refunds_per_account = 0`, `refund_permille = 0`, `authentication_failed_permille = 0`, `forged_permille = 0`, `wallet_permille = 0`, `second_token_permille = 0`, `virtual_card_permille = 0` and `number_misuse_permille = 0`, and the other settings of §15.1, §17.1, §18.1 and §20.1 have their defaults. It has'),
('- **Reports within half a day.** Most blocks then end with equal figures, and a break stands out.','- **Reports within half a day.** Most blocks then end with equal figures, and a break stands out.\n- **No part, reversal, refund, forgery or number.** So each count below comes from the rules of stand-in alone. How those meet a block is shown by the examples of `../rules/stand-in-complete-examples.md` and `../rules/tokens-examples.md` and by the simulator, not by this set.'),
('when the version changes from 6 to 17 or one of the eight','when the version changes from 12 to 17 or one of the eight'),
('has the ingress bytes of the version 6 world with the same settings','has the ingress bytes of the version 12 world with the same settings'),
('**Silences.** `OUTAGE` is drawn as at version 6.','**Silences.** `OUTAGE` is drawn as at version 12.'),
('at version 6, where no silence is longer than a day, one day before is enough.','at versions 6 to 12, where no silence is longer than a day, one day before is enough.'),
('after everything else of that millisecond (rank 13, by approval slot id, `NC-GYM-CARD-WORLD-1438`).','after everything else of that millisecond (rank 13, by approval slot id, `NC-GYM-CARD-WORLD-1438`), the issue of a number included.'),
("with the request's amount and its payload (`NC-GYM-CARD-WORLD-1439`).","with the request's amount and its payload bytes 0 to 19 (`NC-GYM-CARD-WORLD-1439`). How the card was presented and under which number stands on the request alone."),
('One at or after `end` is not written and counted in `late_answers_beyond_range` (`NC-GYM-CARD-WORLD-1440`).','One at or after `end` is not written and counted in `late_answers_beyond_range` (`NC-GYM-CARD-WORLD-1440`). A late request that `card.edge` refuses as forged, one whose token the network refuses and one with a virtual card have a late answer too: the line asks for the time alone, and the record then answers no approval of the network and changes nothing.'),
('unless the second draw loses it (`NC-GYM-CARD-WORLD-1441`). Its time','unless the second draw loses it (`NC-GYM-CARD-WORLD-1441`). A forged request that `card.edge` refuses has no log entry and no report. Its time'),
('A version 17 manifest has `rules_version = 17`, the thirty-five lines of versions 2 to 6 and thirteen more (`NC-GYM-CARD-WORLD-1452`):','A version 17 manifest has `rules_version = 17`, the lines of version 12 and thirteen more, so that a well-formed one has 141 lines (`NC-GYM-CARD-WORLD-1452`):'),
('Example S121 of `../rules/stand-in-complete-examples.md` has them','The lines that version 7 puts directly after `advice_delay_max_s` and `advices_beyond_range`, and `records_reversal`, which it puts directly after `records_advice`, stand behind these here. Example S121 of `../rules/stand-in-complete-examples.md` has the thirteen'),
('| W3, W15 | The known kinds are 1 to 7 and 17; `LATE_ANSWER` stands after `ADVICE` in the order','| W3, W15 | The known kinds are those of version 12 and 17; `LATE_ANSWER` stands after `CREDENTIAL` in the order'),
('has its amount and its payload, is stamped','has its amount and its payload bytes 0 to 19, is stamped'),
('W21 holds as at version 6. An','W21 holds as at version 12. An'),
('Kinds 164 to 173 come after those of version 6 (','Kinds 164 to 173 come after those of version 12 ('),
("A `LATE_ANSWER` with the request's message number, payload and amount,","A `LATE_ANSWER` with the request's message number, payload bytes 0 to 19 and amount,"),
('71 and 72 are dead letters','170 and 171 give dead letters'),
('`standin-days` and its mutation with every kind of version 17 once are pinned like the sets of §3.4','`standin-days` and its mutation with each of the kinds 1 to 64 and 164 to 173 once are pinned like the sets of §3.4'),
)
p='docs/intent/gym/card-year/'+W; t=open(p).read()
a="### 25.7 Decisions"; assert t.count(a)==1
t=t.replace(a,'''In the interface version 17 adds:

```rust
/// The settings of §25.1, in the order of their lines. `default` gives the defaults.
pub struct DayParams {
    pub standin_day2_sum: u32, pub standin_day3_sum: u32, pub standin_day4_sum: u32,
    pub standin_day2_count: u8, pub standin_day3_count: u8, pub standin_day4_count: u8,
    pub late_answer_lost_permille: u32, pub advice_lost_permille: u32,
}
impl Rules { /// The settings of §25.1, at version 17.
    pub fn days(&self) -> Option<&DayParams>; }
impl WorldParams { pub fn standin_days() -> Self; }
// the counts of a manifest, beside `advices_beyond_range`
//     pub late_answer: u64, pub advices_lost: u64, pub late_answers: u64, pub late_answers_beyond_range: u64, pub late_answers_lost: u64
```

'''+a)
open(p,'w').write(t)

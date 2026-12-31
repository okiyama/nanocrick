PLANTS = [
 # examples: values and records of tables, then sentences
 ('E1 table: settled_s 1,947,600 -> 1,944,000', 'E', '1,947,600', '1,944,000', 'E1'),
 ('W1 table: state of slot 10 6 `SERVED` -> 5 `REVERSED`', 'E', '6 `SERVED`', '5 `REVERSED`', 'W1'),
 ('W5 record: AUTH_RECORD at 12:30 -> 13:30', 'E', '20 Jan 12:30', '20 Jan 13:30', 'W5'),
 ('R5 record: outcome dropped -> approved, emitted', 'E', '12,000 | dropped', '12,000 | approved, emitted', 'R5'),
 ('D2 stated value: recon_breaks 1 -> 0', 'E', '`WORLD.recon_breaks` is 1', '`WORLD.recon_breaks` is 0', 'D2'),
 ('D2 sentence: 306,000 -> 309,600 in the equation', 'E', '46,800 = 306,000', '46,800 = 309,600', 'D2'),
 ('E1 sentence: slot 10 is finished -> slot 9 is finished', 'E', 'slot 10 is finished with 0', 'slot 9 is finished with 0', 'E1'),
 ('W1 sentence: "No flag is set" -> "`OVER_CLEARED` is set"', 'E', 'No flag is set.', '`OVER_CLEARED` is set.', 'W1'),
 ('W1 sentence: until 4 Mar -> until 1 Feb', 'E', 'until 4 Mar', 'until 1 Feb', 'W1'),
 ('D2 sentence: two days later -> three days later', 'E', 'two days later than', 'three days later than', 'D2'),
 ('R5 sentence: only `AFTER_END` -> only `OVER_CLEARED`', 'E', 'only `AFTER_END` would', 'only `OVER_CLEARED` would', 'R5'),
 ('title of W1: under the first number -> under the second number', 'E', 'claimed under the first number', 'claimed under the second number', 'W1'),
 # design
 ('design 7.1: lowest-numbered -> highest-numbered bearer', 'G', 'its lowest-numbered approval that is open', 'its highest-numbered approval that is open'),
 ('design 7.1: at most 99,999,999 -> less than 99,999,999', 'G', 'the two together is at most 99,999,999', 'the two together is less than 99,999,999'),
 ('design 7.5: `ESTIMATE_DAYS × 86,400` -> `HOLD_DAYS × 86,400` for an estimate', 'G', 'now − settled_s >= ESTIMATE_DAYS × 86,400', 'now − settled_s >= HOLD_DAYS × 86,400'),
 ('design 7.6: example R1 -> E16', 'G', 'taken from the raised amount (example R1)', 'taken from the raised amount (example E16)'),
 ('design 7.5: example names a missing one, W31 -> W41', 'G', '(example W31)', '(example W41)'),
 ('design 9: free 38,000 -> 39,000 on P5', 'G', '| `EXPIRED`, `AFTER_END` | `CLEARED`, no flag | 38,000', '| `EXPIRED`, `AFTER_END` | `CLEARED`, no flag | 39,000'),
 ('design 9: In 26 nothing else changes -> In 24', 'G', 'In 26 nothing', 'In 24 nothing'),
 ('design 14: rule 2.8 seven for a final one -> nine', 'G', 'seven for a final one', 'nine for a final one'),
 # specs
 ('LIFE-120: default 90 -> 60', 'S', 'state the value 90 for it', 'state the value 60 for it'),
 ('LIFE-152: at most 99,999,999 -> 9,999,999', 'S', 'add up to at most 99,999,999', 'add up to at most 9,999,999'),
 ('LIFE-154: state 6 -> 5', 'S', 'to 6 (`SERVED`) and its `APPROVAL.settled_s`', 'to 5 (`REVERSED`) and its `APPROVAL.settled_s`'),
 ('LIFE-156: the greater -> the lesser', 'S', 'to the greater of its own', 'to the lesser of its own'),
 ('LIFE-132: CRC 0x26465569 -> 0x26465568', 'S', '0x26465569', '0x26465568'),
 ('LIFE-162: set bit 2 -> set bit 1', 'S', 'the card year shall set bit 2 (`AFTER_END`)', 'the card year shall set bit 1 (`AFTER_END`)'),
 # proof
 ('proof 18.4: a slot of a planted image 9 -> 10', 'PR', '| 9 | ', '| 10 | '),
]

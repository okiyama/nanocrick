# Forks of version 3 (model B)

Written from the text of commit 26409af before anything was compared. "RD" is rules-design.md, "RS" rules-specs.md.
Places where the text decides are not listed. Each entry: what is open, what I took, what another reader could take.

| No | Open | Taken | Other reading, and when it shows |
|---|---|---|---|
| V3-1 | The names of the two manifest lines. RD 2.1 names the parameters and the oracle's fields `late_fee_first`, `late_fee_repeat`; no text read here names the lines | `late_fee_first = N` and `late_fee_repeat = N`, cents, decimal without separators, anywhere in the manifest | Any other name. So that this cannot pass unseen, a manifest with an unknown line whose name contains `fee` is refused |
| V3-2 | Which bytes the run tag covers once there is an `identity` line | All bytes before the first byte of that line, the line feed of the line before it included. Only the last line counts as one | Without that line feed. Every run tag and digest would differ |
| V3-3 | An `identity` line whose value is wrong | The manifest is refused | Ignored, or warned about |
| V3-4 | Fee lines in a version 1 or 2 manifest: left to the world leaf by RD 2.1 | The model takes them and reads neither (RS WIRE-144), whatever the value. The lines are part of the run tag, as every byte is | The reader refuses the manifest |
| V3-5 | A fee amount outside 0 ..= 65,535 at R = 3 | Refused, exit 64 (RS WIRE-141, WIRE-142) | none; listed because the exit code is not in the text for a model |
| V3-6 | One of the two lines alone at R = 3 | The missing one gets its own default (RS WIRE-143) | none |
| V3-7 | Whether the fee is added to `cycle_late_fee` or replaces it. RD 6.6 and SETTLE-069 say "set" | Set. An account has at most one due test in a cycle, so an addition would give the same | none that can show |
| V3-8 | A failed test with an amount of 0: is `cycle_late_fee` written | Written as 0; it was 0 before | none that can show |
| V3-9 | SETTLE-091 says that the cycle is not counted; it does not say by which record | The stored `late_fee` of the statements is the only record read (RD 6.6, "How much") | Counting marks differs in F14 and F20, and the text rejects it |
| V3-10 | `open_to_buy` of an account that had no leg in the step but got a fee | Computed again, since RD 6.1 step 3.3 is for every account and follows the day passes. My shortcut scan adds the account | An incremental engine that visits touched accounts only shows a stale figure until the next leg |
| V3-11 | What the first statement's due test looks back to: v = 1, j = 0 ..= 0 | S0, whose fee is always 0 | none |
| V3-12 | Division in `b / 100 + f`: whether f belongs to the numerator | Outside: `(b / 100) + f`, then the greater with 2,500, then the lesser with b and MAX_AMOUNT (STMT-060) | `(b + f) / 100`; differs from the examples |
| V3-13 | The year-to-date total: no slot, no egress, so nothing a comparison of bytes can see | A function `year_to_date` for the worked cases | none |
| V3-14 | The place of the fee lines in a manifest that I write | Directly after `payment_edge_permille` | Any; a reader with a fixed order of lines would refuse mine. Such a reader does not exist yet |

Nothing else in the parts for version 3 left me a choice.

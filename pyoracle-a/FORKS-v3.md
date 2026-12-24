# Forks of version 3 (model A), written before any comparison

Text: `rules-design.md` and `rules-specs.md` at `26409af`. "Forced" means a sentence decides it and I only record that I
looked; "chosen" means the text leaves it open.

| # | Place | Choice | Kind |
|---|---|---|---|
| G1 | Names of the two fee lines in the manifest. §2.1 says the amounts arrive through the manifest; neither the rules nor the world text at this commit names the lines | `late_fee_first` and `late_fee_repeat`, decimal cents, the names of the `Params` fields | **chosen** |
| G2 | One of the two lines is missing | that amount's default alone, 3,000 or 4,100; the other is read (WIRE-143) | forced |
| G3 | Fee lines in a manifest with `rules_version` 1 or 2 ("the world leaf's to say") | ignored, whatever they hold, even text that is no number; the run tag still covers them, because they are bytes of the manifest | **chosen** |
| G4 | Order of refusals when several parameters are out of range | not visible: exit 64 and no output | chosen |
| G5 | Last manifest line `identity = <hex>` (from the task, not from the text) | taken off when the last line starts with `identity = `; `RUN_TAG` comes from the bytes before it. A value that is not the SHA-256 of those bytes refuses the run (exit 64). An `identity` line that is not the last is an ordinary line | **chosen** |
| G6 | `cycle_late_fee` is "set to" the fee, and the balance "rises by it" | assignment. Two fees in one cycle are impossible, so addition would be the same | forced |
| G7 | Range of the look back when `v < 6` | from statement 0 of the same account, never into the slots of another account | forced (F16) |
| G8 | "Late fee was charged in the six cycles before" with a fee of 0 | decided from `late_fee != 0` on the statements, never from `PAST_DUE` (F14, F20) | forced |
| G9 | Lesser of the amount and `z.minimum_due` | the full minimum, not the unpaid part | forced |
| G10 | `open_to_buy` of an account that no record reached in the window but that was charged | recomputed: §6.1 computes it for every account at the end of the step. My program visits only accounts that changed, so a charge now counts as a change | forced |
| G11 | The fee is charged inside the loop over closed days | after the mark, before that day's closes; on several closed days the due test of a later day sees the closes of the earlier ones (F18) | forced |
| G12 | `b / 100 + f` against 2,500 | the fee is added to the 1% part before the greater is taken; `f` is that statement's own `late_fee` | forced |
| G13 | Several statements cut by one step | each is given `cycle_late_fee` as it stands at its own close, so only the first carries the fee (F17) | forced |
| G14 | `credit_limit − posted_balance` below 0 after a fee | stored as a negative `i64`; nothing is clamped | forced |
| G15 | "Version 3 is every run with `R >= 3`" but `R` above 3 | refused; the parameter table allows 1, 2 and 3 | forced |
| G16 | Year-to-date total of fees | derived by a function, by the calendar year of `closing_day`; `oracle.py` writes it to no output, only the case checks use it | chosen (no output is defined for the oracle) |

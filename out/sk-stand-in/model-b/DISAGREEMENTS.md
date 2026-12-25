# Disagreements: model B against `stand-in-examples.md`

`python3 score.py` (output in `score.log`): 45 examples (S01 to S45), 45 equal, 0 not equal.

No misreading, fork or example error was found. The first run of the scorer reported S43 as not equal:
the scorer had no case for a "dead letter, reason 11" row in a table with a header of its own. The model
had returned reason 11 for both rows, as the example says. The scorer was corrected; the model was not
changed after the examples file was opened.

## Not compared
- S41: the kill and resume are not modelled; the records are applied to one table without a stop.
- S44: the last row hands the values to the constructor, the model's only interface; manifests are not modelled.
- Prose outside the table rows and state rows.

## Observed while scoring (not a disagreement)
- S42 cannot tell whether `STANDIN-021` or `STANDIN-022` is implemented. A `domain_id` that is no APPROVAL
  slot either differs from `approval_slot` (`-024`) or equals it, and then `-023` refuses it. An
  `account_slot` that is no AUTH slot has no APPROVAL slot of its own (`-023`). Both lines are implied by
  their neighbours, so no record can isolate them; the reason code is 11 either way.

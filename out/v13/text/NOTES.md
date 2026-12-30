# Notes, text of rules version 13 (kinds of authorization)

Base `cc/v7-text` 8836746e, branch `cc/v13-text`. Python only.

## The step, settled by hand before any model

For each account: close the window; confirm all; join; post all; settle the numbers of each purchase; release and close; mark; expire.
Changes against the source draft (12048751), each found while working the cases by hand:

1. Join only while `request_amount` + added <= 99,999,999. The draft compared what the approval *stands at*: 90 M with 50 M reversed and 50 M added would have a `request_amount` of 140 M, and no reversal could name the whole.
2. An extension joins the lowest-numbered OPEN approval of its purchase, not only the first. In the draft an extension of a *standing* extension found the first one ended and was UNMATCHED, so a hotel that asked anew for the full amount could never extend that.
3. Nothing joins an approval whose last possible end is this very step (longest life over; or a final request whose term is over). The draft joined it and released it in the same step: approved credit gone in the step that confirms it. It stands by itself.
4. An extension that begins to stand after an expiry is for the FULL amount (2.9), so what is already claimed is taken out of it. In the draft 10,000 claimed in time + expiry + 40,000 asked anew held 40,000 beside 10,000 posted, and the same part one day late held 30,000.
5. A posting is late only when no request of the purchase is open. The draft flagged W2 "late and over"; 3.15.1 counts from the LATEST approval, which is 1 day old there. It is over, not late.
6. V11 cannot keep its form: a late claim on an ended estimate is flagged over, a later extension covers it, flags are never cleared.
7. VP2 cannot keep its form: REVERSED, then a standing extension, then a claim under the first number that the extension covers.
8. The longest life also bounds an estimate never extended, so that ESTIMATE_LIFE_DAYS < ESTIMATE_DAYS cannot make an extension shorten a hold.

62 worked examples written by hand as data (cases, expected slot rows, held/posted/free) BEFORE the models existed; the models are run against them afterwards and every disagreement is recorded below.

First run of the models on the hand-worked examples (66): 64 of 66 right on model A.
- W29: BOTH models set UNMATCHED on a first approval (not an extending request) whose purchase was closed when its record came. The hand value (0) is the rule; both models corrected.
- D1: my own case was wrong: request number 2 before number 1 in different windows; a number below `window_base` is never answered. Case reordered.

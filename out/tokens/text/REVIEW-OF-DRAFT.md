# Review of the draft "tokens and virtual card numbers"

Draft: `git show origin/claude/sk-tokens-vcn:docs/intent/gym/card-year/decisions/tokens-and-virtual-cards.md` at `d3dcc9c5`. Read against the tree at `8834ce61` (versions 1 to 6 and 10), the rulings page, and the public manuals as text. "Settled" names what the design text does; "stated" means the text says it plainly and changes nothing.

## Two things in the rulings page that the tree does not bear out

**R1. There is no rule "a record for an account that is not open has no effect and is counted".** The page asks the text to find that rule in versions 1 to 5 and cite it. I searched every rules document for it. What stands there is the opposite, for every record kind that can reach such an account:

| Record | What the base does | Where |
|---|---|---|
| `LIMIT_SET` | accepted, sets the limit | `LIMIT-010`, mid-year rule §3 |
| `PAYMENT` | accepted, credited | `WIRE-134`, HR-32 |
| `CLEARING` | posted and flagged | rules design §6.3 |
| `ADVICE` | accepted, sets its bit | `STANDIN-023` |
| `AUTH_DECIDE` | answered with 3, counted by the request limit | `AUTH-025`, `LIMIT-020` |

The WORLD slot has a counter of ignored TICKs and one of reconciliation breaks, none of ignored records.

**R2. The network cannot obey such a rule.** Whether an account is open is AUTH byte 0, in the issuer's zone. The token words are in the network's zone, and an operator reads only bytes it owns. Only the issuer could do it, for the virtual card, and then the two kinds of number would behave differently.

*Settled:* the rule that is really on the base is followed. A `CREDENTIAL` takes effect whether or not the account is open, as a `LIMIT_SET` does. It gives nobody a purchase in time, since such a request gets code 3. The other reading is a fork.

## Spending more than a virtual card's limit

| # | Attack | Result |
|---|---|---|
| 1 | Two requests in one settlement step | Closed by 3A: the amount falls at the decision. T11 |
| 2 | A repeat of an approved request | Uses nothing, the log entry is taken. T16 |
| 3 | A kill between decision and commit | The table and egress go back together, the replay spends once. T19 |
| 4 | A late issuer | The network declines. The draft gave no code: 7. T25 |
| 5 | More than sixteen requests in a window | Nobody answers them, so nothing may be used. The draft is silent. Settled: T18 |
| 6 | Issue the same number again with a higher limit | No effect. A lost first record and a different second one do change the outcome: stated |
| 7 | **Clear more than was approved, or without an approval** | **Open in the draft and not mentioned.** A clearing carries no number and is posted in full. The limit binds approvals, not what is charged. Stated, T23 |
| 8 | **Leave the number out** | **Open and not mentioned.** The number contains the account. Whoever reads a virtual card number can ask without it, as the card itself, typed or swiped, and none of the controls applies. Stated as the first limit of the area, T34 |
| 9 | Put another number on the record leg | The approval keeps no number, so nothing shows. Stated, T35 |

## Using a token after its end

| # | Attack | Result |
|---|---|---|
| 10 | The settlement step at the month's end is missing | Usable until the next effective TICK (item 235). Stated, T31 |
| 11 | Issue a credential whose month is already over | The same. The draft lists it as a case and gives no answer. Settled: active until the next effective TICK, T32 |
| 12 | A TICK that is ignored | Ends nothing. T31 |
| 13 | A false timestamp on a leg | Decides nothing: position in the stream decides |
| 14 | *End* overtaken by *issue* | Closed: *end* works on a word never issued. T05 |
| 15 | *End* lost from the stream | Nothing can show it. Stated |
| 16 | A TICK far in the future, inside the range | Ends every credential up to that month for good. The same record closes cycles and expires holds too. Stated |

## Restart

| # | Ordering | Result |
|---|---|---|
| 17 | Issue, commit, kill, first use | All four fields are in the image. T20 |
| 18 | Use of a single-use card, commit, kill, second use | Refused. T20 |
| 19 | The draft's own warning: issue and first use between two commits hide a lost byte | True. Aimed kills and a floor in the generated set |

## What a stranger can do with a number

| # | Finding | Result |
|---|---|---|
| 20 | The account can be read off any number, and every number of an account can be computed from any one | Stated wherever numbers are described |
| 21 | A device-wallet token needs the keyed value, which covers the number | Closed on version 10's construction, no second layout: `secondary_value` is message bytes 32 to 39 on my base (`FRONT-012`, both evidence programs). T08 |
| 22 | A merchant's token (card on file) and a checkout without confirmation carry no value | Only claimed. Version 10 refuses any value on "card on file". Stated; a value there too is a fork |
| 23 | "Another token's key" | Does not exist: version 10 has one constant key. What takes its place is a value made for another number, which is wrong. T08 |
| 24 | Refused requests count toward the request limit | A stranger can lock the cardholder out, as in version 10. Stated, T28 |
| 25 | A number with a wrong digit is a dead letter | Nobody answers it. A real network would decline. House rule, stated |

## Contradictions and silences

| # | Draft | Settled |
|---|---|---|
| 26 | The token is tested before the open account, the virtual card after it | One order for both, credential first |
| 27 | No test of how a virtual card is presented. Mastercard Rules 6.6 says that such an account cannot be electronically read | Typed, on file or online only; else code 9. My addition, a fork |
| 28 | Payload byte 32 as a channel | Gone; the entry mode takes its place |
| 29 | "Three operators, four partitions" | Four operators since version 5; the chain does not change |
| 30 | No payload for `CREDENTIAL` | Laid out |
| 31 | What `primary_value` holds on an *end* | 99,999,999 wherever there is no limit, because `WIRE-073` rejects 0 on every data record |
| 32 | A leg that carries the card's own number (class 0) equals one with none | Two ways to write one fact. Class 0 is malformed on a record; a fork |
| 33 | An amount left of 0 | A reusable card stays active and refuses with 10 |
| 34 | The masks widen over bytes `48..64` of every slot kind | The engine no longer guards `state`, `response`, `hold` and `posted` of an approval, nor the cycle payments and fee of a ledger. Lines and a test over every operator and record kind |
| 35 | "Given up: suspending" | An account that changes leaves it out for good. Stated as left out, not as a later step |

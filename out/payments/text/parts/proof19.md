## 19. A Place for Each Payment, and Payments That Come Back

What this document says of a version-8 stream or image holds for one of `PV` as well, with what this section adds. `PV` is the number of the version of `../rules/payments-design.md`, which stands in its §1, and a *payment-place stream* is one whose manifest gives this version.

### 19.1 Commands

- `--rules-version` with the number `PV` makes a stream of this version ({make}). A set of a lower version gets the world leaf's defaults for what it lacks ({lacks}). The settings of `../world/world-design.md` §17.1 have flags of their names, with `-` for `_`, which are usage errors at every other version ({flags}).
- `PV` is a version for a whole run. `--apply-rules` with another version is refused over a stream of it, and `--apply-rules` with `PV` over any other ({apply}). Two versions have two tables of different size, so nothing could be carried over.
- `run` prints on the line `payments` what was credited and what came back, and directly after it the line `refused` ({payline}):

```
payments <n> credited, <cents>; <n> returned, <cents>
refused <n> payments, <cents>; <n> returns, <n> too late, <n> waiting
```

  A number other than 0 on the second line says that money arrived and was not credited, or that a return had no effect. In every other run no text names a returned or refused payment or one of VY1 to VY10 ({silentlow}).

**A statement line** of a payment-place stream has, after the text of the late fee, `, for the minimum due <YYYY-MM-DD>` where a return brought the fee ({feetext}). Directly after the interest of the period follows for each payment that came back in the cycle, in ascending number, `, payment of <YYYY-MM-DD> returned <YYYY-MM-DD> <x>`, and where it added interest `, interest added for it <i>` ({backtext}). `interest this period <t>` stands before `interest this year` when interest was added, and the total of the year contains it ({totaltext}). The line of S2 of P8 contains

```
, sum of daily balances 126970, interest 126, payment of 2028-01-03 returned 2028-02-03 30000, interest added for it 930, interest this period 1056, interest this year 1056
```

### 19.2 Streams in the suites

| Name | Stream |
|---|---|
| `returns` | The world leaf's set `returns`, its small world of this version. Well formed; fourteen months in which two payments of five come back, up to 62 days later ({fx}) |
| `hostile-returns` | `returns` with every mutation kind that the world leaf has for this version applied once ({fxall}) |
| `hostile-returns-<kind>` | `returns` with one of the ten kinds that version 8 does not have, or with `payment_number_unusable` or `payment_flood`, applied three times ({fxkind}) |

What `returns` has to hold is required by the world leaf. `hostile-returns` has a floor of its own ({fxfloor}).

| Suite | `fast` | `release` adds |
|---|---|---|
| `oracle` | `returns`, `hostile-returns`, every barrier ({or}); the payment-place cases, the account without its bad payments and the count of payments (§19.3) | each `hostile-returns-<kind>`, every barrier ({orkind}) |
| `invariants` | `returns`, `hostile-returns` ({inv}) | each `hostile-returns-<kind>` |
| `kills` | the stream of P5: the fixed plans and `P5-aimed` (§19.6) | `returns`: 3 seeds with 25 kills each ({kills}), some of them between a credit and its return ({killsfloor}) |
| `matrix` | `returns`, in the partitions `4` and `1,1,1,1` ({matrixfast}) | `returns` in full ({matrix}) |
| `determinism` | — | `returns` ({det}) |

`long` adds nothing, and the other suites run no stream of this version. `matrix` and `determinism` are shown able to fail with one kept figure changed ({detfail}). No stream of this version has goldens or texts.

### 19.3 Payment-place cases

The worked examples of `../rules/payments-examples.md` are cases of `attack oracle`, at every scale. Those with a line "Run" are one stream each, so the suite has **NSTREAMS payment-place streams** and fails when it ran another number ({cases}). P44 and P45 are records, asked of the two programs directly ({records}).

- **Pipeline and oracle** must agree on both sinks and, at every barrier, on every slot ({agree}), and no invariant may be violated ({caseinv}).
- **The stated values.** Pipeline ({pval}) and oracle ({oval}) are each held by themselves to the values of the example. The check is shown able to fail for each value ({valfail}).
- **Stopped and resumed.** Each stream is also run in two lives, the first of which ends while a payment stands that comes back later, where the example has one ({lives}).
- **The oracle** accepts `R = PV` with its `payment_places` ({orc}). It is written from the rules leaf alone. It does not read a HISTORY slot to form interest again: it keeps the day of every amount itself and forms the cycle anew, and writes HISTORY as an output. An oracle that read it would agree with every wrong figure in it.

**The account without its bad payments** ({equal}). The claim of the area is that a returned payment has repaid nothing, and it can be asked of one program alone:

1. The stream of a case, or of `returns`, is run as it is.
2. At a barrier the suite takes the numbers of the payments that have been returned so far and runs the same records again, the amounts of these payments set to 0 inside the model and every late fee held at the amount and the day of the first run.
3. Balance, sum of daily balances and marks of grace of the two must be *equal*, at the barrier at which a payment has come back and at every later one up to the next return.

The second run is a program of the check and no run of the rules, because a `PAYMENT` of 0 is a dead letter and a fee held from outside is no rule. One cent-day of difference fails ({equalfail}).

**No payment vanishes** ({count}). For every stream of this version, the check counts from the ingress alone the accepted payments of each account and their sum, and from the last table the places with a payment and the refused ones. Together with the exact copies they must be equal. The check is shown able to fail with one refused payment that is not counted ({countfail}).

**This version and version 8** ({as8}). The records of `payments` and of `interest` are run at version 8 and, with the addresses of their payments changed, at `PV`. Up to the first barrier at which a payment is held, the slots up to the last APPROVAL slot are equal but for `32..40` of LEDGER. The records of P29 show the check able to fail ({as8fail}).

### 19.4 Invariants

| Invariants | Need | Evaluated |
|---|---|---|
| VY2 to VY6 and what one image shows of VY1 | one image; VY4 and the last part of VY2 a clean barrier | at every barrier of any payment-place stream ({inv1}) |
| VY1 in full, VY7, VY8, VY9 | an image and the ingress, TICKs included | at every barrier, clean or not, for a run directory; V22 and VI5 are not evaluated there ({inv2}) |
| VY10 | two images | wherever V18 is ({inv3}) |

V2, V3, V4, V13 and V19 have another form, and V14, V20, V21, V24, V25, VI1 and VI2 are not evaluated ({invform}). What cannot be judged is named as skipped ({invskip}). A report names the slot and a field ({invname}).

VY9 is a second program for the interest, not a second call of the first one, and reads no HISTORY slot ({inv9}).

In each image below the named fields are other ones than the example has, by the amount given, and every other byte is right. The checker must report the invariants of the row and no other ({planted}). A day is the barrier at its 00:00, and "payment", "LEDGER", "AUTH" and "HISTORY" are slots of account 0:

PLANTED_TABLE

Rows that report nothing show what one image cannot tell. The checker is also run on the wrong programs of `../rules/payments-design.md` §13 and expected to miss them ({missed}).

### 19.5 Claims

| Id | Claim | Attacks |
|---|---|---|
| R7, in part | At `PV` every accepted payment of an account is credited, or is counted and summed in a slot of that account, whatever its number and whatever came before it, also in a stream that repeats, exchanges and invents payment numbers and in a run that was killed | the count of payments of §19.3 over `returns`, `hostile-returns` and each `hostile-returns-<kind>`; VY1 and VY8 |
| R12, in part | A payment that comes back within 60 days has repaid nothing: balance, sum of daily balances and marks of grace equal, to the cent and the cent-day, those of an account that was never credited with it, with the late fees held as charged. This holds after one, two and three closes, for several payments, when TICKs are missing across a close, and when the run was killed on any day between the credit and the return | the payment-place cases of §19.3, stopped and resumed as well; the account without its bad payments; `returns` and `hostile-returns`; VY7 and VY9; `P5-aimed` and, from the scale `release` on, seeded kills over `returns` |
| R8, in part | Money beyond what an account owed opens no room for 60 days, and an account whose payments come back owes at most one credit limit more for each of them, fees and interest apart | the cases P29 to P33; VY4 |

Not attacked, or known to be false:

| Id | Claim | Why not |
|---|---|---|
| — | Every payment is credited as of its receipt (12 CFR 1026.10) | **False** for a payment under a used number or one without a place. It is counted, and `../rules/payments-design.md` §16.1 states the departure |
| — | An account whose payments come back pays the late fees of one that never paid | **False**. `../rules/payments-design.md` §7.3 has the figures |
| — | A payment comes back after more than 60 days | Not taken back. The slot is marked, and the line `refused` counts it |
| — | A credit balance is paid out | Not claimed. No version up to this one does it |
| — | Returns under storage faults, lost writes, failed calls, exhaustive kills, the engine attacks and kills from outside | **Not attacked**. `sim`, `power`, `errors`, `barriers`, `engine` and `external` run no stream of this version |
| — | A run that changes to this version or from it | Not claimed. The rules refuse it |
| — | Returned payments over a full-size year | **Not attacked**. `returns` is small |

### 19.6 Kills between a credit and its return: `P5-aimed`

At every scale `attack kills` makes one run of explicit plans over the stream of P5 ({aimed}). It has 150 barriers, the first at the start of 1 December 2028. The payment of 28 January is credited by the TICK of 29 January and comes back on 29 March, after three closes. Three lives are killed, in this order:

| Kill | Survivor | What the next life must do |
|---|---|---|
| when the handler returns from the TICK of 29 January 00:00 | 59 | credit the 30,000 again, once, and close cycle 1 with 900 |
| right after the commit of epoch 93 | 93 | go on with the day figures of 58 days and what was missing on three statements, which only the HISTORY slots have |
| when the handler returns from the TICK of 30 March 00:00 | 119 | take the payment back again, form three closed cycles anew and add 1,828 once |

A figure that is lost at the second kill leaves every balance and every statement right until the payment comes back, four weeks later. Sinks and last barrier are compared with the oracle, and slot 9, the statement of 28 April, and slot 23, the payment, with the values of the example ({aimedval}); the checks are shown able to fail ({aimedfail}). Kills over streams of this version are counted on lines of their own ({aimedcount}).

### 19.7 Mutants and allocations

The mutants of this area are made in `card.edge`, in `card.issuer` and in settlement ({mutants}). "P" names a payment-place case; where several fail, the first is named. A mutant that keeps a figure in its own memory passes every case that runs without a stop, and must be seen to do so ({silentmut}):

MUTANT_TABLE

The allocation test of §11.4 also runs `returns`, in the partitions `4` and `1,1,1,1` with verification on and off ({alloc}).

### 19.8 Decisions & Alternatives

| Decision | Chosen | Alternatives | Reason |
|---|---|---|---|
| **What a return is compared with** | The same records without the payment, run by one program | A formula for what is added | The formula is what is being tested. The comparison has none and no tolerance. |
| **The late fees in that comparison** | Held as they were charged | Those of the other account | The rules give up fees (`../rules/payments-design.md` §7.3), so the other account's would differ by design and hide a wrong cent. |
| **The aimed run** | Over P5, with three closes between | Over the plain case P3 | P5 reads all four kept statements and the oldest kept day. |
| **`returns` in `matrix`** | In two partitions at `fast` | From the scale `release` on, as for `interest` | A payment has another operator than before, so the chain has to be looked at early. |
| **What `run` says of refused payments** | A line of its own, also when all is 0 | A line where there is one | The absence of a line proves nothing. A 0 does. |

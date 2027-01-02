J6a's number is large because 150 rules lines bind both programs. For those the oracle lane and the pipeline lane each bring a test and a plant, and J6a sets the marker when both have, which is the rule `P6.md` gives it for the STANDIN lines. J6a writes code for nine of its lines. No old line stands in Z6; Z6 checks at the end that none of the 420 is open without a reason.

## 2. How the lines were divided

1. **World leaf:** G6, all 106. Every one is cited in `src/world`, and outside it only in the `tests/world-*` files.
2. **Engine leaf:** E6, but for seven lines of `RUN` that are decided in `src/wire` or by the list of versions: W6.
3. **Proof leaf:** by the file that holds the behaviour and the owner `P6.md` §1.3 gives that file. Lines about `Model::new`: O6. Command line and run directory: J6a. Checker, output lines of `run` (`digest.rs`) and `report`: C6. `compare` and fixtures: X6. Kill schedule, probe, `measure`: S6.
4. **Rules leaf, 183 lines,** by the paragraphs "Who is bound" of the three specs files and by where each line is cited today:
   - 150 bind the pipeline and the oracle. Marker: J6a. Evidence: O6 for the oracle; W6 where the pipeline decides the line in `src/wire` (20), else E6 (130).
   - 23 are relations at a barrier (V and VL numbers). The pipeline and the oracle produce tables that satisfy them, and the checker is what proves it. Marker: J6b, as the plan has it for `STANDIN-073` to `091`. C6 goes first.
   - 6 bind the checker or the program that shows a statement as text, and no oracle: C6.
   - 3 are about what a manifest or an output records (`RULES-WIRE-013`, `RULES-WIRE-143`, `RULES-LIFE-003`): J6a, after G6. 1 is the refusal of a manifest (`RULES-LIFE-004`): E6, after G6.
5. **A version-less `[x]` line stays `[x]`** when the lane that first makes its part of the program follow version 6 is also the lane that proves it there, so that no joined head carries it unproved. It is **opened now** when that part follows version 6 before the proving lane lands. That is one line, `PROOF-427`.

**Where the plan's lanes do not fit** is in section 10.

## 3. The lines of each lane

Column "Lines" is what the script counts. "(to 6)" after an id: the line ends at version 6.

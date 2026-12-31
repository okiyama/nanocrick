p='/home/julian/Projects/nanocrick-notes/out/v4/L4b/FOR-INSPECTOR.md'; s=open(p).read()
i=s.index('- **`image judged` (finding 5), for the coordinator.**'); j=s.index('\n',i)+1
s=s[:i]+'- **PROOF-1203 and 1233 stay open.** PROOF-1204 was listed for step 2 and is done in part 2.\n- **`expiry_stream(id)`** in `src/proof/compare/payments/expiry.rs` gives the stream of L1 to L32 and X1 by name, for `L26-aimed` and for the examples step 2 needs.\n'+s[j:]
i=s.index('## Part 2 starts from'); j=s.index('## Decided by the author'); s=s[:i]+s[j:]
i=s.index('## Not verified')
s=s[:i]+'''## Part 2

### The leg at `8d207d21`, before any change

| Run | Head | Result |
|---|---|---|
| the leg of part 1 (`logs/leg.log`) | `dc6b9454` | 3,144 passed, 1 failed, 18 ignored |
| the same command (`logs/leg2.log`, 20 min) | `8d207d21` | **3,145 passed, 0 failed, 18 ignored** |

3,163 names in both, none gone, none new; the one other result is the count of cases that `8d207d21` corrects. The release settlement was not run at `8d207d21`, only at `dc6b9454` (203) and at the final head.

### `image judged`

`5f8639de`: a sentence in `proof-design.md` §8, the line PROOF-1237, a test of its own. PROOF-197 is not reworded. Evidence: JUDGED-NO-FLOOR (the plant of the inspection, run again) and JUDGED-ALWAYS, both red.

**The number 1237 is taken elsewhere.** `cc/v5` and `cc/v5-join` (up to 1317) and the text branches `cc/acq-text`, `cc/cb-text`, `cc/changes-text`, `cc/entry-text` and `cc/fop-text` use it with another meaning. It was the next free one of this file, as asked for. One side has to be numbered again at the merge.

### The 33 streams

| Commit | What |
|---|---|
| `8c3d526a` | names only, nothing runs |
| `4fad1c19` | the failing tests: 58 red (`logs/red4.log`), the X2 test green at once |
| `5c5d1889` | the code: 155 of 155 in the same run (`logs/green4.log`) |
| `36287426` | the lines marked, the README |
| `72e79e73`, `9be97e59` | the digests of the fixtures; a warning in a test |

**Finding or break: none.** Pipeline and oracle agree on all 33 streams, and each gives every value the page states. The first green run had L20 refused, and that was the harness: a hand-written stream took the five delays of a clearing from `slice`, and the world leaf refuses a term below their number (WORLD-376, -385). The stream now states no more delays than its term has days, and §9.5 says so.

**Values.** The page's constants are in `expiries.rs`; the tests read the page itself and hold the constants to it.

| | Values |
|---|---|
| counted by the text inspector | 1,271 |
| of these outcomes at intake (61), slot numbers of statements (4), rows of X2 (7) | 72 |
| values of slots | 1,199 |
| of these standing only between two barriers, so in no image | 60 |
| of these stated by another row of the same barrier as well | 125 |
| asked for once each | 1,014 |
| asked for at their barriers, with statements at every barrier from the cut on and six values stated in sentences | 2,231 |

Left out and why:

- **60 between two barriers:** L2 5, L4 8, L9 8, L10 5, L25 24, L31 10. No image has them. The design leaves them to the unit tests of settlement; this lane did not check that those tests hold each of the 60.
- **61 outcomes at intake:** no slot values. The sinks are compared between the two programs, not with the page. `oracle/tests/approval_life.rs` holds the outcomes of the oracle.
- **X2's 7** are held by PROOF-1212, the 4 slot numbers by where the statement is read.
- L31 has 67 cells and L32 has 78 without the outcomes, against the upper bounds of 69 and 81.

### The plants

`plants5.py`, 43 rows at version 4 (`logs/plants5b.log`), all red, all 25 tests green without a plant before and after. The plants reach `card-year` too.

| Line | Plants |
|---|---|
| 1204 | UNSOUND-MUTE, V18-OLD |
| 1207 | STREAM-GONE, COUNT-NOT-ASKED, L21-AT-4 |
| 1208 | AGREE-MUTE, NO-MARK, L31-MIDNIGHT |
| 1209 | PIPE-MUTE, VALUE-GONE, ONE-VALUE-GONE, FIRST-ROW, CUT-ONLY |
| 1210 | ORACLE-MUTE, ORACLE-MIDNIGHT |
| 1211 | HOLD-FREE, NO-REQUIRED |
| 1212 | PIPE-ANY-TERM, PIPE-TERM-AT-3, ORACLE-ANY-TERM, ORACLE-TERM-AT-3 |
| 1213 | STOP-4, L30-STOP-3, RESUMED-MUTE, FORGETS |
| 1214 | MIN-7, SHORT-TERM, F0-IS-F8, EQUAL-PIPE |
| 1215 | EQUAL-PIPE, EQUAL-ORACLE |
| 1236 | CLOSED-DAY, SETTLED-MIDNIGHT, LAST-HOLD, ORACLE-CLOSED-DAY, ORACLE-MIDNIGHT, L31-ROWS-GONE |
| 1237 | JUDGED-NO-FLOOR, JUDGED-ALWAYS |

SETTLED-MIDNIGHT (the pipeline writes midnight in place of the second of the step) leaves the digests of all three fixtures as they are (`logs/plants5d.log`): each step of theirs that closes a day stands at midnight. Among the streams of the suite only the worked examples tell the two apart.

@@DIGESTS@@

### `attack oracle` at `release`

In full: 189 cases passed, 0 failed, **20 s** with the optimized program (`logs/oracle-release.log`, load 12 to 14). It reports 33 expiry streams, floor 1, failed 0. It ran in a clone with the code of `5c5d1889` and the test of the digests, both not yet committed there.

@@LEG@@

### Decided by the author in part 2

- **Of two rows before one barrier the later one says what the image shows.** §9.4 decides it that way for the fee cases.
- **A statement is asked for at every barrier from its cut on**, since the page states it for the rest of the run.
- **`F0-versions-3-4` and `L1-versions-3-4`** are cases of their own, so they are not among the 33.

'''+s[i:]
i=s.index('## Not verified'); s=s[:i]+'''## Not verified

- `attack oracle` at `long`. The other attack suites as commands, `attack mutants`, the ignored tests, the other legs of the gate.
- That the unit tests of settlement hold each of the 60 values between two barriers.
- The outcomes at intake of the page against the pipeline.
- The third opinion (the Python model) was not used: no value was in dispute.
- The plants ran against the tests named here, not against every test. Plants for PROOF-1206 are at version 3 only, not at 1 and 2.
- One defect at a time was planted, never the same one in both programs.
'''
open(p,'w').write(s)

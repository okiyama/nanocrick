# Fixes after the fresh reading of steps 12 to 21

Answers `12-21-READER.md`, finding by finding. Branch `cc/line`, from `19c16cfe` to **`30b58cd5`**. Not pushed.

| Commit | What |
|---|---|
| `667ca756` | finding 10 alone |
| `30b58cd5` | everything else |

I checked each finding in the text before changing it. All thirteen are right; none is refused.

## The findings

| No. | Done | What changed |
|---|---|---|
| 1 | fixed | `ENTRY-003` holds for "20 and no higher"; row in "Lines that end at version 20": `NUMBER-003`, `NUMBER-004`. 18 lines end there now, not 17 |
| 2 | fixed | `WORLD-1436`, `WORLD-1442`: at 21 only a late request that finds its account |
| 3 | fixed | two rows in the version 21 table of the world leaf: `WORLD-885`, for what the two lines count → `-1793`; `WORLD-1680` → `-1784` |
| 4 | fixed | Both §5.3 say: from 21 on a number that was never issued gets no answer, whatever its class, and costs no account anything; so any answer shows that the number was issued, also the 9 for a wallet token and the late 7 for a virtual card. The table in the tokens design is headed "Ended, or up to version 20 never issued". The inspector's sentence stays in the card-numbers design |
| 5 | fixed | `PROOF-1349`: versions 6 to 19. Proof design §8 says that byte 39 holds points from 20 on |
| 6 | fixed | `PROOF-1454` lists 20 and 21 |
| 7 | fixed as marks | All five `vectors.json` say in their header that they were made before the versions were joined, which versions their models lack, that they are not true of the line and are to be made again. Nothing but the header changed. The three places of the proof design that present the files of 12, 20 and 21 say it too, and `PROOF-1835`, `-2415`, `-2497` ask for files "made by models of all rules versions up to" 12, 20, 21. The counts of `limited` and `resolved` have the same mark (world design §28.2 and §29.2, for §28.6 and §29.6 as well) |
| 8 | fixed | The claim is now "after any number of failed requests of his own"; still False. A stranger's part is named beside it |
| 9 | fixed | `STANDIN-158` to `-179` bind the checker |
| 10 | fixed | 57 files left the index; `gym/card-year/third-model/.gitignore` has `__pycache__/` |
| 11 | fixed | one sentence over the table of version 21: a line that cites an ended line means its counterpart |
| 12 | fixed | both sentences say 20 and 21 |
| 13 | fixed | "at the start of a window", and what happens otherwise |

## The calls on the open readings

| Reading | Where it stands now |
|---|---|
| 20-6 | `PROOF-2439`, new: `attack oracle` runs W01 to W11 and fails when one did not run. They are counted apart from the 44. The proof design says that version 20 is not built without them and marks as *open* that their streams are still to be worked. The page of the eleven examples says the same |
| 20-2 | Unchanged as a rule. The price in the reader's words and the other reading stand in `decisions/entry-limits.md` (element 3), entry design §2.3, `card-year-design.md` §11 no. 4, and in `20.md`. **For the owner** |
| `WORLD-1805` | Marked in world design §29.6: added at the join, without a text of a single version, not played; the author of version 21 confirms it, and each kind is played once |

## The source register

Two rows added as asked: Mastercard Rules, 1 December 2026 (rule 6.1.4), and Security Rules and Procedures, Merchant Edition, 4 August 2026. The entry-limits design takes nothing from the second and says so; the row says so too. **A third was missing and is added:** the fact sheet on smallest and largest amounts, February 2015, which entry design §12 lists as read. Edition and hash come from `SOURCES.md`; the grades come from the two design documents. I did not open the texts again.

## Section 9 of `card-year-design.md`

Two rows added; "Three choices" is now "Five choices".

1. **Request numbers can be used up** (version 20). The table is bounded before the run and an account's window only moves forward, so a stranger with the bare number can end an account: one request of a cent for every sixteen numbers left. This follows from *bounded memory*. It breaks no tenet by the letter; it strains the purpose in §1.
2. **The list of card numbers** (version 21) is the first state outside the slot table. It strains *state identity*, and *bounded memory* because its file grows during a run, to at most four entries for an account.

## What the two project-level pages should say

Not changed here.

`docs/high-level-design.md`:

- **Approach §2 and the decision "State identity"** say that state is a flat array of slots indexed by entity. An application may also keep an append-only file beside it, whose committed length stands in the savepoint header. A restore then needs that file too. The card year does so from version 21 on.
- **Approach §3** ties `slab_write_offset` to the coat check. The card year uses the same offset for its number file, with no coat check.
- **Approach §5 and the decision table** should name the limit that version 20 shows: slots allocated in advance bound memory, and can be used up by whoever may address them. Protecting them is the application's work.
- **Milestone P7** calls areas 4 to 10 gaps. That is true of the code. It could say that the rules of versions 4 to 10, 12, 17, 20 and 21 are written, and that only what is implemented is claimed.

`docs/intent/gym/hld-gym.md`:

- **The row "Card Year"** names the layout and the profile. From version 21 on there is a third form, the entry of `numbers.bin` (32 bytes), owned by the rules leaf.
- **Its status** has the same gap as P7.

## Checks

| Check | Result |
|---|---|
| `joined_check.py … --read` | no errors; the 57 lists and 7 sentences to read are counted, not read again |
| `lines` of `numbers`, `entry`, `complete`, `tokens`, `front`, `standin`, `change` | ok; 4,585 lines (one new), 169 of version 20, 179 of version 21 |
| `facts` of `numbers`, `entry`, `complete`, `tokens`, `front`, `change` | ok |
| `planted` of `numbers`, `entry`, `complete`, `tokens`, `front` | every change noticed |
| `vectors` of the five | 0 differences against their own models, which shows only that file and model agree |
| `entry_waiting.py` | 11 examples, 149 values, 0 differ |
| Proof §6.6; `crates/`, `conformance/`, `src`, `tests`, `oracle`, `BREAKS.md` | unchanged |
| Rust, `proof-core` and `proof-errors` | exit 0: 234 passed; 74 passed, 2 ignored; under the lock 15:44:53 to 15:48:08 at `30b58cd56d1a`, 0 changed files, no suspend (`target/line-v21fix.txt`) |

Scripts changed: the header text in the five `*_check.py`; `numbers_docs.py` knows "20 and no higher"; `entry_docs.py` knows `PROOF-2439`.

## Not verified

- **No check finds contradictions like findings 1 to 5.** I looked for more among the rules and engine lines that speak of equal or exactly the same dead letters, and found none. I did not read all older open lines one by one.
- `PROOF-2439` has no streams yet, so it cannot be met today.
- The vectors and counts are marked, not made again.
- `front_check.py write` and `tokens_check.py write` no longer give the old files: one stream of 40 and three of 40 come out with other records. I kept the old streams and changed the header alone. The cause was not looked for.

Clock: 15:29 to 15:49. No helper.

# T6: state

**Branch** `cc/v6` in `/home/julian/projects/nanocrick-v6`, head `2af7f04b`, not pushed. Three commits on `e09a6038`: `8a3ec1bd` (merge of `cc/line` at `6a00c67e`) and `cebabd99` (430 markers back to `[ ]`), `2af7f04b` (one literal of a test).

**Lines.** 6,228: 2,021 `[x]`, 4,207 open (`COUNTS.md`). None lost, none twice. Blocked: none.

**Commands**

| What | Command | Result |
|---|---|---|
| ids, markers, texts | `python3 -B specs_merge.py check ~/projects/nanocrick-v6` | 0 bad |
| the line's cross-check | `python3 -B joined_check.py ~/projects/nanocrick-v6 --landed 1 ... 18 20 21 --read` | only the 8 ids of version 5 outside its blocks |
| document checks of `third-model` | `bash pychecks.sh ~/projects/nanocrick-v6 <empty folder>` | 24 of 24, at `cebabd99` |
| Rust tests that read design pages | `~/projects/slot.sh bash named.sh`, log `target/named.log` | first run at `cebabd99`: 174 passed, 1 failed (X2). After the third commit's change the failing group passes whole, 137 (`target/named2.log`) |
| `proof-evidence`, whole | `flock ~/projects/turnstile.lock flock ~/projects/machine.lock cargo test -p nc-gym-card --test proof-evidence`, log `target/evidence.log` | 120 passed, 0 failed, 5 ignored (at `cebabd99`) |

**Decisions**

1. "N or higher" in an unchanged text is opened too (163 lines), and 20 lines on the border of known versions. Cheaper to undo: one commit, by class.
2. A line over several versions: closes at each version's evidence, or at the last version named? Recommended: the former. Left open, **for the coordinator** (`REOPENED.md`).
3. Checker lines without a version stay `[x]`; J6a opens them, C6 closes them (`REOPENED.md`).
4. `PROOF-685` and `-687` (and `-1277`) judge an image by the manifest's version, `PROOF-1405` the image of `change_epoch` by the older one. Read: 1405 wins under a successor manifest. Recommended: bound the others to an ordinary manifest when the year change is built. Lines not touched.
5. The design pages: `HUNKS.md`.

No money question came up.

**Files touched beyond documents:** `gym/card-year/third-model/` (the line's, one check adapted: `stand-in/standin_docs.py` line 464). One forced Rust change: `gym/card-year/src/proof/compare/payments/tests/expiry.rs` line 466, where the test repeats the rows of example X2 and the page now has 25 for the unknown version, not 6. Nothing in `crates/` or `conformance/`.

**For the line's owner:** `LIMIT-014` and `-042` say "where `R` is 5" beside "13 or higher"; the streams `stays`, `credits`, `returns`, `offers`, `disputes`, `limited` and `resolved` have no row in the §11.4 stream table; the version list of `check --previous` stops at 9; `wire-edge-mapping.md` says that card number and entry mode have no value, which versions 10, 12 and 21 change.

**Next step:** the reader, with `FOR-READER.md`. After version 5 closes, M6: `git merge main` in the worktree; then `specs_merge.py check` will name each marker that version 5 closed since.

**Not verified:** see `FOR-READER.md`.

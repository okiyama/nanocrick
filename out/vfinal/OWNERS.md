# Who owns the loose ends of `BACKLOG-NOTES.md`

Coordinator's placement, 30 December 2026. Item numbers are those of `BACKLOG-NOTES.md`. "Open and unowned" there means only that no page named an owner; this page names one for each. A lane's brief points here; a lane that closes an item says so in its page.

## By version lane

- **Version 3, lane L6 (closing):** 116, 117, 120, 121 (state it: the gate uses a clone), 122, 123, 124, 125, 130 (stated as not opened unless fetched).
- **Version 4, proof lanes:** 135, 136 (text, first proof lane), 137, 139, 155, 156, 157 (the checker lane has a second reader for the 45 lines), 158 (the attacks lane runs the suites and the ignored tests).
- **Version 5, joining step and proof lanes:** 174 (I45, I46: world lane's inspection decides; else joining step), 181, 183, 191. 187 (`cargo fmt`, `clippy`): not a gate leg by `AGENTS.md`; stated, and offered to Julian as a clean-up after the last version, since formatting every file would touch every lane.
- **Version 6:** 200, 201 stated as not read (no value rests on them); 202 closed by the inspections' Rust runs.
- **Version 7:** 208 goes to the first code lane of version 6 or 7, whichever lands first.
- **Version 9:** 220 stated per source; 221 (returned payments) goes to the triage of the design backlog (a candidate new version).
- **Versions 10 and 12:** 227, 233: documents behind a click-through; stated as not opened. No value rests on them: the keyed value is a house rule and says so.
- **Version 11:** 231: the disputes text is rewritten on the new base with a zero-context inspection, which is the second reader.

## Engine and test tools (items 2 to 102 of the first group)

- **Engine breaks and proposals** (2, 3, 8, 9, 11, 20, 23, 29, 30, 32, 33, 34, 35, 79 and whatever of 4 to 15 the engine alone can close): not card-year work. No engine change on a card-year branch. They go to Julian as one list with the `ENGINE` list of `TRIAGE-DESIGN.md`, after the last version.
- **Card-year test tools and suites** (4 to 7, 10, 12, 13, 15, 18, 19, 26, 27, 41, 47 to 50, 54, 56, 57, 63, 64, 66, 67, 69, 70, 92): the cross-version package `HARDEN`, after the last version, with the proof gaps of `TRIAGE-DESIGN.md`. Each known break keeps its entry in `BREAKS.md`.
- **Text of the designs of versions 1 and 2** (24, 52, 55, 60, 61, 72, 80, 81, 87, 93 to 102): one docs lane at the end ("cold read and clean"), because the same files are being edited by every text lane now.
- **Tooling decisions recorded as waiting** (42 to 45, 86, 88, 89, 90): go into the register as entries with the choice in force and a recommendation; none blocks a lane.
- **Machine** (29, 30, 40, 53, 58, 65, 71): the second-machine list of the handoff.
- **Tidy-up** (36, 37, 51, 73): the handoff's clean-up list; 73 is Julian's to run or leave.
- **Sources** (76, 77): 77 is taken up by the statement-completeness draft (the late-fee amounts in force); 76 per area, stated as not opened where nothing rests on it.

## To fetch by hand

The table at the end of `BACKLOG-NOTES.md` is the list for Julian. Only two rows hold work up: the current Chargeback Guide (chargebacks, version 19) and the ISO 20022 schemas (the wire mapping's element names). The rest is stated as not opened.

## Added to `HARDEN` after the owners were set

- 1 January 2027, from the inspection of version 4's step 3 (`out/v4/step3/INSPECT.md`, finding 2): the floors of the suite `kills` are half of what is counted, so the suite still passes with L26, `expiry` or any other single stream taken out; only unit tests hold the list of cases. Wanted: a floor on the number of cases per stream, as `cell-count` has in `matrix`. A design change, so not done in the closing step of version 4. Planner's call, not seen by Julian.

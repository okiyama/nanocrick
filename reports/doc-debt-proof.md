# Doc debt, leaf `proof`

Files: `proof-design.md`, `proof-specs.md` in `~/projects/nanocrick-cy-docs/docs/intent/gym/card-year/proof/`. Nothing built or tested.
Ids are `NC-GYM-CARD-PROOF-NNN`. Before: 543 lines; after: 572. Added: 546 to 574. None gone, none twice (compared with `git show HEAD:`).

| Item | Reworded | Added | Design |
|---|---|---|---|
| 1 | - | 546 | §5.2 evidence table |
| 2 (D) | 119 | 547 | §5.4 grammar, class table, misfits; decision row |
| 3 | 122, 455 | - | §5.3 "Past the end", §5.4 |
| 4 | 120 | 548 (finishing line) | §5.4 |
| 5 (D) | 128, 441 | 549, 550 | §5.2 table, §5.5 check 1; decision row |
| 6 (D) | - | 551, 552 | §5.5 check 1; decision row |
| 7 | 025 | 553 | §5.2 "When evidence is written" (026 already gives the `restored` line) |
| 8 | 145, 196, 459 | 554 (life reports on stderr) | §5.5, §8 |
| 9 | 094 already so | 555 (the parent filters) | §5.3 |
| 10 | 242, 245 | 556, 557 (`mod`, `#[path]`); 479 kept as it was | §11.1 |
| 11 | 165, 267 | - | §7 axes, §3 goldens |
| 12 (D) | 186, 188 kept | 558 | §8 table; decision row |
| 13 | 180, 181, 183, 185, 187 | 559 (V17) | §8 |
| 14 | - | - | §13.2, one row |
| 15 (D) | 474 only as for item 16 | 560 | §9.2; decision row |
| 16 | 219, 224, 471, 474 | 561, 562, 563 | §2 exit codes, §9.2 |
| 17 | 476 (another epoch id) | - | §9.2; 218 and 536 already so |
| 18 | 223 | 564 | §9.2 |
| 19 | 226 | 565 (reserved byte) | §9.2 text and example; 230 already so |
| 20 | - | 566 (228 kept) | §9.2 |
| 21 | 001 kept | 567, 568, 569, 570, 571 | §2; decision row on the base of seeds (not marked D) |
| 22 | 422, 429 | 572 | §2.3 |
| 23 | 009 and 063 kept | 573 | §2 command table |
| 24 | 023 | - | §2 refusal table, §2.1 |
| 25 | 528 | 574 | §2.1 |
| 26 | 010, 011, 041, 042, 427 | - | §2 command table, §4 |
| 27 | 535 | - | §2 |

## Not resolved, or worth a look

1. **473 against 563.** `compare --epochs LIST` on a run without a barrier: 473 gives 64 (no id is in the barrier list), 563 gives 2.
2. **Item 25, symbolic links.** The item covers equal paths only. The design and 528 also refused two paths that reach one directory through a link, which needs the file system. That rule is kept as 574, before any lock. Drop 574 if it was meant to go.
3. **Item 7, 030 and 190.** Both speak of an epoch the run installs or a commit that closes. For a kill at the closing call the copy and the check are made by the next life (032, 191; §5.2). Their wording has no exception for this kill, as 025 now has.
4. **Item 6 against 128.** If evidence names an impossible call and also has a wrong phase, epoch or ordinal, 128 counts the kill as not landed and 552 counts it as neither. No precedence was given.
5. **Item 23.** `--out DIR/export.bin` is refused too, although it names the default file. That is the literal reading.
6. **§9.2 example.** The numbers of the new example (slot 6, `open_to_buy` 241000 against 245500) are illustrative. They fit the three slots listed: the engine posted 4500 cents and kept the hold.

## Second pass: the coordinator's answers to the open points

These replace points 1 to 5 above and the entry for item 23 in the table.

1. 473, 563; §2 exit codes, §9.2: an explicit list with an epoch that is no barrier gives 64, also without any barrier; 563 covers `last` and `all` only.
2. 574 stays; nothing edited.
3. 030, 190; §5.2: after a kill at the closing call, the next life copies the image and checks the invariants (190 excepts the kill; 191 already gives the check to the next life).
4. 128, 551, 552; §5.5 check 1: landing is judged first; the call name only when phase, epoch, ordinal and bytes agree with the plan.
5. 573; §2 command table, §2.1: only the run directory's own files are refused; `export.bin` and any other name are written. The §9.2 example has no caption; nothing edited.

Reworded in this pass: 030, 128, 190, 473, 551, 552, 563, 573. No id added; highest id 574.
573, final wording: refused is every file, and everything in a directory, that §2.1 or the engine leaf's §5.3 names for a run directory, so `base/` and `digest.txt` too, except `export.bin`. Prose in §2.1 (§9.2 says nothing about `export`) and the §2 command table.

# Rules version 6 (stand-in: the network answers for a late issuer): what is settled

Source of the rulings: `out/rulings/RULINGS-LIST.md` items 2.3, 2.6, 4.1 (the order of declines only) and 5, all accepted by Julian on 28 December 2026 ("Go ahead with your recommendations"). "Working" marks a reading by the coordinator that Julian has not seen; each is to be listed for him.

## Ruled

- Stand-in is **rules version 6**, one version for the area. It lands after the request limit (5) and before reversal and clearing in parts (7).
- Taken with these conditions (2.3): new numbers, and every place where the provisional text says "`R` is 4" for its own version reads "6 or higher" (97 places in the source); a rule for a late request on an account with a request limit; world lines for answer times, silences and advice mutations before any generator is written.
- S1 house values and a house advice, on a public shape read only as a summary: yes; the values are run parameters and no value rests on the summary. S2 comparing an answer time with the timer is enough of a race; "both answered" is excluded by construction and never attacked, and the text says so. S3 the network may approve for an account with no credit, or not open: it cannot see the issuer's books. S4 a lost advice stays lost until the clearing; the clearing still posts in full and is flagged. S5 defaults 2,000 ms, $200, $500 and five approvals, all run parameters.
- Numbers (5): record kind 7 is `ADVICE`; response code 6 is a stand-in approval and 7 a stand-in decline (5 is the limit's decline); APPROVAL `legs` bit 2 is stand-in's (reversal and parts later take 3, 4, 5); house rules are HR-S.
- Pairs that need a written rule (2.6): **the limit and stand-in** (count the request, and let the network's answer stand, since it does not know the limit); **stand-in and expiry** (an approval never advised has no hold and stays `PENDING`). Both are written now.
- The order of the decline tests is the one of 4.1: route, credential, open account, presentation, request limit, credential control, funds. Version 6 has only those that exist.
- The recorded digests, pins and texts of versions 1 to 5 do not move.
- Every corrected text gets one fresh inspection before code.

## Julian, 30 December (spoken)

- Nothing blocks version 6; start it.
- How long the tests take on the laptop is not a worry now: the laptop is weaker than the main PC, and in the end the suites run in a cloud container of a fitting size. The five-minute limit of the `fast` tier stays as text; nothing is moved for it now.

## Working (coordinator's readings)

- Version 6 stands on version 5 as `cc/v5` has it at `c73a4fde` (four operators at version 5, `card.limit` third; `LIMIT_SET`; the change of version in mid-year from 4 to 5), not on the older base the provisional branch `origin/claude/sk-stand-in` (`73c6fcf5`) was written against.
- The change of version in a running year stays what version 5 made it: from 4 to 5. Version 6 is a version for a whole run. The text says what `--apply-rules` and a manifest do when they name 6, and why; a change from 5 to 6 in mid-year is a fork for Julian, not something to specify now.
- Sources: the provisional text says no text that could be opened governs stand-in. That is out of date (`out/cite-other/REPORT.md`): rules 2.2.2 and 2.3 of the public Mastercard manual say that a late answer goes to Stand-In, that the issuer is liable, and that limits have floors; they were read through a summarising reader only, and the timer table rule 2.3 points to was not found in the public edition. The text grades the source as read in summary, rests no value on it, and no longer says that it could not be opened. No card network is named in a specs file (it is a source, not a party).
- Requirement numbers: the next free ones on the base for the leaves; a facet of its own for the rules lines if the source's ids collide with what the tree holds. Versions 3, 4 and 5 have lanes still running; they add no new numbers.
- Break numbers follow `BREAKS.md` on the branch; the coordinator renumbers at merges.

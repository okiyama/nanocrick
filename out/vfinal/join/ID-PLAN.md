# The one plan of numbers for the joined line

`id-plan.json` is the plan that `renumber.py` reads; this page explains it and shows its tables. Made from the heads in the first table, 30 December 2026, 18:46. Script and plan were used together for the trial in `MERGE-ORDER.md`.

## Rules of the plan

1. **Own numbers by difference.** A number belongs to a branch when the branch defines it and the commit it was written on does not. A number that a branch did not add is never touched; the script checks this after every rewrite and refuses otherwise.
2. **What is on the line first keeps its numbers.** Version 6 keeps all. The year change was written on version 6 and moves only by what version 6 is left as headroom. Everything else is given out in version order: 7, 8, 9 … 24.
3. **One offset for each branch and facet.** `WORLD-549` to `-623` of version 9 become `WORLD-761` to `-835`, each by 212. So ranges stay ranges, and a reader can work out an old number in the head.
4. **Headroom.** After each block stay free: 5 ids in the four `ENGINE` facets, 15 in `WORLD` and `PROOF`, 10 in a rules facet; the block then ends at the next full ten. The fix rounds seen so far added 1 to 3 ids to a facet (version 6: `WORLD-536` to `-538`, `PROOF-1376`, `-1377`; version 7 is about to add one `LIFE`), so this carries several rounds. The price is holes in the numbering: requirement ids need no closed sequence, and no script asks for one.
5. **A branch still being written** has a block for at least 20 `OPS`, 10 `TICK`, 10 `SETTLE`, 15 `RUN`, 85 `WORLD` and 65 `PROOF`, about the size of the finished ones (standin2 has 17 `OPS`, version 14 has 73 `WORLD`). If it has ids already, they are planned from what is committed.
6. **Dense numbers have no headroom**: mutation kinds, draw concerns, world properties, ranks, D, X, P. `MUTATION_KINDS` is an array without holes, `unknown_kind` takes "the highest kind plus one", and concerns are listed as a closed table. They follow each other in version order. **So when one branch gets a new kind, every branch behind it moves.** Those that have landed are all in front of it and stay.
7. **Rules facets** stay where they are, since each has one owner, but `RULES-LIFE` of version 13 (117–200 → 131–214): version 7 gets `LIFE-117` in its fix round and room to 130.

## Sections: by the script, with a formula

Version `v` has the top section `v + 4` in the engine design, `v + 8` in the world design, `v + 10` in the proof design and `v + 5` in `proof-specs.md` (there version 6 is §10 and the year change §11).

I chose renumbering with the ids, in the same run, over "append at the merge, then renumber" for four reasons. Every text adds exactly one top section, at the end of the same four documents, so the final number is known before any merge. A citation is most easily judged on the branch itself, where `§16.3` can only be one thing; after an append two sections have that number and every bare `§16.3` is open. The merge then only puts blocks one behind the other. And it can be repeated on a moved branch, where a second script over the joined tree could not tell old from new. The price: section numbers of a version that lands out of order would show a gap until the others come. Versions 10, 12, 17 and 22 (`fop`, `v12`, `standin2`, `statement`) have only an unnumbered part in `proof-specs.md`; it stays unnumbered, and 15, 17, 27 stay unused there.

## Using it

```
git clone /home/julian/Projects/nanocrick /somewhere/join && cd /somewhere/join
python3 renumber.py plan   --repo .                     # refreshes id-plan.json; prints the tables below, then notes
python3 renumber.py apply  --repo . --branch v7-text --report v7.md
python3 renumber.py verify --repo . --branch v7-text
```

`apply` never writes in place. It makes one commit `refs/heads/join/<branch>` **on top of** the branch head whose second parent is the renumbered fork; the branch itself does not move. The second parent is what lets git find the right merge base when the version below has already landed under its new numbers. The same input gives the same commit hash. It refuses: a repository with linked worktrees (the original has 67), a branch that has outgrown its block, a rewrite that would double, lose or touch a foreign id, and a parent `join/…` that was made with another plan or another version of the script.

`plan` needs the original branch names: in a clone it reads `origin/cc/…`. Run `git fetch` first.

A fix round on a branch on which others were written (version 7 now, 9 soon) needs nothing special: apply the parent again, then its children. `renumber.py` makes the older commit, renumbered, an ancestor of the new `join/…`, so the merge base is still found. For a commit that comes after its branch has landed and on which nobody stands, name the landed one: `apply --branch X --landed OLDHEAD`. Tried with an invented `LIFE-117` on version 7 and version 8 merged on top: clean, and the line there once.

**Refreshing.** Run `plan` again when a branch has new commits; `plan --only BRANCH,…` refreshes those branches alone and leaves the entry of every other as it is. Starts of blocks never move once given; the ends (`reserved_to`) hold. It stops if the first own id of a branch has changed or a block is full; then give that branch a new and larger block behind the last one, by changing `start` and `reserved_to` in `id-plan.json` (only while it has not landed; a line that is added after the landing takes the next free id of its block, on the line itself). Its last lines name each dense number that moved: every not yet landed branch from there on has to be applied again, **parents before children**. After changing `renumber.py` itself, delete all `join/*` in the clone and apply everything again.

## What the script cannot do

- Counts in words and array sizes, places of loose numbers near "kind": printed under "To read by hand", up to 20 for each branch (`/tmp/claude-1000/s/932045526554/scratchpad/join/reports/<branch>.md`).
- Sections cited without a document in a file that belongs to several: printed.
- Short citations in the lanes' checkers with exactly three digits (`\d{3}`): they do not see `WORLD-1000` and above.
- Anything that is no number: names, meanings, versions.

## How much moves

Places are counted with those that a branch inherited from the one below it.

| Version | Branch | Own ids | Ids that move | Kinds, concerns, W, ranks that move | Places changed | To read |
|---|---|---|---|---|---|---|
| 6 | `v6-text` | 264 | 0 | 0 | 0 | 0 |
| year change | `year-change-text` | 122 | 83 | 0 | 198 | 0 |
| 7 | `v7-text` | 249 | 170 | 20 | 440 | 3 |
| 8 | `v8-text` | 208 | 126 | 7 | 756 | 6 |
| 9 | `v9-text` | 236 | 154 | 15 | 918 | 8 |
| 10 | `fop-text` | 209 | 154 | 15 | 587 | 3 |
| 11 | `v11-text` | 218 | 81 | 15 | 1068 | 16 |
| 12 | `v12-text` | 193 | 114 | 13 | 1084 | 7 |
| 13 | `v13-text` | 214 | 214 | 15 | 1059 | 15 |
| 14 | `v14-text` | 249 | 153 | 19 | 1430 | 15 |
| 15 | `pay-text` | 250 | 143 | 12 | 1183 | 14 |
| 16 | `rate-text` | 253 | 133 | 8 | 1178 | 10 |
| 17 | `standin2-text` | 221 | 138 | 13 | 417 | 4 |
| 18 | `openings-text` | 135 | 110 | 6 | 794 | 9 |
| 19 | `acq-text` | 174 | 117 | 11 | 1330 | 12 |
| 20 | `entry-text` | 109 | 52 | 8 | 1355 | 16 |
| 21 | `numbers-text` | 161 | 114 | 12 | 1594 | 17 |
| 22 | `statement-text` | 226 | 97 | 19 | 1116 | 13 |
| 23 | `cb-text` | 0 | 0 | 0 | 1426 | 26 |
| 24 | `changes-text` | 196 | 136 | 14 | 940 | 15 |
| | **all** | **3887** | **2289** | **222** | | |

The rows of 19, 22, 23 and 24 were made again on 1 January 2027 from the final heads (`aabfb6c0`, `eeabad44`, `89e4048e`, `495d6b45`); "places" and "to read" are of that run, the two columns before them of 30 December. Three rules blocks were too small and were made larger by hand in `id-plan.json` (`RULES-ACQUIRER` to 100, `RULES-PAGE` to 180, `RULES-CHANGE` to 110), and `RULES-CHARGEBACK` reserves to 190. All four were renumbered and verified in a scratch clone: no id twice, every citation as before.

## Shared facets: own ids → final ids (end of the block)

| Version | Branch | Head | ENGINE-OPS | ENGINE-TICK | ENGINE-SETTLE | ENGINE-RUN | WORLD | PROOF |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 6 | `v6-text` | `0228d4dd` | 79–99 → **79–99** (to 104) | 39–45 → **39–45** (to 50) | 89–92 → **89–92** (to 97) | 228–234 → **228–234** (to 239) | 465–538 → **465–538** (to 553) | 1318–1377 → **1318–1377** (to 1392) |
| year change | `year-change-text` | `79daa218` | — (105–110) | 46–50 → **51–55** (to 60) | — (98–110) | 235–253 → **240–258** (to 270) | 539–556 → **554–571** (to 590) | 1378–1430 → **1393–1445** (to 1450) |
| 7 | `v7-text` | `de7851bc`, landed as `adcabfd2` | 79–89 → **111–121** (to 130) | 39–43 → **61–65** (to 70) | 89–94 → **111–116** (to 130) | 228–235 → **271–278** (to 290) | 465–548 → **591–674** and 675–682 new (to 690) | 1318–1373 → **1451–1506** and 1507–1511 new (to 1530) |
| 8 | `v8-text` | `01e71e5e`, landed as `2734a70b` | 90–96 → **131–137** (to 150) | 44–52 → **71–79** (to 90) | 95–97 → **131–133** (to 140) | 236–239 → **291–294** (to 300) | 554–603 → **691–740** (to 760) | 1374–1426 → **1531–1583** (to 1600) |
| 9 | `v9-text` | `0a0e6de1`, landed as `53c60534` | 90–94 → **151–155** (to 160) | 44–49 → **91–96** (to 100) | 95–100 → **141–146** (to 160) | 236–243 → **301–308** (to 320) | 549–624 → **761–836** (to 850) | 1374–1429 → **1601–1656** (to 1680) |
| 10 | `fop-text` | `7d730d73`, landed as `861e6f14` | 100–122 → **161–183** (to 190) | 46 → **101** (to 110) | 93 → **161** (to 170) | 235–239 → **321–325** (to 330) | 536–601 → **851–916** (to 940) | 1376–1433 → **1681–1738** (to 1760) |
| 11 | `v11-text` | `d7646ce1`, landed as `19c2eed3` | 97–103 → **191–197** (to 210) | 53–58 → **111–116** (to 130) | 98–99 → **171–172** (to 180) | 240–246 → **331–337** (to 350) | 604–628 → **941–965** and 966–975 new (to 980) | 1427–1460 → **1761–1794** and 1795–1797 new (to 1810) |
| 12 | `v12-text` | `e80b6235`, landed as `ca2f423e` | 123–139 → **211–227** (to 240) | 47–48 → **131–132** (to 140) | 94 → **181** (to 190) | 240–244 → **351–355** (to 360) | 602–646 → **981–1025** (to 1040) | 1434–1479 → **1811–1856** (to 1880) |
| 13 | `v13-text` | `e26ff640`, landed as `c8c7624e` | 90–95 → **241–246** and 247 new (to 270) | 44–49 → **141–146** (to 160) | 95–101 → **191–197** (to 210) | 236–245 → **361–370** and 371 new (to 380) | 549–610 → **1041–1102** and 1103–1105 new (to 1140) | 1374–1426 → **1881–1933** (to 1960) |
| 14 | `v14-text` | `14b43681` | 95–99 → **271–275** (to 300) | 48–53 → **161–166** (to 180) | 101–106 → **211–216** (to 230) | 244–251 → **381–388** (to 400) | 624–706 → **1141–1223** (to 1240) | 1430–1495 → **1961–2026** (to 2040) |
| 15 | `pay-text` | `1e0409fd` | 97–104 → **301–308** (to 330) | 53–60 → **181–188** (to 200) | 98–101 → **231–234** (to 250) | 240–247 → **401–408** (to 420) | 604–679 → **1241–1316** (to 1340) | 1427–1480 → **2041–2094** (to 2120) |
| 16 | `rate-text` | `8a5eca49`, landed as `fdccdfd1` | 97–102 → **331–336** (to 350) | 53–61 → **201–209** (to 220) | 98–100 → **251–253** (to 260) | 240–246 → **421–427** (to 440) | 604–663 → **1341–1400**, 1401–1402 new (to 1420) | 1427–1480 → **2121–2174**, 2175 new (to 2190) |
| 17 | `standin2-text` | `16ac06d9`, landed as `77f79990` | 100–116 → **351–367** (to 380) | 46–49 → **221–224** (to 230) | 93–97 → **261–265** and 266 new (to 270) | 235–240 → **441–446** and 447–449 new (to 460) | 539–603 → **1421–1485** (to 1500) | 1378–1418 → **2191–2231** and 2232–2233 new (to 2250) |
| 18 | `openings-text` | `10ed4274` | 90–94 → **381–385** (to 390) | 44–50 → **231–237** (to 250) | 95–96 → **271–272** (to 280) | 236–238 → **461–463** (to 470) | 549–601 → **1501–1553** (to 1570) | 1374–1418 → **2251–2295** (to 2310) |
| 19 | `acq-text` | `aabfb6c0`, landed as `495191fe` | 95–100 → **391–396** (to 420) | 48–52 → **251–255** (to 270) | 101 → **281** (to 300) | 244–250 → **471–477** (to 490) | 624–673 → **1571–1620** (to 1670) | 1430–1479 → **2311–2360**, 2361 new (to 2390) |
| 20 | `entry-text` | `97918035`, landed as `8754e73d` | 140–150 → **421–431** (to 450) | 49 → **271** (to 290) | 95–98 → **301–304** (to 320) | 245–249 → **491–495** (to 510) | 645–679 → **1671–1705** (to 1770) | 1480–1527 → **2391–2438**, 2439 new (to 2470) |
| 21 | `numbers-text` | `98b5c0b0`, landed as `19c16cfe` | 140–143 → **451–454** (to 480) | — (291–310) | 95–109 → **321–335** (to 340) | 245–260 → **511–526** (to 530) | 645–678 → **1771–1804**, 1805 new (to 1870) | 1480–1538 → **2471–2529** (to 2550) |
| 22 | `statement-text` | `eeabad44` | 97–102 → **481–486** (to 500) | 53–56 → **311–314** (to 320) | 98–101 → **341–344** (to 350) | 240–245 → **531–536** (to 550) | 604–645 → **1871–1912** (to 1930) | 1427–1469 → **2551–2593** (to 2610) |
| 23 | `cb-text` (being written) | `89e4048e` | 104–107 → **501–504** (to 530) | 59–65 → **321–327** (to 340) | 100–101 → **351–352** (to 370) | 247–253 → **551–557** (to 570) | 629–656 → **1931–1958** (to 2030) | 1461–1497 → **2611–2647** (to 2690) |
| 24 | `changes-text` (being written) | `495d6b45` | 90–97 → **531–538** (to 560) | 44–48 → **341–345** (to 360) | 95–97 → **371–373** (to 390) | 236–243 → **571–578** (to 590) | 549–616 → **2031–2098** (to 2130) | 1374–1425 → **2691–2742** (to 2770) |

**Set aside: `PROOF-676` to `-699`.** The branches on which the versions are built add lines of their own, outside the blocks above: 676 is version 4's and 677 version 5's, and the numbers up to 699 are for the versions after them. No text on the line uses a number of this block, as a line or as a citation (looked for at `1da7f469` in `docs/` and `gym/`), and `renumber.py` gives none of them.

## Rules facets

| Version | Branch | Rules facet | Own ids | Final |
| --- | --- | --- | --- | --- |
| 6 | `v6-text` | `RULES-STANDIN` | 1–91 | 1–91 |
| 6.5 | `year-change-text` | `RULES-SWITCH` | 54–93 | 54–93 |
| 7 | `v7-text` | `RULES-LIFE` | 38–117 | 38–117, 118 and 119 new |
| 8 | `v8-text` | `RULES-INTEREST` | 1–82 | 1–82 |
| 9 | `v9-text` | `RULES-REFUND` | 1–83 | 1–83 (to 100) |
| 10 | `fop-text` | `RULES-FRONT` | 1–55 | 1–55 |
| 11 | `v11-text` | `RULES-DISP` | 1–154 | 1–154, and 155–168 new |
| 12 | `v12-text` | `RULES-TOKEN` | 1–80, without 36, 39, 74, 75 | the same (to 90) |
| 13 | `v13-text` | `RULES-LIFE` | 117–202 | 131–216 (moves), and 217 and 218 new |
| 14 | `v14-text` | `RULES-PAYOUT` | 1–134 | 1–134, and 135–149, 151 and 152 new; 150 was given and is gone (to 160) |
| 15 | `pay-text` | `RULES-PAY` | 1–186 | 1–186, and 187–192 and 194–219 new; 193 was given and is gone (to 220) |
| 16 | `rate-text` | `RULES-OFFER` | 1–121 | 1–121 without 32, and 122–136 new (to 170) |
| 17 | `standin2-text` | `RULES-STANDIN` | 92–178 | 92–178 and 179 new (to 190) |
| 18 | `openings-text` | `RULES-OPEN` | 1–32 | 1–32, and 33 new (to 80) |
| 19 | `acq-text` | `RULES-ACQUIRER` | 1–60 | 1–60 without 15 and 22, and 61–63 new (to 100) |
| 20 | `entry-text` | `RULES-ENTRY` | 1–64 | 1–64 (to 90) |
| 21 | `numbers-text` | `RULES-NUMBER` | 1–50 | 1–50 (to 90) |
| 22 | `statement-text` | `RULES-PAGE` | 1–140 | 1–140 |
| 23 | `cb-text` | `RULES-CHARGEBACK` | 1–147 | 1–147 |
| 24 | `changes-text` | `RULES-CHANGE` | 1–72 | 1–72 |

## Dense numbers and sections

| Version | Branch | Mutation kinds | Draw concerns | World properties | Ranks | D | X | P | engine § | world § | proof § | proof-specs § |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 6 | `v6-text` | 54–64 | 14–16 | 21 | 7 | 37 | 19 | — | — | — | — | 10 |
| 6.5 | `year-change-text` | — | — | 22 | — | — | 20 | — | — | — | — | 11 |
| 7 | `v7-text` | 54–68 → **65–79** | 14–15 → **17–18** | 21–22 → **23–24** | 7 → **8** | — | — | — | 11 | 15 | 17 | 10 → **12** |
| 8 | `v8-text` | 69–72 → **80–83** | 17–18 → **19–20** | 23 → **25** | — | — | — | — | 12 | 16 | 18 | 11 → **13** |
| 9 | `v9-text` | 69–79 → **84–94** | 16 → **21** | 23–24 → **26–27** | 8 → **9** | — | — | — | 12 → **13** | 16 → **17** | 18 → **19** | 11 → **14** |
| 10 | `fop-text` | 65–75 → **95–105** | 17–19 → **22–24** | 22 → **28** | — | 38 | — | 7 | 11 → **14** | 15 → **18** | 17 → **20** | — |
| 11 | `v11-text` | 73–82 → **106–115** | 19–21 → **25–27** | 24–25 → **29–30** | — | — | — | — | 13 → **15** | 17 → **19** | 19 → **21** | 12 → **16** |
| 12 | `v12-text` | 76–84 → **116–124** | 20–21 → **28–29** | 23 → **31** | 8 → **10** | 39 | — | — | 12 → **16** | 16 → **20** | 18 → **22** | — |
| 13 | `v13-text` | 69–79 → **125–135** | 16–18 → **30–32** | 23 → **32** | — | — | — | — | 12 → **17** | 16 → **21** | 18 → **23** | 11 → **18** |
| 14 | `v14-text` | 80–92 → **136–148** | 17–18 → **33–34** | 25–26 → **33–34** | 9–10 → **11–12** | — | — | — | 13 → **18** | 17 → **22** | 19 → **24** | 12 → **19** |
| 15 | `pay-text` | 73–82 → **149–158** | 19 → **35** | 24 → **35** | — | — | — | — | 13 → **19** | 17 → **23** | 19 → **25** | 12 → **20** |
| 16 | `rate-text` | 73–77 → **159–163** | 19–20 → **36–37** | 24 → **36** | — | — | — | — | 13 → **20** | 17 → **24** | 19 → **26** | 12 → **21** |
| 17 | `standin2-text` | 65–74 → **164–173** | 17 → **38** | 22 → **37** | 8 → **13** | — | — | — | 11 → **21** | 15 → **25** | 17 → **27** | — |
| 18 | `openings-text` | 69–72 → **174–177** | 16 → **39** | 23 → **38** | — | — | — | — | 12 → **22** | 16 → **26** | 18 → **28** | 11 → **23** |
| 19 | `acq-text` | 80–89 → **178–187** | — | 25 → **39** | — | — | — | — | 13 → **23** | 17 → **27** | 19 → **29** | 12 → **24** |
| 20 | `entry-text` | 85–90 → **188–193** | 22–23 → **40–41** | — | — | 40 | — | — | 13 → **24** | 17 → **28** | 19 → **30** | — |
| 21 | `numbers-text` | 85–93 → **194–202** | 22–23 → **42–43** | 24 → **40** | — | 40 → **41** | — | — | 13 → **25** | 17 → **29** | 19 → **31** | — |
| 22 | `statement-text` | 73–85 → **203–215** | 19–22 → **44–47** | 24 → **41** | 8 → **14** | — | — | — | 13 → **26** | 17 → **30** | 19 → **32** | — |
| 23 | `cb-text` | 83–94 → **216–227** | 22–24 → **48–50** | 26–27 → **42–43** | — | — | — | — | 14 → **27** | 18 → **31** | 20 → **33** | 13 → **28** |
| 24 | `changes-text` | 69–79 → **228–238** | 16 → **51** | 23 → **44** | 8 → **15** | — | — | — | 12 → **28** | 16 → **32** | 18 → **34** | 11 → **29** |

A dash in a dense column of a branch that is still being written means "nothing committed yet", not "none planned". When such a branch adds a kind or a concern, everything behind them that has not landed moves up; in the twenty minutes between two runs of `plan` this evening four branches got their first ones.

## Gaps that version 10 leaves

The fix round of `cc/fop-text` (`6f4a22e4`) took 24 lines out and gives their numbers to no other line:

- `ENGINE-OPS-107` to `-111` and `-114`, on the line `-168` to `-172` and `-175`;
- `RULES-FRONT-023`, `-024`, `-026` to `-029`, `-031` to `-037`, `-044`, `-045`, `-050`, `-052`, `-053`, on the line with the same numbers.

They stay empty. Measured at the heads that this folder's clone had at 21:14:

| Step | Branch | Head | What it has |
|---|---|---|---|
| 12 | `v12-text` | `e80b6235` | none of them, and it cites none (its earlier head `ace46660` had all 24) |
| 20 | `entry-text` | `b757be3c` | the same |
| 21 | `numbers-text` | `5bcffde6` | the same |
| 17 | `standin2-text` | `16ac06d9` | six lines **of its own** at `ENGINE-OPS-107` to `-111` and `-114`; they have nothing to do with version 10 and move with its own block |

For 20 and 21 the merge offers these lines as "deleted there, changed here". The deletion is right each time. Every citation of one of them then has to be read: the rule behind it is now `FRONT-025` with `-030` and `-038`, and `ENGINE-OPS-162` with `-167`. `joined_check.py` finds a citation that leads nowhere.

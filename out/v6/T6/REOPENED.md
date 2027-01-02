# Lines of `cc/v6` that went back to `[ ]`

This page lists 430 lines opened at the merge and, under "Opened after the reader's page", 5 more. 430 of the 2,451 lines that `cc/v5` (`e09a6038`) has as `[x]`. They were opened in one commit of their own, `cebabd99`, so the choice can be taken back whole or by class (`markers.py`, `reopened.txt`). On `cc/v6` 2,016 lines stay `[x]` and 4,212 are open, the 5 counted. Each opened line holds at versions 1 to 5 as it did: what is missing is the program and the evidence above 5.

**The rule.** A marked line goes back when its text requires something at a version that is not built: by a number (6 or above), by an end above 5 ("9 or lower", "lower than 15"), without an end ("3 or higher", "at every `R`"), or by a parameter, a record kind or a document section that only a later version has. It stays when it ends at 5 or below, or when the later version stands in it only as an exception ("unchanged but, where `R` is 13 or higher, ..."), because it then asks no more of the program than it did.

| Class | Lines | What it is | To take it back |
|---|---|---|---|
| reworded | 247 | the line's text names an unbuilt version, where version 5's had none, "or higher" or a list up to 5 | would be wrong: the text was changed for those versions |
| open-ended | 163 | text untouched by the merge, and it says "N or higher" | possible: these claimed it before the merge as well. Opened because the brief names them, and as the merges into version 5 did with lines whose tests stopped at the version before |
| edge | 20 | "none of 1 to 18, 20 and 21": the text treats 6 as known, the program refuses it. The tests have 0 and `u32::MAX` too, so the evidence is not gone, but each of them also asserts that 6 is refused | possible, same commit as W6 |

**First** is the lowest unbuilt version that the line claims, **up to** the last one. 418 lines claim version 6 and are version 6's to prove. 10 begin later (`7`, `11`, `13`, `15`) and two belong to the year change: version 6 has nothing to do there, and they stay open beyond it.

## A question for the coordinator: when does a line that goes beyond 6 close?

Of the 418 only 29 end at 6. The others go to 7, 14, 21 or have no end.

- **(a)** `[x]` means "proved at every version that is built". The line closes with version 6 and is opened again when 7 is built.
- **(b)** `[x]` means "proved at every version the text names". Then 389 lines stay open beyond version 6, most of them to the last version, and the count of open lines says little.

**Recommendation: (a)**, which is what versions 3 to 5 did in fact (`LIFE-011` was `[x]` at version 5 with "4 or higher"). Then this list is the work list of each version, made again by `classify.py` with the number raised. Cheaper to reverse is what stands now: open, with the list.

## Whose work

| Leaf | Lines | First proof at 6 comes from |
|---|---|---|
| ENGINE-OPS | 31 | E6 |
| ENGINE-RUN | 20 | E6 |
| ENGINE-SETTLE | 11 | E6 |
| ENGINE-TICK | 14 | E6 |
| PROOF | 57 | J6a (command line, `report`, `run`), C6 (checker), X6 (`compare`, oracle cases) |
| RULES-AUTH | 10 | O6 and E6, each for its program; closed where both are joined (J6a) |
| RULES-INV | 16 | C6 (the checker at 6), O6 for the table |
| RULES-LIFE | 28 | O6 and E6, each for its program; closed where both are joined (J6a) |
| RULES-LIMIT | 36 | O6 and E6, each for its program; closed where both are joined (J6a) |
| RULES-SETTLE | 34 | O6 and E6, each for its program; closed where both are joined (J6a) |
| RULES-STMT | 28 | O6 and E6, each for its program; closed where both are joined (J6a) |
| RULES-WIRE | 34 | O6 and E6, each for its program; closed where both are joined (J6a) |
| WORLD | 111 | G6 |

Most of them need no new code: the same test one version higher. What is new is in the lines whose counterpart at 6 the line added.

## Not opened, but false for a time

W6 makes the program take a manifest of version 6, and the checker follows 6 only from C6 on. In between it evaluates nothing at 6, so lines that say without a version what the checker does are not met there. When version 5 was merged these were opened; here they stay `[x]`, because today no program takes a version 6 stream:

`PROOF-183` to `-187`, `-189` to `-193`, `-545`, `-559`, `-702`, `-1013`, `-188`; `INV-001`, `-005` to `-007`, `-012`, `-015`, `-018`, `-029`.

**Recommendation:** whoever joins E6 before C6 (J6a) opens them, and C6 closes them.

## The lines

| Line | Class | First | Up to | Why |
|---|---|---|---|---|
| LIFE-001 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-003 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-004 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-007 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-008 | reworded | 6 | 12 | its versions now end at 12 |
| LIFE-009 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-010 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-011 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-012 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-013 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-014 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-015 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-016 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-017 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-018 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-019 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-020 | reworded | 6 | no end | "N or higher" without an end, or "at every `R`" |
| LIFE-021 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-022 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-023 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-024 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIFE-025 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-026 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-028 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-029 | reworded | 6 | 12 | its versions now end at 12 |
| LIFE-030 | reworded | 6 | 6 | its versions now end at 6 |
| LIFE-032 | reworded | 6 | 12 | its versions now end at 12 |
| LIFE-033 | reworded | 6 | 12 | its versions now end at 12 |
| LIMIT-003 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-004 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-005 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-007 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-008 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-009 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-010 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-015 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-016 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-017 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-018 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-019 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-020 | reworded | 6 | no end | "N or higher" without an end, or "at every `R`" |
| LIMIT-021 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-022 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-023 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-024 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-025 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-026 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-027 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-028 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-029 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-030 | reworded | 6 | no end | "N or higher" without an end, or "at every `R`" |
| LIMIT-031 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-033 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-034 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-035 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-038 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-039 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-040 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-041 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-043 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-044 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-045 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-046 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| LIMIT-047 | reworded | 6 | no end | "N or higher" without an end, or "at every `R`" |
| WIRE-007 | reworded | 6 | 8 | its versions now end at 8 |
| WIRE-013 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WIRE-016 | reworded | 11 | see text | names two fields of the DISPUTE slot |
| WIRE-017 | reworded | 6 | 10 | its versions now end at 10 |
| WIRE-023 | reworded | 6 | see text | names version 6 or later for a part of what it says |
| WIRE-030 | reworded | 6 | 8 | its versions now end at 8 |
| WIRE-038 | reworded | 6 | 6 | its versions now end at 6 |
| WIRE-039 | reworded | 6 | 7 | its versions now end at 7 |
| WIRE-074 | reworded | 6 | 11 | its versions now end at 11 |
| WIRE-076 | reworded | 6 | 7 | its versions now end at 7 |
| WIRE-083 | reworded | 7 | no end | accepts the parts, rates, kinds and presentations of 7, 8, 10 and 13 |
| WIRE-084 | reworded | 7 | no end | names the record kind `REVERSAL` |
| WIRE-085 | reworded | 7 | no end | names the record kind `REVERSAL` |
| WIRE-102 | reworded | 6 | 16 | its versions now end at 16 |
| WIRE-104 | reworded | 6 | 7 | its versions now end at 7 |
| WIRE-105 | reworded | 6 | 7 | its versions now end at 7 |
| WIRE-106 | reworded | 6 | 9 | its versions now end at 9 |
| WIRE-114 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WIRE-115 | reworded | 7 | no end | names the record kind `REVERSAL` |
| WIRE-124 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WIRE-126 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-127 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-128 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WIRE-130 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-131 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-132 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-133 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WIRE-134 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-139 | reworded | 6 | 7 | its versions now end at 7 |
| WIRE-141 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WIRE-142 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WIRE-143 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WIRE-148 | reworded | 6 | 14 | its versions now end at 14 |
| WIRE-149 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-042 | reworded | 6 | 6 | its versions now end at 6 |
| AUTH-046 | reworded | 6 | 6 | its versions now end at 6 |
| AUTH-049 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-050 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-053 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-055 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-056 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-057 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-073 | reworded | 6 | 14 | its versions now end at 14 |
| AUTH-074 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-009 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-017 | reworded | 6 | 16 | its versions now end at 16 |
| SETTLE-018 | reworded | 6 | 16 | its versions now end at 16 |
| SETTLE-031 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-036 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-037 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-038 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-039 | reworded | 6 | 12 | its versions now end at 12 |
| SETTLE-040 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-046 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-047 | reworded | 6 | 6 | its versions now end at 6 |
| SETTLE-049 | reworded | 6 | 8 | its versions now end at 8 |
| SETTLE-050 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-056 | reworded | 6 | 12 | its versions now end at 12 |
| SETTLE-057 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-058 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-060 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-061 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-062 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-063 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-064 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-065 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-066 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-069 | reworded | 6 | 8 | its versions now end at 8 |
| SETTLE-070 | reworded | 6 | 8 | its versions now end at 8 |
| SETTLE-071 | reworded | 6 | 8 | its versions now end at 8 |
| SETTLE-072 | reworded | 6 | 8 | its versions now end at 8 |
| SETTLE-073 | reworded | 6 | 10 | its versions now end at 10 |
| SETTLE-074 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-075 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-076 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-091 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| SETTLE-092 | reworded | 6 | 14 | its versions now end at 14 |
| SETTLE-093 | reworded | 6 | 14 | its versions now end at 14 |
| STMT-005 | reworded | 6 | 17 | its versions now end at 17 |
| STMT-008 | reworded | 6 | 17 | its versions now end at 17 |
| STMT-015 | reworded | 6 | 7 | its versions now end at 7 |
| STMT-020 | reworded | 6 | 7 | its versions now end at 7 |
| STMT-027 | reworded | 6 | 6 | its versions now end at 6 |
| STMT-036 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-037 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-040 | reworded | 6 | 7 | its versions now end at 7 |
| STMT-041 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-042 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-043 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-044 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-045 | reworded | 6 | 8 | its versions now end at 8 |
| STMT-046 | reworded | 6 | 10 | its versions now end at 10 |
| STMT-047 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-048 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-049 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-050 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-052 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-057 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-058 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-059 | reworded | 6 | 7 | its versions now end at 7 |
| STMT-060 | reworded | 6 | 7 | its versions now end at 7 |
| STMT-061 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-062 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-063 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-064 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| STMT-103 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| INV-002 | reworded | 6 | 7 | its versions now end at 7 |
| INV-003 | reworded | 6 | 7 | its versions now end at 7 |
| INV-004 | reworded | 6 | 8 | its versions now end at 8 |
| INV-009 | reworded | 6 | 6 | its versions now end at 6 |
| INV-013 | reworded | 6 | 7 | its versions now end at 7 |
| INV-014 | reworded | 6 | 14 | its versions now end at 14 |
| INV-019 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| INV-020 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| INV-021 | reworded | 6 | 14 | its versions now end at 14 |
| INV-030 | reworded | 6 | 7 | its versions now end at 7 |
| INV-031 | reworded | 6 | 7 | its versions now end at 7 |
| INV-032 | reworded | 6 | 14 | its versions now end at 14 |
| INV-033 | reworded | 6 | 14 | its versions now end at 14 |
| INV-034 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| INV-036 | reworded | 6 | 8 | its versions now end at 8 |
| INV-037 | reworded | 6 | 8 | its versions now end at 8 |
| OPS-003 | reworded | 6 | 9 | its versions now end at 9 |
| OPS-004 | reworded | 6 | 11 | its versions now end at 11 |
| OPS-005 | reworded | 6 | 11 | its versions now end at 11 |
| OPS-006 | open-ended | 6 | see text | the checks "for the run's `R`", so at every one; §3.4 has those of the later kinds |
| OPS-007 | open-ended | 6 | see text | the checks "for the run's `R`", so at every one; §3.4 has those of the later kinds |
| OPS-008 | reworded | 6 | 9 | its versions now end at 9 |
| OPS-013 | reworded | 6 | 19 | its versions now end at 19 |
| OPS-016 | reworded | 6 | 7 | its versions now end at 7 |
| OPS-021 | reworded | 6 | 6 | its versions now end at 6 |
| OPS-025 | reworded | 6 | 11 | its versions now end at 11 |
| OPS-026 | reworded | 6 | 11 | its versions now end at 11 |
| OPS-028 | reworded | 6 | 9 | its versions now end at 9 |
| OPS-030 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-039 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-041 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-042 | open-ended | 6 | no end | says "at every `R`" |
| OPS-043 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-045 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-046 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-047 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-048 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-049 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-051 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-052 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-053 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-054 | reworded | 6 | 14 | its versions now end at 14 |
| OPS-056 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| OPS-070 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| OPS-072 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| OPS-073 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| OPS-074 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| TICK-015 | reworded | 6 | no end | says "at every `R`" |
| TICK-020 | reworded | 6 | 14 | its versions now end at 14 |
| TICK-021 | reworded | 6 | 14 | its versions now end at 14 |
| TICK-022 | reworded | 6 | 7 | its versions now end at 7 |
| TICK-023 | reworded | 6 | 14 | its versions now end at 14 |
| TICK-026 | reworded | 6 | 8 | its versions now end at 8 |
| TICK-027 | reworded | 6 | 8 | its versions now end at 8 |
| TICK-028 | reworded | 6 | 7 | its versions now end at 7 |
| TICK-029 | reworded | 6 | 14 | its versions now end at 14 |
| TICK-030 | reworded | 6 | 14 | its versions now end at 14 |
| TICK-032 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| TICK-033 | reworded | 6 | 12 | its versions now end at 12 |
| TICK-035 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| TICK-037 | reworded | 6 | 17 | says "at every `R`" |
| ENGINE-SETTLE-070 | reworded | 6 | 12 | its versions now end at 12 |
| ENGINE-SETTLE-076 | reworded | 6 | 12 | its versions now end at 12 |
| ENGINE-SETTLE-078 | reworded | 6 | 20 | its versions now end at 20 |
| ENGINE-SETTLE-080 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| ENGINE-SETTLE-081 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| ENGINE-SETTLE-082 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| ENGINE-SETTLE-083 | reworded | 6 | 14 | its versions now end at 14 |
| ENGINE-SETTLE-084 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| ENGINE-SETTLE-085 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| ENGINE-SETTLE-087 | reworded | 6 | 12 | its versions now end at 12 |
| ENGINE-SETTLE-088 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-004 | reworded | 6 | see text | names the four stand-in parameters and those of 9 and 14 |
| RUN-036 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| RUN-045 | reworded | year change | see text | four checks of a successor manifest stand in the order |
| RUN-069 | reworded | 6 | 20 | its versions now end at 20 |
| RUN-121 | reworded | 6 | 20 | its versions now end at 20 |
| RUN-129 | reworded | 6 | 20 | its versions now end at 20 |
| RUN-144 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| RUN-145 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| RUN-146 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| RUN-148 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| RUN-200 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-201 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-202 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-205 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-206 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-207 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-209 | open-ended | 6 | see text | "N or higher" without an end; text as on version 5 |
| RUN-210 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-225 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| RUN-226 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-005 | reworded | 6 | see text | names the sections of the settings of versions 6 to 17 (from §2.8 on) |
| WORLD-007 | reworded | 6 | 14 | its versions now end at 14 |
| WORLD-010 | reworded | 13 | see text | another count of requests from 13 on |
| WORLD-011 | reworded | 13 | see text | another count of requests from 13 on |
| WORLD-028 | reworded | 6 | 17 | its versions now end at 17 |
| WORLD-029 | reworded | 6 | 17 | its versions now end at 17 |
| WORLD-056 | reworded | 6 | 6 | its versions now end at 6 |
| WORLD-060 | reworded | 6 | 6 | its versions now end at 6 |
| WORLD-061 | reworded | 6 | 6 | its versions now end at 6 |
| WORLD-062 | reworded | 6 | 6 | its versions now end at 6 |
| WORLD-063 | reworded | 6 | 6 | its versions now end at 6 |
| WORLD-068 | reworded | 7 | see text | numbers the messages of reversals, refunds, payout requests and take-backs |
| WORLD-085 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-088 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-091 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-100 | reworded | 6 | 8 | its versions now end at 8 |
| WORLD-109 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-120 | reworded | 6 | 17 | its versions now end at 17 |
| WORLD-132 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-150 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-151 | reworded | 6 | 17 | its versions now end at 17 |
| WORLD-164 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-165 | reworded | 6 | 14 | its versions now end at 14 |
| WORLD-194 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-202 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-216 | reworded | 6 | see text | names the sections of the settings of versions 6 to 17 (from §2.8 on) |
| WORLD-243 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-244 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-245 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-251 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-252 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-253 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-256 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-257 | reworded | 6 | 7 | its versions now end at 7 |
| WORLD-258 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-259 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-260 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-261 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-262 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-263 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-264 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-265 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-266 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-267 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-268 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-269 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-270 | reworded | 6 | 14 | its versions now end at 14 |
| WORLD-271 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-272 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-273 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-276 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-277 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-279 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-280 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-281 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-282 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-283 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-284 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-285 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-287 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-289 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-295 | reworded | 6 | 14 | its versions now end at 14 |
| WORLD-301 | reworded | 15 | see text | another field differs at 15 |
| WORLD-303 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-304 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-305 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-312 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-313 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-325 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-344 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-345 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-346 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-349 | open-ended | 6 | see text | "N or higher" without an end; text as on version 5 |
| WORLD-358 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-360 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-361 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-364 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-374 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-375 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-376 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-377 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-378 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-379 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-381 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-382 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-384 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-385 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-386 | reworded | 6 | 6 | its versions now end at 6 |
| WORLD-387 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-388 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-390 | reworded | 7 | 7 | holds at 7 as well |
| WORLD-394 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-409 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| WORLD-410 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-411 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-412 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-414 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-415 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-416 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-417 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-418 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| WORLD-419 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-423 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-424 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-426 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-427 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-429 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-437 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-438 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-445 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| WORLD-447 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| PROOF-004 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-050 | reworded | 6 | 20 | its versions now end at 20 |
| PROOF-083 | reworded | 6 | 20 | its versions now end at 20 |
| PROOF-088 | reworded | 6 | 20 | its versions now end at 20 |
| PROOF-174 | reworded | year change | see text | the image `PROOF-1405` names is one of a changed year of two manifests |
| PROOF-175 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-176 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-182 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-206 | reworded | 6 | no end | "N or higher" without an end, or "at every `R`" |
| PROOF-397 | reworded | 6 | see text | P6 is now the latency of stand-in decisions of `standin` at version 6 |
| PROOF-435 | reworded | 6 | 20 | its versions now end at 20 |
| PROOF-575 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| PROOF-577 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| PROOF-579 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-580 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-582 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-583 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-584 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-585 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-586 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-587 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-588 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-589 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-590 | open-ended | 6 | see text | "N or higher" without an end; text as on version 5 |
| PROOF-591 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-597 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| PROOF-639 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-642 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-644 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-646 | reworded | 6 | 21 | lists the versions one by one up to 21 |
| PROOF-666 | edge | 6 | 21 | draws the border between known and unknown versions, text at 21, program at 5 |
| PROOF-1052 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1053 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1055 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1056 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-1065 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1067 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1068 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1170 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1171 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-1174 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-1177 | reworded | 6 | 14 | its versions now end at 14 |
| PROOF-1194 | reworded | 6 | 12 | its versions now end at 12 |
| PROOF-1196 | reworded | 6 | 7 | its versions now end at 7 |
| PROOF-1197 | reworded | 6 | no end | "N or higher" without an end, or "at every `R`" |
| PROOF-1198 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1200 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1205 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1234 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1240 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1242 | reworded | 6 | 7 | its versions now end at 7 |
| PROOF-1243 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1253 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1270 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1271 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1272 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |
| PROOF-1278 | open-ended | 6 | no end | "N or higher" without an end; text as on version 5 |

`SETTLE-`, `STMT-`, `AUTH-`, `WIRE-`, `INV-`, `LIFE-` and `LIMIT-` are of the rules leaf; `ENGINE-SETTLE-` is written out.

## Opened after the reader's page

Five lines, commit `b1d502ea`. They are in `reopened.txt` too, with the class `reader`; the tables above count the 430 alone.

| Line | First | Up to | Why |
|---|---|---|---|
| RULES-AUTH-052 | 6 | no end | says "`R` >= 2" without an end |
| RULES-AUTH-054 | 6 | no end | says "`R` >= 2" without an end |
| ENGINE-RUN-137 | year change | see text | step 4 of `engine-design.md` §5.4 passes a successor manifest with its `first.manifest`, also in a year from 4 to 5; the program refuses `format` 2 |
| ENGINE-RUN-222 | year change | see text | the same, over the steps 1 to 8 |
| PROOF-573 | year change | see text | §5.3 gives `first.manifest` as a file of a run directory; `export --out` does not protect it |

The two rules lines are for O6 and E6. The other three are for the year change; version 6 has nothing to prove there.

## Reworded and still `[x]`

55 end at version 5 or below, or hold for the versions before the named ones ("none of 5, 6, ..." are 1 to 4; their tests use 6 as one of the others, so W6 has to change them):

`ENGINE-OPS-010`, `ENGINE-OPS-014`, `ENGINE-OPS-015`, `ENGINE-OPS-018`, `ENGINE-OPS-069`, `ENGINE-OPS-071`, `ENGINE-OPS-077`, `ENGINE-RUN-211`, `ENGINE-RUN-213`, `ENGINE-RUN-214`, `ENGINE-RUN-224`, `ENGINE-SETTLE-086`, `ENGINE-TICK-001`, `ENGINE-TICK-031`, `ENGINE-TICK-036`, `ENGINE-TICK-038`, `RULES-INV-008`, `RULES-INV-010`, `RULES-INV-016`, `RULES-INV-017`, `RULES-LIFE-027`, `RULES-LIFE-031`, `RULES-LIFE-034`, `RULES-LIFE-037`, `RULES-LIMIT-006`, `RULES-LIMIT-012`, `RULES-LIMIT-013`, `RULES-LIMIT-014`, `RULES-LIMIT-032`, `RULES-LIMIT-036`, `RULES-LIMIT-037`, `RULES-LIMIT-042`, `RULES-LIMIT-048`, `RULES-SETTLE-026`, `RULES-SETTLE-027`, `RULES-WIRE-040`, `RULES-WIRE-082`, `RULES-WIRE-096`, `RULES-WIRE-110`, `WORLD-059`, `WORLD-113`, `WORLD-121`, `WORLD-127`, `WORLD-128`, `WORLD-171`, `WORLD-191`, `WORLD-223`, `WORLD-225`, `WORLD-278`, `WORLD-286`, `WORLD-359`, `WORLD-383`, `WORLD-389`, `WORLD-425`, `WORLD-439`

50 got an exception or the word "ordinary" and ask no more than before:

`ENGINE-OPS-011`, `ENGINE-OPS-020`, `ENGINE-OPS-023`, `ENGINE-OPS-062`, `ENGINE-OPS-063`, `ENGINE-OPS-064`, `ENGINE-RUN-054`, `ENGINE-RUN-056`, `ENGINE-RUN-071`, `ENGINE-TICK-003`, `ENGINE-TICK-004`, `ENGINE-TICK-014`, `PROOF-056`, `PROOF-057`, `PROOF-061`, `PROOF-065`, `PROOF-1021`, `PROOF-186`, `PROOF-194`, `PROOF-195`, `PROOF-221`, `PROOF-425`, `PROOF-427`, `PROOF-429`, `PROOF-537`, `PROOF-754`, `PROOF-983`, `PROOF-994`, `PROOF-995`, `RULES-AUTH-010`, `RULES-AUTH-029`, `RULES-AUTH-033`, `RULES-AUTH-039`, `RULES-INV-023`, `RULES-SETTLE-005`, `RULES-SETTLE-042`, `RULES-SETTLE-044`, `RULES-STMT-025`, `RULES-WIRE-020`, `RULES-WIRE-072`, `RULES-WIRE-073`, `RULES-WIRE-078`, `WORLD-053`, `WORLD-054`, `WORLD-055`, `WORLD-124`, `WORLD-212`, `WORLD-214`, `WORLD-222`, `WORLD-237`

Doubtful among these, for the reader: `WIRE-020` (names kinds 7, 12 and 14 as not summed), `ENGINE-OPS-062` to `-064` (`card.limit` beside later kinds), `INV-023`, `STMT-025` (reworded throughout, the same at one clearing an approval), `PROOF-186` (its part without a version also speaks at 6).

## Marked lines that defer to a changed section

74 lines that stay `[x]` name no later version but refer to a section of a design page to which the merge added text (`cites.txt`). I read the lines (not their sections) of about 40 that defer to the proof, world and engine pages: each names its own rows, kinds, set or version, or is about a file at hand. Of those that defer to `rules-design.md`, `ENGINE-OPS-006` and `-007` were opened (they name the checks for "the run's `R`"); the others bound their versions or carry an exception, or speak of no version (`ENGINE-RUN-002`, `-038`, `-050` and `-098`: what the section derives from the parameters, to which the merge added slots of later versions).

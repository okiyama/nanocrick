# INSPECT working notes (verdict pending)
started 2026-12-28T23:41:29-05:00
- ids: 2436, none twice, none lost, only 573 and 994 differ from both sides; markers all have code+test @spec.
- crates/conformance diff empty. Gate logs match claims. Red log matches (12 cases, 3 names).
- B-102 reproduced exactly (65, FOREIGN-FILE; by-hand removal lets run go on).
- FOUND: proof-design.md:299 "every command that reads this file refuses it ... with CARD-E-CHANGED" (also 218, 1514) contradicts :155 and PROOF-994; ran: changed + both images bad -> export/check/report NC-E-SAVEPOINT-INVALID 65; no image -> 66.

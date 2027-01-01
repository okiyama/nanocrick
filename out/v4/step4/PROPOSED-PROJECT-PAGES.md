# Project pages that version 4 made stale: proposed text

For Julian to decide. Nothing here is applied. The pages are read at `21c5b716`; line numbers are of that commit.

I searched every `.md` file outside `gym/card-year/` and `docs/intent/gym/card-year/` for the card year, its packages and "rules version". Two places are stale, one is incomplete, the rest is still true.

## 1. `docs/high-level-design.md`, line 48, the row **P7 Card year**: stale

It calls all of areas 5 (the life of an approval) and 6 (interest and fees) gaps. The late fee of area 6 landed with version 3 and expiry, the first part of area 5, with version 4. Part 1 was already stale at version 3.

Now, in the last column:

> areas 1 and 2 of its landing order implemented and attacked: one month of authorization, clearing and statements, then payments with a minimum payment; of area 3 the year 2028 runs for 1,000 accounts and is attacked under one schedule of 100 kills, growth in accounts is a gap; areas 4 to 10 (stand-in, the life of an approval, interest and fees, a rule added mid-year, disputes, tokens, the front of the path) are gaps

Proposed:

> areas 1 and 2 of its landing order implemented and attacked: one month of authorization, clearing and statements, then payments with a minimum payment; of area 3 the year 2028 runs for 1,000 accounts and is attacked under one schedule of 100 kills, growth in accounts is a gap; of area 5 the expiry of an uncleared approval is implemented and attacked, reversal and clearing in parts are gaps; of area 6 the late fee is implemented and attacked, interest and other fees are gaps; area 4 and areas 7 to 10 (stand-in, a rule added mid-year, disputes, tokens, the front of the path) are gaps

## 2. `docs/intent/gym/hld-gym.md`, line 20, the row **Card Year**: stale for the same reason

Now, in the column on the state:

> areas 1 and 2 of its landing order and the year 2028 for 1,000 accounts implemented and attacked; growth in accounts and areas 4 to 10 are gaps (HLD P7 Card year)

Proposed:

> areas 1 and 2 of its landing order, the year 2028 for 1,000 accounts, the expiry of an uncleared approval (area 5) and the late fee (area 6) implemented and attacked; growth in accounts, the rest of areas 5 and 6, area 4 and areas 7 to 10 are gaps (HLD P7 Card year)

## 3. `README.md` of the repository, line 109: true, but incomplete since version 2

Optional. Now:

> `gym/card-year` runs synthetic US credit card accounts through the payment path in one process on nanocrick: authorization, the issuer's decision, clearing and monthly statements, from a seeded stream that can be replayed.

Proposed:

> `gym/card-year` runs synthetic US credit card accounts through the payment path in one process on nanocrick: authorization, the issuer's decision, the expiry of a hold that is never cleared, clearing, payments, late fees and monthly statements, from a seeded stream that can be replayed.

## Looked at and left

- **`AGENTS.md`, line 88** (the card-year gate): the release run of `settle` is already in it on this line, as Julian agreed on 30 December. It reaches `main` with the merge.
- **`AGENTS.md`, line 16** (the segment table): names no rules version and no area, and is true.
- **`docs/high-level-design.md`, line 36**: describes the whole intended path, stand-in, disputes and tokens included, as what the card year "is". The table in line 48 says what of it exists. That is as it was before version 4.
- **`docs/intent/core/runtime/runtime-design.md`, line 370**: about the settlement's index. Version 4 adds no memory to the handler.

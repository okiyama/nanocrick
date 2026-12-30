# Rules version 3: what is settled, for every lane

Source of each item is named. "Julian" means ruled by him (`out/rulings/RULINGS-LIST.md`, accepted whole on 28 December 2026). "Working" means: recommended in `out/v3/PLAN.md` §6, put to Julian on 28 December, not objected to, and taken by the coordinator as the reading to build on. A working item is to be built so that it stays cheap to reverse, and is listed for Julian again when version 3 is handed over.

## The two fold-ins (Julian)

1. **An overtaken payment is credited** when at most five numbers have overtaken it (`decisions/regulation-z-gaps.md`, gap 1). It joins version 3 and gets no version of its own.
2. **The statement text names the possible late fee** from version 3 on.

## How they are read (working)

1. A fee stands when a payment that would have prevented it arrives late: the payment is credited on arrival, in the window in which it arrives, and no fee or past-due mark set before is taken back.
2. "Overtaken by more than five" counts payment numbers, not payments. A payment numbered 10 is lost once number 16 has been taken, even if 11 to 15 never came. It is lost without a dead letter.
3. The phrase `, late fee up to <cents>` stands on every statement of version 3, also one whose minimum payment is 0. `<cents>` is the higher of the two fee parameters, computed, since the rules set no order between them.
4. Version 3 arrives on the card-year line as one merge at the end, from the side branch `cc/v3`.
5. Version 3 has no committed golden texts (PROOF-639). A test over a worked example holds the exact statement line.

## Technical, settled by the coordinator

- The five bits (bits 43 to 47 of the `u48` at LEDGER byte 32) have their own name, `payments_owed`. The low 43 bits keep the name `payments_window`.
- The vectors of the five sketch areas (`origin/claude/sk-*`) are remade only when an area is built.
- No pinned value of rules version 1 or 2 may change at any step: ingress hashes, identities, manifest texts, run digests, the texts under `fixtures/golden`, `fixtures/hostile` and `fixtures/payments`. A lane that would have to change one stops and reports.
- The oracle's author (lane L3a) works from the rules text and the requirement lines alone. That author must not be given `PLAN.md` §3.1, `five-bits-model.py`, the operators' code, or any description of how the pipeline computes the five bits.

## Requirement numbers

Lanes run side by side, so ids are reserved:

| Family | Reserved |
|---|---|
| `NC-GYM-CARD-PROOF-` 1154 to 1159 | lane `cc/land-fix-export` |
| `NC-GYM-CARD-PROOF-` 1160 to 1169 | lane `cc/b072-followup` |
| `NC-GYM-CARD-PROOF-` 1170 and up | version 3 (`cc/v3` and its lanes) |
| every other family (WIRE, AUTH, SETTLE, STMT, INV, OPS, TICK, WORLD, ENGINE) | version 3 takes the next free number on `cc/v3` |

Break numbers in `BREAKS.md`: B-102 and B-103 are taken. A version 3 lane that finds a break writes the full entry into its report and does not number it; the coordinator numbers it.

## Known fault of `cc/v3` before version 3's code exists

Found by the inspection of the merge (`out/v3/L1/INSPECT.md`, other finding 1): on `cc/v3` at `b5b6ad75` a hand-made manifest of rules version 3 without the payment or fee lines is run as version 1 (exit 0; `check` reports 0 violations; only `compare` fails), where the line refused it with 65. The world lane (L3c) repairs it, failing test first, and writes the `BREAKS.md` entry; the coordinator has reserved **B-104** for it. `cc/v3` does not go to the card-year line before this is closed.

## Added 29 December: the mutation seed of `hostile-fees` (working)

Under mutation seed 1 the fixture `hostile-fees` holds five payments taken out of turn and none lost by more than five, so the floor of PROOF-1186 does not hold while PROOF-1085 names seed 1. The floor stands and the seed gives way: `hostile-fees` is made under mutation seed 3 (4 near, 2 far by the comparison lane's count). Every other mutated fixture keeps seed 1. For Julian to see.

## Added 30 December: the five-minute limit of the `fast` tier (open, for Julian)

Proof design section 15 limits the tier `fast` to 5 minutes on the reference machine. The attacks lane (L5) reports that the
card-year leg takes about 14 minutes on the laptop (i7-1255U, other lanes compiling beside it), and that it already did at
`80e9dedc`; its own additions cost about 10 s. Longest test programs: `proof-sim` 218 s, `proof-matrix` 128 s,
`proof-errors` 103 s. Nothing was moved and the text is unchanged.

Working position: no change now. The limit is stated for the reference machine, and these times were taken on another
machine under load. Measure the leg on the main PC, alone, at the handoff; then either the row "Fast" changes or work of
those three programs moves to `release`. This is one of the things to rerun on the second machine.

Seven smaller text points of the same lane (proof design sections 5.5, 11.2, 11.4, 13, 13.2) are in
`out/v3/L5/FOR-INSPECTOR.md` under "Text"; they go to the closing lane (L6).

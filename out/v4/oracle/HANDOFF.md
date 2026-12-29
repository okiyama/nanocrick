# Version 4, the oracle: what the coordinator hands over

This page and `out/v4/RULINGS-V4.md` are the only files of the notes directory the oracle's author reads. Everything else under `out/v4/` and `out/v3/` is closed to this lane, because the oracle has to stay independent of the pipeline and of the models other people wrote. For the same reason the lane does not open `gym/card-year/third-model/**`, `gym/card-year/src/**`, the engine leaf (`docs/intent/gym/card-year/engine/**`) or the proof design; of `proof-specs.md` it reads only the lines on `nc-gym-card-oracle`'s own interface.

## Where the oracle stands

The oracle (`gym/card-year/oracle`, package `nc-gym-card-oracle`, no dependencies) follows rules versions 1, 2 and 3. At version 3 it was judged against a Python model written from the rules text alone: no difference on 9,376 streams. Its tests: 238 passed.

## What the rules text has gained

Rules version 4: an approval expires. The text is `docs/intent/gym/card-year/rules/approval-life-design.md`, `approval-life-specs.md` (facet `LIFE`) and `approval-life-examples.md` (34 worked examples, every value stated), with the bounds that `rules-design.md` and `rules-specs.md` gained. It was inspected by an independent model and found fit to build on. The run parameter is `HOLD_DAYS`; `Model::new` takes it where `R` is 4 or higher (PROOF-206 and the lines beside it in `proof-specs.md`).

Points the inspection found easy to get wrong while still passing most examples; the examples named catch them:

- the term is compared with the settlement step's own second, not with the end of the closed day (L31);
- more than one approval of an account can expire in one step (L31);
- `settled_s` of an expired approval (L1, L10, L31);
- a clearing after expiry is posted in full and counted (L5), and keeps `settled_s` (L5).

## What is asked

1. Tests first, each citing its line, each seen failing for the stated reason before the code; keep the log of the red run. Every worked example L1 to L32 and X1, X2 as a test with every stated value; tests for each LIFE line the oracle can hold; versions 1 to 3 at `HOLD_DAYS` of any value give what they gave (byte equality with the oracle of the base on random streams; keep the harness).
2. Code in `gym/card-year/oracle` only.
3. Plants: at least 16 wrong versions of the new code, the four points above among them; each must turn a test red. A control run without a plant.
4. Tests for an unknown rules version use 4 today; they move to 5.
5. Where the text is silent or contradicts itself, do not decide quietly: write the reading you took and the stream on which the readings differ.

Requirement lines of the rules leaf are marked `[x]` by the pipeline lane, not here; the oracle lane changes no marker and no document.

# Lanes and agents (rewritten 02:47:20 CST host clock)

Heads: integration `cc/card-year` 2722427 (pushed); side `cc/card-year-pay` b7b12c5 (pushed at eea701e).
Fix rounds are based on the side branch from 02:45 on.

## Running or owed
| What | Agent | Branch / worktree | Due | Then |
|---|---|---|---|---|
| measure fix round (B1, B2, N1-N8) | a0b40d3bfbd0acf90 | cc/pay-measure2, nanocrick-pay-measure2 | 03:50 | repeat the inspector's two tests myself, merge |
| PROOF-757 digest pins (Sonnet) | a9e58302ffa7ee5ad | cc/pay-fix-pin, nanocrick-pay-fix-pin | 03:10 | merge |
| payment mutants, real run of 52 | a5ad976a233c16ba7 | cc/pay-proof-evidence, nanocrick-cy-proof-evidence | 03:40 | merge; fragment test repaired there |
| power + sim fix round | abb23108e77468e27 | cc/cy-power2 (from b31911d) | 04:00 | zero-context inspection, merge into side |
| barriers fix round (done f0bd9c4) | a6095a4a6b552eef0 | cc/cy-barriers2 | inspection 03:20 | merge into side |
| inspector: settlement index | a895d0eea414343c4 | reports/code-pay-settle-index.md | 03:20 | fix round by settle author ab152244b2f01190a |
| inspector: barriers2 | a25b5766bed8d38ca | reports/code-barriers2.md | 03:20 | |
| inspector: matrix + determinism | a413721dcc97412df | reports/code-matrix.md | 03:25 | |
| inspector: engine attacks + mutants runner | aab9b5ea3587f297b | reports/code-engine-attacks.md | 03:25 | |
| inspector: pay suites (kills v2, cases, N13, mutants) | a4182fe21fb9e09d0 | reports/code-pay-suites.md | 03:35 | |
| BREAKS second pass | a8d346a5a5f26cff6 | list in scratch/breaks-round2.md | dispatch 04:15 | apply by script, run proof-evidence |

## My own runs
- pay-full4: whole package at a8a6235 in nanocrick-cy-verify -> scratch/pay-full4.out
- year at v1 with pre-wave parameters, cross-check on -> scratch/year-xcheck-v1old.out (digest must be 1083f38d…9321)
- year at v2 under 100 kills vs oracle (pay-proof-kills build) -> scratch/year-kill-v2.out
- still to run: gate rehearsal of the non-card packages; whole package on the final head; `attack all --scale fast`;
  January and year with `--check-invariants`; year and year under kill seed 7 with the final binary.

## Finished, resumable
settle ab152244b2f01190a; N13 a8fbc2cc5b3aa7b00; checker a4932ef009478af88; proof-compare ad1da2791a4803246;
kills v2 a00317b6a8205e2de; docs rules/engine/world ac9efae7ccf9c25bf; docs proof a7fdce5af71ebacf7;
README ac8302993c15de3b6; inspector measure a8432e24afaa95d28; wire-fix (Sonnet) a850211b26a4adef0.

## Lane authors (ids recovered from the transcript 03:08)
proof-matrix a6616adb484b33f3a; proof-core ae749dc091b764327; run-assemble a5c21ae0570dac09c; run-start a548d29fcd77d0515;
proof-evidence a5ad976a233c16ba7; proof-attacks a8fbc2cc5b3aa7b00; proof-sim ac3cb94f584d90d59; proof-barriers ab17f654522060327;
barriers fix a6095a4a6b552eef0; power fix abb23108e77468e27; proof-schedule a84b3b9f7e8525cc5; proof-check a4932ef009478af88;
proof-kill a00317b6a8205e2de; proof-compare ad1da2791a4803246; measure a0b40d3bfbd0acf90; ops a1af33a1d9d3dfc0b;
settle ab152244b2f01190a; oracle-intake a54cfdc1891027424; oracle-settle a6df8c26bc3d2f9d3; world-params a3360d0a494d41166;
world-gen acd66db5e7364b4d4; world-check ace14058598a9c07b; world-mutate ae1e2ba4d1c7f2eb9; decisions list a0347bf52a0fd58c7.

## Fix rounds after the 03:05 inspections (all from side head d6afa24; new ids by range)
kills3 800-804 (a00317b6a8205e2de); compare3 805-809 (ad1da2791a4803246); matrix2 810-819 (a6616adb484b33f3a);
core2 820-824 (ae749dc091b764327); attacks2 825-829 (a8fbc2cc5b3aa7b00); barriers3 830-834 (a6095a4a6b552eef0);
evidence 835-844 (a5ad976a233c16ba7, after its mutants run). Inspector power2: a47b68feeb0f251a5 (03:40).
| verifier of the fix rounds (zero context, Opus medium) | a2614bc3f7ffcf59c | scratch/verify-fixes, reports/verify-fixes.md | 04:40 | per finding: closed / not closed; a "not closed" goes to BREAKS as open or to a one-line fix |
| verifier of the power follow-up (zero context, Opus medium) | ae38dd28ccabd0780 | scratch/verify-power, reports/verify-power.md | 04:45 | as above |

## Final state (05:00 host clock)

No agent is running; none is to be resumed. Last rounds: matrix author a6616adb484b33f3a (`cc/pay-matrix3`, 34742a0,
merged 04:28, worktree removed); decisions compiler a0347bf52a0fd58c7 (`DECISIONS.md`, 441 decisions).
Frozen head `92e99d8` (04:31); `2c5434d` on the side branch adds one switched-on test and one Decisions row (04:54).
Worktrees of mine that are left: `nanocrick-card-year` (integration, kept), `nanocrick-card-year-pay` (side) and
`nanocrick-cy-verify` (the gate), the last two to be removed with their targets after the gate.

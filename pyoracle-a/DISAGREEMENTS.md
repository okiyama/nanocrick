# DISAGREEMENTS (model A)

`oracle.py` was complete, and held to the known answers of the text (`selftest.py`), before the first output of the
pipeline was opened. Every stream compared is in `campaign.log`, `fuzz.log`, `out/*.cmp`.

| Verdict | Entries |
|---|---|
| my bug | 0 |
| two readings | 0 |
| pipeline departs from the text | 0 |

No entry: no byte differed on any stream compared.

## Notes that are not disagreements

- **N1, a gap in what I may read.** The derivation of `RUN_TAG` from the manifest stands only in `engine-design.md`
  §5.2. I guessed the first eight bytes of the manifest's SHA-256, little-endian (`FORKS.md` F1), and the guess held
  on the first stream. The agreement of `WORLD.run_tag` is therefore evidence of a good guess, not of the text.
- **N2, a gap in what I may read.** The order of the savepoint header's fields stands only in the copybook. I found it
  by searching for a layout that gives the known-answer CRC of state-design §11 (`scratch/header_search2.py`).
  Two orders the vector cannot tell apart (egress and dead-letter cursor; layout version and profile) were taken in
  the order the text names them, and held.
- **N3.** `calendar` is no fixture of the binary; proof-design §9.3 says so itself. `calendar_case.py` builds the
  stream from that section's description instead.
- **N4, about the command `run`, not about the rules.** Three streams, `fuzz-5-170`, `-674`, `-698`; the first (kept as `out/fuzz-5-170.ingress.bin` and
  `.manifest`): `run` writes every output, all of it equal to the model at all 26 epochs, then ends with exit 1:
  "LastEpoch: required 31, found 4611686018427387905", "barrier list: required 31 entries by the manifest, found 26".
  The stream is of kind `edited`, covers 30 days, holds 31 CHECKPOINT records and has five of them dead-lettered with
  reason 9. With `records_checkpoint = 30` in the manifest instead of the true 31 the same bytes exit 0. So
  the end check appears to take a count of `DAYS + 1` to mean that every CHECKPOINT is accepted, numbered from 1. The
  rules (§3.3) define the outcome of such a stream, and the outcome is right; only the exit status is wrong.

## How far an agreement could be empty

`mutants.py` puts 38 other readings or slips into the model, one at a time, and asks whether the fuzz streams tell each
from the model that equals the pipeline (`mutants.log`). All are told apart but one, "close past `C`", which the rules
say no stream can reach. Six were not told apart by the first version of `fuzz.py`; it was then aimed at them.

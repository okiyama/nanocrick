# Notes of the pipeline lane, rules version 5

## Order of the work

1. Wire tests, red because the names did not exist (`red-1-wire-compile.log`). Then version 5 made known, which turned the four tests red that use 5 as the unknown version (`red-2-version-5-known.log`). Then the wire code.
2. Tests of the pipeline step, first against no code (`red-3-pipeline-compile.log`: the only missing name is `Options::fits`), then against a skeleton in which `card.limit` stands in the chain of four and writes nothing (`red-4-pipeline-skeleton.log`).
3. The code, then the plants (`plants.py`, `plants.tsv`; second set in `plants-2.py`, `plants-2.tsv`).

## Errors of my own on the way

- The first green run of the pipeline tests used a build directory shared by two exported trees. Cargo took the code of a planted tree for the real one. The run was thrown away. Every later green run was made in the worktree with its own `target/`.
- Some new tests had errors in the test itself: run tags above `i64`, an image compared together with its header page, a batch that ends at its first refused record, due days in one expectation, a lower bound for ended holds too high at version 5, and calls missing in the list of the source scan. They were corrected from the text and from the older code, before the plants were run.
- The red state of the corrected tests is shown by plants and not by the skeleton run. The runner first cut its list of red tests at eight names, so `plants.tsv` counts them in full but does not name them all; `plants-2.tsv` names all.

# Brief: cross-leaf audit of the card year's requirement lines

You are an inspector with no knowledge of how these documents were written. Nobody can answer
questions; report what you find. You change no file. Never read or write under `/mnt/c`. Run no
cargo command and no git command that changes anything; you may write and run small scripts under
`~/projects/card-year-run/scratch/cross-leaf/`.

## What you inspect

`~/projects/nanocrick-card-year/docs/intent/gym/card-year/` holds one parent design
(`card-year-design.md`) and four leaves, each with a design and a file of requirement lines:

| Leaf | Design | Requirement lines | Says |
|---|---|---|---|
| rules | `rules/rules-design.md` | `rules/rules-specs.md` | what a record is, what each record does to which slot bytes, what reaches egress and the dead letters |
| engine | `engine/engine-design.md` | `engine/engine-specs.md` | the operators and tick handler that carry out the rules on the nanocrick engine, and how a run directory is started, checked and ended |
| world | `world/world-design.md` | `world/world-specs.md` | the seeded generator of the input stream, its manifest, the stream checker, the mutation tool |
| proof | `proof/proof-design.md` | `proof/proof-specs.md` | the command line, the kill schedule, the invariant checker, the comparison with an independent oracle, the fault suites, the evidence files |

Each leaf was written and inspected on its own, and each has been read alone by blind readers.
Nobody has yet read the four files of requirement lines **against each other**. A dozen teams are
about to implement them in parallel, one or two groups of lines each, without talking to each
other. Whatever two leaves say differently about the same thing becomes two programs that do not
fit, found late at night at integration. Your job is to find those places now.

## How to work

Read the parent design first, then the four requirement files in full (they are long: about 1,100
lines together; the designs are for looking things up, section by section, not for reading whole).
Then work through the junctions below one by one, quoting ids.

1. **Names and numbers used by more than one leaf.** File names in a run directory (stream,
   manifest, egress, dead letters, savepoint images, lock files, evidence files); exit codes and
   which condition gets which; error code names; record kinds, layout id, profile id; the run
   parameters and their bounds and defaults; the id plan and `slot_count`; `RUN_TAG`; the fixture
   and parameter-set names (`slice`, `year`, `short`, `golden`, `hostile`, and so on) and their
   values. For each, list every line that states it and say whether they agree. A script that greps
   the four files for a term and prints the lines side by side is the right tool.
2. **Who checks what, in which order.** A stream is checked by the generator (as it writes), by the
   stream checker, by `start` (engine leaf), by the `run` command (proof leaf), by the host engine
   (validation order and dead-letter reasons, in the rules leaf), and by `card.edge`. For a given
   defect (a missing final CHECKPOINT; a wrong length; a record with a bad CRC; a manifest that does
   not match the stream; a manifest from another run; a TICK out of order; a foreign savepoint
   image; a missing sink), does exactly one leaf say who refuses it, with which exit code or reason,
   before or after which other check? Find defects that two leaves both claim with different
   outcomes, and defects that every leaf assumes another one catches.
3. **Interfaces.** `engine-design.md` §5.1, `world-design.md` §11 and `proof-design.md` §9.1 give
   Rust blocks. Does every requirement line of another leaf that uses one of those functions or
   types use it as it is declared (arguments it can actually supply, results it can actually get)?
   Is there a line that needs something no interface offers (for example: the proof leaf needs to
   know the number of records an epoch covers; the engine leaf needs a manifest field the world leaf
   does not have; the generator needs a model answer the oracle's interface cannot give)?
4. **Rules carried out twice.** The engine leaf restates parts of the rules (which operator does
   which check and writes which bytes). Find any engine line that says something the rules lines do
   not say, or the opposite: wrong byte offset, different order of checks, a different condition for
   a decline, a different meaning of an effective TICK, a different arithmetic (wrapping, widths).
5. **Expected values.** The manifest carries counts (requests, expected approvals, records by
   kind). Lines in the engine and proof leaves use them as expected results. For each use: is the
   count defined so that it equals what a correct run produces, for every kind of stream
   (well-formed, mutated, edited), or only for some? Is each use limited to the kinds where it holds?
6. **Sequencing across leaves.** Composite scenarios: `run --fresh` on a directory whose manifest
   does not match; `run` resumed after a kill between a CHECKPOINT and the first TICK; a kill during
   `generate`; `mutate` into a directory that already holds a run; two commands on one directory;
   `compare` on a run that was stopped early. Trace each through the lines of all leaves involved
   and say where the lines leave the outcome open or give two outcomes.
7. **Scope words.** A line in one leaf that says "every stream", "any run", "each record" while a
   sibling leaf restricts the same thing (to well-formed streams, to the slice, to `start` but not
   `assemble`).

Do not re-inspect a leaf on its own (wording, coverage of its design, testability): that is done.
Do not report style. If a junction is clean, say so in one line and move on.

## Output

`~/projects/card-year-run/reports/cross-leaf-audit.md`, at most 180 lines: counts first; then
CONTRADICTIONS (two lines that cannot both be implemented), each with both ids, both quotes, the
smallest input or scenario that shows it, and the smallest fix naming the leaf that should change;
then GAPS (something every leaf assumes another states); then FORKS (a junction two teams could
build differently without contradicting any single line); then what you checked and found clean,
and what you did not check.

Your reply to the dispatcher: at most 200 words: counts, each contradiction in one line with its
ids, the three worst gaps or forks, the report path.

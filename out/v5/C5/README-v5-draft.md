# Draft of the README's part on rules version 5 (for Part B)

`<…>` is a gap that a run at the final head fills or a fact still to be read in the merged tree. The section replaces
*Rules version 5, in part*; its anchor becomes `#rules-version-5-the-request-limit` (three links to the old one: the intro of
*What was not attacked*, its bullet, and the section's own first paragraph).

## In *What was not attacked*

- The bullet **Rules that do not exist yet** ends: "The program follows the rules versions 1 to 5; the sections on
  [payments], [the late fee], [the expiry of a hold] and [the request limit] say what each of the versions 2 to 5 adds and which
  suites run it."
- The bullet **Rules version 5, in part** goes; what it says moves into the section below (*What is attacked*, *What is left out*).

## Rules version 5: the request limit

Version 5 is version 4 with a limit on the number of authorization requests an account makes in one statement cycle.
`--world limits` is a small world made for it: 24 accounts over the 366 days of 2028, of which 700 in 1,000 get a limit of 4 to
12 requests, set in August. <check the counts against `report summary`: how many accounts got one.>

```console
$ … run --world limits --dir target/card-year/demo-limits      (as today)
```

<`report decisions … --account N`: one request `DECLINED_LIMIT`, as the version 4 section shows `EXPIRED`. Pick the account and
the line from a run.>

**How the limit works.** A record of a new kind, `LIMIT_SET`, gives an account its limit. It does so once: a second one for the
same account changes nothing. From the next record on every request of the account counts in its cycle, whatever becomes of it;
one that is then declined for its route, its account or its amount has used one of the account's requests. A request beyond the
limit is declined as `DECLINED_LIMIT` before its amount is looked at. So is a request that a later request number has overtaken,
so that turning the order of requests around does not evade the limit. The step that closes the account's cycle sets the count
back to 0. Requests made before the limit was set do not count. The limit, the count and the refusals stand on no statement.

**The settings.** `--rules-version 5` beside another world, or beside none for January, runs that world under version 5.
`--request-limit-permille` sets the share of accounts that get a limit, 500 in 1,000 by default; `--request-limit-min` and
`--request-limit-max` the range of the limits, 10 to 40; `--request-limit-first-day` and `--request-limit-spread-days` the days
after the start before which no limit is set, 14, and the days over which the limits are spread, 14. Below version 5 they are
refused with exit code 64. <check the flag names and the refusal in `cli.rs` and a test.> The limit is a house rule:
[the rules](../../docs/intent/gym/card-year/rules/mid-year-rule-design.md#11-house-rules) <check the anchor>.

### A year that changes its rules

(today's paragraph and console block, then:)

What this shows, and what it does not. No byte of a savepoint or of an output says which version a process applied: before the
first limit both versions write the same bytes. That version 4 ran up to the change is therefore attested by the record each
process leaves (`epochs.tsv` <and the life record of `attack change`: name it as the merged text does>), not observed in the
bytes. The change is offered only at a savepoint before the first `LIMIT_SET` of the stream, in one direction, and between these
two versions; anything else is refused with exit code 64 and `CARD-E-VERSION` before a file changes. The rule was written down
before the year began: the manifest names version 5 from the first record, and one program holds both versions.
[The rules](…mid-year-rule-design.md#9-the-claim) state the claim and what would refute it.

### What `check` does at version 5   (as at the Part A head)

**What is attacked.** `oracle` and `invariants` run `limits` and `hostile-limits` at every scale, and one `hostile-limits-<kind>`
for each of the seven new mutation kinds from `release` on. `oracle` also runs 42 worked examples of a limit, at every scale;
their results are stated on [a page of the rules](…mid-year-rule-examples.md) and required of both programs, and no invariant may
be violated at any of their savepoints. `matrix` runs `limits` at every scale, in 25 cells at `fast` and 132 from `release` on,
because this version has a fourth operator. `kills` runs one of the worked examples at every scale, killed on both sides of a
counted request and of the close that sets the count back, and from `release` on `limits` under three seeds <check: 3>.
`determinism` runs `limits` from `release` on. `change` compares runs that change from version 4 to version 5 at a savepoint,
killed or not, with the run that applies version 5 throughout, and requires of five runs made to differ that they do: over two
worked examples at every scale, and over `limits`, changed <at three savepoints, one of them in July: check against
`change/runs.rs`> from `release` on and at every savepoint before its first limit at `long`. `mutants` holds 39 defects of the
limit. `barriers`, `sim`, `power`, `errors`, `engine` and `external` run no stream of version 5, and no suite runs
`--world year` at that version. [`RESULTS.md`](RESULTS.md#runs-of-rules-version-5) records runs of it by hand <held against the
oracle at every savepoint: only if the run was made>, and what the fourth operator costs over the year.

**What is left out.** A limit cannot be changed or taken away once set. The invariants alone miss several kinds of wrong limit,
which only the oracle finds <six kinds: proof design §13.2>. A change of version under storage faults, in another topology than
the one a comparison uses, or by a program that was not written with both versions is not attacked
([proof design §13.2](…)).

## Other places

- Suites table: the row `change` (from `readme-m3.patch`).
- *What was run*: the new revision's row (reference machine; which suites at `release`); "`change` has none at any scale" is then
  false: it has a row at `release`. The sentence "No row is of the card year's pipeline or of the oracle as they are here" goes:
  the rows of the new revision are. The sentence on `mutants` says what was run of the 153 at the final head.
- *Five minutes*, step 5 and the intro: unchanged.

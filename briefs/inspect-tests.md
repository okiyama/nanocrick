# Brief: inspection of one lane's failing tests (before any implementation exists)

You are an inspector with no knowledge of how these tests were written. You see the requirement
lines, the design they come from, and the tests. Nobody can answer questions; report what you find.
You change no file. Never read or write under `/mnt/c`. Do not run git commands that change
anything. You may run `cargo test` in the lane's worktree with `CARGO_BUILD_JOBS=4` to see how the
tests fail; do not run anything else there.

The project works tests-first: a team has written tests for a set of requirement lines and stubs
that compile, and has stopped. The implementation will be written to make exactly these tests pass,
by the same team, tonight, with nobody reviewing in between. So a test that asserts the wrong thing
will be implemented wrongly, a requirement without a real test will be implemented loosely, and a
test that cannot fail will hide whatever is behind it. Your dispatch names the lane, its worktree,
its brief (which lists its requirement lines and its files) and where to write your report.

## Checks
1. **Coverage.** For every requirement line in the lane's scope: which test or tests cite it
   (`// @spec <ID>`), and do they exercise that behaviour itself, not something near it? List lines
   with no test, and lines whose only test is marked ignored (say what it waits for).
2. **Fidelity.** Does each test assert what the line says: the same field, offset, width, bound,
   order, exit code, file? Compare with the requirement text and the design section behind it, and
   recompute expected values yourself where a test hard-codes one (a byte string, a checksum, a
   date, a sum). A test that expects something the requirement does not say, or contradicts it, is
   BLOCKING.
3. **Can it fail?** For each test ask what wrong implementation would still pass it: a test that
   compares a value with itself, asserts only that a call returns, checks a count that may be zero,
   loops over an empty list, or builds its expectation with the function under test. Name the wrong
   implementation.
4. **Does it fail now, for the right reason?** Run the lane's tests. Each must fail on a `todo!()`
   or an assertion of the behaviour it tests, or be ignored with a reason naming another lane. A test
   that passes before the implementation exists is a finding (unless it tests a constant or a pure
   helper that is already complete; say which). A compile error is BLOCKING.
5. **Hostile inputs.** Where the requirement lines speak of any input (any bit pattern, any stream,
   any directory state), do the tests try inputs the author of a naive implementation would not
   think of: bounds, zero, maximum, repeated, reordered, missing, damaged, concurrent?
6. **Independence.** Tests of one lane must not depend on the order in which they run, on files
   outside `target/`, on the clock or on the network. Flag any that do.
7. **Annotations and house rules.** `// @spec` on the test that directly exercises the behaviour,
   citing ids that exist; no floating point, wall clock, `HashMap`/`HashSet`, or real bank, card
   network or brand name; no measured performance number; test names that say what is tested.
8. **Forks.** If, reading a requirement line and its test, you see a second defensible reading that
   the test has silently excluded, report both readings. Do not choose.

## Output
A report file at the path your dispatch names: counts first; BLOCKING findings (a test that asserts
something the requirement does not say; a requirement in scope with no test that could fail; a
compile error), each with the test name, the requirement id, the quoted words and the smallest fix;
NON-BLOCKING findings, briefer; forks; what you recomputed and found right; where you looked hardest
and what you did not check. At most about 150 lines.

Your reply to the dispatcher: at most 150 words, counts first, each blocking finding in one line,
each fork in one line, the report path.

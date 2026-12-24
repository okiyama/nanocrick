# Inspection A of lane `fix-limits` (`cc/m-fix-limits` at `145ba0e`)

**Counts.** New lines 18 (ENGINE-RUN-177 to 185, PROOF-1025 to 1033), reworded 1 (RUN-045) plus the definition of *start check*.
Blocking 6. Non-blocking 13. Forks 3. Ids: in range, unique, in house form.

Findings marked *measured* rest on small programs and on the existing release binary of `nanocrick-card-year` (made before this
delta), copied to a scratch directory and run there. Everything else is by reading.

## BLOCKING

**B1. `run --fresh` deletes the results and is then refused (`proof-design.md` §2.3, PROOF-429, RUN-185).**
§2.3: "It refuses before it removes. … A stream that could not run again keeps its old results." PROOF-429 lists what must have
passed before a removal: `lock_dir`, `check_inputs`, the flags, the epochs. The delta puts the two new checks only in `start`
(after the removals) and before a *generation*. So `(ulimit -v <too little>; card-year run --fresh --dir d)` on a finished run
removes images, sinks, export, digest and `epochs.tsv`, and only then ends with `CARD-E-MEMORY`. All lines of the delta pass: 1031
speaks only of a run that generates, RUN-046 only of what `start` itself changes.
Fix: §2.3 and PROOF-429 also require `check_limits` to have succeeded; one line: if `check_limits` refuses under `--fresh`, no
file is removed.

**B2. When is a usage error found: before or after the look at standard output? (§2, PROOF-1025, 1026, 1027.)**
"After the command line is parsed and before a command works" against "A command line that is refused ends with 64 as ever". Many
64s are found after parsing: `WorldParams::validate` (PROOF-526), `Options::validate` (530), `MutationRequest::lines` (527), the
two paths of `mutate` (574), the kill limits (714); and some only after files were read or a stream generated: `--keep-images`
(422), an empty barrier list (104), `--epochs` (473), `--previous` (465). For the last group 64 cannot be kept together with 1026
("create … no file"). See fork F1.
Fix: say in §2 and in 1025/1027 which refusals come first, for example "every refusal that §2 makes before a directory or lock
file is created gives 64; every later one is preceded by the look at standard output".

**B3. The second half of B-082 is neither repaired nor recorded.** The entry's other case is `truncate -s 2T d/sp.a; card-year
export d`: abort, exit 134. No line of the delta concerns `export`, and the row of §13.2 speaks of "a **run** that gets no
memory". RUN-156 covers `check_images` alone. All new tests can pass and B-082 be closed while its command still aborts.
Fix: a line for `card-year export` (an image longer than the memory that can be had ends it with a named code), or a row in §13.2
that says **False** for it. If the engine crate has to change, record the request in §8 of the engine leaf.

**B4. The refusal before a generation has no required code name on stderr (PROOF-1030, PROOF-016, §2 *Exit codes*).**
PROOF-016 and the exit-code table name the functions whose code name and message must be the last line of stderr: "`start`,
`lock_dir`, `check_inputs` or `Options::validate`". `check_limits`, which `run` calls itself, is missing. PROOF-419 gives the exit
code 74 only, and 74 is also `NC-E-IO`. The aim of the repair is "a named code".
Fix: add `check_limits` to PROOF-016 and to the first row of the table.

**B5. A closed standard output is ruled but has no line (§2 third bullet, §13.2).** The design states the behaviour (works, exits
by its checks) and says "a test does". PROOF-1029 covers only "`/dev/null`, open for writing or for reading and writing"; a
reader who has only the line does not know that `>&-` arrives as that. Nothing fails if `>&-` ends with 74.
Fix: a line: "When a `card-year` command is started with its standard output closed, it shall exit with the code it has when its
output is read."

**B6. The stack size of the threads tried is in the design only (§5.4 *Threads*; RUN-180).** "with the stack size the engine's
threads get" has no line. A check that starts its threads with a stack of 16 KiB passes RUN-180, 182 and 183 under a limit on the
number of threads, and passes a run under `ulimit -v` whose engine then panics: B-081 half repaired.
Fix: put the stack size into RUN-180. It also gives a test that depends on no other process: a large `RUST_MIN_STACK` and a
`ulimit -v` that holds the sum and two stacks but not three, with the partition `1,1,1`.

## NON-BLOCKING

**N1. The check's own threads can cause the panic it is meant to prevent (measured).** A joined thread has woken its joiner before
the kernel has taken it off the count of `RLIMIT_NPROC`. In a user namespace of its own, with a limit of exactly process plus
three threads, "start three, join, start three again" was refused at the second start in 27 of 2,000 rounds (0 of 2,000 with
room for one more). So at the exact limit a run that starts today can now panic with 101. §5.4 and §13.2 name only "another
process" as the cause. Name this one too. RUN-183 ("shall have ended") is hit as well: a test that counts `/proc/self/task`
directly after the return will fail now and then; "shall have been joined" can be held.

**N2. The sum refuses runs that complete today, when the batch is large (measured).** The slot terms are harmless: `slice` needs
81,584 KiB of address space today; its sum is 68,884 KiB, and a check of that size with one thread passes at about 78,000. The
buffer terms are not. `run --fixture short --batch 1048576` completes under `ulimit -v 872072`; its sum is 1,049,016 KiB.
With `--partition 1,1,1 --batch 1048576 --ring 1048576` it completes under 2,338,867; the sum is 2,621,880. §7 rejects "the
largest amount a run can reach" because "a check for it would refuse runs that complete"; the chosen sum does so too, and nothing
says so. Either lower the factors (512 and 256 a record) or state the cost in §5.4. For `slice` with `1,1,1` the two limits
lie within my resolution of 2,000 KiB: undecided.

**N3. A container's limit is never seen by the check.** A memory cgroup counts pages that are touched, and the design never
touches the reservation. The run passes step 9 and is killed later. §13.2 says "or the kernel kills it"; say plainly that the
check sees limits on address space (and a request above what the kernel's overcommit rule grants), not a container's limit.

**N4. The reservation must not be written to, and no line says so.** "in one piece and never written to". An implementation that
fills the memory passes every line, and is killed in a container where the run itself would have fitted. A line could be tested
by the resident size after a check of a very large slot count.

**N5. "both the reason the system gave" has no line** (RUN-178 and 181 require only the numbers). For a sum of 2^63 or more there
is no reason from the system.

**N6. RUN-178 together with 179.** For a slot count near 2^64 the sum exceeds 64 bits, and 178 asks for it in decimal. Say that
the sum is computed in 128 bits, or bound the slot count (the rules leaf ends it at 2^32 − 1). A saturated number would be
believed right.

**N7. `check_limits` is public and may get a `Topology` that `Options::validate` refuses.** An empty partition gives `S = 0`, and
`S − 1` underflows. State the precondition, or what is returned.

**N8. The message proves the sum computed, not the sum reserved.** RUN-177 passes with any reservation that fails under a very low
limit, and 178 with a right number printed beside a wrong reservation (the table alone). Name a test: a limit between `T` and the
sum must refuse, one above the sum plus the process must not.

**N9. Tests of RUN-180 by `ulimit -u`.** The count is per user, so other processes of the machine decide the result, and the limit
does not bind root. A limit of 1 cannot tell "one thread" from "`S` at once". Use N1's namespace or B6's stacks. A refusal for a
cause outside the run (another process of the user) is possible in production too; the design says so and defends 74.

**N10. On a resume, step 7 comes before step 9.** Too little memory for one image gives `NC-E-IO` (RUN-156), not `CARD-E-MEMORY`.
Consistent with RUN-045, but nothing says it, and PROOF-1032 then does not speak of that refusal. One sentence in §5.4.

**N11. Coverage of the pipe.** §2 says of every command "fails at its first real write and ends with 74"; PROOF-1028 covers `run`
only. Likewise 1025 is one line for some twelve commands: a repair in `run` alone would pass a test of `run`. Ask for the test
over each command, `life` and `timed-life` included, which the design names and the line does not.

**N12. "The two sizes assumed … are never passed to the engine" has no new line.** RUN-068 (options as the caller gave them)
covers it if a test compares the options left out. Not checked further.

**N13. Reading cold.** "ends with 64 **as ever**" narrates. In §2.2 step 1 the inserted sentences separate "So after a killed
`generate --world year` …" from its reason; it now seems to follow from "`start` makes the same check". Move the insertion behind
that sentence.

## FORKS

**F1. Order of a late usage error and an unwritable output.** Input: `card-year run --accounts 0 > /dev/full`. Reading 1: the line
parses, so the look at stdout comes first: 74. Reading 2: PROOF-526 is a refused command line: 64. The same for
`--keep-images 999` on a finished stream.

**F2. "The topology its flags give" in a kill run (PROOF-1030).** `run --kill-at PLAN` without a stream: the topology flags are
excluded, each plan has its own. Reading 1: check the default topology once. Reading 2: check the largest over the reference and
the plans. They differ for a plan with a batch of 2^20 under a limit that holds the default only: refused before the generation,
or generated and then a life that ends with 74, which the parent sees as a kill that did not land.

**F3. What a limit exactly at the need must give (RUN-180, RUN-183).** Reading 1: `check_limits` returns once its threads are
joined; the engine may then panic (N1). Reading 2: it returns once the system no longer counts them. They differ at a limit of
exactly `S` further threads.

## Checked and found right

- Every term of the sum follows from the text by the slot count, partition, batch and ring; `T`, `L` and the defaults 4,096 and
  1,024 agree with the engine, and the engine starts one thread for each stage, also with one stage.
- Zero bytes written: `/dev/full` refuses, `/dev/null` open for reading refuses, open for both accepts, a pipe without a reader
  accepts, as §2 says (measured).
- Order in `start`: the new steps come after lock, images and sinks and before wrappers, `assemble` and `create_sinks`; what a
  refusal leaves (an empty `lock`, and `command.lock` from `run`) is covered by RUN-046, 047, 120 and PROOF-1031.
- Exit codes: 74 for both agrees between §5.4, §5.6 and the lines. `run` writes `digest.txt` before it prints (1028).
- The rows of §13.2 for a closed output, threads and SIGXFSZ claim no more than the text holds, but for N1 and N3.

## Looked hardest at, and not checked

Hardest: the sum, the thread check, the state of the directory after each refusal. Not checked: the world `year` and a resume
under a memory limit; SIGXFSZ in practice (1033); whether the lives of `attack kills` ever draw a topology near a limit; native
Linux; any code of this lane, since none exists. The delta adds no attack, so no line of the kind "shown able to fail" is due.

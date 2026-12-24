# Growth: the year at 10,000 accounts

You run one measured experiment and report numbers. Nobody can answer questions.

**The program:** `~/projects/card-year-run/redteam/bin/card-year` (run it without arguments for its usage; `~/projects/nanocrick-card-year/gym/card-year/README.md` explains it in two pages: read that first). It runs a seeded, synthetic year of credit card accounts through a pipeline and prints a digest. `--world year` is the whole of 2028 for 1,000 accounts (766,032 records, a state table of 132 MB, about a minute on a quiet machine). Nobody has ever run the year for more accounts. You do: **the year at 10,000 accounts.**

**Your scratch directory:** `~/projects/card-year-run/redteam/rt16-growth/` (make it). Write nowhere else. Nothing under `/mnt/c`, nothing in `/tmp`, no sudo, no cargo, no git command that changes anything. The repository is read-only for you.

**Mind the machine.** It is shared with about thirty other agents: 16 threads, 26 GB of memory, and a disk that must not fill (check `df -h /` and `df -h /mnt/c` before you start and after each step; stop and report if `/mnt/c` has less than 75 GB free). Expect a table of about 1.3 GB, an input file of about 1 GB, two savepoint images of 1.3 GB each and output files: about 5 GB per run directory. Never use `--keep-images`. One process of yours at a time, started with `nice -n 5`. Put `timeout 5400` on every command. Read the time with `~/projects/card-year-run/tools/now.sh` and take durations from `/proc/uptime` (this machine's clocks run fast).

**Steps**, each logged with its command, its exit code, its duration and the peak memory of the process (`/usr/bin/time -v` gives "Maximum resident set size"):
1. `card-year run --world year --accounts 10000 --dir <scratch>/y10k` . Note the digest, the counts it prints and the size of every file in the directory.
2. `card-year check <scratch>/y10k` (it must print `violations 0`).
3. `card-year compare <scratch>/y10k --epochs last` (it must find the last savepoint and both output files equal to the oracle).
4. `card-year report summary <scratch>/y10k`.
5. Remove the directory. Then the same world under kills: `card-year run --world year --accounts 10000 --kill-seed 7 --kills 12 --dir <scratch>/y10k-kill` (it makes its own uninterrupted reference run first and fails if the digests differ; it needs room for two directories, so check the disk first). Note whether the digest equals the one of step 1.
6. Remove everything you made except your log.

If a step fails, is killed by its timeout or the machine runs short of memory, stop there: that is the result. Do not retry with other parameters, except this: if the parameter `--accounts 10000` is refused, read the message, read `~/projects/nanocrick-card-year/docs/intent/gym/card-year/world/world-design.md` §2 for what else must change with the account count (for example `--approvals-per-account` or the id plan), fix exactly that, and say what you changed.

**Hand back** by 09:15 CST host clock: a file `~/projects/card-year-run/reports/redteam-rt16-growth.md` with the log, and a reply of at most 150 words: per step the exit code, the duration, the peak memory; the digest; the file sizes; whether the killed run's digest was equal; the disk before and after.

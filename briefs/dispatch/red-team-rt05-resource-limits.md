# Red team rt05 resource limits

Read `~/projects/card-year-run/briefs/m-redteam.md` completely before anything else. It binds you.

Your id: `rt05-limits`. Your scratch: `~/projects/card-year-run/redteam/rt05-limits/`. Hand back by 08:30 CST host clock (`~/projects/card-year-run/tools/now.sh`).

Your surface: **a file system and a kernel that say no while the process lives on.** The night's report lists as never attacked: "a sink or savepoint file that reports a full disk, a short write or a failed sync while the process lives on". There is no root on this machine, so use what a user has:
- `ulimit -f N` in a subshell with SIGXFSZ ignored (`trap '' XFSZ` before starting the program, so that a write past the limit returns EFBIG instead of killing): choose N so that the limit bites in the ingress file while it is generated, in the egress file, in the dead-letter file, in a savepoint image during a commit (early, in the middle, at its last block), in each in turn. Sweep N over many values for `run --fixture short`, January and `--world payments`.
- `ulimit -n` small (the open-file limit: 3, 4, 5, ... 16), `ulimit -v` (address space, so that allocations fail), `ulimit -s` small, `ulimit -t` (CPU seconds: SIGXCPU then SIGKILL), `ulimit -u`.
- Permissions: the run directory read-only (chmod 555) before a fresh run, before a resume, and in the middle of a run; single files read-only or unreadable; the parent directory not searchable.
- Other file systems reachable without root: `/dev/shm` (tmpfs: does the directory lock work there? do two concurrent `run`s in one directory still exclude each other? does a killed run resume?). Put the run directory there (stay under 1 GB there and clean up).
- Paths: a run directory reached through a symlink, through a path of 4,000 bytes, with the egress file replaced by a symlink to `/dev/null` or `/dev/full` or a FIFO before the run starts.
For each: the process must end with a non-zero exit and a named error (not exit 0, not a panic, not a hang), must not print a digest for output it could not write, and after the limit is lifted the same `run` command must bring the directory to the reference digest (`run` in an untouched directory gives the reference). A run that "succeeds" with a short egress file, or a directory that can no longer be resumed and has to be thrown away although the docs promise a resume, is a break. Record for each limit the exit code and the message, as a table.

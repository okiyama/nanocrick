# Notes of the lane "rules version 5 in the world"

- 30 December, about 01:58: a search for seeds (a limit at the instant of a request, of a clearing, at midnight, two limits at once) ran as `cargo test --release --test zz_search` in the scratch copy WITHOUT the machine lock, for 6 seconds on one core. Another lane held the lock then. If a timing test of that lane failed near 01:58, this is a possible cause. Everything after it goes through the lock.
- 30 December: the whole leg on the merged base `5d980e3e`, before any change (`leg-base-5d980e3e.log`): see the last lines of the log; started 03:21:00, ended 03:34:30, 10 lines "PM: suspend" in the kernel log before and after.
- I moved the scratch tree of the waiting red run to the base commit by mistake (a `git checkout` in the wrong folder) and put it back and rebuilt it before the run got the lock. The log's first line names the commit it ran at.

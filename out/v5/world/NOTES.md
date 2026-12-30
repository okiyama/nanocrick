# Notes of the lane "rules version 5 in the world"

- 30 December, about 01:58: a search for seeds (a limit at the instant of a request, of a clearing, at midnight, two limits at once) ran as `cargo test --release --test zz_search` in the scratch copy WITHOUT the machine lock, for 6 seconds on one core. Another lane held the lock then. If a timing test of that lane failed near 01:58, this is a possible cause. Everything after it goes through the lock.

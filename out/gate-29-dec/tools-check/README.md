# Legs 5, 8 and 9 on `main` at 743265c3 with `cobc` and `Xvfb` installed (29 December 2026)

`cobc` (GnuCOBOL) 3.1.2.0 at `/usr/bin/cobc`; `Xvfb` at `/usr/bin/Xvfb`. Laptop, no suspend during the runs.

- conformance and layout: 49 passed, 0 failed, 1 ignored (the full-scale memory test). `nc-layout --test driver` with output shown: 11 passed, no line `skipped: cobc does not run`.
- ants: 63 passed. `--test window` with output shown: 3 passed, no line `window test unavailable`.
- petri: 103 passed. `--test window` with output shown: 6 passed, one line `window test unavailable: needs the desktop's window manager; run with NC_ZOO_DESKTOP=1`.

So one window test (petri, on a desktop) still prints ok without testing; it needs a real desktop session and `NC_ZOO_DESKTOP=1`. `strace` was not looked at.

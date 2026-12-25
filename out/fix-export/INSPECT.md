DO NOT MERGE

Inspected: `claude/fix-export` 672d3b6. Evidence in `/home/claude/nc/out/fix-export/inspect/`.

## Findings

**1. BLOCKING. `export --out` still replaces the only copy of a kept image when the link lies in a directory that is itself reached by a link (B-076; lines 573, 1009).**
`export_cmd.rs`, `is_linked_from` and `is_linked_from_inside`: a linked directory is compared with `FILE` and never listed, so the links in it are not seen. Two forms, both exit 0 with the file replaced:
- `run/images -> ../archive/images`, `archive/images/epoch-1.img -> ../../cold/epoch-1.img`, `export run --out cold/epoch-1.img`
- `run/images/more -> ../../archive/more`, `archive/more/epoch-1.img -> ../../cold/epoch-1.img`, same command
Show: `inspect/attack.sh BIN WORKDIR`, cases 3 and 4 (it makes a slice run first). Consequence: `inspect/after.sh BIN WORKDIR RUN`: `check run --epoch 1` judged the image before; afterwards it exits 65, "expected epoch 1, found 32".
In the first form `run/images/epoch-1.img` is the path §2.1 names and `check` and `export --epoch` read. Line 573 protects what "an entry at any depth of such a directory" leads to; §2.1 says "links are not [walked]". Line and design can be read against each other, and neither the design nor §13.2 states that the file is lost.
Fix, design first: list linked directories too, each resolved directory once, so cycles end; decide what happens when a link leads to a directory that holds the run (the assertion on `run/sub/epoch-1.img` with `round -> ..` fixes today's answer, and the lane's plant `links-walked` fails on this test). Otherwise state the limit in 573 and as a **False** row in §13.2.

**2. Not blocking. The search fails open.** Errors of `read_dir` and `file_type` are dropped. With `images/` at mode 0311 and an unprivileged user, a direct link in it no longer protects its target: `export` exit 0, file replaced. Seen once by hand (no script kept): `chmod 0311 run/images; setpriv --reuid 65534 … card-year export run --out archive/epoch-1.img`. A directory that cannot be listed should end the command.

**3. Not blocking. A link that a protecting link passes through can be replaced.** `run/images/epoch-1.img -> ../../hop/epoch-1.img`, `hop -> archive`, `--out hop`: exit 0. The image survives in `archive/`, but the run's link dangles. `attack.sh` case 6.

**4. Not this lane's.** `proof-design.md` §2.2 holds step 1 twice; the base has it too.

## What held
- The break the finisher reported is closed: direct links, chains, absolute links, linked `DIR`, a kill directory, a linked directory (`attack.sh` 1, 2, 5, 7-9, 11-15).
- Unmodified, my build: `proof-core` 180 passed, `proof-check` 29, `sync-calls` 1.
- Plants: `inspect/plants2-result.txt`. Every plant that ran fails a test: 5 of the lane's repeated, the rest mine (`plants2.py`), on 573, 1005 to 1008, 1013 to 1015, 1022, 1023.
- By hand on the command: 1003 to 1005, 1008, 1013, 1014, 1016 to 1018, 1020, and the unfinished tail of 1000.
- Inspection C: B1 is closed (plant `line-unchecked` fails two tests; its other three plants rest on the lane's results); B2 rests on the lane's plant results; B3 is closed as written, and finding 1 is B3 with one more link.

## Not checked
- `proof-compare`: cut off by my 280 s limit, 64 tests ok and none failed until then, one unfinished. Not a pass.
- Plants marked "not run" in the result file (1016 to 1021, 1024), so those tests are not shown able to fail by me.
- The other test binaries, the goldens, a live run beside `check` and `report`, two real exports at once, a file system that ignores case.
- `attack.sh` case 10 (a linked run that is neither `DIR` nor on the path) loses the file; §2.1 states that limit.

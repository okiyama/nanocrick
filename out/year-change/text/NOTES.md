# NOTES: design text of the change of rules version in a running year, branch cc/year-change-text, base 792f11d5

- Read: the brief, the rulings page, the source (`decisions/year-change.md` on `cc/sk-standin-complete`), its review (findings 4, 5, 6, 8) and revision, version 5's and 6's rulings, texts and pages, `ALLOCATION.md` and `PLAN.md`, the drafts of the later areas for the table of pairs.
- Order of work: models and streams, examples by hand, rules text, engine leaf, world leaf with a Python generator and manifest writer, proof leaf, bounds of old lines, checks, page.
- `network_next <= window_next` holds in the whole unlevelled stretch, so "at least `window_next`" and "`window_next`" are one rule. A plant that tells them apart is impossible.
- The levelling hangs on the first accepted TICK. An ignored TICK writes the tag and so takes the mark away (J09).
- Levelling at every TICK gives the right bytes, but hides a program that loses the number at a restart: over well-formed years such a program is then never seen.
- VS1 needs a bound in the rules although no accepted stream has a barrier in the stretch. VS6 needs one until the counters next start again.
- The tag of the first part follows from the identity of its manifest, so the successor has no line for it. The oracle needs it as a parameter.
- The manifest writer in Python gives for `limits` at version 5 the hash and the identity that the tests on `cc/v5` pin.
- `standin_world.py` (version 6's lane) did not count payments beyond the range. The manifest needs the count, so one line there changed; the stream is the same.
- Epochs of the fixtures: standin 29 out of 20, 23, 26, 29, 32 (one limit half used, 5 refusals at it in the same cycle); noon 62 out of 30, 36, ..., 72 and 62; limits first 183, then 197, because 183 has no late fee of the running cycle at `E` and the floor asks for one.
- `compare` first gave two violations of STANDIN-085 (seeds 233, 243). Cause: the judge skipped the first part when it kept account of late clearings. The rule is right.
- A plant ("the new rules begin at the CHECKPOINT after `E`") showed nowhere as long as every planted model was restarted at `E`. Now each also runs without a restart.
- `misreadings` took hours on the loaded machine. It now stops for a plant after 12 streams that differ, or after 120 streams.
- My first draft of the page called the counts, lengths and the TICK condition additions of mine. The revised source has them all; corrected after reading it again. Its floor for a late repeat after the first TICK was missing in SWITCH-091 and is in now (J03 meets it).
- No Rust run. The two tests that read documents were looked up; the parts they read are unchanged.

## Fix round

- Old lines are bounded to ordinary manifests; the successor half of each stands in a new line, because an `[x]` line may promise only what the program does.
- A search of random streams never showed that a later purchase passes where the whole year declines it. The inspector's hand case did. J31 is now an example of both directions.
- A misreading that no seeded stream can show (entry 15 of the log) is named in the script and held by J33 alone.
- WORLD-550 and 553 had 64 where the old lines on unusable bases say 65.
- House rules are HR-X1 to HR-X5.
- One sentence of rules §5.2 of my own draft was too wide ("declines every overtaken request that the whole year declines"); it now says that the account drops it.

# Notes, text of rules version 5 (request limit), branch cc/v5-text, base 7c39fd22

- Source: 5835ebf2 (design, specs, examples, decision, models, judge). Its engine, world and proof leaves say nothing of the limit; that text is new here.
- Rules lines: facet LIMIT 001 to 051 (VL1 to VL5 are 043 to 047); SWITCH keeps 001 to 050 of the source, 051 to 053 are new (hold that expires after the change, payment owed across it, a run that stands at its stop already).
- Examples: K1 to K31 (limit), Y1 to Y17 (changed year, stream Z in Y16, comparisons in Y17). Not L: L1 to L32 belong to approval-life.
- Models: gym/card-year/third-model/mid-year-rule/ stands on the two models of approval-life (imported, not copied). limit_a tests in front of the decision; limit_b filters version 4's outcome, with the three fields as one number.
- limit_world.py is a Python generator of the world leaf. It reproduces the pinned ingress digests of `fees` and `expiry`, so its stream for `limits` can be trusted as far as that goes. Digests of `limits` are not pinned in the text.
- The generated year alone is incomplete by rule: no barrier inside a window, no payment owed. Beside Z it passes.
- limit_check.py planted: the planted images of proof-design 9.6, and the six wrong programs no invariant sees.
- A table of N5 (back to version 4 after the limit), judged alone by version 5, violates nothing; judged by the version that committed it, V13 speaks at all 21 barriers after the change.
- No break found, nothing for BREAKS.md.
- Commits: d4d1481c third model, 22f92c63 rules, db120df1 engine, d6f2f8af world, 219f53ba proof, then the commits after it.

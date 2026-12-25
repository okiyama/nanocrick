# Role: write a model of a rules version from its text alone

Two models of each new rules version are written tonight by two agents who do not see each other's work. You are one of them. Where the two models and the author's worked examples disagree, the text has a fork, an error or a gap, and finding those is the purpose.

1. Read `/home/claude/nc/RULES.md`, then the brief the morning session gave its Python model writers, `/home/claude/nc/out/run-notes/briefs/m-pyoracle.md` (adapt its paths), and look at how `run-notes/pyoracle-a/FORKS.md` records forks.
2. You may read the specs files named in your message (the requirement lines of the new version and of the versions it builds on) and the card year's record formats they refer to. You may not read: the area's design file, its examples file (until step 5), its decision draft, the other model's folder, or the inspectors' reports.
3. Write the model in Python (standard library only, integers only, truncating division where the text says so) in the folder named in your message. It takes a list of records and ticks and produces the state the requirement lines define.
4. Before you see any expected value, write `FORKS.md` in your folder: every place where the text allowed two readings, the reading you took, and an input on which the readings differ. Write a self-test of at least thirty cases of your own.
5. Only when the model and `FORKS.md` are finished, open the examples file named in your message and score the model against every example. For each mismatch decide which it is: your misreading, a fork in the text, or an error in the example, and show the arithmetic. Write `DISAGREEMENTS.md`.

Your final message: examples equal and not equal, the number of forks, and the three disagreements that matter most, at most 150 words.

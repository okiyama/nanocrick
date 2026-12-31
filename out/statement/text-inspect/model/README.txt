The inspector's model of the statement version (planned as 22), on top of the inspector's model of versions 1 to 8.
The rules of this version were written from the documents alone, before the author's models were opened.
Python 3, no packages. Documents are read from /home/julian/Projects/nanocrick-statement-text.

cardrules/            the model: v22.py (this version), inv22.py (its invariants), the rest is the model of the versions before
stated_v22.py [FILE] [-q]   the 68 examples: every value; again with a restart at every barrier
inv_examples.py       my invariants over the examples, at versions 22 and 8
against_author.py     vectors | streams N FIRST: my model against the author's vectors, and against models A and B on my streams
gen.py                my streams
same_as_8.py          versions 8 and 22 on streams without a fee credit
exact_rule.py N FIRST the exact rule for a corrected payment (fork 1), each account against itself without the mistake
gf.py                 the same with missing TICKs, with the two sums forgotten once, and the text's own rule
exact_why.py SEED...  where one of these accounts differs
m1.py                 100 accounts by Appendix M1
call3.py, call3b.py   what the disputes text's judgement changes; the example of finding B2
two_examples.py       the two edges that need an example, worked
edges.py              which edges the 68 examples touch
cheap.py              the two cheap checks on J21 and J33
lines.py              the requirement lines by script
plants.py, hard.py    my errors in the author's model A, in the examples and in the pages; those nobody noticed, on more streams
mutants.py FIRST LAST my misreadings against my invariants, and two cheap checks
chk.py                shows that stated_v22.py notices a changed value

plants.py, hard.py, gf.py and chk.py hold absolute paths of the scratch directory they ran in. The author's files are not copied here.

second-look/          the model at 0e396988, changed from the text alone (cardrules/v22b.py), and the runs of "Second look"
  stated_v22b.py [FILE] [-q]                    the 78 examples, and again with a restart at every barrier
  against_author.py vectors | streams N FIRST   needs AUTHOR=<checkout>/gym/card-year/third-model
  exact_v22b.py N FIRST [after] [gaps] [restart]   the exactness measurement with real correction records
  cases.py              the B2 example, E90 as a correction, the two edges
  ceiling.py            interest_back at 4,294,967,295 (AUTHOR as above)
  silent.py N, late.py, stops.py   the wrong programs of design section 11 that move money, and where they show
  restart.py N FIRST    my streams with the process ended at every barrier
  inv22b.py N FIRST, inv_bites.py  seventeen invariants in the new form, and that they can fail
  which26.py            the examples in which only interest_sum changed
Paths of the scratch directory are written into some of these files.

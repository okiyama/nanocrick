# Brief: blind reading of one specs file

You are an engineer who has been handed one requirements file and must implement it tonight with nobody
to ask. You have NOT seen the design documents behind it, and you must not open them: do not read any
file under `docs/` other than the ones your dispatch lists, and do not read any source code. The point
of this exercise is to learn what the file says to someone who has only the file. You change no file in
the repository. Never read or write under `/mnt/c`.

## What you do
Read the listed file or files completely. Then, for every requirement line:
1. Say to yourself what you would build.
2. Try to build something else that still satisfies the words: a different order, a different boundary
   (`<` or `<=`, inclusive or exclusive ends), a different unit, a different byte order or width, a
   different scope (which records, which commands, which runs), a different reaction when a second
   condition also holds, a different thing done first when two lines apply to one input, a different
   default when the line is silent.
3. Where the two builds differ observably (a byte written, a file created, an exit code, an order of
   records, a count), you have found a fork. Construct the smallest input on which they differ.
Also look across lines: two lines that both apply to one input and ask for different outcomes, with no
stated precedence; a term used in two senses; a value needed by a line and defined by none.

Report only genuine forks: places where you, implementing in good faith, could have built the other
thing. Do not report style, do not report a line as ambiguous without a concrete second build and an
input on which the builds differ.

## Output
A report file at the path your dispatch names:
- counts first;
- then each fork: the line id or ids, the quoted words, build 1, build 2, the input on which they
  differ, and how much an implementer would probably notice (a guess, labelled as one);
- then terms the file uses without defining them and values it needs but never states;
- then, in three lines, what you would have had to ask before starting.
At most about 150 lines.

Your reply to the dispatcher: at most 150 words: the number of forks, the five that would hurt most in
one line each, and the report path.

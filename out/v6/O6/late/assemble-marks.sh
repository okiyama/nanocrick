#!/bin/bash
# assemble-marks.sh : MARKS.txt from the first agent's rows (late/MARKS-first.txt, as it left them) and
# the rows of gen_marks2.pl for the late work list.
N=~/projects/nanocrick-notes/out/v6/O6; L=$N/late
perl "$L/gen_marks2.pl" > "$L/rows.txt" 2> "$L/rows.summary" || exit 1
{
  echo "# O6, rules version 6 in the oracle. Two parts."
  echo "# Part 1 (first agent, head 9df4fb09): the lines of version 6 handed over, each with the tests that go red under its plant;"
  echo "#   the plants are plants.sh, their logs logs/plants/. Not run again at the later head; no rule changed after them."
  echo "# Part 2 (second agent, head $(cat "$L/wave-head.txt")): the 170 lines of versions 1 to 5 owed at R = 6, the held lines PROOF-1065, 1067, 1205, 206,"
  echo "#   PROOF-207 proved again, STANDIN-025 and 076 to 085; the plants are late/plants-late.sh, their logs logs/late/plants/."
  echo "#   A red test is counted only if it cites the line of its row. $(sed -n 1p "$L/rows.summary")"
  echo "#   $(sed -n 2p "$L/rows.summary")"
  echo "#"
  echo "# ---- part 1 ----"
  grep '^# id' "$L/MARKS-first.txt"
  grep -v '^#' "$L/MARKS-first.txt"
  echo "#"
  echo "# ---- part 2 ----"
  echo "# id | program | proved again (a line that names no version) | reds | tests that go red (first four) | message of the first | plant | how it is known at 6"
  cat "$L/rows.txt"
} > "$N/MARKS.txt"
wc -l "$N/MARKS.txt"; cat "$L/rows.summary"

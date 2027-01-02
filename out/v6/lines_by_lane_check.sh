#!/usr/bin/env bash
# Checks NOTES/out/v6/LINES-BY-LANE.md: every old line that version 6 reaches stands in exactly one lane.
#
#   lines_by_lane_check.sh                 all checks, counts by lane
#   lines_by_lane_check.sh --lane E6       the work list of one lane (after the checks)
#   options: --repo PATH (default ~/projects/nanocrick)  --rev REV (default cc/v6)  --built REV (default e09a6038)
#            --page FILE (default LINES-BY-LANE.md beside this script)
#
# It reads the page, T6/reopened.txt and the specs files of two commits through `git show`. Nothing is checked out,
# and the only files written are in a temporary directory (under ~/projects/cy-scratch where that exists) that is
# removed at the end. Shell, grep and awk: it builds
# nothing, starts no program of the card year, and takes under two seconds. It shares no code and no table with
# T6/reader/lbl/build.sh, which wrote the page.
#
# Checks:
#  1. each line of T6/reopened.txt with first version 6 stands once in column "Lines" of section 3, under one lane
#     of P6.md; nothing else stands there; each row has four cells and its count "(n)" is the number of its ids;
#  2. each line of section 6 stands once there, with a lane and "stays" or "open now", and not in section 3;
#  3. the lines of section 3 are `[ ]` at REV; those of section 6 are `[x]` there (or `[ ]`, if the page says
#     "open now");
#  4. section 4 has one row of seven cells for each rules line of section 3 and no other; its column "marker" is the
#     lane of section 3; a row that J6a marks for both programs names O6 and W6 or E6;
#  5. section 5 has one row of six cells for each proof line of section 3 and no other, with the lane of section 3;
#  6. "(to 6)" in section 3 and the column "to" of sections 4 and 5 agree with reopened.txt (PROOF-397 counts as 6);
#  7. the lines that are `[x]` at BUILT and `[ ]` at REV are exactly those of section 3 and those of reopened.txt
#     with another first version: no opened line is missing from the page;
#  8. each line of reopened.txt with another first version is named in section 8, and no line named in section 8
#     stands in section 3 or 6.
# Exit 0 when all hold, 1 otherwise, 2 for a wrong call.
set -uo pipefail
export LC_ALL=C
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$HOME/projects/nanocrick; REV=cc/v6; BUILT=e09a6038; PAGE=$HERE/LINES-BY-LANE.md; LANE=
while [ $# -gt 0 ]; do
  case "$1" in
    --repo) REPO=$2; shift 2;; --rev) REV=$2; shift 2;; --built) BUILT=$2; shift 2;;
    --page) PAGE=$2; shift 2;; --lane) LANE=$2; shift 2;;
    *) echo "unknown argument: $1" >&2; exit 2;;
  esac
done
REOPENED=$HERE/T6/reopened.txt
for f in "$PAGE" "$REOPENED"; do [ -r "$f" ] || { echo "cannot read $f" >&2; exit 2; }; done
S=$HOME/projects/cy-scratch; [ -d "$S" ] || S=${TMPDIR:-/tmp}
T=$(mktemp -d -p "$S" lblcheck.XXXXXX) || exit 2
trap 'rm -rf "$T"' EXIT
TAB=$(printf '\t')
LANES=" O6 W6 E6 G6 J6a C6 X6 J6b S6 Z6 "
IDRE='(RULES-(LIFE|LIMIT|WIRE|AUTH|SETTLE|STMT|INV)|ENGINE-(OPS|TICK|SETTLE|RUN)|WORLD|PROOF)-[0-9]{3,4}'
: > "$T/bad"
fail() { echo "$*" >> "$T/bad"; }

section() {   # the lines of section N of the page
  awk -v N="$1" '/^## /{ f = ($0 ~ ("^## " N "\\. ")) ; next } f' "$PAGE"
}
markers() {   # id <tab> marker, for every line of the specs files at a commit
  local paths p
  paths=$(git -C "$REPO" ls-tree -r --name-only "$1" docs/intent/gym/card-year | grep -- '-specs\.md$') || return 1
  [ -n "$paths" ] || return 1
  for p in $paths; do git -C "$REPO" show "$1:$p" || return 1; done |
    sed -n 's/^- \[\(.\)\] \*\*NC-GYM-CARD-\([A-Z-]*[0-9]*\)\*\*.*/\2\t\1/p' | sort
}

for n in 3 4 5 6 8; do [ -n "$(section $n)" ] || { echo "the page has no section $n" >&2; exit 2; }; done
markers "$REV" > "$T/now" || { echo "cannot read the specs files at $REV" >&2; exit 2; }
markers "$BUILT" > "$T/built" || { echo "cannot read the specs files at $BUILT" >&2; exit 2; }
for r in now built; do
  d=$(cut -f1 "$T/$r" | uniq -d | head -3 | tr '\n' ' '); [ -z "$d" ] || fail "an id stands twice in the specs files ($r): $d"
done

# what is expected: id <tab> 6 or -   (the last version, from reopened.txt)
awk -F'\t' '$3=="6"{ print $1 "\t" ($4=="6" ? "6" : "-") }' "$REOPENED" | sort > "$T/expect"
awk -F'\t' '$3!="6"{ print $1 }' "$REOPENED" | sort > "$T/elsewhere"

# section 3: id <tab> lane <tab> 6 or -
section 3 | awk -v LANES="$LANES" -v IDRE="$IDRE" -v BAD="$T/bad" '
/^### / { lane=$2; if (!index(LANES, " " lane " ")) print "section 3: " lane " is no lane of P6.md" >> BAD; next }
/^\|/ && !/^\|[-| ]+\|$/ && !/^\| Leaf and section/ {
  n=split($0, c, "|"); if (n!=6) { print "section 3: a row of " lane " has " n-2 " cells" >> BAD; next }
  s=c[3]; k=0
  while (match(s, IDRE "( \\(to 6\\))?")) {
    x=substr(s, RSTART, RLENGTH); t=(x ~ /\(to 6\)/) ? "6" : "-"; sub(/ \(to 6\)/, "", x); print x "\t" lane "\t" t; k++
    s=substr(s, 1, RSTART-1) substr(s, RSTART+RLENGTH) }
  gsub(/[ ,]/, "", s); if (s!="") print "section 3, " lane ": cell Lines holds more than ids: " s >> BAD
  h=c[2]; gsub(/^ +| +$/, "", h)
  if (!match(h, /\([0-9]+\)$/) || substr(h, RSTART+1, RLENGTH-2)+0 != k) print "section 3, " lane ": the count in \"" h "\" is not " k >> BAD
}' | sort > "$T/s3"
cut -f1 "$T/s3" | uniq -d | while read -r i; do fail "$i stands more than once in section 3"; done
cut -f1 "$T/s3" | sort -u > "$T/s3.ids"
comm -23 <(cut -f1 "$T/expect") "$T/s3.ids" | while read -r i; do fail "$i is open for version 6 and stands in no lane"; done
comm -13 <(cut -f1 "$T/expect") "$T/s3.ids" | while read -r i; do fail "$i stands in section 3 and is not among the lines opened for version 6"; done
join -t"$TAB" "$T/expect" <(sort -u "$T/s3") | awk -F'\t' '$2!=$4{ print $1 }' | while read -r i; do fail "$i: \"(to 6)\" in section 3 disagrees with reopened.txt"; done

# section 6: id <tab> lane <tab> stays or open now
section 6 | awk -v LANES="$LANES" -v BAD="$T/bad" '
/^\|/ && !/^\|[-| ]+\|$/ && !/^\| Line / {
  n=split($0, c, "|"); for (i=2; i<n; i++) gsub(/^ +| +$/, "", c[i])
  if (n!=7) { print "section 6: the row of " c[2] " has " n-2 " cells" >> BAD; next }
  if (!index(LANES, " " c[3] " ")) print "section 6: " c[2] " has the lane \"" c[3] "\"" >> BAD
  if (c[4]!="stays" && c[4]!="open now") print "section 6: " c[2] " has the marker word \"" c[4] "\"" >> BAD
  print c[2] "\t" c[3] "\t" c[4] }' | sort > "$T/s6"
grep -vE "^$IDRE$TAB" "$T/s6" | cut -f1 | while read -r i; do fail "section 6: \"$i\" is no id"; done
cut -f1 "$T/s6" | uniq -d | while read -r i; do fail "$i stands twice in section 6"; done
cut -f1 "$T/s6" | sort -u > "$T/s6.ids"
comm -12 "$T/s3.ids" "$T/s6.ids" | while read -r i; do fail "$i stands in section 3 and in section 6"; done

# the markers of the specs files
join -t"$TAB" -a1 -e missing -o 0,2.2 "$T/s3.ids" "$T/now" | awk -F'\t' '$2!=" "{ print $1 "\t" $2 }' |
  while IFS="$TAB" read -r i m; do fail "$i stands in section 3 and is [$m] at $REV"; done
join -t"$TAB" -a1 -e missing -o 0,1.3,2.2 "$T/s6" "$T/now" | awk -F'\t' '!($3=="x" || ($3==" " && $2=="open now")){ print $1 "\t" $3 }' |
  while IFS="$TAB" read -r i m; do fail "$i stands in section 6 and is [$m] at $REV"; done
join -t"$TAB" "$T/now" "$T/built" | awk -F'\t' '$2==" " && $3=="x"{ print $1 }' | sort > "$T/opened"
sort -u "$T/s3.ids" "$T/elsewhere" > "$T/onpage"
comm -23 "$T/opened" "$T/onpage" | while read -r i; do fail "$i was [x] at $BUILT, is open at $REV and is not on the page"; done
comm -13 "$T/opened" "$T/onpage" | while read -r i; do fail "$i is on the page as opened and was not [x] at $BUILT and [ ] at $REV"; done

# section 8
section 8 | grep -oE "$IDRE" | sort -u > "$T/s8.ids"
comm -23 "$T/elsewhere" "$T/s8.ids" | while read -r i; do fail "$i is open, not version 6's, and missing from section 8"; done
sort -u "$T/s3.ids" "$T/s6.ids" | comm -12 - "$T/s8.ids" | while read -r i; do fail "$i stands in section 8 and in a lane"; done

# section 4: id <tab> marker <tab> 6 or - <tab> oracle <tab> pipeline <tab> checker
section 4 | awk -v BAD="$T/bad" '
/^\|/ && !/^\|[-| ]+\|$/ && !/^\| Line / {
  n=split($0, c, "|"); for (i=2; i<n; i++) gsub(/^ +| +$/, "", c[i])
  if (n!=9) { print "section 4: the row of " c[2] " has " n-2 " cells" >> BAD; next }
  if ((c[4]!="O6" && c[4]!="-") || (c[5]!="W6" && c[5]!="E6" && c[5]!="G6" && c[5]!="-") || (c[6]!="C6" && c[6]!="J6a" && c[6]!="-"))
    print c[2] ": section 4 names a lane that cannot be meant" >> BAD
  if (c[7]=="J6a" && c[6]=="-" && !(c[4]=="O6" && (c[5]=="W6" || c[5]=="E6")))
    print c[2] ": J6a marks it for both programs, and one of them has no lane" >> BAD
  print c[2] "\t" c[7] "\t" (c[8]=="6" ? "6" : "-") "\t" c[4] "\t" c[5] "\t" c[6] }' | sort > "$T/s4"
cut -f1 "$T/s4" | uniq -d | while read -r i; do fail "$i stands twice in section 4"; done
diff <(grep '^RULES-' "$T/s3") <(cut -f1-3 "$T/s4") | grep '^[<>]' | cut -f1 | sed 's/^[<>] //' | sort -u |
  while read -r i; do fail "$i: section 4 and section 3 differ (missing, another lane, or another end)"; done

# section 5: id <tab> lane <tab> 6 or -
section 5 | awk -v BAD="$T/bad" '
/^\|/ && !/^\|[-| ]+\|$/ && !/^\| Line / {
  n=split($0, c, "|"); for (i=2; i<n; i++) gsub(/^ +| +$/, "", c[i])
  if (n!=8) { print "section 5: the row of " c[2] " has " n-2 " cells" >> BAD; next }
  print c[2] "\t" c[4] "\t" (c[7]=="6" ? "6" : "-") }' | sort > "$T/s5"
cut -f1 "$T/s5" | uniq -d | while read -r i; do fail "$i stands twice in section 5"; done
diff <(grep '^PROOF-' "$T/s3" | awk -F'\t' -v OFS='\t' '$1=="PROOF-397"{ $3="6" } { print }') "$T/s5" | grep '^[<>]' | cut -f1 | sed 's/^[<>] //' | sort -u |
  while read -r i; do fail "$i: section 5 and section 3 differ (missing, another lane, or another end)"; done

# the report
if [ -n "$LANE" ]; then
  echo "$LANE holds:"; awk -F'\t' -v L="$LANE" '$2==L{ print "  " $1 }' "$T/s3"
  echo "$LANE owes evidence for lines another lane holds (section 4):"
  awk -F'\t' -v L="$LANE" '$2!=L && ($4==L || $5==L || $6==L){ print "  " $1 "  (marker: " $2 ")" }' "$T/s4"
  echo "$LANE proves again at version 6 (section 6):"
  awk -F'\t' -v L="$LANE" '$2==L{ print "  " $1 ($3=="open now" ? "  (open now)" : "") }' "$T/s6"
else
  printf '%-5s %5s %5s %6s %5s %5s %8s %12s\n' lane stand rules engine world proof evidence version-less
  for L in $LANES; do
    awk -F'\t' -v L="$L" '
      FILENAME==ARGV[1] { if ($2==L) { n++; split($1, p, "-"); t[p[1]]++ } next }
      FILENAME==ARGV[2] { for (c=4; c<=6; c++) if ($c==L && $2!=L) e++; next }
      $2==L { v++ }
      END { printf "%-5s %5d %5d %6d %5d %5d %8d %12d\n", L, n, t["RULES"], t["ENGINE"], t["WORLD"], t["PROOF"], e, v }' "$T/s3" "$T/s4" "$T/s6"
  done
  printf '%-5s %5d %44s %12d\n' all "$(wc -l < "$T/s3.ids")" "" "$(wc -l < "$T/s6.ids")"
  echo "expected for version 6: $(wc -l < "$T/expect"); open and not version 6's: $(wc -l < "$T/elsewhere"); opened since $BUILT: $(wc -l < "$T/opened")"
fi
if [ -s "$T/bad" ]; then
  echo; echo "$(wc -l < "$T/bad") FAILED:"; sed 's/^/  /' "$T/bad"; exit 1
fi
echo; echo "every line stands in exactly one lane; all checks hold"

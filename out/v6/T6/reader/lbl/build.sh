#!/usr/bin/env bash
# build.sh > ../../../LINES-BY-LANE.md
# Writes the page from: ../../reopened.txt (the opened lines), info.tsv (id, file, section, marker, line number; made
# by awk from the specs files of cc/v6 at a3964d8f), cites.tsv (which source areas cite an id), the notes-*.tsv and
# vless.tsv (my notes), prose-*.md (the text between the tables). Shell and awk only. It also writes
# lines-by-lane.tsv: id, file, section, subsection, last version, lane, oracle, pipeline, checker, kind, line number.
set -euo pipefail
cd "$(dirname "$0")"
T=$(mktemp -d -p "$HOME/projects/cy-scratch/t6reader.DS66/lbl")
trap 'rm -rf "$T"' EXIT

# ---- the assignment: id file sec sub upto holder oracle pipe proof kind line
awk -F'\t' '
FILENAME==ARGV[1] { if ($3==6) { want[$1]=1; upto[$1]=$4 } next }
FILENAME==ARGV[2] { cite[$1]=" " $2 " "; next }
FILENAME==ARGV[3] { if (!($1 in want)) next
  id=$1; f=$2; sec=$3; sb=$4; c=cite[id]; oracle="-"; pipe="-"; proof="-"; kind="";
  has_o = (c ~ / oracle=/);
  impl_e = (c ~ / (ops|settle|run)=/);
  pipe_e = impl_e || (c ~ / t:(ops|settle|request-limit|run-start|run-assemble)=/);
  impl_w = (c ~ / wire=/); pipe_w = impl_w || (c ~ / t:wire=/);
  if (id ~ /^WORLD-/) holder="G6";
  else if (id ~ /^PROOF-/) {
    n=id; sub(/^PROOF-/,"",n);
    if (index(" 004 050 575 577 646 666 ", " " n " ")) holder="J6a";
    else if (index(" 639 1068 1177 1234 ", " " n " ")) holder="X6";
    else if (index(" 206 597 1065 1067 1205 ", " " n " ")) holder="O6";
    else if (index(" 083 088 397 435 642 1253 ", " " n " ")) holder="S6";
    else holder="C6";
  }
  else if (id ~ /^ENGINE-/) {
    holder = index(" ENGINE-RUN-036 ENGINE-RUN-145 ENGINE-RUN-146 ENGINE-RUN-148 ENGINE-RUN-202 ENGINE-RUN-207 ENGINE-RUN-209 ", " " id " ") ? "W6" : "E6";
    pipe=holder;
  }
  else {
    no_oracle = index(" RULES-WIRE-013 RULES-WIRE-143 RULES-STMT-063 RULES-STMT-064 RULES-STMT-103 RULES-INV-019 RULES-INV-020 RULES-INV-021 RULES-LIFE-003 RULES-LIFE-004 ", " " id " ");
    if (!no_oracle && has_o) oracle="O6";
    if (id=="RULES-LIMIT-004" || id=="RULES-LIMIT-005" || (impl_w && !impl_e)) pipe="W6";
    else if (pipe_e) pipe="E6"; else if (pipe_w) pipe="W6";
    if (c ~ / p:(check|report_cmd)=/) proof="C6";
    if (sec=="INV: invariants V1 to V25" || sec=="LIFE: invariants" || sec=="LIMIT: invariants") { holder="J6b"; kind="invariant" }
    else if (id ~ /^RULES-INV-(019|020|021)$/) { holder="C6"; kind="checker" }
    else if (id ~ /^RULES-STMT-(063|064|103)$/) { holder="C6"; kind="text"; oracle="-" }
    else if (id=="RULES-WIRE-013" || id=="RULES-WIRE-143" || id=="RULES-LIFE-003") { holder="J6a"; kind="command"; proof="J6a"; pipe=(id=="RULES-WIRE-013") ? "W6" : "G6"; sec=sec " (no oracle)" }
    else if (id=="RULES-LIFE-004") { holder="E6"; kind="manifest"; pipe="E6" }
    else { holder="J6a"; kind="both"; if (oracle!="O6" || (pipe!="W6" && pipe!="E6")) { print "no lane for a program: " id > "/dev/stderr"; exit 1 } }
  }
  if ($5!=" ") { print id " is not open" > "/dev/stderr"; exit 1 }
  print id "\t" f "\t" sec "\t" sb "\t" upto[id] "\t" holder "\t" oracle "\t" pipe "\t" proof "\t" kind "\t" $6; seen[id]=1
}
END { for (i in want) if (!(i in seen)) { print i " is not in the specs files" > "/dev/stderr"; exit 1 } }
' ../../reopened.txt cites.tsv info.tsv > "$T/a.tsv"
[ "$(wc -l < "$T/a.tsv")" = 420 ]
cp "$T/a.tsv" lines-by-lane.tsv

lane_table() {   # the groups of one lane
awk -F'\t' -v L="$1" '
BEGIN { fo["rules"]=1; fo["approval-life"]=2; fo["mid-year-rule"]=3; fo["engine"]=4; fo["world"]=5; fo["proof"]=6 }
FILENAME==ARGV[1] { note[$1 "\t" $2 "\t" $3 "\t" $4]=$5 "\t" $6; next }
$6==L { k=$2 "\t" $3 "\t" $4; if (!(k in n)) { n[k]=0; first[k]=$11+0; file[k]=$2 } n[k]++; if ($11+0<first[k]) first[k]=$11+0
        ids[k]=ids[k] (ids[k]=="" ? "" : "\034") sprintf("%07d", $11) "\035" $1 ($5=="6" ? " (to 6)" : "") }
END {
  m=0; for (k in n) key[++m]=k
  for (i=1;i<=m;i++) for (j=i+1;j<=m;j++) { a=key[i]; b=key[j]; if (fo[file[a]]*1000000+first[a] > fo[file[b]]*1000000+first[b]) { key[i]=b; key[j]=a } }
  if (m) { print "| Leaf and section | Lines | Delivers | Shares, and who goes first |"; print "|---|---|---|---|" }
  for (i=1;i<=m;i++) { k=key[i]; split(k,p,"\t"); nk=L "\t" k
    if (nk in note) nt=note[nk];
    else if (L=="J6a" && p[1]!="proof" && p[2] ~ /\(no oracle\)$/) nt="code, test\tG6 first (the defaults of `Rules::of(6)`, the line `rules_version` of the manifest), then the command line";
    else if (L=="J6a" && p[1]!="proof") nt="marker\tO6, and W6 or E6 as section 4 says";
    else if (L=="J6b") nt="marker\tC6 first: the checker evaluates the invariant on an image of version 6 and reports a planted violation. Then the cases show it evaluated on a stream of version 6";
    else if (L=="C6") nt="code, test\tJ6a first (a run of version 6 to judge or to report)";
    else { print "no note for " nk > "/dev/stderr"; exit 1 }
    split(nt,q,"\t"); c=split(ids[k],e,"\034"); for (x=1;x<=c;x++) for (y=x+1;y<=c;y++) if (e[x]>e[y]) { t=e[x]; e[x]=e[y]; e[y]=t }
    s=""; for (x=1;x<=c;x++) { split(e[x],g,"\035"); s=s (x>1 ? ", " : "") g[2] }
    print "| " p[1] ": " p[2] (p[3]=="" ? "" : " / " p[3]) " (" n[k] ") | " s " | " q[1] " | " q[2] " |" }
}' notes-groups.tsv "$T/a.tsv"
}

cat prose-1.md
echo
echo '| Lane | Lines that stand in it | rules | engine | world | proof | Evidence owed for lines another lane holds | Version-less lines |'
echo '|---|---|---|---|---|---|---|---|'
awk -F'\t' '
FILENAME==ARGV[1] { v[$2]++; nv++; next }
{ h[$6]++; split($1,p,"-"); l[$6 "," p[1]]++; t[p[1]]++; for (c=7;c<=9;c++) if ($c!="-" && $c!=$6) e[$c]++ }
END { n=split("O6 W6 E6 G6 J6a C6 X6 J6b S6 Z6",L," ")
  for (i=1;i<=n;i++) { x=L[i]; printf "| %s | %d | %d | %d | %d | %d | %d | %d |\n", x, h[x], l[x ",RULES"], l[x ",ENGINE"], l[x ",WORLD"], l[x ",PROOF"], e[x], v[x] }
  printf "| all | %d | %d | %d | %d | %d | | %d |\n", NR-nv, t["RULES"], t["ENGINE"], t["WORLD"], t["PROOF"], nv }' vless.tsv "$T/a.tsv"
echo
cat prose-2.md
echo
for L in O6 W6 E6 G6 J6a C6 X6 J6b S6 Z6; do
  echo "### $L"; echo
  awk -F'\t' -v L="$L" '$1==L{print $2}' prose-lanes.tsv; echo
  lane_table "$L" > "$T/t"; if [ -s "$T/t" ]; then cat "$T/t"; echo; fi
done
cat prose-4.md
echo
echo '| Line | What it asks for | oracle | pipeline or world | checker, report, command | marker | to |'
echo '|---|---|---|---|---|---|---|'
awk -F'\t' '
FILENAME==ARGV[1] || FILENAME==ARGV[2] { ask[$1]=$2; next }
$1 ~ /^RULES-/ { s=$3; sub(/ \(no oracle\)$/,"",s); a=($1 in ask) ? ask[$1] : ask[s]; if (a=="") { print "no ask for " $1 > "/dev/stderr"; exit 1 }
  u=$5; if (u=="see text") u="later"; o=($2=="rules") ? 1 : ($2=="approval-life") ? 2 : 3
  printf "%d\t%07d\t", o, $11; print "| " $1 " | " a " | " $7 " | " $8 " | " $9 " | " $6 " | " u " |" }' notes-secask.tsv notes-ask.tsv "$T/a.tsv" > "$T/s4"
[ "$(wc -l < "$T/s4")" = 183 ]
sort -t"$(printf '\t')" -k1,1n -k2,2n "$T/s4" | cut -f3-
echo
cat prose-4b.md
echo
echo '| Line | What it asks for | lane | before it | Delivers | to |'
echo '|---|---|---|---|---|---|'
awk -F'\t' '
FILENAME==ARGV[1] { a["PROOF-" $1]=$2; b["PROOF-" $1]=($3=="" ? "-" : $3); d["PROOF-" $1]=$4; next }
$1 ~ /^PROOF-/ { if (!($1 in a)) { print "no note for " $1 > "/dev/stderr"; exit 1 }
  u=$5; if (u=="see text") u="later"; if ($1=="PROOF-397") u="6"; print "| " $1 " | " a[$1] " | " $6 " | " b[$1] " | " d[$1] " | " u " |"; n++ }
END { if (n!=56) { print n " proof lines" > "/dev/stderr"; exit 1 } }' notes-proof.tsv "$T/a.tsv"
echo
cat prose-6.md
echo
echo '| Line | lane | Marker | before it | What is shown at version 6 |'
echo '|---|---|---|---|---|'
awk -F'\t' 'FILENAME==ARGV[1] { mk[$1]=$5; next } { if (mk[$1]!="x") { print $1 " is not [x]" > "/dev/stderr"; exit 1 } print "| " $1 " | " $2 " | " $3 " | " ($4=="" ? "-" : $4) " | " $5 " |" }' info.tsv vless.tsv
echo
cat prose-6b.md
echo
G=$(awk -F'\t' '$5=="6"{printf "%s%s", (n++ ? ", " : ""), $1} END{printf ", PROOF-397"}' "$T/a.tsv")
echo "**Close at version 6 and stay closed (30):** $G. Each ends at 6 in its own words; \`PROOF-397\` names version 6 alone."
echo
awk -F'\t' '$5!="6" && $1!="PROOF-397"{split($1,p,"-"); t[p[1]]++; n++} END{printf "**Close at version 6 and are opened again when the text of version 7 is joined (%d):** every other line of sections 3 to 5 (rules %d, engine %d, world %d, proof %d). ", n, t["RULES"], t["ENGINE"], t["WORLD"], t["PROOF"]}' "$T/a.tsv"
cat prose-7.md
L8=$(awk -F'\t' '$3!=6 && $3!="year change"{printf "%s%s (%s)", (n++ ? ", " : ""), $1, $3}' ../../reopened.txt)
N8=$(awk -F'\t' '$3!=6 && $3!="year change"' ../../reopened.txt | wc -l)
echo "- **First claimed at a later version ($N8):** $L8."
echo
cat prose-9.md

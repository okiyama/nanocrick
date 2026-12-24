#!/usr/bin/env bash
# Reproduces the red team's claimed breaks of 24 December against one binary. Usage: redteam-verify.sh BINARY SCRATCH
# Each block prints what the claim says should not happen, and what happened. Nothing outside SCRATCH is touched.
B=$1; W=$2; rm -rf "$W"; mkdir -p "$W"; cd "$W" || exit 1
R() { prlimit --core=1:1 "$B" "$@"; }
fin() { R run --fixture "${2:-short}" --dir "$1" >/dev/null 2>&1; }
say() { printf '%-4s %s\n' "$1" "$2"; }
fin S; REF=$(sed -n 's/^digest *//p' S/digest.txt | head -1); [ -n "$REF" ] || REF=$(R run --dir S 2>/dev/null | sed -n 's/^digest *//p'); echo "reference digest of short: $REF"

# R1 the orphaned life
fails=0; for i in 1 2 3 4 5 6; do rm -rf o$i; R run --fixture short --dir o$i --kill-seed 7 --kills 1 >/dev/null 2>&1 & p=$!
  for n in $(seq 400); do [ -e o$i/kill-7-1/reference/epochs.tsv ] && break; sleep 0.01; done; kill -9 $p 2>/dev/null; wait $p 2>/dev/null
  R run --fixture short --dir o$i --kill-seed 7 --kills 1 >r1.out 2>r1.err; e=$?; [ $e = 0 ] || { fails=$((fails+1)); last="exit $e: $(tail -1 r1.err | cut -c1-150)"; }; done
say R1 "repeat of a kill run whose parent was killed: $fails of 6 failed; ${last:-none}"
# R2, R3 export's temporary name
echo precious > notes.tmp; R export S --out notes >/dev/null 2>&1; say R2 "export --out notes: exit $?, notes.tmp now: $( [ -e notes.tmp ] && cat notes.tmp || echo GONE )"
mkdir y; R export S --out y >/dev/null 2>&1; say R3 "export --out <directory>: exit $?, left behind: $(ls -d y.tmp 2>/dev/null || echo nothing)"
# R4 export over another run's file
fin e; R export S --out e/egress.bin >/dev/null 2>&1; x=$?; R run --dir e >r4.out 2>&1; say R4 "export onto another run's egress.bin: exit $x; then run --dir e: exit $?, digest $(sed -n 's/^digest *//p' r4.out | cut -c1-12)"
# R5 refusal after generating
R run --fixture short --dir k --keep-images 99 >/dev/null 2>&1; say R5 "run --keep-images 99: exit $?, files left: $(ls k 2>/dev/null | tr '\n' ' ')"
# R7 --fresh on a directory that never held a run
mkdir -p u/images; echo photo > u/images/holiday.jpg; R run --fixture short --dir u --fresh >/dev/null 2>&1; say R7 "run --fresh where no run was: exit $?, foreign images/holiday.jpg: $( [ -e u/images/holiday.jpg ] && echo kept || echo DELETED )"
# R8 ignored option
R report summary S --account 2 >/dev/null 2>r8.err; say R8 "report summary --account 2: exit $?, stderr: $(head -c 80 r8.err)"
# R9 a savepoint of 2 TB
cp -r S h; truncate -s 2T h/sp.a; R export h >/dev/null 2>r9.err; say R9 "export with a sparse 2 TB sp.a: exit $?, $(head -1 r9.err | cut -c1-90)"
# R10 check without the dead letters
fin X hostile-short; rm X/dlq.bin; R check X >r10.out 2>&1; say R10 "check with dlq.bin removed: exit $?, $(grep -i violations r10.out | head -1)"
# R11 generate over a run's stream
fin g; rm g/ingress.manifest; a=$(sha256sum < g/ingress.bin | cut -c1-8); R generate --dir g --world payments >/dev/null 2>&1; x=$?; say R11 "generate over a run whose manifest is gone: exit $x, ingress $a -> $(sha256sum < g/ingress.bin | cut -c1-8)"
# R12 a refused run creates sinks
fin z; : > z/sp.a; : > z/sp.b; rm z/egress.bin z/dlq.bin; R run --dir z >/dev/null 2>r12.err; say R12 "refused run, sinks absent before: exit $?, now: $(ls z | grep -E 'egress|dlq' | tr '\n' ' ') ($(head -1 r12.err | cut -c1-60))"
# R13 another stream's epochs.tsv
fin q; fin G golden; cp G/epochs.tsv q/epochs.tsv; R check q >/dev/null 2>&1; x=$?; R run --dir q >/dev/null 2>&1; say R13 "another stream's epochs.tsv: check exit $x, run exit $?"
# R16 epoch 8 of 9 judged
cp -r S m; rm m/sp.a m/epochs.tsv; R check m >r16.out 2>&1; say R16 "check without sp.a and epochs.tsv: exit $?, $(grep -m1 -i 'epoch' r16.out | cut -c1-80)"
# R17 fifo
cp -r S f; rm f/epochs.tsv; mkfifo f/epochs.tsv; timeout 5 prlimit --core=1:1 "$B" run --dir f >/dev/null 2>&1; say R17 "run with a FIFO as epochs.tsv: exit $? (124 = still hanging after 5 s)"
# R19 export falls back to an older image
cp -r S n; R export n >/dev/null 2>&1; b=$(sha256sum < n/export.bin | cut -c1-8); newest=sp.a; python3 - n/$newest <<'P'
import sys
f = open(sys.argv[1], "r+b"); f.seek(5000); c = f.read(1)[0]; f.seek(5000); f.write(bytes([c ^ 1])); f.close()
P
R export n >r19.out 2>r19.err; say R19 "export after one flipped bit in sp.a: exit $?, export.bin $b -> $(sha256sum < n/export.bin | cut -c1-8), said: $(cat r19.out r19.err | tr '\n' ' ' | cut -c1-110)"
# R21 a manifest digit before the first run
R generate --fixture short --dir v >/dev/null 2>&1; grep -m1 beyond v/ingress.manifest; sed -i 's/^\(clearings_beyond_range.*\)60/\161/' v/ingress.manifest; R run --dir v >r21.out 2>&1; x=$?; R check-stream v >/dev/null 2>&1; y=$?; say R21 "one digit changed in the manifest: run exit $x, digest $(sed -n 's/^digest *//p' r21.out | cut -c1-12) (reference ${REF:0:12}), check-stream exit $y"
# R22 closed standard output
R run --dir S >&-; say R22 "run with standard output closed: exit $?"
R check S 1</dev/null; say R22 "check with standard output open for reading only: exit $?"
# R23 no thread to be had, R24 no memory
(ulimit -u 1; R run --fixture short --dir t >/dev/null 2>r23.err); say R23 "run where no thread can be made: exit $?, $(head -2 r23.err | tr '\n' ' ' | cut -c1-120)"
(ulimit -v 8000; R run --fixture short --dir w >/dev/null 2>r24.err); say R24 "run in 8 MB of address space: exit $?, $(head -1 r24.err | cut -c1-90)"
# R25, R26 links
R generate --fixture short --dir l >/dev/null 2>&1; ln l/ingress.bin l/digest.txt; R run --dir l >r25.out 2>&1; x=$?; R run --dir l >/dev/null 2>&1; say R25 "digest.txt a hard link of the ingress: exit $x, the next run: exit $?"
R generate --fixture short --dir j >/dev/null 2>&1; echo keep > outside.txt; ln -s "$W/outside.txt" j/digest.txt; R run --dir j >/dev/null 2>&1; say R26 "digest.txt a link to a file outside: exit $?, outside.txt now: $(head -c 30 outside.txt | tr '\n' ' ')"
# R27 a refusal that leaves a lock file
R run --world payments --approvals-per-account 1 --dir c >/dev/null 2>&1; say R27 "refused parameters: exit $?, left: $(ls c 2>/dev/null | tr '\n' ' ')"
# R31 bytes appended to egress while the run is alive: hold it with SIGSTOP
hit=0; for i in 1 2 3 4 5 6 7 8; do rm -rf a$i; R generate --world slice --accounts 200 --dir a$i >/dev/null 2>&1; R run --dir a$i >r31.out 2>&1 & p=$!; sleep 0.15; kill -STOP $p 2>/dev/null && [ -e a$i/egress.bin ] && head -c 10 /dev/zero >> a$i/egress.bin; kill -CONT $p 2>/dev/null; wait $p; x=$?; s=$(stat -c %s a$i/egress.bin); [ $x = 0 ] && [ $((s % 128)) != 0 ] && hit=$((hit+1)); done
say R31 "ten bytes appended to egress.bin during a run: $hit of 8 runs exited 0 over a file with a torn record"
# R34 a run that exits 1 still prints a digest
echo "done"

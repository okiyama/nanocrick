#!/bin/bash
# All runs that may have neighbours, in one slot.
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=2; I=/home/julian/projects/nanocrick-notes/out/v5/m3/inspect; D=/home/julian/projects/cy-scratch/tmp.7V6zn3jZ9F
r() { n=$1; d=$2; shift 2; cd $D/$d; timeout 40m "$@" > $I/logs/$n.log 2>&1; echo "$n exit $? $(awk '/^test result/{p+=$4;f+=$6;i+=$8} END{print "passed",p+0,"failed",f+0,"ignored",i+0}' $I/logs/$n.log) compiled $(grep -c Compiling $I/logs/$n.log)"; grep -E '^test .* FAILED$' $I/logs/$n.log | grep -v '^test result' | head -6; }
T="cargo test --no-fail-fast -p nc-gym-card"
tail -1 ~/projects/clock.log; cat /proc/loadavg
r control-readme repo $T --test proof-matrix readme_shows
for p in p06 p07 p08 p09; do git -C $D/repo apply $I/plants/$p*.patch; r $p-readme repo $T --test proof-matrix readme_shows; git -C $D/repo checkout -q -- .; done
r p02-lib A $T --lib proof::measure; r p10-lib A $T --lib proof::kills
r p03-settle B $T --test settle; r p03-matrix B $T --test proof-matrix
r p04-settle C $T --test settle; r p04-matrix C $T --test proof-matrix; r p04-lib C $T --lib limit
r p05-ops D $T --test ops; r p05-matrix D $T --test proof-matrix readme_shows
r p14-oracle E cargo test --no-fail-fast -p nc-gym-card-oracle; r p14-compare E $T --lib compare
r readme-cmds repo python3 -I $I/readme_cmds.py $D/repo; tail -4 $I/logs/readme-cmds.log
r models repo bash -c 'cd gym/card-year/third-model/approval-life && python3 -B check.py examples; echo ex $?; python3 -B check.py vectors; echo vec $?; python3 -B check.py compare; echo cmp $?'; grep -E '^(ex|vec|cmp) ' $I/logs/models.log
r timing repo cargo test --release -p nc-gym-card --test proof-measure -- --ignored --exact scale_long_the_settlement_steps_of_the_year_are_timed_without_and_with_the_look_at_every_approval --nocapture
tail -1 ~/projects/clock.log; git -C $D/repo status --short; echo slot-done

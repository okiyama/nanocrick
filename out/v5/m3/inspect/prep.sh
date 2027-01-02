#!/bin/bash
# One clone per set of plants that cannot hide each other; everything is built before any run. usage: prep.sh
export PATH="$HOME/.cargo/bin:$HOME/micromamba/envs/nc-tools/bin:$PATH" CARGO_BUILD_JOBS=4; I=/home/julian/projects/nanocrick-notes/out/v5/m3/inspect; D=/home/julian/projects/cy-scratch/tmp.7V6zn3jZ9F
mv -n $D/plants $D/A
set_up() { c=$1; shift; [ -d $D/$c ] || { git clone -q ~/projects/nanocrick $D/$c && git -C $D/$c checkout -q e09a603844e094c852c834da94d3662f2d19b98b; }
  for p in "$@"; do git -C $D/$c apply $I/plants/$p*.patch || echo "no apply $p"; done
  (cd $D/$c && cargo test -p nc-gym-card -p nc-gym-card-oracle --no-run > $I/logs/build-$c.log 2>&1; echo "$c built $?: $(git status --short | tr '\n' ' ')"); }
set_up A p02 p10 p11; set_up B p03; set_up C p04; set_up D p05; set_up E p14; set_up F; echo prepared

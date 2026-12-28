. /home/julian/Projects/nanocrick-fix-export-inspect/target/insp/lib.sh
E="$CY export"; r() { cp -a "$TPL" "$1"; }; slim() { r "$1"; rm -rf "$1/images"; mkdir "$1/images"; }
echo "== INSPECT 1"
new; r run; rm -rf run/images; mkdir -p archive/images; ln -s ../archive/images run/images; prec cold/epoch-1.img; ln -s ../../cold/epoch-1.img archive/images/epoch-1.img
say "1a" cold/epoch-1.img "64 kept" $E run --out cold/epoch-1.img
new; slim run; mkdir -p archive/more; ln -s ../../archive/more run/images/more; prec cold/epoch-1.img; ln -s ../../cold/epoch-1.img archive/more/epoch-1.img
say "1b" cold/epoch-1.img "64 kept" $E run --out cold/epoch-1.img
new; slim run; prec archive/epoch-1.img; ln -s ../../archive/epoch-1.img run/images/epoch-1.img; chmod 0311 run/images; say "2 images 0311" archive/epoch-1.img "74 kept" $E run --out archive/epoch-1.img; chmod 755 run/images
rm run/images/epoch-1.img; ln -s ../../hop/epoch-1.img run/images/epoch-1.img; ln -s archive hop; say "3 hop" @hop "64 kept" $E run --out hop
echo "== INSPECT 2"
new; r run; slim other; prec cold/e; ln -s ../../cold/e other/images/epoch-1.img; prec cold/sp.a; rm other/sp.a; ln -s ../cold/sp.a other/sp.a; ln -s other l; ln -s other/.. up
for f in other/../cold/e l/../cold/e up/cold/e other/images/../../cold/e; do say "1 $f" cold/e "64 kept" $E run --out $f; done; say "1 sp.a" cold/sp.a "64 kept" $E run --out other/../cold/sp.a
new; slim d; prec d/export.bin; ln -s ../export.bin d/images/epoch-1.img; say "default export through a link: stated" d/export.bin "0 LOST" $E d; prec d/export.bin; say "the same with --out" d/export.bin "64 kept" $E d --out d/export.bin
new; r d; r o; rm o/ingress.manifest; prec o/sp.a; say "passed run without manifest: stated" o/sp.a "0 LOST" $E d --out o/sp.a
echo "== INSPECT 3"
new; mkdir outer; cp "$TPL/ingress.manifest" outer/; r outer/images; r outer/kill-7-1; r outer/base; r outer/compare.tmp
for x in images/epoch-1.img kill-7-1/kills.txt base/x compare.tmp/x; do prec outer/$x; say "1 $x" outer/$x "64 kept" $E outer/${x%/*} --out outer/$x; done
new; r run; slim d; mkdir -p far/deep/d far/deep/cold; ln -s ../../cold/f d/images/epoch-1.img
for a in "d 64_kept" "far/deep/d 0_LOST"; do set -- $a; prec cold/f; say "2 DIR=$1 (loss stated)" cold/f "${2/_/ }" ns "mount --bind d far/deep/d" $E $1 --out cold/f; done
prec cold/f; say "2 M2 (loss stated)" cold/f "0 LOST" ns "mount --bind d far/deep/d" $E run --out far/deep/d/../../../cold/f
cd "$W"; chmod -R u+rwx "$S"; rm -rf "$S"

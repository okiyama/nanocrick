. /home/julian/Projects/nanocrick-fix-export-inspect/target/insp/lib.sh
E="$CY export"; r() { cp -a "$TPL" "$1"; }
echo "== M. mounts: names in a directory seen twice"
new; r d; prec d/images/epoch-1.img; mkdir m; say "images at m" d/images/epoch-1.img "64 kept" ns "mount --bind d/images m" $E d --out m/epoch-1.img
say "d at m, DIR=m, FILE by d" d/images/epoch-1.img "64 kept" ns "mount --bind d m" $E m --out d/images/epoch-1.img
prec cold/f; ln -s ../../cold/f d/images/l; say "parent at m, FILE=m/cold/f" cold/f "64 kept" ns "mount --bind . m" $E d --out m/cold/f
say "parent at m, DIR=m/d" cold/f "64 kept" ns "mount --bind . m" $E m/d --out cold/f
echo "== N. stated losses"
new; r d; prec st/f; prec d/images/epoch-1.img; say "(1) file mount on a kept image" st/f "0 LOST" ns "mount --bind st/f d/images/epoch-1.img" $E d --out st/f
prec st/f; say "(1') file mount on sp.b.tmp/dlq: any other own file" st/f "0 LOST" ns "mount --bind st/f d/dlq.bin" $E d --out st/f
new; r d; mkdir lo up wk; mv d/images/* lo/; prec up/epoch-1.img; say "(2) overlay, upper" up/epoch-1.img "0 LOST" ns "mount -t overlay overlay -o lowerdir=lo,upperdir=up,workdir=wk,userxattr d/images" $E d --out up/epoch-1.img
prec lo/epoch-2.img; say "(2') overlay, LOWER" lo/epoch-2.img "0 LOST" ns "mount -t overlay overlay -o lowerdir=lo,upperdir=up,workdir=wk,userxattr d/images" $E d --out lo/epoch-2.img
new; r rl; mkdir up wk d; prec rl/images/epoch-1.img; say "(2'') the whole run is an overlay, FILE in its lower" rl/images/epoch-1.img "64 kept" ns "mount -t overlay overlay -o lowerdir=rl,upperdir=up,workdir=wk,userxattr d" $E d --out rl/images/epoch-1.img
new; r d; mkdir -p far/deep/d far/deep/cold; ln -s ../../cold/f d/images/l
prec cold/f; say "(3) control" cold/f "64 kept" ns "mount --bind d far/deep/d" $E d --out cold/f
prec cold/f; say "(3) mount not given" cold/f "0 LOST" ns "mount --bind d far/deep/d" $E far/deep/d --out cold/f
echo "== O. two mounts, BOTH given on the command line"
prec far/deep/cold/f; say "DIR=d, FILE passes far/deep/d; image from there" far/deep/cold/f "64 kept" ns "mount --bind d far/deep/d" $E d --out far/deep/d/../cold/f
prec cold/f; say "DIR=far/deep/d, FILE passes d" cold/f "64 kept" ns "mount --bind d far/deep/d" $E far/deep/d --out d/../cold/f
r run
prec cold/f; say "other run passed by both paths, d then far" cold/f "64 kept" ns "mount --bind d far/deep/d" $E run --out far/deep/d/../../../d/../cold/f
prec far/deep/cold/f; say "other run passed by both, FILE from far" far/deep/cold/f "64 kept" ns "mount --bind d far/deep/d" $E run --out d/../far/deep/d/../cold/f
prec far/deep/cold/f; say "  control: passed by far alone" far/deep/cold/f "64 kept" ns "mount --bind d far/deep/d" $E run --out far/deep/d/../cold/f
echo "== P. one DIR that reaches one archive by two mounts"
for order in "images kill-1-1" "kill-1-1 images" "images base" "base images"; do set -- $order
new; r d; rm -rf d/images; mkdir -p near/ar x/far/ar near/cold x/far/cold; ln -s ../cold/f near/ar/l; ln -s ../near/ar d/$1; ln -s ../x/far/ar d/$2
for f in near/cold/f x/far/cold/f; do prec $f; say "$1->near $2->far, $f" $f "64 kept" ns "mount --bind near/ar x/far/ar" $E d --out $f
 prec $f; say "    the run reads it" $f "0 kept" ns "mount --bind near/ar x/far/ar" sh -c "cat d/$1/l d/$2/l >/dev/null"; done; done
echo "== Q. DIR and a passed run share a directory by two mounts"
new; r d; r o; rm -rf d/images o/images; mkdir -p near/ar x/far/ar near/cold x/far/cold; ln -s ../cold/f near/ar/l; ln -s ../near/ar d/images; ln -s ../x/far/ar o/images
prec x/far/cold/f; say "o reads x/far/cold/f by its images/" x/far/cold/f "64 kept" ns "mount --bind near/ar x/far/ar" $E d --out o/../x/far/cold/f
prec x/far/cold/f; rm d/images; say "  control: d without that link" x/far/cold/f "64 kept" ns "mount --bind near/ar x/far/ar" $E d --out o/../x/far/cold/f
echo "== R. DIR through another mount namespace, /proc/PID/root"
new; r d; mkdir c; mkdir c/run; prec cold/f; r tmpl; rm -rf tmpl/images/*; ln -s "$S/cold/f" tmpl/images/epoch-77.img
unshare --user --map-root-user --mount sh -c 'mount --bind tmpl c/run && echo ok > ready && exec sleep 20' & P=$!; while [ ! -f ready ]; do sleep 0.1; done
Q=$(pgrep -P $P sleep || echo $P); ls -d /proc/$Q/root$S/c/run/sp.a
mkdir probe; echo "   what --epoch 77 of that DIR reads:"; "$CY" export /proc/$Q/root$S/c/run --epoch 77 --out probe/x; (rm cold/f; "$CY" export /proc/$Q/root$S/c/run --epoch 77 --out probe/x 2>&1); prec cold/f
say "DIR=/proc/PID/root/.../c/run, absolute link to FILE" cold/f "64 kept" $E /proc/$Q/root$S/c/run --out cold/f
kill $Q $P 2>/dev/null; wait 2>/dev/null
echo "== S. cwd hidden below a mount"
new; r d; prec cold/f; ln -s ../../cold/f d/images/l; mkdir empty; say "DIR=. while a mount hides its path" cold/f "64 kept" ns "cd d && mount --bind ../empty $S/d" $E . --out ../cold/f
cd "$W"; chmod -R u+rwx "$S"; rm -rf "$S"

echo "== T. repeats of attacks1 with the script mistakes repaired"
new; r d; prec cold/f; ln -s ../../h1/x d/images/zz; mkdir a b; ln -s a h1; ln -s ../h2/y a/x; ln -s b h2; ln -s ../cold/f b/y; cat d/images/zz; echo
for f in h1 h2 a/x b/y; do say "mid-link $f" @$f "64 kept" $E d --out $f; done; say "end" cold/f "64 kept" $E d --out cold/f
new; r d; prec cold/f; mkdir -p d/kill-3-1/killed/kill-4-1; ln -s ../../../../cold d/kill-3-1/killed/kill-4-1/x; cat d/kill-3-1/killed/kill-4-1/x/f; echo;  say "kill in kill" cold/f "64 kept" $E d --out cold/f
new; r d; r o; prec o/images/epoch-1.img; ln -s d dl; say "stdout lost?" o/images/epoch-1.img "64 kept" $E dl/images/../ --out dl/../o/images/epoch-1.img
prec cold/f; ln -s /dev/fd/9 d/images/fdl; exec 9<cold/f; say "kept image by /dev/fd (text is this process only)" cold/f "64 kept" $E d --out cold/f; exec 9<&-
mkdir notrun; prec notrun/x; say "DIR no run directory, FILE own-like name" notrun/x "66 kept" $E notrun --out notrun/x
say "DIR missing" cold/f "66 kept" $E nowhere --out cold/f; ls -A notrun
cd "$W"; chmod -R u+rwx "$S"; rm -rf "$S"

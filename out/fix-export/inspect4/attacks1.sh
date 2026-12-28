. /home/julian/Projects/nanocrick-fix-export-inspect/target/insp/lib.sh
E="$CY export"
if [ ! -f "$TPL/ingress.manifest" ]; then mkdir -p "$W/target/insp"; "$CY" run --fixture golden --dir "$TPL" --keep-images all >/dev/null || { echo no template; exit 1; }; fi
ls -A "$TPL" "$TPL/images" | tr '\n' ' '; echo
r() { cp -a "$TPL" "$1"; }      # a whole run with images
echo "== A. own names of DIR"
new; r d
for f in ingress.bin ingress.manifest sp.a sp.b sp.a.tmp sp.b.tmp export.bin.tmp egress.bin dlq.bin lock command.lock epochs.tsv digest.txt images/epoch-1.img images/n base/x compare.tmp/x kill-1-2/x; do
  prec d2/x; cp -a d/. d2/ ; prec d2/$f; say "own $f" d2/$f "64 kept" $E d --epoch 1 --out d2/$f 2>&1 | sed 's/own/other/'
  # DIR itself: --epoch 1 from kept image is not needed, the refusal comes first
  mv d2 dd; say "own $f" dd/$f "64 kept" $E dd --out dd/$f; rm -rf dd; done
for f in ingress.bin.tmp ingress.manifest.tmp kills.txt life-0.tsv paused images.tar; do prec d/$f; say "not named: $f" d/$f "0 LOST" $E d --out d/$f; done
prec d/export.bin; say "default export" d/export.bin "0 LOST" $E d
say "trailing slash" - "64 n/a" $E d --out d/images/
say "file with slash" d/ingress.manifest "64 LOST" $E d --out d/sp.a/
echo "== B. spelling"
new; r d; prec d/images/epoch-1.img; ln -s d dl; ln -s "$PWD/d/images" abs; mkdir other; ln -s ../d/images/epoch-1.img other/f; ln -s /proc/self/cwd/d prc
I=d/images/epoch-1.img
say "dl/" $I "64 kept" $E d --out dl/images/epoch-1.img
say "abs" $I "64 kept" $E d --out abs/epoch-1.img
say "dir by dl, file by abs" $I "64 kept" $E dl/ --out abs/../images//./epoch-1.img
say "/proc/self/cwd" $I "64 kept" $E d --out /proc/self/cwd/d/images/epoch-1.img
say "DIR /proc/self/cwd" $I "64 kept" $E /proc/self/cwd/d --out d/images/epoch-1.img
say "DIR prc" $I "64 kept" $E prc --out d/images/epoch-1.img
say "/proc/self/root" $I "64 kept" $E d --out /proc/self/root$PWD/d/images/epoch-1.img
say "DIR /proc/self/root" $I "64 kept" $E /proc/self/root$PWD/d --out d/images/epoch-1.img
say "last name a link elsewhere: link replaced, image kept" $I "0 kept" $E d --out other/f
say "link DIR is given by" @dl "64 kept" $E dl --out dl
say "link DIR is given by, slash" @dl "64 kept" $E dl/ --out other/../dl
( cd d/images; say "from images: DIR .." epoch-1.img "64 kept" $E .. --out epoch-1.img; say "from images: DIR ../../dl" epoch-1.img "64 kept" $E ../../dl --out ./epoch-1.img )
( cd d; exec 9<images; say "fd dir" images/epoch-1.img "64 kept" $E . --out /proc/self/fd/9/epoch-1.img; say "DIR by fd" images/epoch-1.img "64 kept" sh -c 'exec 8<.; exec "$@"' sh $E /dev/fd/8 --out images/epoch-1.img )
echo "== C. hard link"
new; r d; prec d/images/epoch-1.img; ln d/images/epoch-1.img hard; say "hard link outside: name replaced, image kept" d/images/epoch-1.img "0 kept" $E d --out hard
ln d/images/epoch-1.img d/hard; say "hard link in DIR" d/images/epoch-1.img "0 kept" $E d --out d/hard
echo "== D. links of every kind out of the run"
for kind in sp.a.tmp dlq.bin export.bin.tmp images base compare.tmp kill-1-1 kill-at-0123456789abcdef; do new; r d; rm -rf d/$kind; prec store/t; mkdir store/dir; prec store/dir/f; ln -s ../store/t d/$kind; say "$kind -> file" store/t "64 kept" $E d --out store/t; rm d/$kind; ln -s ../store/dir d/$kind; say "$kind -> dir" store/dir/f "64 kept" $E d --out store/dir/f; done
new; r d; prec cold/f; ln -s ../../h1/x d/images/epoch-9.img; mkdir a b; ln -s a h1; ln -s ../h2/y a/x; ln -s b h2; ln -s ../cold/f b/y
for f in h1 h2 a/x b/y; do say "mid-link $f" @$f "64 kept" $E d --out $f; done; say "end" cold/f "64 kept" $E d --out cold/f
new; r d; prec cold/f; mkdir -p p/q; ln -s "../../p/q/../../cold/./f" d/images/z; say "dots in link text" cold/f "64 kept" $E d --out p/q/../../cold/f
new; r d; prec cold/f; ln -s /proc/self/cwd/cold/f d/images/z; say "link by /proc/self/cwd" cold/f "64 kept" $E d --out cold/f
new; r d; prec cold/f; ln -s ../../cold d/images/z; mkdir cold/s; ln -s ../../w cold/s/k; prec w/v/f; say "dir-link-dir-link-dir" w/v/f "64 kept" $E d --out w/v/f; say "new name there" - "64 n/a" $E d --out w/v/new
new; r d; prec cold/f; mkdir -p d/kill-3-1/killed/images d/kill-3-1/killed/kill-4-1; ln -s ../../../../../cold d/kill-3-1/killed/kill-4-1/x; say "kill in kill" cold/f "64 kept" $E d --out cold/f
new; r d; prec cold/f; ln -s ../cold d/kill-x-1; ln -s ../cold d/kill-1-1x; ln -s ../cold d/sub; say "no kill names: free" cold/f "0 LOST" $E d --out cold/f
echo "== E. runs above, beside, inside, passed only"
new; r d; r o; prec o/export.bin; say "other export.bin" o/export.bin "64 kept" $E d --out o/export.bin
mkdir -p cold; prec cold/f; ln -s ../../cold/f o/images/l; say "passed by .." cold/f "64 kept" $E d --out o/../cold/f
say "not passed (stated loss)" cold/f "0 LOST" $E d --out cold/f
prec cold/f; ln -s o/images il; say "passed by link" cold/f "64 kept" $E d --out il/../../cold/f
( cd o; say "passed by cwd, relative" ../cold/f "64 kept" $E ../d --out ../cold/f; say "cwd in run, absolute (not passed)" ../cold/f "0 LOST" $E ../d --out "$S/cold/f" )
prec cold/f; ln -s o oln; say "L/../L replaces the link by which another run is passed" @oln "64 kept" $E d --out oln/../oln
say "L alone" @oln "0 LOST" $E d --out oln
echo "== F. DIR inside another run"
new; r o; for x in images base compare.tmp kill-7-1 kill-at-0123456789abcdef images/more kill-7-1/killed kill-7-1/killed/images sub; do mkdir -p $(dirname o/$x); [ -d o/$x ] || r o/$x; cp -an "$TPL/." o/$x/; done
cp "$TPL/ingress.manifest" o/kill-7-1/killed/
for x in images base compare.tmp kill-7-1 kill-at-0123456789abcdef kill-7-1/killed/images; do prec o/$x/keep; say "DIR=$x" o/$x/keep "64 kept" $E o/$x --out o/$x/keep; prec o/$x/s/keep; say "DIR=$x deep" o/$x/s/keep "64 kept" $E o/$x --out o/$x/s/keep; done
for x in images/more kill-7-1/killed sub; do prec o/$x/keep; say "DIR=$x free" o/$x/keep "0 LOST" $E o/$x --out o/$x/keep; prec o/$x/images/epoch-1.img;  say "DIR=$x own" o/$x/images/epoch-1.img "64 kept" $E o/$x --out o/$x/images/epoch-1.img; done
ln -s ../o/kill-7-1/killed kl 2>/dev/null; ln -sfn o/kill-7-1/killed kl; prec o/images/epoch-1.img; say "DIR=kl, into o/images" o/images/epoch-1.img "64 kept" $E kl --out kl/../../images/epoch-1.img
prec o/kill-7-1/reference/x; say "DIR=killed, into reference" o/kill-7-1/reference/x "64 kept" $E kl --out o/kill-7-1/reference/x
prec o/kill-7-1/kills.txt; say "DIR=killed, kills.txt" o/kill-7-1/kills.txt "64 kept" $E kl --out o/kill-7-1/killed/../kills.txt
prec o/kill-7-1/killed/keep; ln -s ../kill-7-1/killed/keep o/images/k1; say "DIR=killed, o links to file in it" o/kill-7-1/killed/keep "64 kept" $E kl --out kl/keep
rm o/images/k1; prec o/kill-7-1/killed/x1/keep; ln -s ../kill-7-1/killed/x1 o/images/k1; say "DIR=killed, o links to dir in it" o/kill-7-1/killed/x1/keep "64 kept" $E kl --out kl/x1/keep
rm o/images/k1; ln -s .. o/images/k1; prec o/kill-7-1/killed/keep; say "o links above itself: still excepted" o/kill-7-1/killed/keep "0 LOST" $E kl --out kl/keep
rm o/images/k1; ln -s ../../../../o/images o/kill-7-1/killed/images/up; prec o/images/epoch-2.img; say "DIR=killed link into o" o/images/epoch-2.img "64 kept" $E kl --out o/images/epoch-2.img
echo "== G. link of DIR above DIR, ring, root"
new; mkdir st; r st/d; ln -s ../.. st/d/images/up; prec st/n; prec st/d/n; prec st/x/y/n; for f in st/n st/d/n st/x/y/n st/d/export.bin; do prec $f; say "up: $f" $f "64 kept" $E st/d --out $f; done; prec out; say "outside" out "0 LOST" $E st/d --out out
echo "== H. permissions, long paths"
new; r d; prec cold/f; mkdir -p shut; ln -s ../../shut/l d/images/z; ln -s ../cold/f shut/l; chmod 0 shut; say "link through shut dir" cold/f "74 kept" $E d --out cold/f; chmod 700 shut
chmod 311 d/images; say "images unlistable" cold/f "74 kept" $E d --out cold/f; chmod 700 d/images
r o; ln -s ../../cold/f o/images/zz; chmod 0 o; say "passed run unsearchable" cold/f "74 kept" $E d --out cold/../cold/f; chmod 311 o; rm -f d/images/z; say "passed run unlistable, .." cold/f "74 kept" $E d --out o/../cold/f; chmod 700 o
new; r d; L=$(printf 'n%.0s' $(seq 200)); ( cd "$S"; p=.; for i in $(seq 25); do mkdir $L; cd $L; done; mkdir cold; printf precious > cold/f; pwd > "$S/deep" ) ; ( cd "$S"; ln -s $L s; ln -s "$S/d" dlink
 a=$S; for i in $(seq 25); do a=$a/$L; done; echo "deep path length ${#a}"; ln -s ../../s/$L d/images/long )
prec cold/f; say "run reaches a tree deeper than PATH_MAX" cold/f "74 kept" $E d --out cold/f
( cd "$S"; for i in $(seq 25); do cd $L; done; say "FILE in a cwd deeper than PATH_MAX" cold/f "74 kept" $E "$S/d" --out cold/f )
chmod -R u+rwx "$S"; cd "$W"; rm -rf "$S"

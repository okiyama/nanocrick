. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
echo "== unprivileged (uid 65534)"
setup() { new a3; W=$PWD; other other; mkdir -p cold other/sub; echo precious > cold/f; ln -s ../../cold/f other/images/epoch-1.img; chmod -R a+rwX .; }
for m in 711 311 111 755; do for im in 755 311 644 000; do
  setup; chmod $im other/images; chmod $m other
  try "u-other=$m-images=$im kept-image" cold/f -- nobody $CY export run --out other/../cold/f
  try "u-other=$m-images=$im free-name" cold/f -- nobody $CY export run --out other/../cold/free
  [ -e cold/free ] && echo "   (cold/free written)"; chmod 755 other other/images
done; done
setup; chmod 600 other
try "u-other=600 (no search): system cannot pass" cold/f -- nobody $CY export run --out other/../cold/f
chmod 755 other
# manifest is a dangling link / unreadable manifest
setup; rm other/ingress.manifest; ln -s nowhere other/ingress.manifest
try "u-manifest-dangling-link" cold/f -- nobody $CY export run --out other/../cold/f
setup; chmod 000 other/ingress.manifest
try "u-manifest-mode-000" cold/f -- nobody $CY export run --out other/../cold/f
# DIR unlistable for the kill directories, FILE elsewhere and reached by a kill dir link
setup; mkdir -p run/kill-7-1; ln -s ../../cold/f run/kill-7-1/kills.txt; chmod 777 run/kill-7-1; chmod 311 run
try "u-DIR=311 kill-dir link hidden" cold/f -- nobody $CY export run --out cold/f
chmod 777 run
# the directory of the link text is searchable but the middle of the chain is closed
setup; mkdir mid; ln -s ../cold/f mid/hop; rm other/images/epoch-1.img; ln -s ../../mid/hop other/images/epoch-1.img; chmod 600 mid
try "u-chain-through-closed-dir" cold/f -- nobody $CY export run --out other/../cold/f
chmod 755 mid
echo "== spared: DIR is the images/ of a run around it"
new a3s; W=$PWD; mkdir outer; echo manifest > outer/ingress.manifest; cp -a $S/tpl outer/images; echo precious > outer/images/epoch-1.img
try "s1 DIR=outer/images FILE=outer/images/epoch-1.img" outer/images/epoch-1.img -- $CY export outer/images --out outer/images/epoch-1.img
mkdir -p outer/kill-7-1; cp -a $S/tpl outer/kill-7-1/killed; echo precious > outer/kill-7-1/kills.txt
try "s2 DIR=outer/kill-7-1/killed FILE=DIR/../kills.txt" outer/kill-7-1/kills.txt -- $CY export outer/kill-7-1/killed --out outer/kill-7-1/killed/../kills.txt
try "s3 DIR=outer/kill-7-1/killed FILE=DIR/free (design: written)" outer/kill-7-1/kills.txt -- $CY export outer/kill-7-1/killed --out outer/kill-7-1/killed/free
cp -a $S/tpl/* outer/kill-7-1/
try "s4 DIR=outer/kill-7-1 FILE=DIR/kills.txt" outer/kill-7-1/kills.txt -- $CY export outer/kill-7-1 --out outer/kill-7-1/kills.txt

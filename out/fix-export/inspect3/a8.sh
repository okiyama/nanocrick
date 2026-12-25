. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
echo "== INSPECT.md 1 to 3, as uid 65534"
new a8a; mkdir -p archive/images cold; echo precious > cold/epoch-1.img; ln -s ../../cold/epoch-1.img archive/images/epoch-1.img; ln -s ../archive/images run/images; chmod -R a+rwX .
try "I1a linked images/, link inside" cold/epoch-1.img -- nobody $CY export run --out cold/epoch-1.img
new a8b; mkdir -p archive/more cold run/images; echo precious > cold/epoch-1.img; ln -s ../../cold/epoch-1.img archive/more/epoch-1.img; ln -s ../../archive/more run/images/more; chmod -R a+rwX .
try "I1b linked directory inside images/" cold/epoch-1.img -- nobody $CY export run --out cold/epoch-1.img
new a8c; mkdir -p archive run/images; echo precious > archive/epoch-1.img; ln -s ../../archive/epoch-1.img run/images/epoch-1.img; chmod -R a+rwX .; chmod 311 run/images
try "I2 images/ 0311, kept image" archive/epoch-1.img -- nobody $CY export run --out archive/epoch-1.img
try "I2 images/ 0311, new name" archive/epoch-1.img -- nobody $CY export run --out archive/mine.img
chmod 755 run/images
new a8d; mkdir -p archive run/images; echo precious > archive/epoch-1.img; ln -s archive hop; ln -s ../../hop/epoch-1.img run/images/epoch-1.img; chmod -R a+rwX .
try "I3 --out hop" archive/epoch-1.img -- nobody $CY export run --out hop; readlink hop
echo "== INSPECT-2.md 1, as uid 65534"
new a8e; other other; mkdir cold; echo precious > cold/e; echo precious > cold/sp.a; ln -s ../../cold/e other/images/epoch-1.img; ln -s ../cold/sp.a other/sp.a; ln -s other l; ln -s other/.. up; chmod -R a+rwX .
try "I2-1 other/../cold/e" cold/e -- nobody $CY export run --out other/../cold/e
try "I2-1 l/../cold/e" cold/e -- nobody $CY export run --out l/../cold/e
try "I2-1 up/cold/e" cold/e -- nobody $CY export run --out up/cold/e
try "I2-1 other/../cold/sp.a" cold/sp.a -- nobody $CY export run --out other/../cold/sp.a
try "I2-1 control other/images/../../cold/e" cold/e -- nobody $CY export run --out other/images/../../cold/e

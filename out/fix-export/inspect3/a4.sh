. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
new a4; W=$PWD; other other; mkdir -p cold m far/deep/m far/deep/cold far/deep/r mi; echo precious > cold/f; ln -s ../../cold/f other/images/epoch-1.img
mkdir run/images; ln -s ../../cold/g run/images/epoch-1.img; echo precious > cold/g; echo precious > other/images/epoch-2.img
mount --bind other m || exit 99; mount --bind other far/deep/m || exit 99; mount --bind run far/deep/r || exit 99; mount --bind other/images mi || exit 99
try "M1 other bound beside itself, --out m/../cold/f" cold/f -- $CY export run --out m/../cold/f
try "M2 other bound at another depth, --out far/deep/m/../../../cold/f" cold/f -- $CY export run --out far/deep/m/../../../cold/f
try "M3 DIR given by its mount at another depth, --out cold/g" cold/g -- $CY export far/deep/r --out cold/g
try "M3c control: DIR by home path, --out cold/g" cold/g -- $CY export run --out cold/g
try "M4 images/ of an unpassed run bound at mi, --out mi/epoch-2.img (13.2 row: neither DIR nor passed)" other/images/epoch-2.img -- $CY export run --out mi/epoch-2.img
try "M5 same, path passes other first: --out other/../mi/epoch-2.img" other/images/epoch-2.img -- $CY export run --out other/../mi/epoch-2.img

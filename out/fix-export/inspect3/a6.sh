. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
new a6; mkdir -p run/images other/images cold; echo precious > run/export.bin; ln -s ../export.bin run/images/epoch-1.img
try "stated: export without --out, kept image links to export.bin" run/export.bin -- $CY export run
echo precious > cold/f; ln -s ../../cold/f other/images/epoch-1.img
try "stated: passed run without manifest" cold/f -- $CY export run --out other/../cold/f
echo m > other/ingress.manifest
try "control: with manifest" cold/f -- $CY export run --out other/../cold/f

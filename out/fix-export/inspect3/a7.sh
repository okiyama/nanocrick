. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
new a7; mkdir cold; echo precious > cold/f; ln -s run l; ln -s l ll
try "link DIR is given by: export l --out l" cold/f -- $CY export l --out l; readlink l
try "export ll --out l (middle of the chain)" cold/f -- $CY export ll --out l; readlink l
try "export l/ --out l" cold/f -- $CY export l/ --out l; readlink l
try "export run/../l --out l" cold/f -- $CY export run/../l --out l; readlink l
# compare.tmp left behind as DIR
mkdir -p outer; echo m > outer/ingress.manifest; cp -a $S/tpl outer/compare.tmp
try "DIR=outer/compare.tmp --out DIR/x (written by design)" cold/f -- $CY export outer/compare.tmp --out outer/compare.tmp/x
try "DIR=outer/compare.tmp --out DIR/sp.a" cold/f -- $CY export outer/compare.tmp --out outer/compare.tmp/sp.a

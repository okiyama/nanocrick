. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
new a5; W=$PWD; mkdir outer cold; echo manifest > outer/ingress.manifest; cp -a $S/tpl outer/images; echo precious > outer/images/epoch-1.img; echo precious > cold/f
try "s1-control DIR=run, FILE=outer/images/epoch-1.img" outer/images/epoch-1.img -- $CY export run --out outer/images/epoch-1.img
try "s1 DIR=outer/images, FILE=outer/images/epoch-1.img" outer/images/epoch-1.img -- $CY export outer/images --out outer/images/epoch-1.img
try "s1b DIR=outer/images, FILE=outer/images/../images/epoch-1.img" outer/images/epoch-1.img -- $CY export outer/images --out outer/images/../images/epoch-1.img
mkdir -p run/images; ln -s / run/images/root
timeout 60 $CY export run --out cold/f > big.out 2>&1; echo "link to / in images: exit $? $(tail -2 big.out | tr '\n' ' ' | cut -c1-200)"; isp cold/f && echo kept

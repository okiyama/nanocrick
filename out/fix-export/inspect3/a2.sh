. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
new a2; W=$PWD; other other; mkdir -p cold other/sub; echo precious > cold/f
t=; for i in $(seq 1 500); do t="${t}sub/../"; done
ln -s "../${t}../cold/f" other/images/epoch-3.img
isp other/images/epoch-3.img && echo "system reads epoch-3 via $(readlink other/images/epoch-3.img | wc -c)-byte link"
try 25-long-link-text cold/f -- timeout 20 $CY export run --out other/../cold/f
# FILE path longer than PATH_MAX in text but resolvable? the kernel refuses >4095 bytes outright
long="other/../"; p=; for i in $(seq 1 500); do p="${p}${long}"; done
try 26-file-path-4500-bytes cold/f -- timeout 20 $CY export run --out "${p}cold/f"
p=; for i in $(seq 1 440); do p="${p}${long}"; done
echo "len $(( ${#p} + 6 ))"; try 27-file-path-under-limit cold/f -- timeout 20 $CY export run --out "${p}cold/f"
# deep cwd: absolute form of a short relative path exceeds PATH_MAX
new a2deep; W=$PWD; n=$(printf 'd%.0s' $(seq 1 200)); d=$W; for i in $(seq 1 22); do mkdir "$n"; cd "$n"; done
cp -a $S/tpl run; other other; mkdir cold; echo precious > cold/f; ln -s ../../cold/f other/images/epoch-1.img
pwd | wc -c
try 28-deep-cwd-short-relative cold/f -- timeout 20 $CY export run --out other/../cold/f
try 29-deep-cwd-control-no-pass cold/f -- timeout 20 $CY export run --out cold/f
try 30-deep-cwd-own cold/f -- timeout 20 $CY export run --out run/sp.a

. /home/claude/nc/scratch/fix-export-inspect3/lib.sh
new a1; W=$PWD; other other; mkdir -p cold other/sub plain; echo precious > cold/f; ln -s ../../cold/f other/images/epoch-1.img
ln -s other/.. up; ln -s "$W/other" abs; ln -s other/. dot; ln -s other/ sl; ln -s other/sub/.. subup; ln -s ../other/images plain/im
try 00-control-unpassed cold/f -- $CY export run --out cold/f
try 01-enter-leave cold/f -- $CY export run --out other/../cold/f
try 02-link-with-dotdot cold/f -- $CY export run --out up/cold/f
try 03-abs-link cold/f -- $CY export run --out abs/../cold/f
try 04-dot-link cold/f -- $CY export run --out dot/../cold/f
try 05-slash-link cold/f -- $CY export run --out sl/../cold/f
try 06-slashes cold/f -- $CY export run --out other//..//cold//f
try 07-dots cold/f -- $CY export run --out ./other/./../cold/./f
try 08-proc-cwd cold/f -- $CY export run --out /proc/self/cwd/other/../cold/f
try 09-proc-fd cold/f -- bash -c "exec 3<other/images; exec $CY export run --out /proc/self/fd/3/../../cold/f"
try 10-subup cold/f -- $CY export run --out subup/../cold/f
try 11-link-in-plain cold/f -- $CY export run --out plain/im/../../cold/f
try 12-cwd-in-other cold/f -- bash -c "cd other/sub && exec $CY export ../../run --out ../../cold/f"
try 13-cwd-in-other-abs-UNPASSED cold/f -- bash -c "cd other && exec $CY export ../run --out $W/cold/f"
try 14-dir-path-passes-only cold/f -- $CY export other/../run --out cold/f
try 15-trailing-slash cold/f -- $CY export run --out other/../cold/f/
try 16-root-relative cold/f -- $CY export run --out "/$(realpath --relative-to=/ $W)/other/../cold/f"
try 17-doubleslash-root cold/f -- $CY export run --out "/$W/other/../cold/f"
# hard link
rm other/images/epoch-1.img; echo precious > other/images/epoch-1.img; ln other/images/epoch-1.img cold/h
try 20-hardlink-name other/images/epoch-1.img -- $CY export run --out other/../cold/h
ls -li cold/h other/images/epoch-1.img | awk '{print $1,$2,$NF}'
# loop in reach
rm -f cold/h; ln -s b other/images/a; ln -s a other/images/b
try 21-loop-in-reach cold/f -- timeout 20 $CY export run --out other/../cold/f
ln -s ../../cold/f other/images/epoch-2.img
try 22-loop-and-link cold/f -- timeout 20 $CY export run --out other/../cold/f
try 23-replace-loop-member cold/f -- timeout 20 $CY export run --out other/images/a
# loop on FILE path
ln -s lb la; ln -s la lb
try 24-loop-on-path cold/f -- timeout 20 $CY export run --out la/../cold/f
# long link text
t=; for i in $(seq 1 600); do t="${t}sub/../"; done
ln -s "../${t}../cold/f" other/images/epoch-3.img; rm other/images/epoch-2.img
cat other/images/epoch-3.img >/dev/null 2>&1 && echo "system reads epoch-3 via ${#t}-byte link"
try 25-long-link-text cold/f -- timeout 20 $CY export run --out other/../cold/f

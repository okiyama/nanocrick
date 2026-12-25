#!/bin/bash
# attack.sh: each case makes a fresh workspace, moves things, exports with --out, and compares what the run reads before and after.
S=/home/claude/nc/scratch/fix-export-inspect2; W=$S/w; U="setpriv --reuid 65534 --regid 65534 --clear-groups"
sum(){ echo "$($U sha256sum "$1" 2>&1 | cut -c1-12)/$($U stat -Lc %i "$1" 2>&1)"; }
fresh(){ cd $S; grep -o "$W/[^ ]*" /proc/self/mounts | tac | xargs -r -n1 umount 2>/dev/null; rm -rf $W/*; cd $W; cp -r $S/base run; cp -r $S/base other; mkdir archive cold; find . -name command.lock -delete; }
own(){ chown -R 65534:65534 $W; }
t(){ # name victim(as the run reads it) expected-DIR out [cwd]
  own; local b=$(sum "$2"); local o; o=$(cd "${5:-$W}" && $U $S/cy export "$3" --out "$4" 2>&1); local c=$?; local a=$(sum "$W/$2")
  [ "$b" = "$a" ] && r=kept || r="LOST"; printf '%-46s exit %-3s %-5s %s\n' "$1" $c $r "$(echo "$o"|tail -1|cut -c1-110)"; }
mv1(){ mv run/images/epoch-1.img archive/e1.img; }
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; t "plain link" run/images/epoch-1.img run archive/e1.img
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; t "out via .. segments" run/images/epoch-1.img run run/images/../../cold/../archive/e1.img
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; t "out with double slash and dot" run/images/epoch-1.img run archive//./e1.img
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; t "out with trailing slash" run/images/epoch-1.img run archive/e1.img/
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; t "out relative, cwd archive" run/images/epoch-1.img ../run e1.img $W/archive
fresh; mv1; ln -s /proc/self/cwd/archive/e1.img run/images/epoch-1.img; t "link through /proc/self/cwd" run/images/epoch-1.img run archive/e1.img
fresh; mv1; ln -s /proc/self/root$W/archive/e1.img run/images/epoch-1.img; t "link through /proc/self/root" run/images/epoch-1.img run archive/e1.img
fresh; mv1; ln -s x/../../../archive/e1.img run/images/epoch-1.img; mkdir run/images/x; t "link text with .." run/images/epoch-1.img run archive/e1.img
fresh; mv1; mkdir -p cold/a/b; ln -s ../cold/a/b archive/j; ln -s ../../archive/j/../../../archive/e1.img run/images/epoch-1.img; t "link text: .. after a link" run/images/epoch-1.img run archive/e1.img
fresh; mv1; p=e1.img; for i in $(seq 1 39); do ln -s $p archive/l$i; p=l$i; done; ln -s ../../archive/$p run/images/epoch-1.img; t "chain of 40 links" run/images/epoch-1.img run archive/e1.img
fresh; mv1; ln run/sp.a cold/hard; t "hard link of sp.a replaced" run/sp.a run cold/hard
fresh; mv1; ln archive/e1.img run/images/epoch-1.img; t "hard link of kept image replaced" run/images/epoch-1.img run archive/e1.img
fresh; ln -s run r2; t "DIR by link, out by name" run/images/epoch-1.img r2 run/images/epoch-1.img
fresh; ln -s run r2; t "DIR by name, out by link" run/images/epoch-1.img run r2/images/epoch-1.img
fresh; t "DIR is ., out ./sp.a" run/sp.a . ./sp.a $W/run
fresh; t "kept image of another run passed" other/images/epoch-1.img run other/images/epoch-1.img
fresh; mkdir other/kill-1-1; mv other/images/epoch-1.img cold/e; ln -s ../../cold other/kill-1-1/k; t "file of other run by link, other passed by .." cold/e run other/../cold/e
fresh; mv other/images/epoch-1.img cold/e; ln -s ../../cold other/images/k; t "same, control: other/images/../../cold/e" cold/e run other/images/../../cold/e
fresh; mv other/images/epoch-1.img cold/e; ln -s ../../cold other/images/k; ln -s other l; t "same, l -> other, l/../cold/e" cold/e run l/../cold/e
fresh; mkdir -p other/kill-7-1/killed; mv other/images/epoch-1.img cold/e; ln -s ../../cold other/images/k; ln -s other/.. up; t "same, link text other/.., up/cold/e" cold/e run up/cold/e
fresh; mv other/sp.a cold/sp.a; ln -s ../cold/sp.a other/sp.a; t "sp.a of other is a link, other/../cold/sp.a" other/sp.a run other/../cold/sp.a
fresh; rm other/ingress.manifest; t "other run that lost its manifest, sp.a" other/sp.a run other/sp.a
fresh; mv other/ingress.manifest cold/m; ln -s ../cold/m other/ingress.manifest; t "other run, manifest is a link" other/sp.a run other/sp.a
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; chmod 311 archive; t "archive searchable, not listable" run/images/epoch-1.img run archive/e1.img
fresh; mv1; mkdir run/images/z; ln -s ../../../archive/e1.img run/images/z/epoch-1.img; own; chmod 000 run/images/z; t "unreadable dir hides link" archive/e1.img run archive/e1.img
fresh; mv1; printf x > run/images/$'bad\xff'; ln -s ../../archive/e1.img run/images/$'l\xff'; t "link name not UTF-8" archive/e1.img run archive/e1.img
fresh; mv1; ln -s ../../archive/e1.img run/images/epoch-1.img; own; mount --bind archive cold; t "archive by a bind mount" run/images/epoch-1.img run cold/e1.img
fresh; own; mount --bind run/images cold; t "run/images by a bind mount" run/images/epoch-1.img run cold/epoch-1.img
fresh; own; mount --bind run cold; t "run by a bind mount" run/images/epoch-1.img run cold/images/epoch-1.img
fresh; own; mount --bind other/images cold; t "OTHER run's images by a bind mount" other/images/epoch-1.img run cold/epoch-1.img
fresh; mv1; : > run/images/epoch-1.img; own; mount --bind archive/e1.img run/images/epoch-1.img; t "kept image is a FILE bind mount" archive/e1.img run archive/e1.img; printf '    after umount and mount again the run reads: '; umount run/images/epoch-1.img; mount --bind archive/e1.img run/images/epoch-1.img; sum run/images/epoch-1.img
umount run/images/epoch-1.img
fresh; mkdir -p t; mount -t tmpfs t t; mkdir t/up t/wk t/lo; mv run/images/* t/up/; own; mount -t overlay o -o lowerdir=t/lo,upperdir=t/up,workdir=t/wk run/images && t "images is an overlay, out in its upper dir" run/images/epoch-1.img run t/up/epoch-1.img
umount -R $W/run/images $W/t 2>/dev/null
fresh; mv1; ln -sf ../../archive/e1.img other/images/epoch-9.img; t "case 10: linking run is not looked for" other/images/epoch-9.img run archive/e1.img
fresh; own; mv run/images/epoch-1.img run/export.bin; ln -s ../export.bin run/images/epoch-1.img; b=$(sum run/images/epoch-1.img); $U $S/cy export run; echo "default export, kept image links to export.bin: exit $? before $b after $(sum run/images/epoch-1.img)"
$U $S/cy export run --out run/export.bin; echo "same with --out run/export.bin: exit $?"
cd $S; rm -rf $W/*

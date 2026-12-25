#!/bin/bash
# attack.sh BIN WORKDIR : links around a run directory; prints exit code and whether the precious file survived
B=$1; W=$2; rm -rf "$W"; mkdir -p "$W"; cd "$W" || exit 2
"$B" run --world slice --dir base0 --keep-images all > run.log 2>&1; echo "run exit $?"; ls base0 base0/images | head -40
fresh(){ rm -rf t; mkdir t; cp -a base0 t/run; mkdir -p t/archive t/cold; cd t; I=$(ls run/images | head -1); }
try(){ # label out precious
  local h; h=$(sha256sum < "$3"); "$B" export run --out "$2" > o.log 2>&1; local c=$?; local s=kept; [ "$(sha256sum < "$3" 2>/dev/null)" = "$h" ] || s=LOST
  echo "$1 | exit $c | $s | $(head -c 160 o.log|tr '\n' ' ')"; cd "$W"; }
fresh; mv run/images/$I archive/; ln -s ../../archive/$I run/images/$I; try "1 file link in images" archive/$I archive/$I
fresh; mv run/images archive/images; ln -s ../archive/images run/images; try "2 images linked" archive/images/$I archive/images/$I
fresh; mv run/images archive/images; ln -s ../archive/images run/images; mv archive/images/$I cold/; ln -s ../../cold/$I archive/images/$I; try "3 images linked, file in it linked on" cold/$I cold/$I
fresh; mkdir archive/more; mv run/images/$I cold/; ln -s ../../cold/$I archive/more/$I; ln -s ../../archive/more run/images/more; try "4 dir link inside images, file linked on" cold/$I cold/$I
fresh; mv run/images/$I archive/; ln -s archive hop; ln -s ../../hop/$I run/images/$I; try "5 through hop, out by real path" archive/$I archive/$I
fresh; mv run/images/$I archive/; ln -s archive hop; ln -s ../../hop/$I run/images/$I; try "6 out replaces hop itself" hop run/images/$I
fresh; mv run/egress.bin archive/; ln -s "$PWD/archive/egress.bin" run/egress.bin; try "7 absolute link egress" archive/../archive/egress.bin archive/egress.bin
fresh; mv run/images/$I archive/a; ln -s a archive/b; ln -s b archive/c; ln -s ../../archive/c run/images/$I; try "8 chain: end" archive/a archive/a
fresh; mv run/images/$I archive/a; ln -s a archive/b; ln -s b archive/c; ln -s ../../archive/c run/images/$I; try "9 chain: middle link" archive/b run/images/$I
fresh; mkdir -p other; cp -a run/. other/; mv other/images/$I archive/; ln -s ../../archive/$I other/images/$I; try "10 unrelated run linked (documented limit)" archive/$I archive/$I
fresh; mv run store; ln -s store run; mv store/images/$I archive/; ln -s ../../archive/$I store/images/$I; try "11 DIR itself a link" archive/$I archive/$I
fresh; mkdir -p run/kill-7-1/killed; mv run/images/$I archive/; ln -s ../../../archive/$I run/kill-7-1/killed/sp.a; try "12 sp.a of a killed run linked" archive/$I archive/$I
fresh; mv run/images/$I run/kept.img; ln -s ../kept.img run/images/$I; try "13 linked to an ordinary name in run" run/kept.img run/kept.img
fresh; ln -s images run/alias; try "14 alias of images" run/alias/$I run/images/$I
fresh; mv run/kill-x run/y 2>/dev/null; mkdir run/inner; mv run/base0 x 2>/dev/null; ln -s ../run/images archive/imgs; try "15 outside link into images" archive/imgs/$I run/images/$I
echo DONE

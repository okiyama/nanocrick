#!/bin/bash
# hand.sh BIN WORKDIR RUN (as root): an unreadable images/ under user 65534, and a mount of images/ under another path
B=$1; W=$2; rm -rf "$W"; mkdir -p "$W/archive" "$W/alias"; cd "$W" || exit 2; cp -a "$3" run; rm -f run/command.lock run/lock
mv run/images/epoch-1.img archive/; ln -s ../../archive/epoch-1.img run/images/epoch-1.img; chmod 0777 run archive; chmod 0311 run/images
h=$(sha256sum < archive/epoch-1.img)
setpriv --reuid 65534 --regid 65534 --clear-groups "$B" export run --out archive/epoch-1.img; echo "images 0311: exit $?"
[ "$(sha256sum < archive/epoch-1.img)" = "$h" ] && echo kept || echo LOST
chmod 0755 run/images; I=$(ls run/images | sed -n 2p); h=$(sha256sum < "run/images/$I")
unshare -m sh -c "mount --bind run/images alias && $B export run --out alias/$I; echo \"mount: exit \$?\""
[ "$(sha256sum < "run/images/$I")" = "$h" ] && echo kept || echo LOST

set -u
S=/tmp/claude-1000/s/932045526554/scratchpad; M=$S/mnt; N=$S/probe-new/target/debug/probe; O=$S/probe-old/target/debug/probe
echo "== user namespace, tmpfs of 3 MiB, images of 1,056,768 bytes"
mount -t tmpfs -o size=3m t $M; cd $M
echo "-- fresh run, repaired engine, 4 commits"; $N $M/sp 4; sha256sum sp.a sp.b > /tmp/sums.$$
echo "-- restart, repaired engine"; $N $M/sp 1; echo "exit $?"; ls -l; sha256sum -c /tmp/sums.$$; df $M | tail -1
echo "-- restart again"; $N $M/sp 1; echo "exit $?"; sha256sum -c /tmp/sums.$$
echo "-- room made (remount 5m), restart"; mount -o remount,size=5m $M; $N $M/sp 3; echo "exit $?"; ls
cd /; umount $M; mount -t tmpfs -o size=3m t $M
echo "-- same disk, OLD engine: fresh 4, restart 2"; $O $M/sp 4 >/dev/null; $O $M/sp 2; echo "exit $?"; umount $M; rm -f /tmp/sums.$$
echo "== bind-mounted single image"
D=$S/ident/bind; mkdir -p $D $S/ident/else; $N $D/sp 2 >/dev/null; cp $D/sp.a $S/ident/else/a; mount --bind $S/ident/else/a $D/sp.a; $N $D/sp 1; echo "exit $?"; umount $D/sp.a

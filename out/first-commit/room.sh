S=/tmp/claude-1000/s/932045526554/scratchpad; M=$S/mnt; N=$S/probe-new/target/debug/probe
mount -t tmpfs -o size=4m t $M; head -c 1500000 /dev/zero > $M/other
echo "== tmpfs of 4 MiB with another file of 1.5 MB: fresh 4, restart 1"; $N $M/sp 4 | tail -1; $N $M/sp 1; echo "exit $?"
echo "-- other file removed, restart 3"; rm $M/other; $N $M/sp 3; echo "exit $?"; ls $M; umount $M

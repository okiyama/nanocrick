S=/home/claude/nc/scratch/fix-export-inspect2; cd $S; mkdir -p m && mount -t tmpfs t m && cd m && cp -r $S/base run && mkdir up wk lo && mv run/images/* up/
O="mount -t overlay o -o lowerdir=lo,upperdir=up,workdir=wk run/images"; $O && sha256sum run/images/epoch-1.img | cut -c1-12
$S/cy export run --out up/epoch-1.img; echo "overlay exit $?"; umount run/images; $O; sha256sum run/images/epoch-1.img | cut -c1-12; umount run/images
truncate -s 20M v.img; (mkfs.vfat v.img && mkdir v && mount -o loop v.img v) 2>&1 | tail -2; if mountpoint -q v; then cp -r $S/base v/run; sha256sum v/run/egress.bin | cut -c1-12; $S/cy export v/run --out v/run/EGRESS.BIN; echo "vfat exit $?"; sha256sum v/run/egress.bin | cut -c1-12; umount v; fi
cd $S; umount m

S=/tmp/claude-1000/s/932045526554/scratchpad; N=$S/probe-new/target/debug/probe; O=$S/probe-old/target/debug/probe
for e in OLD:$O NEW:$N; do n=${e%%:*}; b=${e#*:}; D=$S/ident/$n; rm -rf $D; mkdir -p $D/far; umask 022
echo "== $n engine on $(findmnt -no FSTYPE -T $D)"; $b $D/sp 2 >/dev/null; mv $D/sp.a $D/far/a; ln -s far/a $D/sp.a; chmod 600 $D/far/a; ln $D/far/a $D/far/hard
stat -c '%N mode %a inode %i' $D/sp.a $D/far/a $D/far/hard; sha256sum $D/far/hard | cut -c1-16
$b $D/sp 1; stat -c '%N mode %a inode %i' $D/sp.a $D/far/a $D/far/hard; sha256sum $D/far/hard | cut -c1-16; done

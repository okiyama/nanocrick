#!/bin/bash
# My mount and /proc cases of pass 5. Usage: mounts.sh BIN TEMPLATE NEW-SCRATCH
B=$(realpath "$1"); T=$(realpath "$2"); S=$3; rm -rf "$S"; mkdir -p "$S"; S=$(realpath "$S")
ns() { unshare --user --map-root-user --mount bash -c "$1"; }
new() { rm -rf "$S/c"; mkdir "$S/c"; cd "$S/c"; cp -a "$T" d; mkdir -p d/images cold; }
end() { local c=$?; echo "$1 | exit $c | $2 $([ "$(head -c 8 "$2" 2>/dev/null | tr -d '\0')" = precious ] && echo kept || echo LOST)"; }
export B S
new; echo precious > cold/f; ln -s ../../cold/f d/images/l
ns 'mount -t tmpfs t d/images; $B export d --out cold/f'; end "C1 a tmpfs covers images/, whose hidden link leads to FILE (no second path)" cold/f
new; echo precious > d/images/e.img; mkdir m
ns 'mount --bind . m; mount -t tmpfs t d/images; $B export d --out m/d/images/e.img'; end "C2 images/ covered, its hidden file by a mount of the parent" d/images/e.img
new; mkdir ar at; ln -s ../at d/images/more; echo precious > cold/f; ln -s ../cold/f ar/l
$B export d --out cold/f; end "C3 the archive is not mounted now (bind of ar at at), its link leads to FILE" cold/f
new; mkdir -p jail/arch; mv d jail/d; echo precious > jail/arch/f; ln -s /arch/f jail/d/images/l
$B export jail/d --out jail/arch/f; end "C4 a run of a chroot: absolute link, no mount" jail/arch/f
new; mkdir m1; echo precious > cold/f; ln -s ../../cold/f d/images/l
ns 'mount -t tmpfs t m1; mkdir -p m1/x; mount --bind m1/x cold2 2>/dev/null; $B export d --out cold/f'; end "C5 control: an unrelated mount" cold/f
new; mkdir -p t2 far/t2; echo precious > cold/f
ns 'mount -t tmpfs t d/images; ln -s ../../cold/f d/images/l; $B export d --out cold/f'; end "C6 control: images/ is itself a mount, one path each" cold/f
new; mkdir -p far/deep/im far/cold; echo precious > far/cold/f; ln -s ../../cold/f d/images/l; rm -rf cold
ns 'mount --bind d/images far/deep/im; mv d/images/l d/images/k; $B export d --out far/cold/f'; end "C7 link of images/ read at its second mount only (stated: second path)" far/cold/f
new; echo precious > cold/f; exec 9<cold/f; ln -s /proc/self/fd/9 d/images/l
$B export d --out cold/f; end "C8 link through /proc/self/fd, text right" cold/f
mv cold/f cold/g; echo other > cold/f; mv cold/f cold/h; $B export d --out cold/g; end "C9 the same, file renamed" cold/g; exec 9<&-
echo "--- line 1142"
new; echo precious > d/images/e.img; mkdir m
for o in m/e.img m/new; do ns "mount --bind d/images m; \$B export d --out $o"; end "D1 images/ at m, --out $o" d/images/e.img; done
new; mkdir -p ar d/images/sub; echo precious > ar/f; ln -s ../../ar/f d/images/l
ns 'mount --bind ar d/images/sub; $B export d --out d/images/sub/f'; end "D2 the second place lies in images/" ar/f
ns 'mount --bind ar cold; $B export d --out cold/f'; end "D3 one name reached by a link" ar/f
ns 'mount --bind ar cold; $B export d --out cold/other'; echo "D4 another name there: exit $?, $(ls ar)"
ns 'mount --bind d cold; $B export d --out cold/export.bin'; echo "D5 DIR/export.bin at the other place: exit $?"
ns 'mount --bind ar cold; mount --bind cold m2 2>/dev/null; ln -s "$PWD/cold" cl; $B export d --out cl/f'; end "D6 through a link to the second place" ar/f
ns 'mount --bind ar cold; mkdir -p em; cd cold; mount --bind ../em "$S/c/cold"; $B export ../d --out f'; end "D7 relative FILE, second place covered later" ar/f; ls em
cd "$S/.."; rm -rf "$S"

#!/bin/bash
# The commands of the fifth pass in ../breaks.md, as they stand there, each case in a directory of its own.
# Usage: breaks-commands.sh <card-year binary> <empty scratch directory> <result file>
B=$(realpath "$1"); S=$2; R=$3; mkdir -p "$S" "$S.bin"; S=$(realpath "$S"); ln -sf "$B" "$S.bin/card-year"; export PATH="$S.bin:$PATH"; cd "$S" || exit 1
[ -z "$(ls -A)" ] || { echo "$S is not empty"; exit 1; }
end() { local c=$?; echo "$1: exit $c, $2 $(cmp -s <(echo precious) "$2" && echo kept || echo REPLACED)"; }
ns() { unshare --user --map-root-user --mount sh -c "$1"; }
case_() { cd "$S"; mkdir "$1"; cd "$1"; cp -a ../d .; }
{
sha256sum "$B"
card-year run --fixture short --dir d > run.log 2>&1; echo "run: exit $?"
echo "--- B1.1: one run that reaches an archive by two mounts"
case_ a; mkdir -p near/ar near/cold x/far/ar x/far/cold; ln -s ../cold/f near/ar/l; ln -s ../near/ar d/images; ln -s ../x/far/ar d/base; echo precious > x/far/cold/f; echo precious > near/cold/f
ns 'mount --bind near/ar x/far/ar; echo "d/base/l reads: $(cat d/base/l)"; card-year export d --out near/cold/f'; end "B1.1 control, by the mount listed first" near/cold/f
ns 'mount --bind near/ar x/far/ar; card-year export d --out x/far/cold/f'; end "B1.1" x/far/cold/f
echo "--- B1.2: DIR and a passed run share the archive"
case_ b; cp -a d o; mkdir -p near/ar near/cold x/far/ar x/far/cold; ln -s ../cold/f near/ar/l; ln -s ../x/far/ar o/images; echo precious > x/far/cold/f
ns 'mount --bind near/ar x/far/ar; card-year export d --out o/../x/far/cold/f'; end "B1.2 control, without a link in d" x/far/cold/f
ln -s ../near/ar d/images
ns 'mount --bind near/ar x/far/ar; card-year export d --out o/../x/far/cold/f'; end "B1.2" x/far/cold/f
echo "--- B1.3: both paths of a run on the command line"
case_ c; cp -a d run; mkdir -p d/images cold far/deep/d far/deep/cold; ln -s ../../cold/f d/images/l
echo precious > far/deep/cold/f; ns 'mount --bind d far/deep/d; card-year export run --out far/deep/d/../cold/f'; end "B1.3 control, passed by one path" far/deep/cold/f
echo precious > far/deep/cold/f; ns 'mount --bind d far/deep/d; card-year export d --out far/deep/d/../cold/f'; end "B1.3 a" far/deep/cold/f
echo precious > cold/f; ns 'mount --bind d far/deep/d; card-year export far/deep/d --out d/../cold/f'; end "B1.3 b" cold/f
echo precious > far/deep/cold/f; ns 'mount --bind d far/deep/d; card-year export run --out d/../far/deep/d/../cold/f'; end "B1.3 c" far/deep/cold/f
echo "--- B2.1: DIR through /proc/<pid>/root"
case_ e; mkdir -p c/run cold d/images; echo precious > cold/f; ln -s "$PWD/cold/f" d/images/epoch-77.img
unshare --user --map-root-user --mount sh -c 'mount --bind d c/run; echo $$ > pid; exec sleep 20' & until [ -s pid ]; do sleep 0.1; done
card-year export d --out cold/f; end "B2.1 control, d by its own path" cold/f
card-year export "/proc/$(cat pid)/root$PWD/c/run" --out cold/f; end "B2.1" cold/f
echo "--- a FILE through /proc/<pid>/root: where is it written?"
card-year export d --out "/proc/$(cat pid)/root$PWD/c/run/mine.img"; echo "exit $?; in d (what the path names): $(ls d | grep -c mine.img); in c/run of this namespace: $(ls c/run | grep -c mine.img)"
kill "$(cat pid)"; wait 2>/dev/null
echo "--- B2.2: the current directory below a later mount"
case_ g; mkdir -p cold empty d/images; ln -s ../../cold/f d/images/l; echo precious > cold/f
(cd d; card-year export . --out ../cold/f); end "B2.2 control, without the mount" cold/f
ns 'cd d; mount --bind ../empty "$PWD"; card-year export . --out ../cold/f'; end "B2.2" cold/f
echo "--- N3: a file mounted on another name of the run; the lower directory of an overlay"
case_ h; mkdir st; echo precious > st/f; ns 'mount --bind st/f d/dlq.bin; card-year export d --out st/f'; end "N3 file" st/f
mkdir lo up wk d/images; echo precious > lo/epoch-1.img; ns 'mount -t overlay overlay -o lowerdir=lo,upperdir=up,workdir=wk,userxattr d/images; echo "d reads: $(cat d/images/epoch-1.img)"; card-year export d --out lo/epoch-1.img'; end "N3 overlay" lo/epoch-1.img
} 2>&1 | tee "$R"

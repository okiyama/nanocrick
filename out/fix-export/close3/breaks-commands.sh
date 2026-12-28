#!/bin/bash
# The commands of the fourth pass in ../breaks.md, as they stand there, over finished runs of the binary itself.
# Usage: breaks-commands.sh <card-year binary> <empty scratch directory> <result file>
B=$(realpath "$1"); S=$2; R=$3; mkdir -p "$S" "$S.bin"; ln -sf "$B" "$S.bin/card-year"; export PATH="$S.bin:$PATH"; cd "$S" || exit 1
[ -z "$(ls -A)" ] || { echo "$S is not empty"; exit 1; }
end() { local c=$?; echo "$1: exit $c, $2 $(cmp -s <(echo precious) "$2" && echo kept || echo REPLACED)"; }
{
sha256sum "$B"
card-year run --fixture short --dir d > run.log 2>&1; echo "run: exit $?"
echo "--- 1: DIR stands in the place of another run's own directory"
mkdir outer; cp d/ingress.manifest outer/; cp -a d outer/images; echo precious > outer/images/epoch-1.img
card-year export outer/images --out outer/images/epoch-1.img; end images outer/images/epoch-1.img
cp -a d outer/kill-7-1; echo precious > outer/kill-7-1/kills.txt
card-year export outer/kill-7-1 --out outer/kill-7-1/kills.txt; end kill-7-1 outer/kill-7-1/kills.txt
cp -a d outer/base; echo precious > outer/base/x
card-year export outer/base --out outer/base/x; end base outer/base/x
cp -a d outer/compare.tmp; echo precious > outer/compare.tmp/x
card-year export outer/compare.tmp --out outer/compare.tmp/x; end compare.tmp outer/compare.tmp/x
echo "--- 2: a link of DIR to a directory that holds DIR"
mkdir store; cp -a d store/run; mkdir -p store/run/images store/run/sub; ln -s ../../../store store/run/images/up; echo precious > store/run/sub/kept
card-year export store/run --out store/run/sub/kept; end link-above store/run/sub/kept
echo "--- 3: a directory with two mounts (accepted)"
cp -a d run; mkdir -p d/images cold far/deep/d far/deep/cold; ln -s ../../cold/f d/images/epoch-1.img
ns() { unshare --user --map-root-user --mount sh -c 'mount --bind d far/deep/d && exec "$@"' sh "$@"; }
echo precious > cold/f; ns card-year export d --out cold/f; end control cold/f
echo precious > cold/f; ns card-year export far/deep/d --out cold/f; end M3 cold/f
echo precious > cold/f; ns card-year export run --out far/deep/d/../../../cold/f; end M2 cold/f
} 2>&1 | tee "$R"

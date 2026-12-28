#!/bin/bash
# The cases of INSPECT-3 findings 1 and 2, and the mount test on a host without mounts.
# Usage: hand.sh <worktree>, after `cargo test -p nc-gym-card --test proof-core --no-run`. Writes hand-result.txt beside itself.
# CARD_YEAR names another binary, RESULT another file for the result; ONLY_CARD_YEAR=1 leaves out the mount test.
W=$1; O=$(cd "$(dirname "$0")" && pwd); CY=${CARD_YEAR:-$W/target/debug/card-year}; TPL=$O/../inspect3/tpl; S=$W/target/tmp/export-hand
R=${RESULT:-$O/hand-result.txt}
new() { rm -rf "$S"; mkdir -p "$S"; cd "$S" || exit 1; }
say() { local what=$1 file=$2 want=$3; shift 3; local out code kept=LOST; out=$("$@" 2>&1); code=$?; [ "$(head -c 8 "$file" 2>/dev/null | tr -d '\0')" = precious ] && kept=kept
  local ok=ok; [ "$code $kept" = "$want" ] || ok="NOT AS EXPECTED ($want)"; echo "$ok | $what: exit $code, $kept | ${out:0:160}"; }
{
git -C "$W" log --oneline -1; echo "binary: $CY"
new; mkdir outer; echo m > outer/ingress.manifest; for d in images base kill-7-1 compare.tmp; do cp -a "$TPL" outer/$d; done
echo precious > outer/images/epoch-1.img; echo precious > outer/kill-7-1/kills.txt; echo precious > outer/compare.tmp/x; echo precious > outer/base/x
say "finding 1, images/" outer/images/epoch-1.img "64 kept" "$CY" export outer/images --out outer/images/epoch-1.img
say "finding 1, kill directory" outer/kill-7-1/kills.txt "64 kept" "$CY" export outer/kill-7-1 --out outer/kill-7-1/kills.txt
say "finding 1, base/" outer/base/x "64 kept" "$CY" export outer/base --out outer/base/x
say "finding 1, compare.tmp/" outer/compare.tmp/x "64 kept" "$CY" export outer/compare.tmp --out outer/compare.tmp/x
new; mkdir -p store; cp -a "$TPL" store/run; mkdir -p store/run/images store/run/sub; ln -s ../../../store store/run/images/up; echo precious > store/run/sub/kept
say "a link of DIR to a directory that holds it" store/run/sub/kept "64 kept" "$CY" export store/run --out store/run/sub/kept
new; cp -a "$TPL" run; cp -a "$TPL" d; echo m > d/ingress.manifest; mkdir -p d/images cold far/deep/d far/deep/cold; ln -s ../../cold/f d/images/epoch-1.img
in_ns() { unshare --user --map-root-user --mount sh -c 'mount --bind d far/deep/d || exit 99; exec "$@"' sh "$@"; }
again() { rm -f cold/f; echo precious > cold/f; }
again; say "finding 2 control: d by its own path" cold/f "64 kept" in_ns "$CY" export d --out cold/f
again; say "finding 2, M3, accepted loss: DIR is the second mount" cold/f "0 LOST" in_ns "$CY" export far/deep/d --out cold/f
again; say "finding 2, M2, accepted loss: the path passes the second mount" cold/f "0 LOST" in_ns "$CY" export run --out far/deep/d/../../../cold/f
[ -n "$ONLY_CARD_YEAR" ] && { rm -rf "$S"; exit; }
T=$(find "$W/target/debug" -name 'proof_core-*' -type f -perm -u+x -printf '%T@ %p\n' | sort -n | tail -1 | cut -d' ' -f2-); echo "test binary: $T"; cd "$W/gym/card-year"; N=export_knows_a_directory_again_at_another_path
echo "--- the mount test here (no line 'unavailable'):"; "$T" $N 2>&1 | grep -aE 'unavailable|^test '
echo "--- without the program unshare:"; PATH=/nonexistent "$T" $N 2>&1 | grep -aE 'unavailable|^test '
echo "--- user namespaces refused:"; unshare --user --map-root-user sh -c 'echo 0 > /proc/sys/user/max_user_namespaces && exec "$@"' sh "$T" $N 2>&1 | grep -aE 'unavailable|^test '
rm -rf "$S"
} | tee "$R"

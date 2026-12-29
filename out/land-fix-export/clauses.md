# Hand cases for the order clauses

Branch `cc/order-clauses`, head `72649f9c`, debug build of `card-year`, under the machine lock, 29 December 2026.
`base` is `run --fixture short --keep-images all`; `big` the same world with 16 accounts (1073 slots); `tag` the same
world with another seed (1609 slots). Each case damages a copy `w` of `base`; `$D` is the scratch directory.
"Damaged slots" is one bit flipped at byte 4166, "header page damaged" one bit at byte 0.

## Order seen for `--epoch 2` on `images/epoch-2.img`

1. absent: `NC-E-INPUT-MISSING` 66
2. cannot be read: `NC-E-IO` 74
3. header page or length: `NC-E-SAVEPOINT-INVALID` 65
4. `check`: slot count or profile: `CARD-E-IMAGE-FOREIGN` 65
5. (memory: `NC-E-IO` 74, from the code only)
6. damaged slots or another epoch: `NC-E-SAVEPOINT-INVALID` 65
7. `check`: run tag: `CARD-E-IMAGE-FOREIGN` 65

Not run by hand: a refused memory request, another profile. `report` with both savepoint files damaged prints both
lines. A closed stdout is `/dev/null` to the program and is no refusal.

## Outputs

```
base: seed = 4341524459454152 accounts = 24 slot_count = 1609 
big: seed = 4341524459454152 accounts = 16 slot_count = 1073 
tag: seed = 1111111111111111 accounts = 24 slot_count = 1609 

## untouched
$ card-year export w --epoch 2 --out $D/out.bin
epoch 2, 114688 bytes, $D/out.bin
exit 0
$ card-year check w --epoch 2
epoch      2
evaluated  V1, V2, V3, V4, V5, V6, V7, V8, V9, V10, V11, V12, V13, V14, V15, V16, V17, V18, INV-029, recon_breaks, ticks_ignored, approval_flags
barriers   9 clean, 0 not
violations 0
judged     the state at epoch 2, as asked; the contents of egress.bin and dlq.bin are for compare to judge
exit 0

## missing
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-INPUT-MISSING: w: no savepoint file and no kept image holds epoch 2
exit 66
$ card-year check w --epoch 2
card-year: NC-E-INPUT-MISSING: w: no savepoint file and no kept image holds epoch 2
exit 66

## a directory in its place
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-IO: w/images/epoch-2.img: Is a directory (os error 21)
exit 74
$ card-year check w --epoch 2
card-year: NC-E-IO: w/images/epoch-2.img: Is a directory (os error 21)
exit 74

## no read permission
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-IO: w/images/epoch-2.img: Permission denied (os error 13)
exit 74
$ card-year check w --epoch 2
card-year: NC-E-IO: w/images/epoch-2.img: Permission denied (os error 13)
exit 74

## header page damaged
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Magic
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Magic
exit 65

## one slot short (length)
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: FileSize, 114624 bytes where its header requires 114688
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: FileSize, 114624 bytes where its header requires 114688
exit 65

## another slot count (a world of 16 accounts, epoch 2)
$ card-year export w --epoch 2 --out $D/out.bin
epoch 2, 77824 bytes, $D/out.bin
exit 0
$ card-year check w --epoch 2
card-year: CARD-E-IMAGE-FOREIGN: the image of epoch 2 is of another run: its slot count is 1073, the manifest gives 1609
exit 65

## damaged slots
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Leaf(0)
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Leaf(0)
exit 65

## another epoch (own epoch 3)
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: expected epoch 2, found 3
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: expected epoch 2, found 3
exit 65

## another run tag (other seed, epoch 2)
$ card-year export w --epoch 2 --out $D/out.bin
epoch 2, 114688 bytes, $D/out.bin
exit 0
$ card-year check w --epoch 2
card-year: CARD-E-IMAGE-FOREIGN: the image of epoch 2 is of another run: its run tag is 2bf30381b8c4fdfd, the manifest gives 890f95caddda8eb3
exit 65

## header damaged + another slot count
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Magic
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Magic
exit 65

## length wrong + another slot count
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: FileSize, 77760 bytes where its header requires 77824
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: FileSize, 77760 bytes where its header requires 77824
exit 65

## another slot count + damaged slots
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Leaf(0)
exit 65
$ card-year check w --epoch 2
card-year: CARD-E-IMAGE-FOREIGN: the image of epoch 2 is of another run: its slot count is 1073, the manifest gives 1609
exit 65

## another slot count + another epoch
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: expected epoch 2, found 3
exit 65
$ card-year check w --epoch 2
card-year: CARD-E-IMAGE-FOREIGN: the image of epoch 3 is of another run: its slot count is 1073, the manifest gives 1609
exit 65

## damaged slots + another run tag
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Leaf(0)
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: not a valid savepoint image: Leaf(0)
exit 65

## another epoch + another run tag
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: expected epoch 2, found 3
exit 65
$ card-year check w --epoch 2
card-year: NC-E-SAVEPOINT-INVALID: w/images/epoch-2.img: expected epoch 2, found 3
exit 65

## missing kept image + damaged sp.a
$ card-year export w --epoch 2 --out $D/out.bin
card-year: NC-E-INPUT-MISSING: w: no savepoint file and no kept image holds epoch 2; w/sp.a is no valid image
exit 66
$ card-year check w --epoch 2
invalid    w/sp.a: not a valid savepoint image: Leaf(0)
card-year: NC-E-INPUT-MISSING: w: no savepoint file and no kept image holds epoch 2; w/sp.a is no valid image
exit 66

## report: sp.a and sp.b damaged
$ card-year report summary w
damaged file w/sp.a: not a valid savepoint image: Leaf(0)
damaged file w/sp.b: not a valid savepoint image: Leaf(0)
card-year: NC-E-SAVEPOINT-INVALID: w: no savepoint image is valid; w/sp.a is no valid image; w/sp.b is no valid image
exit 65
$ card-year check w
invalid    w/sp.a: not a valid savepoint image: Leaf(0)
invalid    w/sp.b: not a valid savepoint image: Leaf(0)
card-year: NC-E-SAVEPOINT-INVALID: w: no savepoint image is valid; w/sp.a is no valid image; w/sp.b is no valid image
exit 65

## report: sp.a damaged, sp.b absent
$ card-year report summary w
damaged file w/sp.a: not a valid savepoint image: Leaf(0)
card-year: NC-E-SAVEPOINT-INVALID: w: no savepoint image is valid; w/sp.a is no valid image
exit 65

## stdout alone
$ card-year check w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74
$ card-year check w   [stdout readonly]
card-year: NC-E-IO: standard output: Bad file descriptor (os error 9)
exit 74
$ card-year check w   [stdout closed]

exit 0
$ card-year export w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74
$ card-year report summary w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74

## stdout + unknown flag (parse)
$ card-year check w --nonsense   [stdout full]
card-year: check: unexpected flag "--nonsense"
exit 64
$ card-year export w --epoch x   [stdout full]
card-year: --epoch: "x" is no number it takes
exit 64

## stdout + file to write is a directory (export.bin made a directory)
$ card-year export w
card-year: w/export.bin exists and is no plain file
exit 64
$ card-year export w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74

## stdout + --out names a file of the run
$ card-year export w --out w/sp.a
card-year: --out w/sp.a names a file that a run directory needs
exit 64
$ card-year export w --out w/sp.a   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74

## stdout + command.lock held
(under flock w/command.lock)
$ card-year export w
card-year: CARD-E-LOCKED: w/command.lock: another command works on this directory
exit 75
$ card-year export w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74

## stdout + check_inputs error (no manifest)
$ card-year check w
card-year: NC-E-INPUT-MISSING: w/ingress.manifest: No such file or directory (os error 2)
exit 66
$ card-year check w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74
$ card-year report summary w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74

## stdout + unreadable sp.a
$ card-year export w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74
$ card-year check w   [stdout full]
card-year: NC-E-IO: standard output: No space left on device (os error 28)
exit 74
```

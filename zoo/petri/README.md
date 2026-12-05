# nc-petri — a dish of cells laid over the display

`nc-petri` is a zoo exhibit of the `nanocrick` crate (design: `docs/intent/zoo/petri/petri-design.md`,
specs: `docs/intent/zoo/petri/petri-specs.md`). The dish is a `W × H` grid for a `W × H`-pixel
monitor, one 64-byte `StateTable` slot per cell, advanced one tick per display refresh; the GPU
draws pixel `(x, y)` (from the bottom-left) straight from slot `y × W + x`. One creature per tick
enters at the edge of a painted disc that grows from the bottom-left corner, in a colour that
follows a slowly drifting palette; creatures crawl, push bones, eat, breed, kill sleeping plants,
age and die into remains; plants bloom on the remains and sleep when there is nothing to do.
Matter is never destroyed, so the disc grows by exactly one cell per tick: 7.1 hours at
2560 × 1440 and 144 Hz, and the palette paints it in growth rings. The savepoint is the picture.

```sh
cargo run --release -p nc-petri                                        # fullscreen on the primary monitor
cargo run --release -p nc-petri -- --headless --ticks 1000 --size 640x360 --png dish.png
cargo run --release -p nc-petri -- png --dir petri-run dish.png        # the committed picture, no process
```

The window needs a GPU adapter with compute shaders, storage buffers in the compute and fragment
stages, storage bindings of at least `slot_count × 64` bytes and a non-sRGB 8-bit surface format;
otherwise `nc-petri` exits `69` naming what is missing, before it touches any file.

## Controls (window)

| Input | Action |
|---|---|
| `Esc`, window close | commit a barrier after the next tick, then stop |
| `Space` | pause at the next frame boundary; press again to resume |
| `S` | commit a barrier after the next tick |
| `P` | write the current picture to `<dir>/frames/<tick:020>.png` |
| left mouse button | seed a creature (from the viewer's own stream) into the cell under the cursor |

## Flags

| Flag | Range | Default | In manifest |
|---|---|---|---|
| `--size WxH` | each `8 ..= 16,384` (window: `slot_count < 2^26`) | window: the monitor; headless: `2560x1440` | yes |
| `--max-fps M` | `20 ..= 1000` | `144` | no |
| `--fps F` | `1 ..= 1000` | window: the monitor's refresh, clamped to `20 ..= M`; headless: `clamp(144, 20, M)` | yes (`tick_hz`) |
| `--seed S` | `u64` | `1` | yes |
| `--checkpoint-every C` | `1 ..= 2^32 − 1` ticks | `tick_hz × 300` | yes |
| `--spawn-energy E` | `1 ..= energy_cap` | `min(energy_cap, 4 × (W + H))` (`16000` at 2560 × 1440) | yes |
| `--photosynthesis P` | `0 ..= 65,535` | `1` | yes |
| `--energy-cap X` | `1 ..= 4,294,967,295` | `65535` | yes |
| `--longevity L` | `1 ..= 4,294,967,295` ticks | `65536` | yes |
| `--weather K` | `0 ..= 2^20` dormant-cell probes per tick | `max(8, 256 × W × H / 3,686,400)` | yes |
| `--timelapse-every N` | `0 ..= 2^32 − 1` ticks (`0` off) | `0` | no |
| `--frame-queue Q` | `1 ..= 65,536` frames | `1024` | no |
| `--dir D` | path | `petri-run` | — |
| `--fresh` | deletes the six run files and `frames/` first | off | — |
| `--headless` | no window, unpaced; needs `--ticks` | off | — |
| `--ticks T` | absolute id of the last tick, `1 ..= 2^63` | — | no |
| `--png PATH` | headless: the picture after tick `T` | none | no |

A run lives in `--dir`: `petri.a`, `petri.b` (the A/B savepoint pair), `ingress.bin` (every
record the run generated, so a restart replays it), `egress.bin`, `dlq.bin`, `manifest`, and
`frames/` for PNGs. Starting again in the same directory resumes from the manifest; a flag that
contradicts it exits `64`, a malformed manifest exits `65`. Usage errors exit `64` before any file
is created or changed.

The headless JSON line:

```json
{"w":W,"h":H,"slot_count":S,"ticks":T,"last_epoch":E,"state_root":"<64 hex>","live":0,"remains":0,"spawns":0,"tick_ns":{"p50":0,"p99":0,"max":0},"wall_ns":0}
```

`state_root` is the Merkle root of the slot region after tick `T`, so two runs compare by one
string. Measurements live in `RESULTS.md`.

## Tests

`cargo test -p nc-petri` runs on small grids (64 × 36 and below). The render tests draw into an
offscreen texture on the software adapter and report `unavailable` when no adapter with compute
shaders and fragment-stage storage buffers exists. The window tests run `nc-petri` under a private
`Xvfb` and press its keys and mouse buttons through XTest (`tests/x11/x11drive.py`); they report
`unavailable` without `Xvfb`, `python3`, `libXtst` or an adapter that can present to the window.
`NC_ZOO_DESKTOP=1` adds a check on the desktop's own display that the window is fullscreen on the
chosen monitor (it opens a fullscreen window for a moment and injects no input).

# Murmuration capacity matrix

The entity capacity the murmuration exhibit (`zoo/murmuration`, design `docs/intent/zoo/zoo-design.md` §9) can carry on
the reference box, measured for the loads the design names. The EARS specs pin the capacities and the mechanisms; the
numbers live here, as `AGENTS.md` invariant 7 requires.

**Platform.** WSL2 (Linux 6.18.54.1-microsoft-standard-WSL2) on an Intel Core i5-12600K (16 threads) with 16 GiB of RAM
and an NVIDIA GeForce RTX 3080 12 GiB (driver 610.88). Native: rustc 1.99.1, `cargo build --release` of `zoo/sim`
(`nc-zoo`). `wasm32`: the module built by `bun run build:sim`, run under bun 1.4.4. Headless frames: bun 1.4.4 with the
`webgpu` npm package 0.6.2 (Dawn) on the RTX 3080. Browser frames: Chromium-class browser on the same box, read from the
HUD (`KeyH`) by an operator; blank where none has been recorded. The box was otherwise idle; every figure is the median
over the stated window unless the column says otherwise.

**Instruments.**

- Native tick time: `nc-zoo gen --seed 7 --slots S --boids N --bugs M --ticks T --checkpoint-every 1000000 --out in.bin`,
  then `nc-zoo run --in in.bin --out out.bin --dlq dlq.bin --savepoint sp --slots S`, once with `T = 400` and once with
  `T = 1,200`; the tick time is the difference of the two stop records' `elapsed_ns` (a monotonic clock around `run`)
  divided by the `800` extra ticks, so the genesis phase (the spawns batched `256` a tick over the first `G` ticks,
  identical in both runs) cancels. Shell wall-clock figures were discarded: WSL2's realtime clock was being slewed
  during the session (a `6 s` monotonic sleep read `5.5 s` of realtime).
- `wasm32` tick time: `bun run ./scripts/bench.ts --boids N --bugs M --slots S --ticks 200` (20 warm-up ticks, then the
  median, 90th percentile and maximum of 200 timed `TICK` ingests).
- Headless frame time: `bun --preload ./tests/preload.ts ./scripts/frame-bench.ts --boids N --bugs M --slots S --frames 180`
  (the preload makes shallot and the exhibit share one TypeGPU; 90 warm-up frames,
  then 180 frames of `1 / 60 s` at `1920 × 1080`, each timed from the start of the frame to the GPU queue's completion;
  the same-thread channel runs the sim tick inside every third frame, so frames with and without a tick are listed
  apart; the browser runs the tick in a worker, so its frames resemble the "without tick" column).
- Browser frames per second: the HUD's `fps` line and band (`target ≥ 144`, `good ≥ 60`, `fine ≥ 20`, `poor` below) at
  `?boids=N&bugs=M&slots=S`, after the flock has settled (a minute in).

## Matrix

Measured 2026-11-02 at commit `4d05fc7` of `claude/zoo-shallot`. Every load has `28` trees and the resident harrier
besides its boids and bugs; `alive` counts confirmed the whole load was placed.

| Load (boids / bugs / slots) | Native tick (ms) | wasm32 tick (ms, median / p90) | Headless frame without tick (ms, median / p90) | Headless frame with tick (ms, median) | Browser fps (band) |
|---|---|---|---|---|---|
| default: `4,096` / `512` / `8,192` | 3.06 | 5.36 / 5.83 | 781 / 808 | 796 | |
| `16,384` / `512` / `32,768` | 15.98 | 24.2 / 25.8 | 1,256 / 1,317 | 1,299 | |
| `32,768` / `512` / `65,536` | 42.4 | 55.7 / 58.2 | 1,937 / 2,109 | 2,029 | |
| largest: `64,959` / `512` / `65,536` | 105.7 | 126.0 / 130.6 | 2,737 / 3,076 | 2,889 | |

The headless frames were rendered by **Mesa llvmpipe**, a software rasteriser: this WSL2 has no hardware Vulkan driver
for bun's WebGPU to find, so the column is the CPU cost of rasterising a `1920 × 1080` frame, not a figure for the
RTX 3080. The browser column is the hardware number and is left to an operator.

## Reading the matrix

- **The sim budget is one tick per `50 ms`.** Native, the rules keep `20 Hz` through `32,768` boids (`42 ms`) and fall
  to about `9.5` ticks a second at `64,959` (`106 ms`). The `wasm32` module costs `1.2` to `1.75` times native: the
  default load takes about a tenth of the budget (`5.4 ms`), `16,384` boids fit (`24 ms`), `32,768` just overrun it
  (`56 ms`, about `18` ticks a second with the in-flight limit), and `64,959` run at about `8` ticks a second. The HUD's
  achieved tick rate and skipped-tick count show this live; the presentation interpolates between the tables it does
  get, so a slow sim shows as slow birds, not as stutter.
- **Scaling is a little worse than linear**: `4,096 → 16,384` costs `5.2 ×`, each doubling after that about `2.5 ×`.
  The world is the same size at every load, so the cells grow denser and each neighbour scan walks more of its cell
  before its sample is full.
- **The tick is single-threaded** on both hosts; a parallel tick is deferred in the design (§12).
- **Memory** is small at every load: the live table is `64 B × slots` (`4 MiB` at `65,536`), the GPU slot buffer holds
  two copies (`8 MiB`), and the three instance sets are sized to `slot_count`.
- **Frame cost** cannot be read from this box's headless column; the design's bands (`target ≥ 144`, `good ≥ 60`,
  `fine ≥ 20`) are to be read from the HUD in a browser on the RTX 3080 at
  `?boids=4096&bugs=512&slots=8192`, `?boids=16384&bugs=512&slots=32768`, `?boids=32768&bugs=512&slots=65536` and
  `?boids=64959&bugs=512&slots=65536`, and written into the last column with the browser named.

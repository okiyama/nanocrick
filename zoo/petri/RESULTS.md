# nc-petri — measurements

Numbers measured by `nc-petri --headless` and the windowed exhibit (petri-design §8.4). Every
table declares its platform (WSL2 or native Linux on the reference i5-12600K / RTX 3080 box), the
build (`cargo build --release -p nc-petri`) and the date. `tick_ns` is the interval between
consecutive pulls that return a TICK, measured by the source: one tick's spawn, rules and frame,
and, at every barrier, the commit of the whole slot region.

## Headless tick intervals, 2560 × 1440

Platform: **WSL2** (kernel 6.18.54.1-microsoft-standard-WSL2) on the reference box, release build,
run directory on ext4, default constants (`spawn_energy=16000`, `photosynthesis=1`,
`energy_cap=65535`, `longevity=65536`, `weather=256`, `checkpoint_every=43200`), seed 7.
Measured 2026-11-06.
Command: `nc-petri --headless --ticks T --size 2560x1440 --fps 144 --seed 7 --fresh --dir D`.

| Ticks | p50 tick | p99 tick | max tick | wall | spawns | non-empty at the end |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000,000 | 0.385 ms | 0.794 ms | 201 ms | 411 s | 1,000,000 | 1,000,000 |

`max` is a barrier commit (below). At 144 Hz the budget per tick is 6.94 ms; the p99 is nine
times inside it. The acting set stays small because plants with nothing to do are dormant
(petri-design §4.5): at tick 1,000,000 the table held 855,365 LIVE cells and 144,635 REMAINS, and
the tick still cost 0.4 ms.

## Fill and populations over time, 2560 × 1440

Same run. `non-empty` is read from the timelapse PNGs (`--timelapse-every 100000`) and equals the
tick id exactly, as NC-ZOO-PETRI-SIM-067 requires (no SEED commands, matter never destroyed, one
spawn per tick while a cell is empty). `bright` counts pixels at full brightness in the PNG, an
approximation of LIVE cells (REMAINS are drawn at 55 %); the CLI reports LIVE and REMAINS only at
the final tick, and does not separate awake from dormant cells (a gap).

| Tick | Non-empty | Bright (≈ LIVE) |
|---:|---:|---:|
| 100,000 | 100,000 | 5,240 |
| 200,000 | 200,000 | 14,296 |
| 400,000 | 400,000 | 33,901 |
| 600,000 | 600,000 | 230,632 |
| 800,000 | 800,000 | 449,347 |
| 1,000,000 | 1,000,000 | 547,246 (CLI: LIVE 855,365, REMAINS 144,635) |

Up to about 400,000 ticks the disc is mostly remains with a thin live frontier; from about
500,000 ticks on plants colonise the remains and the disc turns into a mosaic of colonies that
keeps changing (deaths by age and weather wakes, children on the remains, crawlers killing
sleeping plants). The full 2560 × 1440 fill takes 3,686,400 ticks: 7.1 hours at 144 Hz.

## Barrier commit stall (whole-region commit)

Platform: WSL2, as above. The runtime marks the whole table dirty after every tick handler
call, so every barrier writes the full slot region and re-hashes every 64 KiB chunk.

| Grid | Slot region | Commit stall (max tick) |
|---|---:|---:|
| 2560 × 1440 | 235,929,600 B | 0.2–1.5 s observed across runs (201 ms in the run above; 1.1–1.5 s in earlier runs on a busier machine) |

With the default `checkpoint_every = tick_hz × 300` the stall happens once every five minutes.
Precise dirty tracking for tick handlers is a `NC-CORE-RT` request (petri-design §10).

## Windowed frame rate

Not measured on hardware yet: the window needs a hardware Vulkan adapter, which WSL2 does not
provide (AGENTS.md, Environment). Under WSLg (Mesa `lvp` software adapter, 640 × 360 dish at
60 Hz) the window opens and the observer path writes timelapse frames at the paced tick rate
(3,600 ticks in 60 s). To be recorded from a native run on the RTX 3080:
`cargo run --release -p nc-petri` (fullscreen on the primary monitor, one tick per refresh).

## Observed under WSL2 (llvmpipe)

Date 2026-12-05. Platform: **WSL2** (kernel 6.18.58.1-microsoft-standard-WSL2) with WSLg, the
release window as an X11 client under XWayland and its window manager, Mesa `lvp` adapter. Not a
hardware measurement.
Command: `NC_ZOO_DESKTOP=1 DISPLAY=:0 cargo test -p nc-petri --test window on_a_desktop -- --nocapture`.

- With `--size 64x36`, the window was 2560 × 1440 at `+2560+0` in the `_NET_WM_STATE_FULLSCREEN`
  state, exactly the monitor petri-design §7.1 chooses (three 2560 × 1440 monitors, none marked
  primary, so the first listed), and closing it exited `0` (NC-ZOO-PETRI-VIEW-021).

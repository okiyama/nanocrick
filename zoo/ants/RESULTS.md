# nc-ants — measurements

Numbers measured by `nc-ants --headless` (ants-design §9.3, §10.4). `tick_ns` is the interval
between consecutive pulls that return a TICK, measured by the source: one tick's rule stages,
the frame copy and, at every 20th tick, the barrier commit of the whole table.

## Headless, 200 ticks, default arena and parameters

Platform: **WSL2** (kernel 6.18.54.1-microsoft-standard-WSL2) on the reference box, Intel Core
i5-12600K, release build (`cargo build --release -p nc-ants`), run directory on ext4.
Command: `nc-ants --headless --ticks 200 --fresh --ants N [--rules R | --swap-at 5] --dir D`.
Measured 2026-11-06.

| Ants | Slots | Rules | p50 tick | p99 tick | max tick | wall (200 ticks) | `swap_resume_ns` |
|---:|---:|---|---:|---:|---:|---:|---:|
| 200,000 | 200,704 | basic | 15.8 ms | 37.6 ms | 38.8 ms | 3.42 s | — |
| 200,000 | 200,704 | berserker | 26.7 ms | 47.3 ms | 47.3 ms | 5.58 s | — |
| 200,000 | 200,704 | basic → berserker at epoch 5 | 26.5 ms | 53.9 ms | 61.4 ms | 4.96 s | 29.5 ms |
| 20,000 | 20,480 | basic | 1.40 ms | 13.2 ms | 13.3 ms | 0.38 s | — |
| 20,000 | 20,480 | berserker | 2.06 ms | 14.3 ms | 22.4 ms | 0.56 s | — |
| 20,000 | 20,480 | basic → berserker at epoch 5 | 1.94 ms | 17.7 ms | 43.4 ms | 0.54 s | 9.4 ms |

`wall` includes generating, logging and applying the 200,001 initial `SPAWN`/`SET_RULES`
records. `swap_resume_ns` is the time from the first pipeline's `run` returning to the first
TICK the `berserker` pipeline's source hands out: the manifest rewrite, building the pipeline,
restoring epoch 5 from `ants.a`/`ants.b` (full Merkle verification of the 12.8 MB slot region at
200,000 ants) and re-reading the committed barrier from the log.

In the default 1.6 km arena the two colonies, spawned within 100 m of nests 800 m apart, do not
meet within 200 ticks (10 s of simulated time), so no ant fights: `berserker` then writes the same
bytes as `basic` (zero rage, timers and bias), and every row of one ant count reports the same
`state_root` (`9760b591…` at 200,000, `49550840…` at 20,000). The `berserker` rows measure the
cost of its two extra stages and grids, not of a battle.

## Windowed frame rate

Not measured yet: the window needs a hardware Vulkan adapter, which WSL2 does not provide
(AGENTS.md, Environment). To be recorded from a native run on the RTX 3080.

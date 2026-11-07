# nc-petri — measurements

Numbers measured by `nc-petri --headless` and the windowed exhibit (petri-design §8.4). Every
table declares its platform (WSL2 or native Linux on the reference i5-12600K / RTX 3080 box), the
build (`cargo build --release -p nc-petri`) and the date. `tick_ns` is the interval between
consecutive pulls that return a TICK, measured by the source.

## Headless tick intervals, 2560 × 1440, first 100,000 ticks

Platform: _to be measured_. Command: `nc-petri --headless --ticks 100000 --fresh --dir D`.

| Ticks | p50 tick | p99 tick | max tick | wall |
|---:|---:|---:|---:|---:|
| | | | | |

## Populations over time, 2560 × 1440

Platform: _to be measured_.

| Tick | Non-empty | Active (LIVE, awake) | Dormant | REMAINS |
|---:|---:|---:|---:|---:|
| | | | | |

## Barrier commit stall (whole-region commit)

Platform: _to be measured_.

| Grid | Slot region | Commit stall |
|---|---:|---:|
| 2560 × 1440 | 235,929,600 B | |

## Windowed frame rate

Platform: _to be measured_ (native Linux; WSL2 has no hardware Vulkan driver).

| Monitor | Refresh | Frames per second | Frame-queue losses |
|---|---:|---:|---:|
| | | | |

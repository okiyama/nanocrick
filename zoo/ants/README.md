# nc-ants — two ant colonies in nanocrick slots

`nc-ants` is the zoo showcase of the `nanocrick` crate (design: `docs/intent/zoo/ants/ants-design.md`,
specs: `docs/intent/zoo/ants/ants-specs.md`). Two colonies, red and blue, of 200,000 ants by default
forage, fight and swarm in a 1.6 km × 0.9 km arena. Every ant is one 64-byte slot of a
`StateTable`; the GPU draws the ants straight from those slot bytes; a ring of barrier snapshots
lets you scrub the battle backward and forward; and `H` swaps the one-stage rule pipeline for a
three-stage one mid-battle by restoring the savepoint the smaller pipeline committed.

```sh
cargo run --release -p nc-ants                                  # window, 200,000 ants, rules=basic
cargo run --release -p nc-ants -- --headless --ticks 200        # no window; prints one JSON line
cargo run --release -p nc-ants -- --headless --ticks 200 --swap-at 5 --fresh
```

The window needs a GPU adapter with storage buffers in the vertex stage and a
`max_storage_buffer_binding_size` of at least `slot_count × 64` bytes; otherwise `nc-ants` exits
`69` naming the missing capability, before it touches any file. Under WSL2 there is no hardware
Vulkan driver, so run the window natively; the headless mode needs no adapter.

## Controls (window)

| Input | Action |
|---|---|
| `Space` | pause at the next frame boundary; press again to resume |
| `[` / `]` | while paused, step the DVR cursor one barrier snapshot older / newer (the frame shows that snapshot) |
| resume on an older snapshot | the battle forks from that snapshot; the newer snapshots are discarded |
| `H` | hot-swap `basic` → `berserker` at the next barrier (ignored under `berserker` or while a swap is pending) |
| left / right mouse button | spawn up to 64 red / blue ants at the cursor, into the lowest free slots |
| `Esc`, window close | stop; the run directory keeps everything up to the last barrier, and the next start replays the rest |

Colours: red `#d94040` (foraging), `#f0a030` (carrying), `#ff8080` (fighting); blue `#4070e0`,
`#30c0e0`, `#80a0ff`; dead ants `#505050`, on `#101014`.

## Flags

| Flag | Range | Default | In manifest |
|---|---|---|---|
| `--ants N` | `1 ..= 16,777,215` | `200000` | yes |
| `--seed S` | `u64` | `1` | yes |
| `--arena WxH` | each `1 ..= 2^30` mm | `1600000x900000` | yes |
| `--tick-hz F` | `1 ..= 1000` | `20` | yes |
| `--checkpoint-every C` | `1 ..= 2^20` ticks | `20` | yes |
| `--spawn-health H` | `1 ..= 2^30` | `100` | yes |
| `--rules R` | `basic`, `berserker` | `basic` | yes |
| `--dir D` | path | `ants-run` | — |
| `--fresh` | deletes the six run files first | off | — |
| `--dvr-depth D` | `0 ..= 64` snapshots (`0` disables the DVR) | `64` | no |
| `--ant-px P` | `1 ..= 16` pixels | `2` | no |
| `--headless` | no window, unpaced; needs `--ticks` | off | — |
| `--ticks T` | absolute id of the last tick, `1 ..= 2^63` | — | no |
| `--swap-at E` | headless only: hot-swap at epoch `E` | none | no |

A run lives in `--dir`: `ants.a`, `ants.b` (the A/B savepoint pair), `ingress.bin` (every record
the run generated, so a restart replays it), `egress.bin`, `dlq.bin` and `manifest`. Starting
again in the same directory resumes: the savepoint is restored, the log after it is replayed and
the run parameters come from the manifest; a flag that contradicts the manifest exits `64`.
Usage errors exit `64` before any file is created or changed.

The headless JSON line:

```json
{"ants":N,"slot_count":S,"rules":"basic","ticks":T,"last_epoch":E,"state_root":"<64 hex>","tick_ns":{"p50":0,"p99":0,"max":0},"wall_ns":0}
```

`state_root` is the Merkle root of the last frame, so two runs compare by one string; with
`--swap-at` the line adds `"swap_resume_ns"`. Measurements live in `RESULTS.md`.

## Tests

`cargo test -p nc-ants` runs the simulation headless. The render tests draw into an offscreen
texture on the software adapter (Mesa lavapipe) and report `unavailable` when no adapter with
vertex-stage storage buffers exists. The window tests run `nc-ants` under a private `Xvfb` and
press its keys and mouse buttons through XTest (`tests/x11/x11drive.py`); they report
`unavailable` without `Xvfb`, `python3`, `libXtst` or an adapter that can present to the window.

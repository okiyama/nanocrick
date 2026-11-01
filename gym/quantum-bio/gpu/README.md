# GPU solver worker

`csym_tridiag.py` reduces large `H_eff` matrices to tridiagonal form on an NVIDIA GPU, for the eigenvalue solver in `src/csym.rs` (`docs/intent/gym/quantum-bio/quantum-bio-design.md` §9). It runs in the `nc-md` environment (`md/environment.yml`, which includes CuPy):

```sh
export MAMBA_ROOT_PREFIX=$HOME/micromamba
export QUGB_GPU_SOLVER="$HOME/.local/bin/micromamba run -n nc-md python $PWD/gym/quantum-bio/gpu/csym_tridiag.py"
cargo test --release --test parity -- --ignored g2_ten_spiral_md_ensemble_qy
```

The harness starts the worker once and sends it every `H_eff` with `N ≥ 2,000`. When the variable is unset, or the worker fails, everything runs on the CPU. Set `QUGB_GPU_TIMING=1` to have the worker report its receive and reduction times on stderr. The command is split on whitespace, so its paths must not contain spaces. With `QUGB_GPU_TIMING` set the worker also reports the least `|vᵀv|/‖v‖²` of its reflectors and how many fell below 10⁻³ … 10⁻⁷; a reflector below 10⁻⁶ declines the reduction (design §9), which the worker abandons within 256 further steps instead of finishing it, and `QUGB_CSYM_MIN_RATIO` overrides that threshold in both the worker and the CPU reduction for diagnostics only.

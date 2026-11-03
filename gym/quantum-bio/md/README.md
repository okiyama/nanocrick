# Baseline MD ensemble

These scripts generate `reference/md-frames/`, the 3,100 tubulin-dimer frames that the MD-ensemble parity targets build assemblies from (`docs/intent/gym/quantum-bio/quantum-bio-design.md` §9). They read only committed inputs: `reference/1TVK.pdb`, `reference/1JFF.pdb`, and the Chemical Component Dictionary entries in `ligands/`.

```sh
micromamba create -n nc-md -f gym/quantum-bio/md/environment.yml
cd gym/quantum-bio
micromamba run -n nc-md python md/prep.py out/md/prep                    # system, ~6 min
micromamba run -n nc-md python md/run_md.py out/md/prep out/md/run       # NVIDIA GPU; resumable
micromamba run -n nc-md python md/extract.py out/md/prep out/md/run reference/md-frames
```

The environment builds from `environment.yml` alone: a cold `micromamba create` on a machine without the environment downloads about 2 GB and resolves to OpenMM 8.6.1 with the CUDA platform, AmberTools 26.0 (`tleap`, `cpptraj` V7.6.2, `antechamber`, `parmchk2`), PDBFixer, pdb2pqr 3.8.0, PROPKA 3.5.1, NumPy and CuPy. OpenMM and `cpptraj` match the versions `reference/md-frames/provenance.toml` records.

- `prep.py` builds the solvated system. It starts from 1TVK with GTP and GDP, rebuilds the missing residues with PDBFixer, and protonates at pH 7 with PROPKA. It gives the nucleotides GAFF2 types and AM1-BCC charges, then builds the system in `tleap` with ff14SB, a 25 Å TIP3P box and Na⁺/Cl⁻.
- `run_md.py` runs minimization, restrained heating and NPT equilibration, then 6.2 ns of NPT production at 310 K, saving every 2 ps. Production runs in 100-frame chunks, and rerunning the command resumes from the last finished chunk. `--frames N --smoke` gives a short end-to-end check.
- `run_md.py --coupling berendsen` replaces the Langevin thermostat with Berendsen weak coupling, the scheme the published ensemble was run with in AMBER (design §6.1; τ_T = 1 ps, AMBER's `tautp` default). OpenMM has no Berendsen integrator, so the option builds one as a `CustomIntegrator`: leapfrog Verlet with constrained positions, whose velocities are scaled every step by λ = √(1 + (Δt/τ_T)(T₀/T − 1)), with T the instantaneous temperature of the half-step velocities over 3N − constraints − 3 degrees of freedom. Pressure stays with the Monte Carlo barostat at 1 bar: a Berendsen barostat needs the instantaneous virial, which OpenMM does not expose, so the option changes the thermostat only. The heating and equilibration schedule, the restraints and the seeds are those of the default; the seed then sets only the initial velocities and the barostat, since the thermostat is deterministic. The default, `--coupling langevin`, is the protocol that generated `reference/md-frames/`.
- `run_md.py --production-restraint K` keeps a harmonic positional restraint of strength K (kcal/mol/Å², default 0) on the protein Cα atoms through the end of equilibration and the whole production run, instead of releasing it with the other restraints; it exists to test whether holding the backbone keeps the single-dimer yield at the start-structure value (design §6.1). The restraint is a second force, `k·d²` with periodic distance d, whose reference is the coordinates in `system.inpcrd`, the same reference the heating restraints use. It switches on at the final release step, where the heavy-atom restraints drop to zero, so the heating and the stepwise releases are those of the default; the thermostat, barostat, schedule and seeds are unchanged. With K = 0 the force is not added and the run is the committed protocol.
- `extract.py` pairs MD residues with 1JFF residues by sequence position and has cpptraj superpose every frame onto 1JFF over the paired Cα atoms. It then writes `frame-NNNN.csv` and `provenance.toml`.

Working files go under `out/`, which is not committed. GPU dynamics are not bitwise reproducible across hardware, so the committed frames are the reference ensemble.

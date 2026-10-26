# Baseline MD ensemble

These scripts generate `reference/md-frames/`, the 3,100 tubulin-dimer frames that the MD-ensemble parity targets build assemblies from (`docs/intent/gym/quantum-bio/quantum-bio-design.md` §9). They read only committed inputs: `reference/1TVK.pdb`, `reference/1JFF.pdb`, and the Chemical Component Dictionary entries in `ligands/`.

```sh
micromamba create -n nc-md -f gym/quantum-bio/md/environment.yml
cd gym/quantum-bio
micromamba run -n nc-md python md/prep.py out/md/prep                    # system, ~6 min
micromamba run -n nc-md python md/run_md.py out/md/prep out/md/run       # NVIDIA GPU; resumable
micromamba run -n nc-md python md/extract.py out/md/prep out/md/run reference/md-frames
```

- `prep.py` builds the solvated system. It starts from 1TVK with GTP and GDP, rebuilds the missing residues with PDBFixer, and protonates at pH 7 with PROPKA. It gives the nucleotides GAFF2 types and AM1-BCC charges, then builds the system in `tleap` with ff14SB, a 25 Å TIP3P box and Na⁺/Cl⁻.
- `run_md.py` runs minimization, restrained heating and NPT equilibration, then 6.2 ns of NPT production at 310 K, saving every 2 ps. Production runs in 100-frame chunks, and rerunning the command resumes from the last finished chunk. `--frames N --smoke` gives a short end-to-end check.
- `extract.py` pairs MD residues with 1JFF residues by sequence position and has cpptraj superpose every frame onto 1JFF over the paired Cα atoms. It then writes `frame-NNNN.csv` and `provenance.toml`.

Working files go under `out/`, which is not committed. GPU dynamics are not bitwise reproducible across hardware, so the committed frames are the reference ensemble.

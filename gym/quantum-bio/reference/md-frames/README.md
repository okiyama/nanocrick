# MD frame fixtures

Pre-extracted frames of the baseline tubulin-dimer MD ensemble (`quantum-bio-design.md` §9). They do not exist yet. They come from the authors' own cpptraj snapshots (requested from them) or, failing that, from a local run of the AMBER 22 `pmemd` protocol, which needs a CUDA GPU.

Layout, one file per frame, `frame-NNNN.csv` with `NNNN` = 0000…3099:

- the header line `# frame: NNNN`;
- 32 rows `trp,atom,x_A,y_A,z_A`, where `trp` = 1…8 and `atom` ∈ {CD1, CD2, CE2, NE1};
- 2 rows `centroid,alpha|beta,x_A,y_A,z_A`, with centroids of protein heavy atoms, altloc blank or `A`, and no HETATM or water.

Coordinates are in Å, in the 1JFF frame: each frame is superposed onto 1JFF by least squares over the Cα atoms of residues present in both structures before extraction (`quantum-bio-design.md` §9). `provenance.toml` names the generating protocol (`quantum-bio-design.md` §9) and the SHA-256 of every frame file.

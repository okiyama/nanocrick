# quantum-bio reference data

| Path | Content | Status |
|---|---|---|
| `1JFF.pdb` | RCSB PDB entry 1JFF, the ordered αβ-tubulin structure | committed |
| `seeds.toml` | one master seed per parity target (`quantum-bio-design.md` §5a) | committed |
| `curves/*.csv` | one file per published figure panel; header lines name the source, digitization tool and axis calibration | digitized, except `g1-backflow-dk.csv` (`digitization-tool: pending`; its target NC-GYM-QUGB-007 is deferred) |
| `curves/g2-scalars.csv` | scalar targets transcribed from [G2] text and captions | committed |
| `md-frames/` | baseline MD frame fixtures | not generated (see its README) |
| `addtrp-pocket/` | added-tryptophan proxy | defined in the design; no data |

[G1] is arXiv:2602.02868 and [G2] is arXiv:2604.18604.

#!/usr/bin/env python3
"""Turns the baseline MD trajectory into the parity suite's frame fixtures
(quantum-bio-design.md §9).

    micromamba run -n nc-md python gym/quantum-bio/md/extract.py PREPDIR RUNDIR OUTDIR

1. Pairs the MD residues with the residues resolved in reference/1JFF.pdb by sequence
   position within each chain (1JFF numbers chain B with gaps, the MD topology numbers
   1..N), and checks that the pairs agree in residue type and that the 8 tryptophans map
   to TRP residues.
2. Has cpptraj superpose every frame onto 1JFF by least squares over the paired Cα atoms.
3. Writes OUTDIR/frame-NNNN.csv (CD1, CD2, CE2, NE1 of Trp1–Trp8 and the α and β
   centroids of the heavy atoms 1JFF's own centroid counts, in Å) and provenance.toml.
"""
import difflib
import glob
import hashlib
import os
import struct
import subprocess
import sys

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))
REF = os.path.join(HERE, "..", "reference")
# Trp1–Trp8 in 1JFF numbering (quantum-bio-design.md §3).
TRP_1JFF = [("A", 21), ("A", 346), ("A", 388), ("A", 407), ("B", 21), ("B", 103), ("B", 346), ("B", 407)]
TRP_ATOMS = ["CD1", "CD2", "CE2", "NE1"]
ONE = {"ALA": "A", "ARG": "R", "ASN": "N", "ASP": "D", "ASH": "D", "CYS": "C", "CYX": "C", "CYM": "C", "GLN": "Q",
       "GLU": "E", "GLH": "E", "GLY": "G", "HIS": "H", "HID": "H", "HIE": "H", "HIP": "H", "ILE": "I", "LEU": "L",
       "LYS": "K", "LYN": "K", "MET": "M", "PHE": "F", "PRO": "P", "SER": "S", "THR": "T", "TRP": "W", "TYR": "Y",
       "VAL": "V"}


def sha256(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()


def is_h(name, element):
    if element:
        return element.upper() in ("H", "D")
    return name.lstrip("0123456789").startswith("H")


def read_1jff():
    """Resolved residues per chain, in file order: [(resnum, resname, {heavy atom: xyz})]."""
    chains = {"A": [], "B": []}
    for line in open(os.path.join(REF, "1JFF.pdb")):
        if line.startswith("ENDMDL"):
            break
        if not line.startswith("ATOM  ") or line[16] not in " A" or line[21] not in chains:
            continue
        name, element = line[12:16].strip(), line[76:78].strip()
        if is_h(name, element):
            continue
        rn, num = line[17:20].strip(), int(line[22:26])
        res = chains[line[21]]
        if not res or res[-1][0] != num:
            res.append((num, rn, {}))
        res[-1][2].setdefault(name, tuple(float(line[c:c + 8]) for c in (30, 38, 46)))
    return chains


def read_md(prep):
    """MD residues per source chain from residues.tsv and tleap's dimer.pdb:
    [(leap_resid, resname, {atom name: 0-based solute atom index})]."""
    src = {}
    for line in open(os.path.join(prep, "residues.tsv")).read().splitlines()[1:]:
        k, ch, _, _ = line.split("\t")
        src[int(k)] = ch
    res, idx = {}, 0
    for line in open(os.path.join(prep, "dimer.pdb")):
        if not line.startswith(("ATOM", "HETATM")):
            continue
        k, rn, name = int(line[22:26]), line[17:20].strip(), line[12:16].strip()
        ch = src[k]
        lst = res.setdefault(ch, [])
        if not lst or lst[-1][0] != k:
            lst.append((k, rn, {}))
        lst[-1][2][name] = idx
        idx += 1
    return res, idx


def pair_chains(jff, md):
    """Sequence-position pairs (1JFF residue, MD residue) for chains A and B."""
    pairs = {}
    for ch in ("A", "B"):
        a = jff[ch]
        b = [r for r in md[ch] if r[1] in ONE]
        sa = "".join(ONE[r[1]] for r in a)
        sb = "".join(ONE[r[1]] for r in b)
        m = difflib.SequenceMatcher(None, sa, sb, autojunk=False)
        p = []
        for blk in m.get_matching_blocks():
            p += [(a[blk.a + i], b[blk.b + i]) for i in range(blk.size)]
        if len(p) != len(a):
            sys.exit(f"chain {ch}: only {len(p)} of {len(a)} resolved 1JFF residues pair with the MD model")
        pairs[ch] = p
    return pairs


def read_dcd(path):
    """Coordinates (nframes, natoms, 3) in Å from a CHARMM/NAMD-style DCD."""
    data = open(path, "rb").read()
    off = 0

    def record():
        nonlocal off
        (n,) = struct.unpack_from("<i", data, off)
        body = data[off + 4:off + 4 + n]
        off += n + 8
        return body

    hdr = record()
    icntrl = struct.unpack_from("<20i", hdr, 4)
    has_cell = icntrl[10] != 0
    record()  # title
    (natoms,) = struct.unpack("<i", record())
    frames = []
    while off < len(data):
        if has_cell:
            record()
        xyz = [np.frombuffer(record(), dtype="<f4") for _ in range(3)]
        frames.append(np.stack(xyz, axis=1))
    out = np.array(frames, dtype=np.float64)
    if out.shape[1] != natoms:
        sys.exit(f"{path}: {out.shape[1]} atoms per frame, header says {natoms}")
    return out


def main():
    prep, rundir, outdir = (os.path.abspath(p) for p in sys.argv[1:4])
    os.makedirs(outdir, exist_ok=True)
    jff = read_1jff()
    md, natoms = read_md(prep)
    pairs = pair_chains(jff, md)

    # The 8 tryptophans, and the centroid atom sets 1JFF's own centroid counts.
    trp_idx = []
    for ch, num in TRP_1JFF:
        hit = [m for j, m in pairs[ch] if j[0] == num]
        if len(hit) != 1 or hit[0][1] != "TRP":
            sys.exit(f"1JFF Trp {ch}{num} does not pair with an MD TRP residue")
        trp_idx.append([hit[0][2][a] for a in TRP_ATOMS])
    cen_idx, ref_cen = {}, {}
    for ch in ("A", "B"):
        idx, ref = [], []
        for j, m in pairs[ch]:
            for name, xyz in j[2].items():
                if name not in m[2]:
                    sys.exit(f"1JFF {ch}{j[0]} {j[1]} atom {name} has no MD counterpart in {m[1]} {m[0]}")
                idx.append(m[2][name])
                ref.append(xyz)
        cen_idx[ch], ref_cen[ch] = idx, np.mean(ref, axis=0)

    # cpptraj: least-squares fit over the paired Cα atoms onto a Cα-only 1JFF reference.
    md_ca, ref_lines = [], []
    for ch in ("A", "B"):
        for j, m in pairs[ch]:
            md_ca.append(m[2]["CA"] + 1)
            x, y, z = j[2]["CA"]
            ref_lines.append(f"ATOM  {len(ref_lines) + 1:5d}  CA  {j[1]:>3s} {ch}{j[0]:4d}    {x:8.3f}{y:8.3f}{z:8.3f}  1.00  0.00           C\n")
    ref_pdb = os.path.join(rundir, "ref-1jff-ca.pdb")
    with open(ref_pdb, "w") as f:
        f.writelines(ref_lines)
        f.write("END\n")
    dcds = sorted(glob.glob(os.path.join(rundir, "prod-*.dcd")))
    fitted = os.path.join(rundir, "fitted.dcd")
    cmds = [f"parm {os.path.join(prep, 'dimer.prmtop')} [md]", f"parm {ref_pdb} [ca]", f"reference {ref_pdb} parm [ca] [ref]"]
    cmds += [f"trajin {d} parm [md]" for d in dcds]
    cmds += [f"rms fit ref [ref] @{','.join(map(str, md_ca))} @* out {os.path.join(rundir, 'ca-rmsd.dat')}",
             f"trajout {fitted} dcd", "run", "quit"]
    cin = os.path.join(rundir, "fit.cpptraj")
    open(cin, "w").write("\n".join(cmds) + "\n")
    with open(os.path.join(rundir, "cpptraj.log"), "w") as f:
        r = subprocess.run(["cpptraj", "-i", cin], stdout=f, stderr=subprocess.STDOUT)
    if r.returncode != 0:
        sys.exit("cpptraj failed; see cpptraj.log")
    xyz = read_dcd(fitted)
    if xyz.shape[1] != natoms:
        sys.exit(f"fitted trajectory has {xyz.shape[1]} atoms, topology {natoms}")
    rmsd = np.loadtxt(os.path.join(rundir, "ca-rmsd.dat"), comments="#")[:, 1]

    for old in glob.glob(os.path.join(outdir, "frame-*.csv")):
        os.remove(old)
    digests = []
    for f, fr in enumerate(xyz):
        lines = [f"# frame: {f:04d}\n"]
        for k, idx in enumerate(trp_idx, 1):
            for a, i in zip(TRP_ATOMS, idx):
                lines.append(f"{k},{a},{fr[i, 0]:.4f},{fr[i, 1]:.4f},{fr[i, 2]:.4f}\n")
        for ch, label in (("A", "alpha"), ("B", "beta")):
            c = fr[cen_idx[ch]].mean(axis=0)
            lines.append(f"centroid,{label},{c[0]:.4f},{c[1]:.4f},{c[2]:.4f}\n")
        name = f"frame-{f:04d}.csv"
        with open(os.path.join(outdir, name), "w", newline="\n") as fh:
            fh.writelines(lines)
        digests.append((name, sha256(os.path.join(outdir, name))))

    run = open(os.path.join(rundir, "run.json")).read()
    import json
    meta = json.loads(run)
    try:
        import openmm
        omm = openmm.__version__
    except ImportError:
        omm = meta.get("openmm", "")
    amber = subprocess.run(["cpptraj", "--version"], capture_output=True, text=True).stdout.strip().splitlines()
    with open(os.path.join(outdir, "provenance.toml"), "w", newline="\n") as f:
        f.write("# Baseline tubulin-dimer MD frames (quantum-bio-design.md §9), generated by gym/quantum-bio/md/.\n")
        f.write('protocol = "gym/quantum-bio/md: prep.py (1TVK, PDBFixer, pdb2pqr/PROPKA pH 7, ff14SB + GAFF2/AM1-BCC GTP/GDP, '
                'TIP3P 25 A box, Na+/Cl- neutralized), run_md.py (OpenMM CUDA, 2 fs, H-bond constraints, NPT 310 K, '
                '6.2 ns, every 1,000 steps), extract.py (cpptraj Ca fit onto 1JFF)"\n')
        f.write(f'openmm = "{omm}"\n')
        f.write(f'cpptraj = "{amber[-1] if amber else ""}"\n')
        f.write(f'seed = "{meta["seed"]}"\n')
        for n in ("reference/1TVK.pdb", "reference/1JFF.pdb", "md/ligands/GTP.cif", "md/ligands/GDP.cif"):
            f.write(f'"input:{n}" = "{sha256(os.path.join(HERE, "..", n))}"\n')
        f.write(f'ca_pairs = "{len(md_ca)}"\n')
        f.write(f'ca_rmsd_to_1jff_A = "min {rmsd.min():.3f}, mean {rmsd.mean():.3f}, max {rmsd.max():.3f}"\n')
        for ch, label in (("A", "alpha"), ("B", "beta")):
            f.write(f'centroid_atoms_{label} = "{len(cen_idx[ch])}"\n')
        f.write("\n[frames]\n")
        for name, d in digests:
            f.write(f'"{name}" = "{d}"\n')
    print(f"wrote {len(digests)} frames; Cα RMSD to 1JFF {rmsd.min():.2f}–{rmsd.max():.2f} Å (mean {rmsd.mean():.2f})")


if __name__ == "__main__":
    main()

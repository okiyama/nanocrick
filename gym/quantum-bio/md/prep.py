#!/usr/bin/env python3
"""Builds the solvated 1TVK tubulin-dimer system for the baseline MD run (quantum-bio-design.md §9).

    micromamba run -n nc-md python gym/quantum-bio/md/prep.py OUTDIR

Inputs are repository files only: reference/1TVK.pdb and md/ligands/{GTP,GDP}.cif. Writes
OUTDIR/system.prmtop, system.inpcrd, system.pdb (tleap's view of the solvated system),
dimer.prmtop (protein and nucleotides only, the atoms the trajectory keeps) and
residues.tsv (tleap residue number -> source chain, residue number and name).
"""
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
REF = os.path.join(HERE, "..", "reference")

# Nucleotides kept from 1TVK; epothilone A and any water are dropped (design §9).
LIGANDS = {"GTP": ("A", -4, {"HOG2", "HOG3", "HOB2", "HOA2"}), "GDP": ("B", -3, {"HOB2", "HOB3", "HOA2"})}
BOX_BUFFER_A = 25.0


def run(cmd, cwd, log):
    with open(os.path.join(cwd, log), "w") as f:
        r = subprocess.run(cmd, cwd=cwd, stdout=f, stderr=subprocess.STDOUT)
    if r.returncode != 0:
        sys.exit(f"{cmd[0]} failed; see {os.path.join(cwd, log)}")


def cif_atoms(path):
    """(name, element, ideal xyz) from a PDB Chemical Component Dictionary entry."""
    rows, cols, in_loop = [], [], False
    for line in open(path):
        line = line.strip()
        if line.startswith("_chem_comp_atom."):
            cols.append(line.split(".", 1)[1])
            in_loop = True
            continue
        if in_loop and cols and not line.startswith("_"):
            if line.startswith("#") or line.startswith("loop_"):
                break
            f = [x.strip('"') for x in line.split()]
            d = dict(zip(cols, f))
            xyz = tuple(float(d[f"pdbx_model_Cartn_{c}_ideal"]) for c in "xyz")
            rows.append((d["atom_id"], d["type_symbol"], xyz))
    return rows


def pdb_atom(serial, name, resname, chain, resnum, xyz, element, het=False):
    nm = name if len(name) == 4 or len(element) == 2 else " " + name
    rec = "HETATM" if het else "ATOM  "
    return f"{rec}{serial:5d} {nm:<4s} {resname:>3s} {chain}{resnum:4d}    {xyz[0]:8.3f}{xyz[1]:8.3f}{xyz[2]:8.3f}  1.00  0.00          {element:>2s}\n"


def ligand_params(out):
    """GAFF2 types and AM1-BCC charges for GTP(4-) and GDP(3-) from the CCD ideal geometry."""
    for res, (_, charge, acidic_h) in LIGANDS.items():
        atoms = [a for a in cif_atoms(os.path.join(HERE, "ligands", f"{res}.cif")) if a[0] not in acidic_h]
        with open(os.path.join(out, f"{res}-ideal.pdb"), "w") as f:
            for i, (n, el, xyz) in enumerate(atoms, 1):
                f.write(pdb_atom(i, n, res, "X", 1, xyz, el, het=True))
            f.write("END\n")
        run(["antechamber", "-i", f"{res}-ideal.pdb", "-fi", "pdb", "-o", f"{res}.mol2", "-fo", "mol2",
             "-c", "bcc", "-nc", str(charge), "-at", "gaff2", "-rn", res, "-an", "no", "-pf", "y"], out, f"antechamber-{res}.log")
        run(["parmchk2", "-i", f"{res}.mol2", "-f", "mol2", "-o", f"{res}.frcmod", "-s", "gaff2"], out, f"parmchk2-{res}.log")


def protein(out):
    """Rebuilds missing residues and atoms (PDBFixer, from SEQRES), then assigns protonation
    states at pH 7 with PROPKA through pdb2pqr. Returns the heavy-atom lines of each chain."""
    from openmm.app import PDBFile
    from pdbfixer import PDBFixer

    fx = PDBFixer(filename=os.path.join(REF, "1TVK.pdb"))
    fx.removeHeterogens(keepWater=False)
    fx.findMissingResidues()
    fx.findNonstandardResidues()
    fx.replaceNonstandardResidues()
    fx.findMissingAtoms()
    fx.addMissingAtoms(seed=1)
    with open(os.path.join(out, "fixed.pdb"), "w") as f:
        PDBFile.writeFile(fx.topology, fx.positions, f, keepIds=True)
    run(["pdb2pqr", "--ff=AMBER", "--ffout=AMBER", "--titration-state-method=propka", "--with-ph=7.0",
         "--keep-chain", "--pdb-output", "protonated.pdb", "fixed.pdb", "protonated.pqr"], out, "pdb2pqr.log")
    chains = {}
    for line in open(os.path.join(out, "protonated.pdb")):
        if not line.startswith("ATOM"):
            continue
        name = line[12:16].strip()
        if name.startswith("H") or (name[0].isdigit() and name[1:].startswith("H")):
            continue
        chains.setdefault(line[21], []).append(line)
    return chains


def ligand_heavy_atoms():
    out = {}
    for line in open(os.path.join(REF, "1TVK.pdb")):
        if line.startswith("HETATM") and line[17:20] in LIGANDS and line[16] in " A":
            out.setdefault(line[17:20], []).append(line)
    return out


def main():
    out = os.path.abspath(sys.argv[1])
    os.makedirs(out, exist_ok=True)
    ligand_params(out)
    chains = protein(out)
    ligs = ligand_heavy_atoms()
    residues = []  # tleap residue order: chain A, chain B, GTP, GDP
    with open(os.path.join(out, "complex.pdb"), "w") as f:
        for ch in ("A", "B"):
            last = None
            for line in chains[ch]:
                key = (line[21], int(line[22:26]), line[17:20].strip())
                if key != last:
                    residues.append(key)
                    last = key
                f.write(line)
            f.write("TER\n")
        for res, (ch, _, _) in LIGANDS.items():
            lines = ligs[res]
            residues.append((ch, int(lines[0][22:26]), res))
            for line in lines:
                f.write(line)
            f.write("TER\n")
        f.write("END\n")
    with open(os.path.join(out, "residues.tsv"), "w") as f:
        f.write("leap_resid\tchain\tresnum\tresname\n")
        for i, (ch, n, rn) in enumerate(residues, 1):
            f.write(f"{i}\t{ch}\t{n}\t{rn}\n")
    leap = ["source leaprc.protein.ff14SB", "source leaprc.water.tip3p", "source leaprc.gaff2"]
    for res in LIGANDS:
        leap += [f"{res} = loadmol2 {res}.mol2", f"loadamberparams {res}.frcmod"]
    leap += [
        "m = loadpdb complex.pdb",
        "check m",
        "savepdb m dimer.pdb",
        "saveamberparm m dimer.prmtop dimer.inpcrd",
        f"solvatebox m TIP3PBOX {BOX_BUFFER_A}",
        "addions m Na+ 0",
        "addions m Cl- 0",
        "charge m",
        "savepdb m system.pdb",
        "saveamberparm m system.prmtop system.inpcrd",
        "quit",
    ]
    with open(os.path.join(out, "leap.in"), "w") as f:
        f.write("\n".join(leap) + "\n")
    run(["tleap", "-f", "leap.in"], out, "tleap.log")
    # tleap renumbers residues 1..N in input order; check that order against residues.tsv.
    seen = []
    for line in open(os.path.join(out, "dimer.pdb")):
        if line.startswith(("ATOM", "HETATM")):
            k = int(line[22:26])
            if not seen or seen[-1][0] != k:
                seen.append((k, line[17:20].strip()))
    if len(seen) != len(residues):
        sys.exit(f"tleap kept {len(seen)} residues, expected {len(residues)}")
    for (k, rn), (ch, n, src) in zip(seen, residues):
        if rn[-3:] != src[-3:] and not (src in ("HIS", "HID", "HIE", "HIP") and rn in ("HID", "HIE", "HIP")):
            sys.exit(f"tleap residue {k} is {rn}, expected {ch}{n} {src}")
    print(f"prepared {len(residues)} residues in {out}")


if __name__ == "__main__":
    main()

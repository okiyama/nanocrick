#!/usr/bin/env python3
"""Runs the baseline tubulin-dimer MD with OpenMM on the prepared AMBER topology
(quantum-bio-design.md §9).

    micromamba run -n nc-md python gym/quantum-bio/md/run_md.py PREPDIR RUNDIR [--frames N] [--smoke]
        [--coupling {langevin,berendsen}] [--production-restraint K]

Minimization, restrained NVT heating to 310 K, NPT equilibration with the restraints
released stepwise, then NPT production at 310 K and 1 bar with a 2 fs step, saving the
protein and nucleotide atoms every 1,000 steps (2 ps). Production runs in chunks of 100
frames, each with its own DCD and checkpoint, so an interrupted run resumes from the last
finished chunk. --smoke shortens equilibration to check the pipeline end to end.
--coupling berendsen replaces the Langevin thermostat with a Berendsen weak-coupling
thermostat (tau_T = 1 ps) built as a CustomIntegrator; pressure stays with the Monte Carlo
barostat in both modes.
--production-restraint K (kcal/mol/Å², default 0) keeps a positional restraint on the protein Calpha
atoms, referenced to system.inpcrd, from the final release step through production.
"""
import argparse
import json
import os
import sys
import time

import openmm as mm
from openmm import app, unit

SEED = 20260425
TEMP = 310.0 * unit.kelvin
PRESSURE = 1.0 * unit.bar
STEP = 2.0 * unit.femtoseconds
FRICTION = 1.0 / unit.picosecond
TAU_T = 1.0 * unit.picosecond  # Berendsen coupling time, AMBER's tautp default
STEPS_PER_FRAME = 1000
FRAMES_PER_CHUNK = 100
RESTRAINT_KCAL = [10.0, 5.0, 2.0, 1.0, 0.5]  # kcal/mol/Å², NPT stages of 100 ps each


def log(rundir, msg):
    line = f"{time.strftime('%Y-%m-%d %H:%M:%S')} {msg}"
    print(line, flush=True)
    with open(os.path.join(rundir, "run.log"), "a") as f:
        f.write(line + "\n")


def berendsen_integrator(system):
    """Leapfrog Verlet with Berendsen velocity scaling, lambda = sqrt(1 + (dt/tau)(T0/T - 1)),
    T from the half-step velocities over the unconstrained degrees of freedom."""
    ndof = 3 * system.getNumParticles() - system.getNumConstraints()
    if any(isinstance(system.getForce(i), mm.CMMotionRemover) for i in range(system.getNumForces())):
        ndof -= 3
    kb = unit.MOLAR_GAS_CONSTANT_R.value_in_unit(unit.kilojoule_per_mole / unit.kelvin)
    ig = mm.CustomIntegrator(STEP)
    ig.addGlobalVariable("T0", TEMP.value_in_unit(unit.kelvin))
    ig.addGlobalVariable("tau", TAU_T.value_in_unit(unit.picosecond))
    ig.addGlobalVariable("ndofkb", ndof * kb)
    ig.addGlobalVariable("ke", 0.0)
    ig.addGlobalVariable("lam", 1.0)
    ig.addPerDofVariable("x1", 0.0)
    ig.addUpdateContextState()
    ig.addComputeSum("ke", "0.5*m*v*v")
    ig.addComputeGlobal("lam", "sqrt(1 + (dt/tau)*(T0/max(2*ke/ndofkb, 1e-3) - 1))")
    ig.addComputePerDof("v", "lam*(v + dt*f/m)")
    ig.addComputePerDof("x1", "x")
    ig.addComputePerDof("x", "x + dt*v")
    ig.addConstrainPositions()
    ig.addComputePerDof("v", "(x - x1)/dt")
    return ig


def set_temperature(integrator, t):
    if isinstance(integrator, mm.CustomIntegrator):
        integrator.setGlobalVariableByName("T0", t.value_in_unit(unit.kelvin))
    else:
        integrator.setTemperature(t)


def build(prep, smoke, coupling="langevin", ca_restraint=False):
    prmtop = app.AmberPrmtopFile(os.path.join(prep, "system.prmtop"))
    inpcrd = app.AmberInpcrdFile(os.path.join(prep, "system.inpcrd"))
    system = prmtop.createSystem(nonbondedMethod=app.PME, nonbondedCutoff=1.0 * unit.nanometer,
                                 constraints=app.HBonds, rigidWater=True, ewaldErrorTolerance=5e-4)
    solute = [a.index for a in prmtop.topology.atoms() if a.residue.name not in ("WAT", "HOH", "Na+", "Cl-", "NA", "CL")]
    heavy = [a.index for a in prmtop.topology.atoms() if a.index in set(solute) and a.element is not None and a.element.symbol != "H"]
    restraint = mm.CustomExternalForce("k*periodicdistance(x, y, z, x0, y0, z0)^2")
    restraint.addGlobalParameter("k", 0.0)
    for p in ("x0", "y0", "z0"):
        restraint.addPerParticleParameter(p)
    for i in heavy:
        restraint.addParticle(i, inpcrd.positions[i].value_in_unit(unit.nanometer))
    system.addForce(restraint)
    if ca_restraint:
        ca = mm.CustomExternalForce("kca*periodicdistance(x, y, z, x0, y0, z0)^2")
        ca.addGlobalParameter("kca", 0.0)
        for p_ in ("x0", "y0", "z0"):
            ca.addPerParticleParameter(p_)
        for a_ in prmtop.topology.atoms():
            if a_.name == "CA" and a_.element is not None and a_.element.symbol == "C" and a_.index in set(solute):
                ca.addParticle(a_.index, inpcrd.positions[a_.index].value_in_unit(unit.nanometer))
        system.addForce(ca)
    barostat = mm.MonteCarloBarostat(PRESSURE, TEMP, 25)
    barostat.setRandomNumberSeed(SEED)
    barostat.setFrequency(0)  # off until NPT
    system.addForce(barostat)
    if coupling == "berendsen":
        integrator = berendsen_integrator(system)
    else:
        integrator = mm.LangevinMiddleIntegrator(TEMP, FRICTION, STEP)
        integrator.setRandomNumberSeed(SEED)
    platform = mm.Platform.getPlatformByName("CUDA")
    props = {"Precision": "mixed", "DeterministicForces": "true"}
    sim = app.Simulation(prmtop.topology, system, integrator, platform, props)
    sim.context.setPositions(inpcrd.positions)
    if inpcrd.boxVectors is not None:
        sim.context.setPeriodicBoxVectors(*inpcrd.boxVectors)
    return sim, barostat, solute


def kcal_to_k(kcal):
    # E = k·d² with d in nm: kcal/mol/Å² → kJ/mol/nm².
    return kcal * 4.184 * 100.0


def equilibrate(sim, barostat, rundir, smoke, ca_k=0.0):
    scale = 0.1 if smoke else 1.0
    sim.context.setParameter("k", kcal_to_k(10.0))
    log(rundir, "minimizing")
    sim.minimizeEnergy(tolerance=10.0 * unit.kilojoule_per_mole / unit.nanometer, maxIterations=20000)
    e = sim.context.getState(getEnergy=True).getPotentialEnergy()
    log(rundir, f"minimized: E = {e}")
    sim.context.setVelocitiesToTemperature(10.0 * unit.kelvin, SEED)
    heat_steps = int(5000 * scale)  # 10 stages of 10 ps
    for i in range(1, 11):
        t = 310.0 * i / 10
        set_temperature(sim.integrator, t * unit.kelvin)
        sim.step(heat_steps)
    log(rundir, f"heated to 310 K over {100 * scale:g} ps (NVT, restrained)")
    barostat.setFrequency(25)
    sim.context.reinitialize(preserveState=True)
    for kcal in RESTRAINT_KCAL:
        sim.context.setParameter("k", kcal_to_k(kcal))
        sim.step(int(50000 * scale))
        log(rundir, f"NPT {100 * scale:g} ps at restraint {kcal} kcal/mol/Å²")
    sim.context.setParameter("k", 0.0)
    if ca_k > 0:
        sim.context.setParameter("kca", kcal_to_k(ca_k))
        log(rundir, f"Calpha positional restraint {ca_k} kcal/mol/Å² on")
    sim.step(int(250000 * scale))
    st = sim.context.getState()
    log(rundir, f"NPT {500 * scale:g} ps unrestrained; box {st.getPeriodicBoxVectors()}")
    sim.saveCheckpoint(os.path.join(rundir, "equilibrated.chk"))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("prep")
    ap.add_argument("rundir")
    ap.add_argument("--frames", type=int, default=3100)
    ap.add_argument("--smoke", action="store_true")
    ap.add_argument("--coupling", choices=("langevin", "berendsen"), default="langevin")
    ap.add_argument("--production-restraint", type=float, default=0.0, metavar="K")
    a = ap.parse_args()
    os.makedirs(a.rundir, exist_ok=True)
    sim, barostat, solute = build(a.prep, a.smoke, a.coupling, a.production_restraint > 0)
    meta = {"seed": SEED, "frames": a.frames, "smoke": a.smoke, "openmm": mm.__version__,
            "solute_atoms": len(solute), "steps_per_frame": STEPS_PER_FRAME}
    if a.coupling != "langevin":
        meta["coupling"] = a.coupling
    if a.production_restraint > 0:
        meta["production_restraint_kcal"] = a.production_restraint
    with open(os.path.join(a.rundir, "run.json"), "w") as f:
        json.dump(meta, f, indent=1)
    eq = os.path.join(a.rundir, "equilibrated.chk")
    if os.path.exists(eq):
        barostat.setFrequency(25)
        sim.context.reinitialize(preserveState=True)
        sim.loadCheckpoint(eq)
        log(a.rundir, "resumed from equilibrated.chk")
    else:
        equilibrate(sim, barostat, a.rundir, a.smoke, a.production_restraint)
    sim.context.setParameter("k", 0.0)
    if a.production_restraint > 0:
        sim.context.setParameter("kca", kcal_to_k(a.production_restraint))
    nchunks = -(-a.frames // FRAMES_PER_CHUNK)
    for c in range(nchunks):
        done = os.path.join(a.rundir, f"prod-{c:02d}.done")
        chk = os.path.join(a.rundir, f"prod-{c:02d}.chk")
        if os.path.exists(done):
            sim.loadCheckpoint(chk)
            continue
        frames = min(FRAMES_PER_CHUNK, a.frames - c * FRAMES_PER_CHUNK)
        dcd = os.path.join(a.rundir, f"prod-{c:02d}.dcd")
        rep = app.DCDReporter(dcd, STEPS_PER_FRAME, append=False, enforcePeriodicBox=False, atomSubset=solute)
        sim.reporters = [rep]
        t0 = time.time()
        sim.step(frames * STEPS_PER_FRAME)
        sim.reporters = []
        rep._out.close()
        sim.saveCheckpoint(chk)
        open(done, "w").write(f"{frames}\n")
        ns_day = frames * STEPS_PER_FRAME * 2e-6 / ((time.time() - t0) / 86400)
        log(a.rundir, f"chunk {c:02d}: {frames} frames ({ns_day:.1f} ns/day)")
    log(a.rundir, "production finished")


if __name__ == "__main__":
    sys.exit(main())

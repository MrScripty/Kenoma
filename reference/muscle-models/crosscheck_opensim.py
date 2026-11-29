#!/usr/bin/env python3
"""Differential check of the transcription against an installed OpenSim.

This is NOT how checkpoints.csv is produced (compute_checkpoints.py does that
with the standard library only). It is supporting evidence: it evaluates the
same quantities with the OpenSim Python bindings and prints the largest
absolute difference per group.

Run with the interpreter of an environment that has `opensim` installed:
    <env>/bin/python crosscheck_opensim.py            # everything
    <env>/bin/python crosscheck_opensim.py dgf-probe AB   # internal sub-run

Nothing is written to disk.
"""
import csv
import math
import os
import random
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import compute_checkpoints as cc  # noqa: E402
import opensim as osim  # noqa: E402

AMAX = math.acos(0.1)
ROWS = list(csv.DictReader(open(os.path.join(HERE, "checkpoints.csv"))))
worst = {}


def note(key, mine, theirs):
    d = abs(mine - theirs)
    if d >= worst.get(key, (-1.0,))[0]:
        worst[key] = (d, mine, theirs)


def build(muscle):
    """One muscle between ground and a body on a slider; path length = q."""
    model = osim.Model()
    model.setGravity(osim.Vec3(0))
    body = osim.Body("b", 1.0, osim.Vec3(0), osim.Inertia(1, 1, 1))
    model.addBody(body)
    joint = osim.SliderJoint("slider", model.getGround(), body)
    model.addJoint(joint)
    muscle.addNewPathPoint("p1", model.getGround(), osim.Vec3(0))
    muscle.addNewPathPoint("p2", body, osim.Vec3(0))
    model.addForce(muscle)
    state = model.initSystem()
    return model, state, model.getCoordinateSet().get(0)


def thelen(p, alpha0):
    m = osim.Thelen2003Muscle("m", 1.0, 1.0, 1.0, alpha0)
    m.set_FmaxTendonStrain(p["FmaxTendonStrain"])
    m.set_FmaxMuscleStrain(p["FmaxMuscleStrain"])
    m.set_KshapeActive(p["KshapeActive"])
    m.set_KshapePassive(p["KshapePassive"])
    m.set_Af(p["Af"])
    m.set_Flen(p["Flen"])
    m.set_activation_time_constant(p["activation_time_constant"])
    m.set_deactivation_time_constant(p["deactivation_time_constant"])
    model, state, coord = build(m)
    return model, state, coord, osim.Thelen2003Muscle.safeDownCast(model.getForceSet().get(0))


def dgf_activation_model(b, t_act, t_deact):
    m = osim.DeGrooteFregly2016Muscle()
    m.setName("m")
    m.set_ignore_tendon_compliance(True)
    m.set_activation_dynamics_smoothing(b)
    m.set_activation_time_constant(t_act)
    m.set_deactivation_time_constant(t_deact)
    model, state, coord = build(m)
    coord.setValue(state, 0.3)
    return model, state, osim.DeGrooteFregly2016Muscle.safeDownCast(model.getForceSet().get(0))


def dgf_rate(model, state, m, a, e):
    m.setActivation(state, a)
    model.setControls(state, osim.Vector(1, e))
    model.realizeAcceleration(state)
    return m.getStateVariableDerivativeValue(state, "activation")


def dgf_probe(order):
    """Evaluate two DeGrooteFregly2016Muscle objects with different activation
    parameters in the given order inside ONE process."""
    cases = {"A": (0.1, 0.015, 0.060), "B": (10.0, 0.010, 0.040)}
    keep = []
    for name in order:
        b, ta, td = cases[name]
        model, state, m = dgf_activation_model(b, ta, td)
        keep.append(model)
        print("  muscle %s (b=%g, tau_a=%g, tau_d=%g): OpenSim da/dt(a=0.5, e=1) = %.12g;"
              " transcription with this muscle's own parameters = %.12g" % (
                  name, b, ta, td, dgf_rate(model, state, m, 0.5, 1.0),
                  cc.dgf_activation_rate(0.5, 1.0, ta, td, b)))


def dgf_b10_rows():
    model, state, m = dgf_activation_model(10.0, 0.015, 0.060)
    w = 0.0
    for r in ROWS:
        if r["formulation"] == "degroote2016" and r["variant"] == "b_10_code_recommended":
            w = max(w, abs(float(r["y"]) - dgf_rate(model, state, m, float(r["x1"]), float(r["x2"]))))
    print("  %.3e  degroote2016 / activation_dynamics / b_10_code_recommended "
          "(first DeGrooteFregly2016Muscle evaluated in its process)" % w)


def main():
    print("oracle:", osim.GetVersionAndDate())
    random.seed(7)

    # ---- curve objects and closed-form curves --------------------------------
    afl01 = osim.ActiveForceLengthCurve()
    afl00 = osim.ActiveForceLengthCurve()
    afl00.setMinValue(0.0)
    fv0 = osim.ForceVelocityCurve()
    fvh = osim.ForceVelocityCurve(0.125, 0.25, 5.0, 0.075, 0.15, 1.4, 0.6, 0.9)
    fvinv = osim.ForceVelocityInverseCurve(0.125, 0.25, 5.0, 0.075, 0.15, 1.4, 0.6, 0.9)
    fpe = osim.FiberForceLengthCurve()
    fse = osim.TendonForceLengthCurve()
    act_m = osim.MuscleFirstOrderActivationDynamicModel(0.010, 0.040, 0.01, "m")
    act_td = osim.MuscleFirstOrderActivationDynamicModel(0.015, 0.050, 0.01, "t")
    act_ta = osim.MuscleFirstOrderActivationDynamicModel(0.01, 0.04, 0.01, "t")
    dgf = osim.DeGrooteFregly2016Muscle()
    for r in ROWS:
        f, c, v = r["formulation"], r["curve"], r["variant"]
        x1, y = float(r["x1"]), float(r["y"])
        x2 = float(r["x2"]) if r["x2"] else None
        key = (f, c, v)
        if f == "millard2013":
            if c == "active_force_length":
                note(key, y, (afl01 if "0.1" in v else afl00).calcValue(x1))
            elif c == "force_velocity":
                note(key, y, (fv0 if v.startswith("end_slopes_0") else fvh).calcValue(x1))
            elif c == "force_velocity_inverse":
                note(key, y, fvinv.calcValue(x1))
            elif c == "passive_force_length":
                note(key, y, fpe.calcValue(x1))
            elif c == "tendon_force_length":
                note(key, y, fse.calcValue(x1))
            elif c == "activation_dynamics_code":
                note(key, y, act_m.calcDerivative(x1, x2))
        elif f == "thelen2003" and c == "activation_dynamics":
            note(key, y, (act_td if v == "opensim_default" else act_ta).calcDerivative(x1, x2))
        elif f == "degroote2016" and v.startswith("opensim_4.6"):
            if c == "active_force_length":
                note(key, y, dgf.calcActiveForceLengthMultiplier(x1))
            elif c == "force_velocity":
                note(key, y, dgf.calcForceVelocityMultiplier(x1))
            elif c == "force_velocity_inverse":
                note(key, y, dgf.calcForceVelocityInverseCurve(x1))
            elif c == "passive_force_length":
                note(key, y, dgf.calcPassiveForceMultiplier(x1))
            elif c == "tendon_force_length":
                note(key, y, dgf.calcTendonForceMultiplier(x1))

    # ---- Thelen2003Muscle ----------------------------------------------------
    keep = []
    for vname, p in (("opensim_default", cc.THELEN_DEFAULT), ("arm26", cc.THELEN_ARM26)):
        # checkpoint rows of the four curves (unpennated unit muscle)
        model, state, coord, m = thelen(p, 0.0)
        keep.append(model)
        for r in ROWS:
            if r["formulation"] != "thelen2003" or r["variant"] != vname:
                continue
            x, y, c = float(r["x1"]), float(r["y"]), r["curve"]
            if c in ("active_force_length", "passive_force_length"):
                coord.setValue(state, x + 1.0)
                m.setActivation(state, 0.5)
                m.setFiberLength(state, x)
                model.realizeDynamics(state)
                note(("thelen2003", c, vname), y,
                     m.getActiveForceLengthMultiplier(state) if c.startswith("active")
                     else m.getPassiveForceMultiplier(state))
            elif c == "tendon_force_length":
                coord.setValue(state, 1.0 + x)
                m.setActivation(state, 0.5)
                m.setFiberLength(state, 1.0)
                model.realizeDynamics(state)
                note(("thelen2003", c, vname), y, m.getTendonForce(state))
            elif c == "force_velocity_forward" and float(r["x3"]) > 0.0:
                a, fv = x, float(r["x3"])
                lo, hi = 1.0, 1.5      # tendon length whose force equals a*fv
                for _ in range(200):
                    mid = 0.5 * (lo + hi)
                    if cc.thelen_fse(mid, p) < a * fv:
                        lo = mid
                    else:
                        hi = mid
                coord.setValue(state, 1.0 + 0.5 * (lo + hi))
                m.setActivation(state, a)
                m.setFiberLength(state, 1.0)
                model.realizeDynamics(state)
                note(("thelen2003", c, vname + " (rows with fv > 0)"), y,
                     m.getNormalizedFiberVelocity(state))
            elif c == "force_velocity_inverse":
                a, v = x, float(r["x3"])
                note(("thelen2003", c, vname + " (OpenSim Newton tol 1e-6)"), y,
                     m.calcActiveFiberForceAlongTendon(a, 1.0, v * 10.0) / a)
        # fibre-velocity state equation at random states, three pennation angles
        for alpha0 in (0.0, 0.2, 0.20943951):
            model, state, coord, m = thelen(p, alpha0)
            keep.append(model)
            for _ in range(400):
                lce = random.uniform(0.35, 1.9)
                strain = random.uniform(-0.01, 1.3 * p["FmaxTendonStrain"])
                a = random.uniform(0.0, 1.0)
                phi = cc.penn_angle(lce, 1.0, alpha0, AMAX)
                coord.setValue(state, lce * math.cos(phi) + 1.0 + strain)
                coord.setSpeedValue(state, random.uniform(-3.0, 3.0))
                m.setActivation(state, a)
                m.setFiberLength(state, lce)
                model.realizeDynamics(state)
                ac = cc.clamp(p["minimum_activation"], a, 1.0)
                fal, fpe_, fse_ = cc.thelen_fal(lce, p), cc.thelen_fpe(lce, p), cc.thelen_fse(1.0 + strain, p)
                afalfv = fse_ / math.cos(phi) - fpe_
                dl = cc.thelen_dlce_n(ac, fal, afalfv, p)
                theirs = m.getNormalizedFiberVelocity(state)
                k = ("thelen2003", "state equation at 1200 random states", vname)
                note(k + ("pennation angle",), phi, m.getPennationAngle(state))
                note(k + ("norm fibre velocity, relative difference",),
                     (dl - theirs) / max(1.0, abs(theirs)), 0.0)
            for r in ROWS:
                if (r["formulation"] == "thelen2003" and r["curve"].startswith("static_equilibrium")
                        and r["variant"] == "%s_alpha0_%g" % (vname, alpha0)):
                    coord.setValue(state, float(r["x2"]))
                    coord.setSpeedValue(state, 0.0)
                    m.setActivation(state, float(r["x1"]))
                    model.equilibrateMuscles(state)
                    model.realizeDynamics(state)
                    note(("thelen2003", r["curve"], r["variant"]), float(r["y"]),
                         m.getNormalizedFiberLength(state) if r["curve"].endswith("fiber_length")
                         else m.getTendonForce(state))
    model, state, coord, m = thelen(cc.THELEN_DEFAULT, 0.20943951)
    keep.append(model)
    for r in ROWS:
        if r["formulation"] == "thelen2003" and r["curve"] in ("pennation_angle", "pennation_cos"):
            coord.setValue(state, 3.0)
            m.setFiberLength(state, float(r["x1"]))
            model.realizePosition(state)
            note(("thelen2003", r["curve"], r["variant"]), float(r["y"]),
                 m.getPennationAngle(state) if r["curve"] == "pennation_angle"
                 else m.getCosPennationAngle(state))
    for alpha0 in (0.0, 0.2):
        model, state, coord, m = thelen(cc.THELEN_DEFAULT, alpha0)
        keep.append(model)
        print("Thelen2003Muscle alpha0=%g: getMinimumFiberLength = %r (0.01*lopt would be 0.01)"
              % (alpha0, m.getMinimumFiberLength()))

    # ---- Millard2012EquilibriumMuscle (default = damped) ---------------------
    fal0 = cc.millard_active_force_length(ylow=0.0)
    fv_c = cc.millard_force_velocity()
    fpe_c = cc.millard_fiber_force_length()
    fse_c = cc.millard_tendon_force_length()
    for alpha0 in (0.0, 0.2):
        mm = osim.Millard2012EquilibriumMuscle("m", 1.0, 1.0, 1.0, alpha0)
        model, state, coord = build(mm)
        keep.append(model)
        m = osim.Millard2012EquilibriumMuscle.safeDownCast(model.getForceSet().get(0))
        if alpha0 == 0.0:
            print("Millard2012EquilibriumMuscle defaults in use after initSystem: fiber_damping=%r, "
                  "minimum_activation=%r, fal minimum_value=%r, fv end slopes=(%r, %r), "
                  "minimum fibre length=%r" % (
                      m.getFiberDamping(), m.getMinimumActivation(),
                      m.getActiveForceLengthCurve().getMinValue(),
                      m.getForceVelocityCurve().getConcentricSlopeAtVmax(),
                      m.getForceVelocityCurve().getEccentricSlopeAtVmax(),
                      m.getMinimumFiberLength()))
        for r in ROWS:
            if (r["formulation"] == "millard2013" and r["curve"].startswith("static_equilibrium")
                    and r["variant"] == "damped_default_alpha0_%g" % alpha0):
                coord.setValue(state, float(r["x2"]))
                coord.setSpeedValue(state, 0.0)
                m.setActivation(state, float(r["x1"]))
                model.equilibrateMuscles(state)
                model.realizeDynamics(state)
                note(("millard2013", r["curve"], r["variant"]), float(r["y"]),
                     m.getNormalizedFiberLength(state) if r["curve"].endswith("fiber_length")
                     else m.getTendonForce(state))
        for _ in range(300):
            lce = random.uniform(0.5, 1.7)
            strain = random.uniform(0.0, 0.05)
            a = random.uniform(0.0, 1.0)
            phi = cc.penn_angle(lce, 1.0, alpha0, AMAX)
            coord.setValue(state, lce * math.cos(phi) + 1.0 + strain)
            coord.setSpeedValue(state, random.uniform(-2.0, 2.0))
            m.setActivation(state, a)
            m.setFiberLength(state, lce)
            model.realizeDynamics(state)
            vn = m.getNormalizedFiberVelocity(state)
            ac = cc.clamp(m.getMinimumActivation(), a, 1.0)
            res = ((ac * fal0.value(lce) * fv_c.value(vn) + fpe_c.value(lce) + 0.1 * vn)
                   * math.cos(phi) - fse_c.value(1.0 + strain))
            note(("millard2013", "damped equilibrium (paper Eq. 8) residual of the transcription "
                  "at OpenSim's fibre velocity, 600 random states", ""), res, 0.0)

    # ---- DeGrooteFregly2016Muscle ---------------------------------------------
    for alpha0 in (0.0, 0.2):
        d = osim.DeGrooteFregly2016Muscle()
        d.setName("m")
        d.set_max_isometric_force(1.0)
        d.set_optimal_fiber_length(1.0)
        d.set_tendon_slack_length(1.0)
        d.set_pennation_angle_at_optimal(alpha0)
        d.set_ignore_tendon_compliance(False)
        model, state, coord = build(d)
        keep.append(model)
        m = osim.DeGrooteFregly2016Muscle.safeDownCast(model.getForceSet().get(0))
        for r in ROWS:
            if (r["formulation"] == "degroote2016" and r["curve"].startswith("static_equilibrium")
                    and r["variant"] == "opensim_4.6_alpha0_%g" % alpha0):
                coord.setValue(state, float(r["x2"]))
                coord.setSpeedValue(state, 0.0)
                m.setActivation(state, float(r["x1"]))
                model.equilibrateMuscles(state)
                model.realizeDynamics(state)
                note(("degroote2016", r["curve"], r["variant"]), float(r["y"]),
                     m.getNormalizedFiberLength(state) if r["curve"].endswith("fiber_length")
                     else m.getNormalizedTendonForce(state))
    model, state, m = dgf_activation_model(0.1, 0.015, 0.060)
    for r in ROWS:
        if r["formulation"] == "degroote2016" and r["variant"] == "b_0.1_paper_and_code_default":
            note(("degroote2016", "activation_dynamics", r["variant"]), float(r["y"]),
                 dgf_rate(model, state, m, float(r["x1"]), float(r["x2"])))

    print("\nmax |transcription - OpenSim| per group:")
    for k in sorted(worst, key=str):
        d, a, b = worst[k]
        print("  %.3e  %s" % (d, " / ".join(s for s in map(str, k) if s)))

    print("\nDeGrooteFregly2016Muscle activation dynamics, separate processes:")
    for args in (["dgf-b10"], ["dgf-probe", "AB"], ["dgf-probe", "BA"]):
        if args[0] == "dgf-probe":
            print(" one process, muscles evaluated in order %s:" % args[1])
        out = subprocess.run([sys.executable, os.path.abspath(__file__)] + args,
                             capture_output=True, text=True).stdout
        sys.stdout.write("".join(l + "\n" for l in out.splitlines() if l.startswith("  ")))


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "dgf-probe":
        dgf_probe(sys.argv[2])
    elif len(sys.argv) > 1 and sys.argv[1] == "dgf-b10":
        dgf_b10_rows()
    else:
        main()

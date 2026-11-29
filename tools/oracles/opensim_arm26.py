#!/usr/bin/env python3
"""Generate OpenSim reference fixtures ("oracle" outputs) for a musculoskeletal model.

OpenSim is used here only as an independent reference implementation. Nothing in
this file is imported by the simulator; it writes CSV/JSON fixtures that tests
compare against.

Run with the Python of the OpenSim environment described in README.md:

    .tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py
    .tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py --profile tools/oracles/profiles/<name>.json

The default profile is profiles/arm26.json. A profile names the model file, the
output directory, the postures and grids, optional in-memory model edits and
muscle-class variants, and which parts to produce:

    a  musculotendon length and moment arms on posture grids
    b  muscle curves (active force-length, force-velocity, passive, tendon)
    c  isometric fibre-tendon equilibrium per muscle
    d  total maximal isometric elbow flexion / extension moment
    e  activation dynamics for an excitation step
    f  forward dynamics with fixed excitations
    g  rigid-body, joint, path and muscle parameters as OpenSim reports them

Every output directory gets a metadata.json sidecar that records the OpenSim
version, input hashes, the exact settings, and for each file its row count,
SHA-256, columns with units, and the OpenSim calls that produced it.
"""

import argparse
import csv
import datetime
import hashlib
import json
import math
import platform
import sys
from pathlib import Path

import opensim as osim

SCRIPT_PATH = Path(__file__).resolve()
REPO_ROOT = SCRIPT_PATH.parents[2]
DEFAULT_PROFILE = SCRIPT_PATH.parent / "profiles" / "arm26.json"
METADATA_SCHEMA = "opensim-oracle-fixture-metadata/1"

VARIANT_CLASS = {
    "millard2012": "Millard2012EquilibriumMuscle",
    "degroote2016": "DeGrooteFregly2016Muscle",
}
# Properties that only affect display; left out of the part g dump.
DISPLAY_ONLY_PROPERTIES = {"Appearance", "attached_geometry", "frame_geometry", "FrameGeometry"}
# Muscle classes for which ignore_tendon_compliance=true is implemented.
RIGID_TENDON_CLASSES = {"Millard2012EquilibriumMuscle", "DeGrooteFregly2016Muscle"}
FINITE_DIFFERENCE_STEP_RAD = 1.0e-4
NON_CROSSING_MOMENT_ARM_M = 1.0e-9
# Fibre velocity above which a solved "equilibrium" row is counted as loose in the self-checks.
EQUILIBRIUM_RESIDUAL_M_PER_S = 1.0e-6


# --------------------------------------------------------------------------
# small utilities
# --------------------------------------------------------------------------

_START = datetime.datetime.now()


def progress(text):
    elapsed = (datetime.datetime.now() - _START).total_seconds()
    print(f"[{elapsed:7.1f} s] {text}", file=sys.stderr, flush=True)


def sha256_file(path):
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def rel(path):
    """Repository-relative path (keeps absolute paths out of the fixtures)."""
    path = Path(path).resolve()
    try:
        return path.relative_to(REPO_ROOT).as_posix()
    except ValueError:
        return path.name


def fmt(value):
    """CSV cell text. Floats use repr(), the shortest string that round-trips."""
    if value is None:
        return ""
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, float):
        if math.isnan(value):
            return ""
        return repr(value)
    return str(value)


def json_safe(value):
    if isinstance(value, float) and not math.isfinite(value):
        return "NaN" if math.isnan(value) else ("Infinity" if value > 0 else "-Infinity")
    if isinstance(value, dict):
        return {k: json_safe(v) for k, v in value.items()}
    if isinstance(value, (list, tuple)):
        return [json_safe(v) for v in value]
    return value


def linspace_exact(start, stop, count):
    """count evenly spaced values including both ends, each computed from its index."""
    if count == 1:
        return [float(start)]
    return [start + (stop - start) * k / (count - 1) for k in range(count)]


def degree_grid(start, stop, step):
    count = int(round((stop - start) / step)) + 1
    return [start + step * k for k in range(count)]


def vec3(v):
    return [v.get(0), v.get(1), v.get(2)]


def short_error(exc):
    text = " ".join(str(exc).split())
    marker = "Thrown at"
    if marker in text:
        text = text.split(marker)[0].strip()
    return text[:240]


class Output:
    """Writes fixture files into one directory and remembers what it wrote."""

    def __init__(self, out_dir):
        self.dir = Path(out_dir)
        self.dir.mkdir(parents=True, exist_ok=True)
        self.files = []

    def write_csv(self, name, columns, rows, quantity, api, notes=None):
        path = self.dir / name
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, "w", newline="") as handle:
            writer = csv.writer(handle, lineterminator="\n")
            writer.writerow([c[0] for c in columns])
            for row in rows:
                if len(row) != len(columns):
                    raise ValueError(f"{name}: row has {len(row)} cells, expected {len(columns)}")
                writer.writerow([fmt(v) for v in row])
        record = {
            "file": name,
            "format": "csv",
            "rows": len(rows),
            "sha256": sha256_file(path),
            "quantity": quantity,
            "columns": [{"name": c[0], "unit": c[1], "description": c[2]} for c in columns],
            "opensim_api": api,
        }
        if notes:
            record["notes"] = notes
        self.files.append(record)
        return record

    def write_json(self, name, obj, quantity, api, notes=None, entries=None):
        path = self.dir / name
        path.parent.mkdir(parents=True, exist_ok=True)
        with open(path, "w") as handle:
            json.dump(json_safe(obj), handle, indent=1, allow_nan=False)
            handle.write("\n")
        record = {
            "file": name,
            "format": "json",
            "sha256": sha256_file(path),
            "quantity": quantity,
            "opensim_api": api,
        }
        if entries is not None:
            record["entries"] = entries
        if notes:
            record["notes"] = notes
        self.files.append(record)
        return record

    def note_file(self, name, quantity, api, notes=None):
        path = self.dir / name
        record = {
            "file": name,
            "format": path.suffix.lstrip("."),
            "sha256": sha256_file(path),
            "quantity": quantity,
            "opensim_api": api,
        }
        if notes:
            record["notes"] = notes
        self.files.append(record)
        return record


# --------------------------------------------------------------------------
# model construction
# --------------------------------------------------------------------------

# Set once by main() from the profile: in-memory edits applied to every model that is
# built, and extra properties for the replacement muscle classes.
MODEL_SETTINGS = {"edits": {}, "variant_properties": {}}


def remove_wrapping(model):
    """Delete every PathWrap from every muscle path and every wrap object from every frame."""
    removed = {"path_wraps": 0, "wrap_objects": 0}
    muscles = model.getMuscles()
    for i in range(muscles.getSize()):
        wraps = muscles.get(i).updGeometryPath().updWrapSet()
        removed["path_wraps"] += wraps.getSize()
        wraps.clearAndDestroy()
    bodies = model.getBodySet()
    frames = [model.getGround()] + [bodies.get(i) for i in range(bodies.getSize())]
    for frame in frames:
        objects = frame.upd_WrapObjectSet()
        removed["wrap_objects"] += objects.getSize()
        objects.clearAndDestroy()
    # Rebuild the component tree; without this the deleted objects are still referenced.
    model.finalizeFromProperties()
    return removed


def muscle_names(model):
    muscles = model.getMuscles()
    return [muscles.get(i).getName() for i in range(muscles.getSize())]


def concrete(muscle):
    """Down-cast a Muscle proxy to its concrete class so class-specific calls work."""
    cls = getattr(osim, muscle.getConcreteClassName(), None)
    if cls is not None and hasattr(cls, "safeDownCast"):
        cast = cls.safeDownCast(muscle)
        if cast is not None:
            return cast
    return muscle


def muscle_list(model):
    muscles = model.getMuscles()
    return [concrete(muscles.get(i)) for i in range(muscles.getSize())]


def new_variant_muscle(variant, old):
    """A muscle of another class with the same four architecture parameters.

    Copied from the published muscle: max isometric force, optimal fibre length,
    tendon slack length, pennation angle at optimal length, max contraction
    velocity, control bounds and the path. Everything else keeps the class default.
    """
    name = old.getName()
    if variant == "millard2012":
        new = osim.Millard2012EquilibriumMuscle(
            name,
            old.getMaxIsometricForce(),
            old.getOptimalFiberLength(),
            old.getTendonSlackLength(),
            old.getPennationAngleAtOptimalFiberLength(),
        )
    elif variant == "degroote2016":
        new = osim.DeGrooteFregly2016Muscle()
        new.setName(name)
        new.set_max_isometric_force(old.getMaxIsometricForce())
        new.set_optimal_fiber_length(old.getOptimalFiberLength())
        new.set_tendon_slack_length(old.getTendonSlackLength())
        new.set_pennation_angle_at_optimal(old.getPennationAngleAtOptimalFiberLength())
    else:
        raise ValueError(f"unknown muscle model variant {variant!r}")
    new.set_max_contraction_velocity(old.getMaxContractionVelocity())
    new.set_min_control(old.getMinControl())
    new.set_max_control(old.getMaxControl())
    for name, value in MODEL_SETTINGS["variant_properties"].get(variant, {}).items():
        getattr(new, "set_" + name)(value)
    return new


def build_model(model_path, variant="as_published", rigid_tendon=False, unlock=()):
    """Load the model and optionally swap every muscle for another muscle class.

    `unlock` names coordinates whose default lock is removed before the system is
    built, so that they can be moved (see set_posture).
    """
    model = osim.Model(str(model_path))
    coords = model.getCoordinateSet()
    for name in unlock:
        if coords.get(name).getDefaultLocked():
            coords.get(name).setDefaultLocked(False)
    if MODEL_SETTINGS["edits"].get("remove_wrapping"):
        remove_wrapping(model)
    if variant != "as_published":
        if not hasattr(osim, VARIANT_CLASS[variant]):
            raise RuntimeError(f"{VARIANT_CLASS[variant]} is not provided by this OpenSim build")
        force_set = model.updForceSet()
        for name in muscle_names(model):
            old = model.getMuscles().get(name)
            new = new_variant_muscle(variant, old)
            new.set_path(old.getPath())
            force_set.remove(force_set.getIndex(name))
            model.addForce(new)
        model.finalizeConnections()
    if rigid_tendon:
        muscles = model.getMuscles()
        for i in range(muscles.getSize()):
            muscles.get(i).set_ignore_tendon_compliance(True)
    return model


def muscle_classes(model_path, variant):
    probe = build_model(model_path, variant)  # must stay alive while its muscles are read
    return {m.getConcreteClassName() for m in muscle_list(probe)}


def tendon_modes(model_path, variant):
    """Which tendon treatments OpenSim accepts for the muscle classes of this variant."""
    classes = muscle_classes(model_path, variant)
    modes = ["compliant_tendon"]
    if classes == {"Thelen2003Muscle"}:
        # Thelen2003Muscle refuses ignore_tendon_compliance=true at initSystem.
        modes.append("rigid_tendon_assembled")
    elif classes <= RIGID_TENDON_CLASSES:
        modes.append("rigid_tendon")
    return modes


def variant_label(model_path, variant):
    if variant != "as_published":
        return variant
    probe = osim.Model(str(model_path))
    classes = sorted({m.getConcreteClassName() for m in muscle_list(probe)})
    known = {"Thelen2003Muscle": "thelen2003", "Millard2012EquilibriumMuscle": "millard2012",
             "DeGrooteFregly2016Muscle": "degroote2016", "Schutte1993Muscle_Deprecated": "schutte1993"}
    if len(classes) == 1 and classes[0] in known:
        return known[classes[0]]
    return "published"


# --------------------------------------------------------------------------
# posture handling
# --------------------------------------------------------------------------

def coordinate_units(coord):
    motion = coord.getMotionType()
    if motion == osim.Coordinate.Rotational:
        return "rad"
    if motion == osim.Coordinate.Translational:
        return "m"
    return "coupled"


def to_internal(coord, value):
    """Profile values are degrees for rotational coordinates, metres otherwise."""
    if coord.getMotionType() == osim.Coordinate.Rotational:
        return math.radians(value)
    return value


def set_posture(model, state, posture_deg):
    """Set the named coordinates (degrees), zero all speeds, then assemble.

    Coordinates that are not named keep the value they have in `state`. The named
    coordinates must not be locked: build_model(..., unlock=names) removes default
    locks before initSystem, because a coordinate that is locked when the system is
    built is pinned by the model's assembly solver and silently returns to its
    default value on Model.assemble().
    """
    coords = model.getCoordinateSet()
    for i in range(coords.getSize()):
        coords.get(i).setSpeedValue(state, 0.0)
    for name, value in posture_deg.items():
        coord = coords.get(name)
        if coord.getLocked(state):
            raise RuntimeError(f"coordinate {name} is locked; it cannot be given a posture value")
        coord.setValue(state, to_internal(coord, value), False)
    model.assemble(state)
    worst = 0.0
    for name, value in posture_deg.items():
        coord = coords.get(name)
        worst = max(worst, abs(coord.getValue(state) - to_internal(coord, value)))
    return worst


# --------------------------------------------------------------------------
# part a: geometry
# --------------------------------------------------------------------------

def part_a(ctx):
    profile, out = ctx["profile"], ctx["out"]
    model = build_model(ctx["model_path"], unlock=ctx["posed"])
    state = model.initSystem()
    muscles = muscle_list(model)
    coords = model.getCoordinateSet()
    ma_names = profile["moment_arm_coordinates"]
    ma_coords = [coords.get(n) for n in ma_names]
    checks = {}
    for sweep in profile["geometry_sweeps"]:
        primary = sweep["coordinate"]
        primary_index = ma_names.index(primary) if primary in ma_names else None
        secondary = sweep.get("secondary")
        sec_values = secondary["values_deg"] if secondary else [None]
        grid = degree_grid(sweep["start_deg"], sweep["stop_deg"], sweep["step_deg"])
        rows = []
        worst_fd = {"max_abs_difference_m": 0.0}
        worst_assembly = 0.0
        failures = []
        for sec in sec_values:
            for angle in grid:
                posture = dict(profile["neutral_posture_deg"])
                if secondary:
                    posture[secondary["coordinate"]] = sec
                posture[primary] = angle
                # finite-difference lengths first, then the grid posture itself
                fd_lengths = []
                for offset in (-FINITE_DIFFERENCE_STEP_RAD, FINITE_DIFFERENCE_STEP_RAD):
                    shifted = dict(posture)
                    shifted[primary] = angle + math.degrees(offset)
                    set_posture(model, state, shifted)
                    model.realizePosition(state)
                    fd_lengths.append([m.getLength(state) for m in muscles])
                worst_assembly = max(worst_assembly, set_posture(model, state, posture))
                model.realizePosition(state)
                for k, muscle in enumerate(muscles):
                    length = muscle.getLength(state)
                    arms = []
                    for coord in ma_coords:
                        try:
                            arms.append(muscle.computeMomentArm(state, coord))
                        except Exception as exc:  # noqa: BLE001 - recorded, not hidden
                            arms.append(float("nan"))
                            failures.append({"muscle": muscle.getName(), "coordinate": coord.getName(),
                                             "error": short_error(exc)})
                    fd_arm = -(fd_lengths[1][k] - fd_lengths[0][k]) / (2.0 * FINITE_DIFFERENCE_STEP_RAD)
                    row = [angle]
                    if secondary:
                        row.append(sec)
                    row += [muscle.getName(), length] + arms + [fd_arm]
                    rows.append(row)
                    if primary_index is not None and not math.isnan(arms[primary_index]):
                        diff = abs(fd_arm - arms[primary_index])
                        if diff > worst_fd["max_abs_difference_m"]:
                            worst_fd = {"max_abs_difference_m": diff, "muscle": muscle.getName(),
                                        primary + "_deg": angle,
                                        "moment_arm_m": arms[primary_index],
                                        "minus_dlength_dq_m": fd_arm}
                            if secondary:
                                worst_fd[secondary["coordinate"] + "_deg"] = sec
        columns = [(primary + "_deg", "deg", "swept coordinate value")]
        if secondary:
            columns.append((secondary["coordinate"] + "_deg", "deg", "second coordinate value"))
        columns += [("muscle", "", "muscle name"),
                    ("musculotendon_length_m", "m", "origin-to-insertion path length including wrapping")]
        columns += [("moment_arm_" + n + "_m", "m",
                     "moment arm about " + n + "; positive when muscle tension tends to increase the coordinate")
                    for n in ma_names]
        columns.append(("minus_dlength_d_" + primary + "_m", "m",
                        "-(L(q+h) - L(q-h)) / 2h for the swept coordinate with h = 1e-4 rad: the moment arm "
                        "implied by the length curve, for comparison with computeMomentArm"))
        name = f"a_geometry_{sweep['id']}.csv"
        out.write_csv(
            name, columns, rows,
            quantity="musculotendon length and moment arms on a posture grid",
            api=["Coordinate.setValue(state, value, False) for each named coordinate, then Model.assemble(state)",
                 "Model.realizePosition(state)",
                 "Muscle.getLength(state)",
                 "Muscle.computeMomentArm(state, coordinate)",
                 "Muscle.getLength(state) again at the swept coordinate -/+ 1e-4 rad for the central difference"],
            notes="Other coordinates are held at the neutral posture in the profile. Speeds are zero.")
        checks[name] = {
            "moment_arm_vs_central_difference_of_length": dict(
                worst_fd, step_rad=FINITE_DIFFERENCE_STEP_RAD,
                meaning="largest |computeMomentArm - (-dL/dq)| over the grid for the swept coordinate; "
                        "the two agree only where no other coordinate is coupled to the swept one"),
            "largest_posture_assembly_error": worst_assembly,
            "moment_arm_failures": failures[:20],
            "moment_arm_failure_count": len(failures),
        }
    ctx["self_checks"]["a_geometry"] = checks


# --------------------------------------------------------------------------
# part b: muscle curves
# --------------------------------------------------------------------------

def make_bench(source_muscle, rigid_tendon):
    """One muscle stretched along a slider: ground origin to a sliding body.

    The slider coordinate equals the musculotendon length. The muscle is a new
    object of the same class with every property except the path copied from
    `source_muscle`, so its curves are the ones the model's muscle uses.
    """
    cls = type(source_muscle)
    bench = osim.Model()
    bench.setName("single_muscle_bench")
    bench.setGravity(osim.Vec3(0))
    body = osim.Body("slider_body", 1.0, osim.Vec3(0), osim.Inertia(1, 1, 1))
    bench.addBody(body)
    joint = osim.SliderJoint("slider", bench.getGround(), body)
    bench.addJoint(joint)
    muscle = cls()
    for i in range(source_muscle.getNumProperties()):
        prop = source_muscle.getPropertyByIndex(i)
        if prop.getName() in ("path", "GeometryPath"):
            continue
        muscle.updPropertyByIndex(i).assign(prop)
    muscle.setName(source_muscle.getName())
    muscle.addNewPathPoint("origin", bench.getGround(), osim.Vec3(0))
    muscle.addNewPathPoint("insertion", body, osim.Vec3(0))
    muscle.set_ignore_tendon_compliance(rigid_tendon)
    bench.addForce(muscle)
    state = bench.initSystem()
    return bench, state, concrete(bench.getMuscles().get(0)), bench.getCoordinateSet().get(0)


def curve_grids(profile):
    spec = profile["curves"]
    return {
        "lN": linspace_exact(spec["norm_fiber_length"]["start"], spec["norm_fiber_length"]["stop"],
                             spec["norm_fiber_length"]["count"]),
        "vN": linspace_exact(spec["norm_fiber_velocity"]["start"], spec["norm_fiber_velocity"]["stop"],
                             spec["norm_fiber_velocity"]["count"]),
        "strain": linspace_exact(spec["tendon_strain"]["start"], spec["tendon_strain"]["stop"],
                                 spec["tendon_strain"]["count"]),
        "activations": spec["force_velocity_activations"],
        "fv_lN": spec["force_velocity_norm_fiber_length"],
    }


def curves_thelen(source, grids):
    """Thelen2003Muscle: its curve functions are private, so read them through a state.

    Compliant tendon bench (the only mode the class supports); the fibre length
    state is set directly with setFiberLength.
    """
    bench, state, muscle, coord = make_bench(source, rigid_tendon=False)
    fmax = muscle.getMaxIsometricForce()
    lopt = muscle.getOptimalFiberLength()
    lts = muscle.getTendonSlackLength()
    vmax = muscle.getMaxContractionVelocity()
    height = lopt * math.sin(muscle.getPennationAngleAtOptimalFiberLength())

    def along_tendon(fiber_length):
        return math.sqrt(max(fiber_length * fiber_length - height * height, 0.0))

    active, passive = [], []
    for ln in grids["lN"]:
        fiber = ln * lopt
        coord.setValue(state, lts + along_tendon(fiber))
        coord.setSpeedValue(state, 0.0)
        muscle.setActivation(state, 1.0)
        muscle.setFiberLength(state, fiber)
        bench.realizePosition(state)
        got = muscle.getNormalizedFiberLength(state)
        active.append((ln, got, muscle.getActiveForceLengthMultiplier(state)))
        passive.append((ln, got, muscle.getPassiveForceMultiplier(state)))

    tendon = []
    for strain in grids["strain"]:
        coord.setValue(state, lts * (1.0 + strain) + along_tendon(lopt))
        coord.setSpeedValue(state, 0.0)
        muscle.setActivation(state, 1.0)
        muscle.setFiberLength(state, lopt)
        bench.realizeDynamics(state)
        tendon.append((strain, muscle.getTendonStrain(state), muscle.getTendonForce(state) / fmax))

    fiber = grids["fv_lN"] * lopt
    cos_phi = along_tendon(fiber) / fiber
    coord.setValue(state, lts + along_tendon(fiber))
    coord.setSpeedValue(state, 0.0)
    muscle.setFiberLength(state, fiber)
    bench.realizePosition(state)
    fal = muscle.getActiveForceLengthMultiplier(state)
    velocity = []
    for activation in grids["activations"]:
        for vn in grids["vN"]:
            force = muscle.calcActiveFiberForceAlongTendon(activation, fiber, vn * vmax * lopt)
            velocity.append((activation, grids["fv_lN"], vn, force / (fmax * activation * fal * cos_phi)))

    # Cross-check: the same multiplier as it comes out of the compliant-tendon
    # force balance (velocity solved from force), compared with the forward call.
    worst = 0.0
    worst_in_range = 0.0
    samples = 0
    for activation in grids["activations"]:
        for k in range(1, 241):
            strain = 0.06 * k / 240
            coord.setValue(state, lts * (1.0 + strain) + along_tendon(fiber))
            muscle.setActivation(state, activation)
            muscle.setFiberLength(state, fiber)
            bench.realizeDynamics(state)
            vn_state = muscle.getNormalizedFiberVelocity(state)
            fv_state = muscle.getForceVelocityMultiplier(state)
            force = muscle.calcActiveFiberForceAlongTendon(activation, fiber, vn_state * vmax * lopt)
            diff = abs(force / (fmax * activation * fal * cos_phi) - fv_state)
            worst = max(worst, diff)
            if abs(vn_state) <= 1.0:
                worst_in_range = max(worst_in_range, diff)
                samples += 1
    check = {
        "force_velocity_forward_call_vs_state_force_balance": {
            "max_abs_difference_all": worst,
            "max_abs_difference_for_abs_norm_velocity_le_1": worst_in_range,
            "samples_with_abs_norm_velocity_le_1": samples,
            "meaning": "calcActiveFiberForceAlongTendon evaluated at the fibre velocity that the "
                       "compliant-tendon state reports, against getForceVelocityMultiplier(state)",
        }
    }
    return {"active": active, "passive": passive, "tendon": tendon, "velocity": velocity}, check


def curves_from_functions(source, grids, kind):
    """Millard2012EquilibriumMuscle and DeGrooteFregly2016Muscle expose their curves directly."""
    bench, state, muscle, coord = make_bench(source, rigid_tendon=True)
    fmax = muscle.getMaxIsometricForce()
    lopt = muscle.getOptimalFiberLength()
    lts = muscle.getTendonSlackLength()
    vmax = muscle.getMaxContractionVelocity()
    height = lopt * math.sin(muscle.getPennationAngleAtOptimalFiberLength())
    if kind == "millard2012":
        fal_curve = muscle.getActiveForceLengthCurve()
        fpe_curve = muscle.getFiberForceLengthCurve()
        fv_curve = muscle.getForceVelocityCurve()
        fse_curve = muscle.getTendonForceLengthCurve()
        f_active, f_passive = fal_curve.calcValue, fpe_curve.calcValue
        f_velocity, f_tendon = fv_curve.calcValue, fse_curve.calcValue
    else:
        f_active, f_passive = muscle.calcActiveForceLengthMultiplier, muscle.calcPassiveForceMultiplier
        f_velocity, f_tendon = muscle.calcForceVelocityMultiplier, muscle.calcTendonForceMultiplier

    def along_tendon(fiber_length):
        return math.sqrt(max(fiber_length * fiber_length - height * height, 0.0))

    active, passive = [], []
    worst_length = {"active": 0.0, "passive": 0.0, "compared": 0, "skipped_state_fibre_length_clamped": 0}
    for ln in grids["lN"]:
        active.append((ln, ln, f_active(ln)))
        passive.append((ln, ln, f_passive(ln)))
        fiber = ln * lopt
        coord.setValue(state, lts + along_tendon(fiber))
        coord.setSpeedValue(state, 0.0)
        muscle.setActivation(state, 1.0)
        bench.realizeDynamics(state)
        if abs(muscle.getNormalizedFiberLength(state) - ln) < 1e-9:
            worst_length["compared"] += 1
            worst_length["active"] = max(worst_length["active"],
                                         abs(muscle.getActiveForceLengthMultiplier(state) - active[-1][2]))
            worst_length["passive"] = max(worst_length["passive"],
                                          abs(muscle.getPassiveForceMultiplier(state) - passive[-1][2]))
        else:
            worst_length["skipped_state_fibre_length_clamped"] += 1

    tendon = [(strain, strain, f_tendon(1.0 + strain)) for strain in grids["strain"]]

    fiber = grids["fv_lN"] * lopt
    cos_phi = along_tendon(fiber) / fiber
    velocity = []
    worst_velocity = 0.0
    for activation in grids["activations"]:
        for vn in grids["vN"]:
            value = f_velocity(vn)
            velocity.append((activation, grids["fv_lN"], vn, value))
            coord.setValue(state, lts + along_tendon(fiber))
            coord.setSpeedValue(state, vn * vmax * lopt / cos_phi)
            muscle.setActivation(state, activation)
            bench.realizeDynamics(state)
            if abs(muscle.getNormalizedFiberVelocity(state) - vn) < 1e-9:
                worst_velocity = max(worst_velocity, abs(muscle.getForceVelocityMultiplier(state) - value))

    # tendon cross-check through a compliant-tendon state
    bench2, state2, muscle2, coord2 = make_bench(source, rigid_tendon=False)
    worst_tendon = 0.0
    for strain in grids["strain"]:
        expected = f_tendon(1.0 + strain)
        if kind == "millard2012":
            coord2.setValue(state2, lts * (1.0 + strain) + along_tendon(lopt))
            coord2.setSpeedValue(state2, 0.0)
            muscle2.setActivation(state2, 1.0)
            muscle2.setFiberLength(state2, lopt)
            bench2.realizeDynamics(state2)
            worst_tendon = max(worst_tendon, abs(muscle2.getTendonForce(state2) / fmax - expected))
        elif expected >= 0.0:
            coord2.setValue(state2, lts + along_tendon(lopt))
            coord2.setSpeedValue(state2, 0.0)
            muscle2.setActivation(state2, 1.0)
            muscle2.setNormalizedTendonForce(state2, expected)
            bench2.realizeDynamics(state2)
            worst_tendon = max(worst_tendon, abs(muscle2.getTendonStrain(state2) - strain))
    check = {
        "curve_functions_vs_state_getters": {
            "active_force_length_max_abs_difference": worst_length["active"],
            "passive_force_length_max_abs_difference": worst_length["passive"],
            "length_samples_compared": worst_length["compared"],
            "length_samples_skipped_because_state_fibre_length_is_clamped":
                worst_length["skipped_state_fibre_length_clamped"],
            "force_velocity_max_abs_difference": worst_velocity,
            "tendon_max_abs_difference": worst_tendon,
            "meaning": "curve function values against Muscle.get*Multiplier(state) on a rigid-tendon "
                       "single-muscle bench (lengths, velocities) and a compliant-tendon bench (tendon)",
        }
    }
    return {"active": active, "passive": passive, "tendon": tendon, "velocity": velocity}, check


CURVE_API = {
    "Thelen2003Muscle": {
        "active": ["single-muscle bench, compliant tendon: Muscle.setFiberLength(state, lN*optimal_fiber_length)",
                   "Model.realizePosition(state)", "Muscle.getActiveForceLengthMultiplier(state)"],
        "passive": ["single-muscle bench, compliant tendon: Muscle.setFiberLength(state, lN*optimal_fiber_length)",
                    "Model.realizePosition(state)", "Muscle.getPassiveForceMultiplier(state)"],
        "velocity": ["Thelen2003Muscle.calcActiveFiberForceAlongTendon(activation, fiberLength, fiberVelocity)",
                     "divided by max_isometric_force * activation * getActiveForceLengthMultiplier(state) "
                     "* cos(pennation)"],
        "tendon": ["single-muscle bench, compliant tendon: slider set so tendon length = "
                   "tendon_slack_length*(1+strain) with the fibre at optimal length",
                   "Model.realizeDynamics(state)", "Muscle.getTendonStrain(state)",
                   "Muscle.getTendonForce(state) / max_isometric_force"],
    },
    "Millard2012EquilibriumMuscle": {
        "active": ["Millard2012EquilibriumMuscle.getActiveForceLengthCurve().calcValue(lN)"],
        "passive": ["Millard2012EquilibriumMuscle.getFiberForceLengthCurve().calcValue(lN)"],
        "velocity": ["Millard2012EquilibriumMuscle.getForceVelocityCurve().calcValue(vN)"],
        "tendon": ["Millard2012EquilibriumMuscle.getTendonForceLengthCurve().calcValue(1 + strain)"],
    },
    "DeGrooteFregly2016Muscle": {
        "active": ["DeGrooteFregly2016Muscle.calcActiveForceLengthMultiplier(lN)"],
        "passive": ["DeGrooteFregly2016Muscle.calcPassiveForceMultiplier(lN)"],
        "velocity": ["DeGrooteFregly2016Muscle.calcForceVelocityMultiplier(vN)"],
        "tendon": ["DeGrooteFregly2016Muscle.calcTendonForceMultiplier(1 + strain)"],
    },
}


def part_b(ctx, variant):
    profile, out = ctx["profile"], ctx["out"]
    label = ctx["labels"][variant]
    model = build_model(ctx["model_path"], variant)
    model.initSystem()
    grids = curve_grids(profile)
    tables = {"active": [], "passive": [], "tendon": [], "velocity": []}
    checks = {}
    classes = set()
    for muscle in muscle_list(model):
        cls = muscle.getConcreteClassName()
        classes.add(cls)
        if cls == "Thelen2003Muscle":
            data, check = curves_thelen(muscle, grids)
        elif cls == "Millard2012EquilibriumMuscle":
            data, check = curves_from_functions(muscle, grids, "millard2012")
        elif cls == "DeGrooteFregly2016Muscle":
            data, check = curves_from_functions(muscle, grids, "degroote2016")
        else:
            raise NotImplementedError(f"part b does not know how to evaluate curves of {cls}")
        checks[muscle.getName()] = check
        name = muscle.getName()
        tables["active"] += [(name,) + r for r in data["active"]]
        tables["passive"] += [(name,) + r for r in data["passive"]]
        tables["tendon"] += [(name,) + r for r in data["tendon"]]
        tables["velocity"] += [(name,) + r for r in data["velocity"]]
    if len(classes) != 1:
        raise NotImplementedError("part b expects one muscle class per model variant")
    api = CURVE_API[classes.pop()]
    length_columns = lambda what, text: [  # noqa: E731
        ("muscle", "", "muscle name"),
        ("norm_fiber_length", "optimal fibre lengths", "requested fibre length / optimal fibre length"),
        ("norm_fiber_length_opensim", "optimal fibre lengths", "the value OpenSim reports for that sample"),
        (what, "max isometric force", text)]
    out.write_csv(f"b_curves_{label}_active_force_length.csv",
                  length_columns("active_force_length_multiplier", "active force-length multiplier"),
                  tables["active"], "active force-length multiplier versus normalised fibre length",
                  api["active"])
    out.write_csv(f"b_curves_{label}_passive_force_length.csv",
                  length_columns("passive_force_multiplier", "passive fibre force multiplier"),
                  tables["passive"], "passive force multiplier versus normalised fibre length",
                  api["passive"])
    out.write_csv(f"b_curves_{label}_force_velocity.csv",
                  [("muscle", "", "muscle name"),
                   ("activation", "", "activation the multiplier was evaluated at"),
                   ("norm_fiber_length", "optimal fibre lengths", "fibre length the multiplier was evaluated at"),
                   ("norm_fiber_velocity", "max_contraction_velocity * optimal fibre length per second",
                    "fibre velocity / (max_contraction_velocity * optimal_fiber_length); negative is shortening"),
                   ("force_velocity_multiplier", "", "force-velocity multiplier")],
                  tables["velocity"], "force-velocity multiplier versus normalised fibre velocity",
                  api["velocity"],
                  notes="For Millard2012 and DeGrooteFregly2016 the multiplier does not depend on activation; "
                        "both activation blocks are written so the three variants share one layout.")
    out.write_csv(f"b_curves_{label}_tendon_force_strain.csv",
                  [("muscle", "", "muscle name"),
                   ("tendon_strain", "", "requested (tendon length - slack length) / slack length"),
                   ("tendon_strain_opensim", "", "the value OpenSim reports for that sample"),
                   ("norm_tendon_force", "max isometric force", "tendon force / max isometric force")],
                  tables["tendon"], "normalised tendon force versus tendon strain", api["tendon"])
    ctx["self_checks"].setdefault("b_curves", {})[label] = checks


# --------------------------------------------------------------------------
# parts c and d: isometric equilibrium
# --------------------------------------------------------------------------

ISOMETRIC_COLUMNS = [
    ("status", "", "ok, or why OpenSim could not produce the row"),
    ("musculotendon_length_m", "m", "path length"),
    ("fiber_length_m", "m", "fibre length at equilibrium"),
    ("norm_fiber_length", "optimal fibre lengths", "fibre length / optimal fibre length"),
    ("pennation_angle_rad", "rad", "pennation angle at equilibrium"),
    ("tendon_length_m", "m", "tendon length"),
    ("tendon_strain", "", "(tendon length - slack length) / slack length"),
    ("tendon_force_N", "N", "tendon force"),
    ("active_fiber_force_N", "N", "active fibre force along the fibre"),
    ("passive_fiber_force_N", "N", "passive fibre force along the fibre"),
    ("active_fiber_force_along_tendon_N", "N", "active fibre force projected on the tendon"),
    ("passive_fiber_force_along_tendon_N", "N", "passive fibre force projected on the tendon"),
    ("fiber_velocity_m_per_s", "m/s", "fibre velocity OpenSim reports at the solved state (equilibrium residual)"),
]


def measure_muscle(state, muscle, status):
    if status != "ok":
        return [status] + [None] * (len(ISOMETRIC_COLUMNS) - 1)
    try:
        return [status, muscle.getLength(state), muscle.getFiberLength(state),
                muscle.getNormalizedFiberLength(state), muscle.getPennationAngle(state),
                muscle.getTendonLength(state), muscle.getTendonStrain(state), muscle.getTendonForce(state),
                muscle.getActiveFiberForce(state), muscle.getPassiveFiberForce(state),
                muscle.getActiveFiberForceAlongTendon(state), muscle.getPassiveFiberForceAlongTendon(state),
                muscle.getFiberVelocity(state)]
    except Exception as exc:  # noqa: BLE001
        return ["read_failed: " + short_error(exc)] + [None] * (len(ISOMETRIC_COLUMNS) - 1)


def solve_isometric(model, state, muscles, activation_by_name):
    """Activation set, fibre-tendon equilibrium solved per muscle at zero joint speed.

    This is what Model.equilibrateMuscles does (Muscle.computeEquilibrium for every
    muscle after realizing to Velocity), done per muscle so one failure is recorded
    against that muscle instead of aborting the posture.
    """
    for muscle in muscles:
        muscle.setActivation(state, activation_by_name[muscle.getName()])
    model.realizeVelocity(state)
    status = {}
    for muscle in muscles:
        try:
            muscle.computeEquilibrium(state)
            status[muscle.getName()] = "ok"
        except Exception as exc:  # noqa: BLE001
            status[muscle.getName()] = "equilibrium_failed: " + short_error(exc)
    try:
        model.realizeDynamics(state)
    except Exception as exc:  # noqa: BLE001
        for name in status:
            if status[name] == "ok":
                status[name] = "realize_failed: " + short_error(exc)
        return [[status[m.getName()]] + [None] * (len(ISOMETRIC_COLUMNS) - 1) for m in muscles]
    return [measure_muscle(state, m, status[m.getName()]) for m in muscles]


def solve_thelen_rigid_assembled(model, state, muscles, activation_by_name):
    """Rigid-tendon numbers for Thelen2003Muscle, assembled from public OpenSim calls.

    OpenSim rejects ignore_tendon_compliance=true for this class, so there is no
    rigid-tendon state to read. Instead: fibre length and pennation come from the
    muscle's pennation model with the tendon at slack length, the active force from
    calcInextensibleTendonActiveFiberForce, the passive multiplier from the muscle
    with its fibre-length state set to that fibre length. The sum on the tendon is
    formed here, not by OpenSim.
    """
    model.realizeVelocity(state)
    rows = []
    for muscle in muscles:
        try:
            activation = activation_by_name[muscle.getName()]
            fmax = muscle.getMaxIsometricForce()
            lts = muscle.getTendonSlackLength()
            length = muscle.getLength(state)
            pennation_model = muscle.getPennationModel()
            fiber = pennation_model.calcFiberLength(length, lts)
            angle = pennation_model.calcPennationAngle(fiber)
            active_along = muscle.calcInextensibleTendonActiveFiberForce(state, activation)
            muscle.setFiberLength(state, fiber)
            model.realizePosition(state)
            passive = fmax * muscle.getPassiveForceMultiplier(state)
            cos_angle = math.cos(angle)
            status = "ok"
            if fiber <= pennation_model.getMinimumFiberLength():
                status = "ok_fiber_at_minimum_length"
            rows.append([status, length, fiber, fiber / muscle.getOptimalFiberLength(), angle, lts, 0.0,
                         active_along + passive * cos_angle, active_along / cos_angle, passive,
                         active_along, passive * cos_angle, 0.0])
            model.realizeVelocity(state)
        except Exception as exc:  # noqa: BLE001
            rows.append(["failed: " + short_error(exc)] + [None] * (len(ISOMETRIC_COLUMNS) - 1))
    return rows


ISOMETRIC_API = {
    "compliant_tendon": [
        "Coordinate.setValue / Model.assemble for the posture, all speeds zero",
        "Muscle.setActivation(state, a)",
        "Model.realizeVelocity(state); Muscle.computeEquilibrium(state) for each muscle "
        "(the loop inside Model.equilibrateMuscles)",
        "Model.realizeDynamics(state)",
        "Muscle.getFiberLength, getNormalizedFiberLength, getPennationAngle, getTendonLength, getTendonStrain, "
        "getTendonForce, getActiveFiberForce, getPassiveFiberForce, getActiveFiberForceAlongTendon, "
        "getPassiveFiberForceAlongTendon, getFiberVelocity (state)",
        "Muscle.computeMomentArm(state, coordinate); moment = moment arm * tendon force",
    ],
    "rigid_tendon": [
        "Muscle.set_ignore_tendon_compliance(True) on every muscle before Model.initSystem()",
        "then exactly as compliant_tendon (computeEquilibrium has nothing to solve)",
    ],
    "rigid_tendon_assembled": [
        "Thelen2003Muscle with ignore_tendon_compliance=true is rejected by Model.initSystem(), so:",
        "Thelen2003Muscle.getPennationModel().calcFiberLength(musculotendon_length, tendon_slack_length)",
        "MuscleFixedWidthPennationModel.calcPennationAngle(fiber_length)",
        "Thelen2003Muscle.calcInextensibleTendonActiveFiberForce(state, activation) -> active force along tendon",
        "Muscle.setFiberLength(state, fiber_length); Model.realizePosition(state); "
        "Muscle.getPassiveForceMultiplier(state) * max_isometric_force -> passive fibre force",
        "tendon force = active along tendon + passive * cos(pennation), summed by this script",
        "Muscle.computeMomentArm(state, coordinate); moment = moment arm * tendon force",
    ],
}


def isometric_models(ctx, variant):
    """(mode, model, state, muscles, solver) for every tendon treatment of a variant."""
    for mode in ctx["tendon_modes"][variant]:
        model = build_model(ctx["model_path"], variant, rigid_tendon=(mode == "rigid_tendon"),
                            unlock=ctx["posed"])
        state = model.initSystem()
        muscles = muscle_list(model)
        solver = solve_thelen_rigid_assembled if mode == "rigid_tendon_assembled" else solve_isometric
        yield mode, model, state, muscles, solver


def part_c(ctx, variant):
    profile, out = ctx["profile"], ctx["out"]
    spec = profile["isometric"]
    label = ctx["labels"][variant]
    grid = degree_grid(spec["start_deg"], spec["stop_deg"], spec["step_deg"])
    for mode, model, state, muscles, solver in isometric_models(ctx, variant):
        coord = model.getCoordinateSet().get(spec["coordinate"])
        rows = []
        worst_velocity = 0.0
        not_ok = 0
        loose = 0
        for angle in grid:
            posture = dict(profile["neutral_posture_deg"])
            posture[spec["coordinate"]] = angle
            for activation in spec["activations"]:
                set_posture(model, state, posture)
                results = solver(model, state, muscles, {m.getName(): activation for m in muscles})
                model.realizePosition(state)
                for muscle, result in zip(muscles, results):
                    arm = muscle.computeMomentArm(state, coord)
                    force = result[7]
                    moment = None if force is None else arm * force
                    rows.append([angle, muscle.getName(), activation] + result + [arm, moment])
                    if result[0].startswith("ok"):
                        worst_velocity = max(worst_velocity, abs(result[12]))
                        if abs(result[12]) > EQUILIBRIUM_RESIDUAL_M_PER_S:
                            loose += 1
                    else:
                        not_ok += 1
        columns = [(spec["coordinate"] + "_deg", "deg", "coordinate value; other coordinates at neutral posture"),
                   ("muscle", "", "muscle name"), ("activation", "", "activation of this muscle")]
        columns += ISOMETRIC_COLUMNS
        columns += [("moment_arm_" + spec["coordinate"] + "_m", "m", "moment arm about the coordinate"),
                    ("moment_" + spec["coordinate"] + "_Nm", "N m",
                     "moment arm * tendon force; positive tends to increase the coordinate")]
        name = f"c_isometric_{label}_{mode}.csv"
        out.write_csv(name, columns, rows,
                      "isometric fibre-tendon equilibrium per muscle, posture and activation",
                      ISOMETRIC_API[mode],
                      notes="All muscles carry the same activation in each solve; each row is one muscle.")
        ctx["self_checks"].setdefault("c_isometric", {})[name] = {
            "largest_abs_fiber_velocity_m_per_s": worst_velocity,
            "rows_with_abs_fiber_velocity_above_%g_m_per_s" % EQUILIBRIUM_RESIDUAL_M_PER_S: loose,
            "rows_not_ok": not_ok,
        }


def classify_muscles(ctx, model, state, muscles, spec):
    """Flexor / extensor / non-crossing from the sign of the mean moment arm over the grid."""
    coord = model.getCoordinateSet().get(spec["coordinate"])
    grid = degree_grid(spec["start_deg"], spec["stop_deg"], spec["step_deg"])
    sums = {m.getName(): 0.0 for m in muscles}
    peaks = {m.getName(): 0.0 for m in muscles}
    for angle in grid:
        posture = dict(ctx["profile"]["neutral_posture_deg"])
        posture[spec["coordinate"]] = angle
        set_posture(model, state, posture)
        model.realizePosition(state)
        for muscle in muscles:
            arm = muscle.computeMomentArm(state, coord)
            sums[muscle.getName()] += arm
            peaks[muscle.getName()] = max(peaks[muscle.getName()], abs(arm))
    roles = {}
    for name in sums:
        if peaks[name] < NON_CROSSING_MOMENT_ARM_M:
            roles[name] = "non_crossing"
        else:
            roles[name] = "flexor" if sums[name] > 0.0 else "extensor"
    return roles, {n: sums[n] / len(grid) for n in sums}


def part_d(ctx, variant):
    profile, out = ctx["profile"], ctx["out"]
    spec = profile["max_moment"]
    label = ctx["labels"][variant]
    a_min = profile["minimum_activation"]
    grid = degree_grid(spec["start_deg"], spec["stop_deg"], spec["step_deg"])
    conditions = (("max_flexion", "flexor"), ("max_extension", "extensor"))
    for mode, model, state, muscles, solver in isometric_models(ctx, variant):
        coord = model.getCoordinateSet().get(spec["coordinate"])
        roles, mean_arms = classify_muscles(ctx, model, state, muscles, spec)
        totals, detail = [], []
        for condition, agonist_role in conditions:
            activation = {m.getName(): (1.0 if roles[m.getName()] == agonist_role else a_min) for m in muscles}
            for angle in grid:
                posture = dict(profile["neutral_posture_deg"])
                posture[spec["coordinate"]] = angle
                set_posture(model, state, posture)
                results = solver(model, state, muscles, activation)
                model.realizePosition(state)
                total = agonist = other = 0.0
                failed = 0
                for muscle, result in zip(muscles, results):
                    name = muscle.getName()
                    if roles[name] == "non_crossing":
                        continue
                    arm = muscle.computeMomentArm(state, coord)
                    force = result[7]
                    if force is None:
                        failed += 1
                        detail.append([condition, angle, name, roles[name], activation[name], result[0],
                                       None, None, arm, None])
                        continue
                    moment = arm * force
                    total += moment
                    if roles[name] == agonist_role:
                        agonist += moment
                    else:
                        other += moment
                    detail.append([condition, angle, name, roles[name], activation[name], result[0],
                                   result[2], force, arm, moment])
                totals.append([condition, angle, total, agonist, other, failed])
        name = f"d_max_isometric_moment_{label}_{mode}.csv"
        out.write_csv(
            name,
            [("condition", "", "max_flexion: flexors at activation 1, the rest at minimum; max_extension: reverse"),
             (spec["coordinate"] + "_deg", "deg", "coordinate value; other coordinates at neutral posture"),
             ("total_moment_Nm", "N m", "sum over crossing muscles of moment arm * tendon force"),
             ("agonist_moment_Nm", "N m", "part of the total from the fully activated group"),
             ("antagonist_moment_Nm", "N m", "part of the total from the group held at minimum activation"),
             ("muscles_without_result", "", "muscles OpenSim could not solve; excluded from the sums")],
            totals, "total maximal isometric moment about the elbow coordinate versus angle",
            ISOMETRIC_API[mode] + ["muscle roles: sign of the mean moment arm over the grid (see metadata settings)"])
        out.write_csv(
            f"d_max_isometric_moment_{label}_{mode}_by_muscle.csv",
            [("condition", "", "max_flexion or max_extension"),
             (spec["coordinate"] + "_deg", "deg", "coordinate value"),
             ("muscle", "", "muscle name"), ("role", "", "flexor or extensor"),
             ("activation", "", "activation used"), ("status", "", "ok, or why there is no result"),
             ("fiber_length_m", "m", "fibre length at equilibrium"), ("tendon_force_N", "N", "tendon force"),
             ("moment_arm_m", "m", "moment arm about the coordinate"),
             ("moment_Nm", "N m", "moment arm * tendon force")],
            detail, "per-muscle contributions to the maximal isometric moment", ISOMETRIC_API[mode])
        ctx["self_checks"].setdefault("d_max_moment", {})[name] = {
            "roles": roles,
            "mean_moment_arm_m": mean_arms,
            "minimum_activation_used": a_min,
        }


# --------------------------------------------------------------------------
# parts e and f: time integration
# --------------------------------------------------------------------------

INTEGRATORS = {
    "RungeKuttaMerson": "IntegratorMethod_RungeKuttaMerson",
    "RungeKuttaFeldberg": "IntegratorMethod_RungeKuttaFeldberg",
    "RungeKutta3": "IntegratorMethod_RungeKutta3",
    "CPodes": "IntegratorMethod_CPodes",
}


def set_excitations(model, muscles, excitations):
    """Constant excitations through the model's default controls (no Controller objects)."""
    if model.getNumControls() == 0:
        return
    controls = osim.Vector(model.getNumControls(), 0.0)
    for muscle in muscles:
        value = excitations.get(muscle.getName(), excitations.get("default", 0.0))
        muscle.setControls(osim.Vector(1, value), controls)
    model.setDefaultControls(controls)


def new_manager(model, state, integrator, accuracy):
    manager = osim.Manager(model)
    manager.setIntegratorMethod(getattr(osim.Manager, INTEGRATORS[integrator]))
    manager.setIntegratorAccuracy(accuracy)
    state.setTime(state.getTime())  # invalidates Time stage and above so new controls are picked up
    manager.initialize(state)
    return manager


def simulate(model, state, muscles, schedule, duration, dt, integrator, accuracy, sample, keep_going=None):
    """Integrate with piecewise-constant excitations, sampling every dt.

    `schedule` is a list of (start_time, excitations). The integrator is stopped
    exactly at every sample time and restarted at every schedule change, so no
    interpolation is involved and a step never straddles an excitation change.
    If `keep_going(state)` is given and returns False, that sample is discarded
    and the run ends there.
    """
    steps = int(round(duration / dt))
    change_at = {int(round(t / dt)): exc for t, exc in schedule}
    if 0 not in change_at:
        raise ValueError("the excitation schedule must start at time 0")
    set_excitations(model, muscles, change_at[0])
    state.setTime(0.0)
    manager = new_manager(model, state, integrator, accuracy)
    current = manager.getState()
    model.realizeDynamics(current)
    rows = [sample(current)]
    for k in range(1, steps + 1):
        current = manager.integrate(round(k * dt, 12))
        if k in change_at:
            carried = osim.State(current)
            set_excitations(model, muscles, change_at[k])
            manager = new_manager(model, carried, integrator, accuracy)
            current = manager.getState()
        model.realizeDynamics(current)
        if keep_going is not None and not keep_going(current):
            break
        rows.append(sample(current))
    return rows


def max_abs_column_difference(rows_a, rows_b, columns, prefix_groups):
    groups = {}
    for index, (name, _unit, _text) in enumerate(columns):
        for group, prefix in prefix_groups.items():
            if name.startswith(prefix):
                worst = max(abs(a[index] - b[index]) for a, b in zip(rows_a, rows_b))
                groups[group] = max(groups.get(group, 0.0), worst)
    return groups


def part_e(ctx, variant):
    profile, out = ctx["profile"], ctx["out"]
    spec = profile["activation_dynamics"]
    label = ctx["labels"][variant]
    schedule = [(t, {"default": u}) for t, u in spec["excitation_schedule"]]

    # Activation dynamics do not depend on the fibre or tendon state. Where the class
    # allows a rigid tendon it is used here, so activation is the only muscle state;
    # DeGrooteFregly2016Muscle with a compliant tendon becomes singular as activation
    # decays towards zero and the integration does not finish in reasonable time.
    rigid = "rigid_tendon" in ctx["tendon_modes"][variant]

    def run(integrator, accuracy):
        model = build_model(ctx["model_path"], variant, rigid_tendon=rigid, unlock=ctx["posed"])
        state = model.initSystem()
        muscles = muscle_list(model)
        set_posture(model, state, profile["neutral_posture_deg"])
        coords = model.getCoordinateSet()
        for i in range(coords.getSize()):
            coords.get(i).setLocked(state, True)
        for muscle in muscles:
            muscle.setActivation(state, spec["initial_activation"])
        set_excitations(model, muscles, schedule[0][1])
        model.equilibrateMuscles(state)

        def sample(st):
            return [st.getTime(), muscles[0].getExcitation(st)] + [m.getActivation(st) for m in muscles]

        rows = simulate(model, state, muscles, schedule, spec["duration_s"], spec["sample_interval_s"],
                        integrator, accuracy, sample)
        return rows, [m.getName() for m in muscles]

    rows, names = run(spec["integrator"], spec["accuracy"])
    columns = [("time_s", "s", "time"),
               ("excitation", "", "excitation applied to every muscle from this time on (right-continuous)")]
    columns += [("activation_" + n, "", "activation of " + n) for n in names]
    name = f"e_activation_dynamics_{label}.csv"
    out.write_csv(
        name, columns, rows, "activation versus time for an excitation step up at 0 s and down at 0.3 s",
        [("Muscle.set_ignore_tendon_compliance(True) before Model.initSystem(), so activation is the only "
          "muscle state" if rigid else "compliant tendon (the only mode this muscle class supports)"),
         "Muscle.setActivation(state, initial_activation); all coordinates locked at the neutral posture",
         "excitation: Muscle.setControls(Vector(1, u), controls); Model.setDefaultControls(controls)",
         "Manager(model); setIntegratorMethod; setIntegratorAccuracy; initialize(state); "
         "integrate(t_k) for every sample time; a new Manager at each excitation change",
         "Muscle.getExcitation(state), Muscle.getActivation(state)"],
        notes="Activation dynamics are those built into the muscle class. Rounded to the sample grid, the "
              "sample at 0.3 s is the last one produced with excitation 1; its excitation column already "
              "shows the new value.")
    ctx["self_checks"].setdefault("e_activation", {})[name] = {
        "max_abs_difference_from_comparison_runs": [
            dict(other, **max_abs_column_difference(
                rows, run(other["integrator"], other["accuracy"])[0], columns, {"activation": "activation_"}))
            for other in spec["comparisons"]],
    }


def build_scenario(ctx, scenario):
    profile = ctx["profile"]
    spec = profile["forward_dynamics"]
    variant = spec.get("variant", "as_published")
    model = build_model(ctx["model_path"], variant, rigid_tendon=bool(scenario.get("rigid_tendon")),
                        unlock=ctx["posed"])
    if scenario.get("remove_all_forces"):
        model.updForceSet().clearAndDestroy()
    muscles_in_model = model.getMuscles()
    for i in range(muscles_in_model.getSize()):
        if scenario.get("disable_muscles"):
            # appliesForce=false removes the force, but OpenSim would still integrate the
            # muscle's activation and fibre states (singular for some classes when the
            # excitation is zero). Where the class allows it, drop those states as well.
            muscles_in_model.get(i).set_appliesForce(False)
            if muscles_in_model.get(i).getConcreteClassName() in RIGID_TENDON_CLASSES:
                muscles_in_model.get(i).set_ignore_tendon_compliance(True)
                muscles_in_model.get(i).set_ignore_activation_dynamics(True)
        if scenario.get("ignore_activation_dynamics"):
            muscles_in_model.get(i).set_ignore_activation_dynamics(True)
    load = scenario.get("point_mass")
    if load:
        parent = model.getBodySet().get(load["body"])
        body = osim.Body("point_mass_load", load["mass_kg"], osim.Vec3(0), osim.Inertia(0, 0, 0))
        model.addBody(body)
        location = osim.Vec3(*load["location_m"])
        weld = osim.WeldJoint("point_mass_weld", parent, location, osim.Vec3(0), body, osim.Vec3(0), osim.Vec3(0))
        model.addJoint(weld)
    state = model.initSystem()
    muscles = muscle_list(model)
    coords = model.getCoordinateSet()
    posture = dict(profile["neutral_posture_deg"])
    posture.update(scenario.get("locked_deg", {}))
    posture.update(scenario.get("initial_deg", {}))
    set_posture(model, state, posture)
    for name in scenario.get("locked_deg", {}):
        coords.get(name).setLocked(state, True)
    active = bool(muscles) and not scenario.get("disable_muscles")
    if active and not scenario.get("ignore_activation_dynamics"):
        for muscle in muscles:
            muscle.setActivation(state, spec["initial_activation"])
    set_excitations(model, muscles, scenario.get("excitations", {}))
    if active:
        model.equilibrateMuscles(state)
    return model, state, muscles, active


def part_f(ctx):
    profile, out = ctx["profile"], ctx["out"]
    spec = profile["forward_dynamics"]
    checks = {}
    runs = {}
    for scenario in spec["scenarios"]:
        progress(f"part f: {scenario['id']}")
        duration = scenario.get("duration_s", spec["duration_s"])
        stop_outside = bool(scenario.get("stop_when_outside_range"))

        def run(integrator, accuracy):
            model, state, muscles, active = build_scenario(ctx, scenario)
            coords = model.getCoordinateSet()
            coord_list = [coords.get(i) for i in range(coords.getSize())]
            fmax = [m.getMaxIsometricForce() for m in muscles]

            def sample(st):
                row = [st.getTime()]
                row += [c.getValue(st) for c in coord_list]
                row += [c.getSpeedValue(st) for c in coord_list]
                if active:
                    forces = [m.getTendonForce(st) for m in muscles]
                    row += [m.getExcitation(st) for m in muscles]
                    row += [m.getActivation(st) for m in muscles]
                    row += [m.getFiberLength(st) for m in muscles]
                    row += forces
                    row += [f / f0 for f, f0 in zip(forces, fmax)]
                    row += [m.getFiberVelocity(st) for m in muscles]
                    row += [m.getLength(st) for m in muscles]
                    for c in coord_list:
                        row += [m.computeMomentArm(st, c) * f for m, f in zip(muscles, forces)]
                else:
                    row += [m.getLength(st) for m in muscles]
                    row += [m.getLengtheningSpeed(st) for m in muscles]
                return row

            columns = [("time_s", "s", "time")]
            for c in coord_list:
                columns.append((c.getName() + "_" + coordinate_units(c), coordinate_units(c), "coordinate value"))
            for c in coord_list:
                columns.append((c.getName() + "_speed_" + coordinate_units(c) + "_per_s",
                                coordinate_units(c) + "/s", "coordinate speed"))
            if active:
                for prefix, unit, text in (("excitation_", "", "excitation"), ("activation_", "", "activation"),
                                           ("fiber_length_m_", "m", "fibre length"),
                                           ("tendon_force_N_", "N", "tendon force"),
                                           ("norm_tendon_force_", "max isometric force",
                                            "tendon force / max isometric force"),
                                           ("fiber_velocity_m_per_s_", "m/s", "fibre velocity"),
                                           ("musculotendon_length_m_", "m", "path length")):
                    columns += [(prefix + m.getName(), unit, text + " of " + m.getName()) for m in muscles]
                for c in coord_list:
                    columns += [("generalized_force_" + c.getName() + "_Nm_" + m.getName(), "N m",
                                 "moment arm of " + m.getName() + " about " + c.getName() + " * its tendon force: "
                                 "the generalized force the muscle applies to that coordinate")
                                for m in muscles]
            else:
                columns += [("musculotendon_length_m_" + m.getName(), "m", "path length of " + m.getName())
                            for m in muscles]
                columns += [("musculotendon_lengthening_speed_m_per_s_" + m.getName(), "m/s",
                             "rate of change of the path length of " + m.getName()) for m in muscles]
            ranges = {c.getName(): (c.getRangeMin(), c.getRangeMax()) for c in coord_list}

            def inside(st):
                return all(ranges[c.getName()][0] - 1e-12 <= c.getValue(st) <= ranges[c.getName()][1] + 1e-12
                           for c in coord_list)

            schedule = [(0.0, scenario.get("excitations", {}))]
            rows = simulate(model, state, muscles, schedule, duration, spec["sample_interval_s"],
                            integrator, accuracy, sample, keep_going=inside if stop_outside else None)
            facts = {
                "gravity_m_per_s2": vec3(model.getGravity()),
                "muscle_classes": sorted({m.getConcreteClassName() for m in muscles}),
                "muscles_apply_force": active,
            }
            return rows, columns, ranges, [c.getName() for c in coord_list], facts

        rows, columns, ranges, coord_names, facts = run(spec["integrator"], spec["accuracy"])
        first_outside = None
        for row in rows:
            for index, cname in enumerate(coord_names):
                low, high = ranges[cname]
                if row[1 + index] < low - 1e-12 or row[1 + index] > high + 1e-12:
                    first_outside = row[0]
                    break
            if first_outside is not None:
                break
        expected_rows = int(round(duration / spec["sample_interval_s"])) + 1
        stopped_early = len(rows) < expected_rows
        name = f"f_forward_{scenario['id']}.csv"
        notes = None
        if stopped_early:
            notes = (f"Stopped early: a coordinate left its range after t = {rows[-1][0]} s, so the file holds "
                     f"{len(rows)} of {expected_rows} samples; the first out-of-range sample is not written.")
        out.write_csv(
            name, columns, rows, "forward dynamics with fixed excitations: " + scenario["description"],
            ["Model built from the .osim (plus the profile's model edits and muscle variant); optional point mass: "
             "Body(mass, zero inertia) + WeldJoint to the named body; optional Muscle.set_appliesForce(False) "
             "(then also ignore_tendon_compliance and ignore_activation_dynamics true, so the disabled muscles "
             "add no state variables), set_ignore_tendon_compliance(True), set_ignore_activation_dynamics(True) "
             "before Model.initSystem()",
             "Coordinate.setValue / setSpeedValue(0) / setLocked(state, True) for the scenario posture",
             "Muscle.setActivation(state, initial_activation) unless activation dynamics are ignored; "
             "excitations through Muscle.setControls + Model.setDefaultControls (no Controller)",
             "Model.equilibrateMuscles(state) -> initial fibre state (static, zero speed)",
             "Manager(model); setIntegratorMethod; setIntegratorAccuracy; initialize(state); "
             "integrate(t_k) for every sample time",
             "Model.realizeDynamics(state); Coordinate.getValue/getSpeedValue; Muscle.getExcitation, getActivation, "
             "getFiberLength, getTendonForce, getFiberVelocity, getLength, getLengtheningSpeed",
             "generalized force per muscle and coordinate: Muscle.computeMomentArm(state, coordinate) * "
             "Muscle.getTendonForce(state)"],
            notes=notes)
        runs[name] = dict(
            facts,
            scenario=scenario,
            muscle_model_variant=spec.get("variant", "as_published"),
            integrator=spec["integrator"], accuracy=spec["accuracy"],
            sample_interval_s=spec["sample_interval_s"], requested_duration_s=duration,
            last_sample_time_s=rows[-1][0], stopped_early_because_a_coordinate_left_its_range=stopped_early,
            initial_activation=(None if (not facts["muscles_apply_force"]
                                         or scenario.get("ignore_activation_dynamics"))
                                else spec["initial_activation"]),
            activation_source=(
                "muscles apply no force" if not facts["muscles_apply_force"]
                else "ignore_activation_dynamics is true: activation equals the constant control listed under "
                     "scenario.excitations at all times" if scenario.get("ignore_activation_dynamics")
                else "the muscle class's activation dynamics integrate the constant excitations listed under "
                     "scenario.excitations ('default' applies to every muscle not named); activations start at "
                     "initial_activation, set with Muscle.setActivation"),
            tendon=("rigid (ignore_tendon_compliance true)" if scenario.get("rigid_tendon") else "compliant"),
            initial_state="row 0 of the file: coordinates as listed in the scenario, all speeds zero, "
                          "fibre state from Model.equilibrateMuscles at that posture",
            coordinate_ranges={k: list(v) for k, v in ranges.items()},
            first_time_outside_coordinate_range_s=first_outside)
        checks[name] = {
            "max_abs_difference_from_comparison_runs": [
                dict(other, **max_abs_column_difference(
                    rows, run(other["integrator"], other["accuracy"])[0], columns,
                    {"coordinates_and_speeds": tuple(n + "_" for n in coord_names),
                     "activations": "activation_", "fiber_lengths_m": "fiber_length_m_",
                     "tendon_forces_N": "tendon_force_N_", "generalized_forces_Nm": "generalized_force_"}))
                for other in spec["comparisons"]],
        }
    ctx["self_checks"]["f_forward"] = checks
    ctx["runs"] = runs


# --------------------------------------------------------------------------
# part g: model facts
# --------------------------------------------------------------------------

def property_value(prop, depth):
    helper = osim.PropertyHelper
    kind = prop.getTypeName()
    count = prop.size()
    if prop.isObjectProperty():
        values = [dump_object(prop.getValueAsObject(i), depth + 1) for i in range(count)]
    elif kind == "double":
        values = [helper.getValueDouble(prop, i) for i in range(count)]
    elif kind == "int":
        values = [helper.getValueInt(prop, i) for i in range(count)]
    elif kind == "bool":
        values = [helper.getValueBool(prop, i) for i in range(count)]
    elif kind == "string":
        values = [helper.getValueString(prop, i) for i in range(count)]
    elif kind == "Vec3" and count == 1:
        return [helper.getValueVec3(prop, k) for k in range(3)]
    elif kind == "Vec6" and count == 1:
        return [helper.getValueVec6(prop, k) for k in range(6)]
    else:
        return {"type": kind, "text": prop.toString()}
    if prop.isListProperty() or count != 1:
        return values
    return values[0]


def dump_object(obj, depth=0):
    """Every serialised property of an OpenSim object, recursively, at full precision."""
    result = {"class": obj.getConcreteClassName(), "name": obj.getName()}
    if depth > 12:
        return result
    properties = {}
    for i in range(obj.getNumProperties()):
        prop = obj.getPropertyByIndex(i)
        name = prop.getName()
        if name in DISPLAY_ONLY_PROPERTIES or name == "components" and prop.size() == 0:
            continue
        properties[name] = property_value(prop, depth)
    result["properties"] = properties
    return result


def frame_facts(frame):
    facts = {"name": frame.getName(), "class": frame.getConcreteClassName(),
             "base_frame": frame.findBaseFrame().getName()}
    offset = osim.PhysicalOffsetFrame.safeDownCast(frame)
    if offset is not None:
        facts["parent_frame"] = offset.getParentFrame().getName()
        facts["translation_in_parent_m"] = vec3(offset.get_translation())
        facts["orientation_in_parent_xyz_body_fixed_rad"] = vec3(offset.get_orientation())
    else:
        facts["parent_frame"] = frame.getName()
        facts["translation_in_parent_m"] = [0.0, 0.0, 0.0]
        facts["orientation_in_parent_xyz_body_fixed_rad"] = [0.0, 0.0, 0.0]
    return facts


def part_g(ctx):
    out = ctx["out"]
    model = build_model(ctx["model_path"], ctx["profile"].get("facts_variant", "as_published"))
    state = model.initSystem()
    facts = {
        "model": {
            "name": model.getName(),
            "credits": model.get_credits(),
            "publications": model.get_publications(),
            "length_units": model.get_length_units(),
            "force_units": model.get_force_units(),
            "gravity_m_per_s2": vec3(model.getGravity()),
        },
        "bodies": [], "joints": [], "coordinates": [], "constraints": [], "muscles": [],
        "other_forces": [], "markers": [],
    }
    bodies = model.getBodySet()
    for i in range(bodies.getSize()):
        body = bodies.get(i)
        inertia = body.getInertia()
        moments, products = inertia.getMoments(), inertia.getProducts()
        wraps = []
        wrap_set = body.getWrapObjectSet()
        for k in range(wrap_set.getSize()):
            wrap = wrap_set.get(k)
            dumped = dump_object(wrap)
            wraps.append({"name": wrap.getName(), "class": wrap.getConcreteClassName(), "body": body.getName(),
                          "properties": dumped["properties"]})
        facts["bodies"].append({
            "name": body.getName(),
            "mass_kg": body.getMass(),
            "mass_center_in_body_m": vec3(body.getMassCenter()),
            "inertia_about_mass_center_kg_m2": {
                "xx": moments.get(0), "yy": moments.get(1), "zz": moments.get(2),
                "xy": products.get(0), "xz": products.get(1), "yz": products.get(2)},
            "wrap_objects": wraps,
        })
    joints = model.getJointSet()
    for i in range(joints.getSize()):
        joint = joints.get(i)
        entry = {
            "name": joint.getName(), "class": joint.getConcreteClassName(),
            "parent_frame": frame_facts(joint.getParentFrame()),
            "child_frame": frame_facts(joint.getChildFrame()),
            "coordinates": [joint.get_coordinates(k).getName() for k in range(joint.numCoordinates())],
        }
        custom = osim.CustomJoint.safeDownCast(joint)
        if custom is not None:
            transform = custom.getSpatialTransform()
            axes = []
            for k in range(6):
                axis = transform.getTransformAxis(k)
                names = axis.getCoordinateNamesInArray()
                axes.append({"name": axis.getName(),
                             "kind": "rotation" if k < 3 else "translation",
                             "axis": vec3(axis.getAxis()),
                             "coordinates": [names.get(q) for q in range(names.getSize())],
                             "function": dump_object(axis.getFunction())})
            entry["spatial_transform_axes"] = axes
        else:
            dumped = dump_object(joint)["properties"]
            entry["properties"] = {k: v for k, v in dumped.items() if k not in ("frames", "coordinates")}
        facts["joints"].append(entry)
    coords = model.getCoordinateSet()
    for i in range(coords.getSize()):
        coord = coords.get(i)
        facts["coordinates"].append({
            "name": coord.getName(), "joint": coord.getJoint().getName(), "units": coordinate_units(coord),
            "default_value": coord.getDefaultValue(), "default_speed": coord.getDefaultSpeedValue(),
            "range": [coord.getRangeMin(), coord.getRangeMax()],
            "clamped": coord.getDefaultClamped(), "locked": coord.getDefaultLocked(),
            "prescribed": coord.get_prescribed(),
            "is_dependent_on_other_coordinates": coord.isDependent(state),
        })
    constraints = model.getConstraintSet()
    for i in range(constraints.getSize()):
        facts["constraints"].append(dump_object(constraints.get(i)))
    forces = model.getForceSet()
    for i in range(forces.getSize()):
        force = forces.get(i)
        muscle = osim.Muscle.safeDownCast(force)
        if muscle is None:
            facts["other_forces"].append(dump_object(force))
            continue
        muscle = concrete(muscle)
        dumped = dump_object(muscle)["properties"]
        path = dumped.pop("path", None) or dumped.pop("GeometryPath", None)
        entry = {"name": muscle.getName(), "class": muscle.getConcreteClassName(), "parameters": dumped,
                 "path_points": [], "path_wraps": []}
        if path is not None and "PathPointSet" in path.get("properties", {}):
            geometry = muscle.getGeometryPath()
            points = geometry.getPathPointSet()
            dumped_points = path["properties"]["PathPointSet"]["properties"]["objects"]
            for k in range(points.getSize()):
                point = points.get(k)
                props = dict(dumped_points[k]["properties"])
                entry["path_points"].append({
                    "name": point.getName(), "class": point.getConcreteClassName(),
                    "body": point.getBodyName(),
                    "location_in_body_at_default_pose_m": vec3(point.getLocation(state)),
                    "properties": props,
                })
            wraps = geometry.getWrapSet()
            for k in range(wraps.getSize()):
                wrap = wraps.get(k)
                entry["path_wraps"].append({
                    "name": wrap.getName(), "wrap_object": wrap.getWrapObjectName(),
                    "wrap_object_body": wrap.getWrapObject().getFrame().getName(),
                    "method": wrap.getMethodName(),
                    "range": [wrap.getStartPoint(), wrap.getEndPoint()],
                })
        else:
            entry["path"] = path
        facts["muscles"].append(entry)
    markers = model.getMarkerSet()
    for i in range(markers.getSize()):
        marker = markers.get(i)
        facts["markers"].append({"name": marker.getName(), "frame": marker.getParentFrameName(),
                                 "location_m": vec3(marker.get_location())})
    out.write_json(
        "g_model_facts.json", facts,
        "bodies, joints, coordinates, constraints, wrap objects, path points and muscle parameters",
        ["Body.getMass, getMassCenter, getInertia().getMoments()/getProducts() (about the mass centre, body axes)",
         "Joint.getParentFrame/getChildFrame; PhysicalOffsetFrame.get_translation/get_orientation",
         "CustomJoint.getSpatialTransform().getTransformAxis(k): getAxis, getCoordinateNamesInArray, getFunction",
         "Coordinate.getDefaultValue, getRangeMin/Max, getDefaultLocked, getDefaultClamped, isDependent(state)",
         "Body.getWrapObjectSet(); GeometryPath.getPathPointSet(), getWrapSet(); "
         "AbstractPathPoint.getLocation(state), getBodyName",
         "every serialised property of each object: Object.getPropertyByIndex + PropertyHelper.getValue*"],
        notes=("Display-only properties (Appearance, attached geometry, frame geometry) are omitted. Angles in "
               "radians, lengths in metres. Orientations are body-fixed X-Y-Z Euler angles as stored by OpenSim."
               + (" These are the facts of the DERIVED model (model edits "
                  + json.dumps(MODEL_SETTINGS["edits"], sort_keys=True) + ", muscle variant "
                  + ctx["profile"].get("facts_variant", "as_published") + "), not of the published file."
                  if MODEL_SETTINGS["edits"] or ctx["profile"].get("facts_variant", "as_published") != "as_published"
                  else "")),
        entries={"bodies": len(facts["bodies"]), "joints": len(facts["joints"]),
                 "coordinates": len(facts["coordinates"]), "constraints": len(facts["constraints"]),
                 "muscles": len(facts["muscles"]), "other_forces": len(facts["other_forces"]),
                 "markers": len(facts["markers"]),
                 "wrap_objects": sum(len(b["wrap_objects"]) for b in facts["bodies"]),
                 "path_points": sum(len(m["path_points"]) for m in facts["muscles"])})


# --------------------------------------------------------------------------
# extra checks and derived models
# --------------------------------------------------------------------------

def generalized_force_check(ctx):
    """Sum of moment arm * tendon force against M * udot in a zero-gravity copy of the model.

    Only meaningful for a model without constraints, where the muscles are the only
    source of generalized force once gravity is removed.
    """
    model = build_model(ctx["model_path"], ctx["variants"][0], unlock=ctx["posed"])
    if model.getConstraintSet().getSize() > 0:
        return {"skipped": "model has constraints"}
    model.setGravity(osim.Vec3(0))
    state = model.initSystem()
    muscles = muscle_list(model)
    coords = model.getCoordinateSet()
    if state.getNU() != coords.getSize():
        return {"skipped": "coordinates and mobilities are not one-to-one"}
    worst = 0.0
    samples = 0
    for a, values in ((0.5, (10.0, 30.0)), (1.0, (60.0, 90.0)), (0.2, (-20.0, 120.0))):
        posture = {}
        for i in range(coords.getSize()):
            posture[coords.get(i).getName()] = values[i % len(values)]
        set_posture(model, state, posture)
        for muscle in muscles:
            muscle.setActivation(state, a)
        model.equilibrateMuscles(state)
        model.realizeAcceleration(state)
        tau = osim.Vector(state.getNU(), 0.0)
        model.getMatterSubsystem().multiplyByM(state, state.getUDot(), tau)
        for i in range(coords.getSize()):
            coord = coords.get(i)
            summed = sum(m.computeMomentArm(state, coord) * m.getTendonForce(state) for m in muscles)
            worst = max(worst, abs(summed - tau.get(i)))
            samples += 1
    return {"max_abs_difference_Nm": worst, "samples": samples,
            "meaning": "sum over muscles of computeMomentArm * getTendonForce, against the generalized force "
                       "M*udot from Model.realizeAcceleration with gravity set to zero"}


def write_derived_models(ctx):
    """Save every model that differs from the input file, so its parameters can be inspected."""
    out = ctx["out"]
    edits = MODEL_SETTINGS["edits"]
    written = []
    for variant in ctx["variants"]:
        if variant == "as_published" and not edits:
            continue
        model = build_model(ctx["model_path"], variant)
        model.initSystem()
        suffix = "" if variant == "as_published" else "_" + variant
        name = f"models/{ctx['profile']['name']}{suffix}.osim"
        (out.dir / "models").mkdir(exist_ok=True)
        model.printToXML(str(out.dir / name))
        steps = ["Model(path)"]
        if edits.get("remove_wrapping"):
            steps.append("every PathWrap removed from every muscle path (GeometryPath.updWrapSet().clearAndDestroy()) "
                         "and every wrap object removed from ground and every body "
                         "(upd_WrapObjectSet().clearAndDestroy()); Model.finalizeFromProperties()")
        if variant != "as_published":
            extra = MODEL_SETTINGS["variant_properties"].get(variant, {})
            steps.append("for each muscle: new " + VARIANT_CLASS[variant] + " with max_isometric_force, "
                         "optimal_fiber_length, tendon_slack_length, pennation_angle_at_optimal, "
                         "max_contraction_velocity, min_control, max_control and path copied"
                         + (", and set explicitly: " + json.dumps(extra, sort_keys=True) if extra else "")
                         + "; ForceSet.remove(old); Model.addForce(new); Model.finalizeConnections()")
        steps.append("Model.printToXML")
        out.note_file(name, "derived model used for these fixtures (not the published file)", steps,
                      notes="Derived in memory from the input model; the input file is not changed. Properties "
                            "not listed keep the class default of this OpenSim build. The input model's credits "
                            "and licence statement are carried inside the file.")
        written.append((name, steps))
    if written:
        lines = ["Derived models", "==============", "",
                 "The .osim files in this folder are NOT published models. They were derived in memory from",
                 rel(ctx["model_path"]) + " by " + rel(SCRIPT_PATH) + " and saved so that every",
                 "parameter behind the fixtures can be inspected. The input file was not changed.", ""]
        for name, steps in written:
            lines.append(name.split("/", 1)[1])
            lines += ["  - " + step for step in steps]
            lines.append("")
        (out.dir / "models" / "DERIVED.txt").write_text("\n".join(lines))
        out.note_file("models/DERIVED.txt", "note that the models in this folder are derived", [])


# --------------------------------------------------------------------------
# metadata and entry point
# --------------------------------------------------------------------------

def conda_package_record():
    meta_dir = Path(sys.prefix) / "conda-meta"
    for path in sorted(meta_dir.glob("opensim-*.json")):
        with open(path) as handle:
            data = json.load(handle)
        return {k: data.get(k) for k in ("name", "version", "build", "build_number", "channel", "sha256",
                                         "md5", "license")}
    return None


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--profile", default=str(DEFAULT_PROFILE), help="profile JSON (default: profiles/arm26.json)")
    parser.add_argument("--parts", default=None, help="comma-separated subset of the profile's parts")
    args = parser.parse_args(argv)

    osim.Logger.setLevelString("error")
    profile_path = Path(args.profile).resolve()
    with open(profile_path) as handle:
        profile = json.load(handle)
    model_path = (REPO_ROOT / profile["model"]).resolve()
    MODEL_SETTINGS["edits"] = profile.get("model_edits", {})
    MODEL_SETTINGS["variant_properties"] = profile.get("variant_properties", {})
    neutral = profile["neutral_posture_deg"]
    needed = set(profile.get("moment_arm_coordinates", []))
    needed.update(sweep["coordinate"] for sweep in profile.get("geometry_sweeps", []))
    missing = sorted(needed - set(neutral))
    if missing:
        raise SystemExit(f"profile error: neutral_posture_deg must name every analysed coordinate; missing {missing}")
    out = Output(REPO_ROOT / profile["out_dir"])
    parts = profile["parts"] if args.parts is None else [p for p in args.parts.split(",") if p]
    variants = [v for v in profile.get("muscle_model_variants", ["as_published"])]
    problems = []
    available = []
    for variant in variants:
        if variant != "as_published" and not hasattr(osim, VARIANT_CLASS[variant]):
            problems.append(f"{VARIANT_CLASS[variant]} is not provided by this OpenSim build; variant skipped")
            continue
        available.append(variant)
    ctx = {
        "profile": profile, "model_path": model_path, "out": out, "variants": available,
        "labels": {v: variant_label(model_path, v) for v in available},
        "tendon_modes": {v: tendon_modes(model_path, v) for v in available},
        "posed": sorted(neutral),
        "self_checks": {},
        "runs": {},
    }
    lock_probe = osim.Model(str(model_path))  # kept alive while its coordinate set is read
    probe_coords = lock_probe.getCoordinateSet()
    default_locked = [probe_coords.get(i).getName() for i in range(probe_coords.getSize())
                      if probe_coords.get(i).getDefaultLocked()]
    locks_removed = [name for name in ctx["posed"] if name in default_locked]
    for variant in available:
        if ctx["tendon_modes"][variant] == ["compliant_tendon"]:
            problems.append(
                f"variant {variant}: no rigid-tendon files are written for "
                f"{sorted(muscle_classes(model_path, variant))} (ignore_tendon_compliance is only relied on "
                "for Millard2012EquilibriumMuscle and DeGrooteFregly2016Muscle)")
        if "rigid_tendon_assembled" in ctx["tendon_modes"][variant]:
            problems.append(
                "Thelen2003Muscle: Model.initSystem() fails with 'ignore_tendon_compliance flag is not currently "
                "implemented', so the rigid-tendon files for this class are assembled from public calls "
                "(suffix rigid_tendon_assembled) instead of read from a rigid-tendon state")

    if "a" in parts:
        progress("part a: geometry")
        part_a(ctx)
    for letter, function in (("b", part_b), ("c", part_c), ("d", part_d), ("e", part_e)):
        if letter in parts:
            for variant in available:
                progress(f"part {letter}: {ctx['labels'][variant]}")
                function(ctx, variant)
    if "f" in parts:
        part_f(ctx)
    if "g" in parts:
        progress("part g: model facts")
        part_g(ctx)
    write_derived_models(ctx)
    if profile.get("generalized_force_check", False) and ("c" in parts or "d" in parts):
        ctx["self_checks"]["generalized_force"] = generalized_force_check(ctx)

    probe = osim.Model(str(model_path))
    metadata = {
        "schema": METADATA_SCHEMA,
        "generated_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "generator": {
            "script": rel(SCRIPT_PATH), "script_sha256": sha256_file(SCRIPT_PATH),
            "profile": rel(profile_path), "profile_sha256": sha256_file(profile_path),
            "parts_run": parts,
        },
        "opensim": {
            "version": osim.GetVersion(), "version_and_date": osim.GetVersionAndDate(),
            "conda_package": conda_package_record(),
            "python": platform.python_version(), "platform": platform.platform(),
        },
        "model": {
            "path": rel(model_path), "sha256": sha256_file(model_path), "name": probe.getName(),
            "credits": probe.get_credits(), "publications": probe.get_publications(),
            "muscle_classes": sorted({m.getConcreteClassName() for m in muscle_list(probe)}),
            "gravity_m_per_s2": vec3(probe.getGravity()),
            "edits_applied_in_memory": MODEL_SETTINGS["edits"],
            "licence": profile.get("model_licence",
                                   "not recorded in the profile; see the model's own files before reusing"),
        },
        "settings": profile,
        "muscle_model_variants": {v: {"file_label": ctx["labels"][v], "tendon_modes": ctx["tendon_modes"][v]}
                                  for v in available},
        "coordinate_locks": {
            "locked_by_default_in_model": default_locked,
            "default_lock_removed_for_these_fixtures": locks_removed,
            "note": "Parts a, c and d move the coordinates named in neutral_posture_deg, so their default "
                    "locks are removed before Model.initSystem(). Part g reports the model as published.",
        },
        "conventions": {
            "units": "SI: metres, radians, seconds, newtons, newton metres; columns ending _deg are degrees",
            "moment_arm_sign": "positive when muscle tension tends to increase the coordinate",
            "moment": "moment arm * tendon force",
            "normalised_fiber_velocity": "fibre velocity / (max_contraction_velocity * optimal_fiber_length); "
                                         "negative is shortening",
            "tendon_strain": "(tendon length - tendon slack length) / tendon slack length",
            "numbers": "floats are written with Python repr(), which round-trips IEEE-754 doubles",
        },
        "files": out.files,
        "forward_dynamics_runs": ctx["runs"],
        "self_checks": ctx["self_checks"],
        "problems": problems,
    }
    with open(out.dir / "metadata.json", "w") as handle:
        json.dump(json_safe(metadata), handle, indent=1, allow_nan=False)
        handle.write("\n")

    print(f"wrote {len(out.files)} files to {rel(out.dir)}")
    for record in out.files:
        size = record.get("rows", record.get("entries", ""))
        print(f"  {record['file']:<70} {size}")
    for problem in problems:
        print("note:", problem)
    return 0


if __name__ == "__main__":
    sys.exit(main())

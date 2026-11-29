# OpenSim oracle tooling

## Purpose

OpenSim is an independent reference implementation for the simulator's muscle, tendon, path-geometry and multibody code. The scripts here drive a locally installed OpenSim and write reference outputs ("fixtures") that tests compare against. OpenSim is a test-data generator only: nothing in the simulator, its build, or its tests at run time imports it.

## Responsibility

Owned here:

- the recipe for the local OpenSim environment (`.tools/`, git-ignored) and its pinned package list (`opensim-env.explicit.txt`);
- `opensim_arm26.py`, which turns a profile (`profiles/*.json`) into fixtures plus a `metadata.json` sidecar;
- `verify_opensim_env.py`, which checks the environment against the pinned version.

Not owned here: the fixtures themselves once promoted out of `reference/_staging/opensim/`, the tolerances tests apply to them, and the model files (each keeps its own licence; see `reference/_staging/opensim/models/*/SOURCE.txt`).

## Invariants

- A fixture directory is reproducible from three inputs: the OpenSim build, the model file and the profile. `metadata.json` records all three by hash, plus the SHA-256 of the script.
- Fixture CSVs are byte-identical between runs on the same machine (checked by running twice). Only `generated_utc` in `metadata.json` changes.
- Every value in a fixture comes from an OpenSim call named in `metadata.json` (`files[].opensim_api`). Where this script combines OpenSim values itself, the file name or column description says so (`rigid_tendon_assembled`, `minus_dlength_d_*`, `generalized_force_*`).
- The published model files are never edited. Variants (other muscle classes, no wrapping, an added point mass) are built in memory, and any saved copy goes under the fixture directory's `models/` with a `DERIVED.txt` note.
- Nothing is written outside the repository. The micromamba calls below set `HOME` to a folder inside `.tools/`, because micromamba otherwise records the environment in `~/.conda/environments.txt`.

## Entry points

| Command | What it does |
| --- | --- |
| `.tools/opensim-env/bin/python -I tools/oracles/verify_opensim_env.py` | Imports OpenSim, loads Arm26, prints coordinates and muscles, fails if the version or model differs from the pinned ones |
| `.tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py` | Arm26 fixtures (profile `profiles/arm26.json`) into `reference/_staging/opensim/arm26/` |
| `... opensim_arm26.py --profile tools/oracles/profiles/<name>.json` | Fixtures for another profile |
| `... opensim_arm26.py --parts a,g` | Only some parts of the profile |

`-I` runs Python in isolated mode, so nothing in the working directory or the user site can shadow a module while downloaded model files are being read.

## Recreate the environment

Linux x86_64. Run from the repository root. No root rights, no conda installation and no shell-profile change are needed; everything lands in `.tools/` (about 1.2 GB, of which 0.9 GB is the package cache and can be deleted afterwards).

```bash
mkdir -p .tools/micromamba .tools/mamba-root .tools/home

# 1. micromamba 2.10.0, a single static binary
curl -Ls https://micro.mamba.pm/api/micromamba/linux-64/2.10.0 -o .tools/micromamba/micromamba.tar.bz2
echo "9a97976244929bbae28fb1fae504e74a3e7e6d1932870e3a03321f01b7fbd07b  .tools/micromamba/micromamba.tar.bz2" | sha256sum -c
tar -xjf .tools/micromamba/micromamba.tar.bz2 -C .tools/micromamba bin/micromamba

# 2. the environment, from the pinned package list (37 packages, each with its MD5)
export MAMBA_ROOT_PREFIX="$PWD/.tools/mamba-root" CONDA_PKGS_DIRS="$PWD/.tools/mamba-root/pkgs"
HOME="$PWD/.tools/home" .tools/micromamba/bin/micromamba create --no-rc -y \
    -p "$PWD/.tools/opensim-env" --file tools/oracles/opensim-env.explicit.txt

# 3. check it
.tools/opensim-env/bin/python -I tools/oracles/verify_opensim_env.py
```

The pinned list was produced by solving this request and exporting the result, which is also how to move to a newer OpenSim:

```bash
HOME="$PWD/.tools/home" .tools/micromamba/bin/micromamba create --no-rc -y \
    -p "$PWD/.tools/opensim-env" --override-channels -c opensim-org -c conda-forge \
    "python=3.12" "opensim=4.6=py312np24" "numpy=2.4"
HOME="$PWD/.tools/home" .tools/micromamba/bin/micromamba env export --no-rc \
    -p "$PWD/.tools/opensim-env" --explicit --md5 > tools/oracles/opensim-env.explicit.txt
```

What is installed:

| Item | Value |
| --- | --- |
| OpenSim | `opensim 4.6`, build `py312np24` (build number 1), channel `opensim-org`, SHA-256 `8cb2774bb199fda8e2fe5b90dc15459ea9a7cdc95009938ddbd6a4f4dd2cd3fc` |
| `opensim.GetVersionAndDate()` | `version 4.6-2026-03-27-4e5ffda9c, build date 19:17:38 Apr 13 2026` (opensim-core commit `4e5ffda9cea582597c1c21cc21570b5993753f89`) |
| Python / NumPy | 3.12.16 / 2.4.6 (conda-forge) |
| micromamba | 2.10.0 |

The environment path contains a space on this machine. Calling `bin/python` directly works; conda entry-point scripts with shebang lines (`pip`, `opensim-cmd` wrappers) may not, and are not used.

## Generate the fixtures

```bash
.tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py                                                   # about 1 min
.tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py --profile tools/oracles/profiles/arm26_nowrap.json
.tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py --profile tools/oracles/profiles/thoracoscapular_seth2019.json
.tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py --profile tools/oracles/profiles/das3.json
.tools/opensim-env/bin/python -I tools/oracles/opensim_arm26.py --profile tools/oracles/profiles/wrist_gonzalez1997.json
```

Each run rewrites the profile's `out_dir` files and its `metadata.json`. Edit the script or a profile and the recorded hashes change, so regenerate before promoting fixtures.

## Output layout and conventions

One directory per profile under `reference/_staging/opensim/`. File names start with the part letter. `metadata.json` lists every file with its row count, SHA-256, column names, units and descriptions, and the OpenSim calls behind it. It also holds the profile verbatim (`settings`), the model's hash, gravity and licence note (`model`), every forward-dynamics run's settings (`forward_dynamics_runs`), the self-checks, and anything that did not work (`problems`).

- SI units: metres, radians, seconds, newtons, newton metres. A column ending `_deg` is in degrees (grid coordinates only).
- CSV, comma separated, one header row, no comment lines. Floats are written with Python `repr()`, which round-trips a double exactly. An empty cell means OpenSim produced no value; the `status` column says why.
- Moment arm: positive when muscle tension tends to increase the coordinate. Moment = moment arm x tendon force.
- Normalised fibre velocity = fibre velocity / (`max_contraction_velocity` x `optimal_fiber_length`); negative is shortening.
- Tendon strain = (tendon length - slack length) / slack length.
- Muscle-class labels in file names: `thelen2003`, `millard2012`, `degroote2016`, `schutte1993`. When a profile swaps the muscle class, the new muscle copies max isometric force, optimal fibre length, tendon slack length, pennation angle, max contraction velocity, control bounds and the path; everything else is the class default of this OpenSim build unless the profile's `variant_properties` sets it. The derived model is saved under `models/`.

## How each quantity is obtained

All postures are set with `Coordinate.setValue(state, value, False)` for the coordinates named in the profile, speeds zero, followed by `Model.assemble(state)`. Coordinates that a model locks by default are unlocked before `Model.initSystem()` when a part has to move them (see "OpenSim behaviours" below).

**a. Geometry** (`a_geometry_<sweep>.csv`). `Model.realizePosition(state)`, then for every muscle `Muscle.getLength(state)` and `Muscle.computeMomentArm(state, coordinate)` for each coordinate in `moment_arm_coordinates`. The extra column `minus_dlength_d_<coordinate>_m` is a central difference of `getLength` at the swept coordinate -/+ 1e-4 rad, formed by the script.

**b. Curves** (`b_curves_<class>_*.csv`), per muscle on a single-muscle bench: a new muscle of the same class with every property except the path copied, stretched between ground and a body on a `SliderJoint`, so the slider coordinate is the musculotendon length.

| Class | Active force-length, passive force-length | Force-velocity | Tendon force-strain |
| --- | --- | --- | --- |
| `Thelen2003Muscle` (curve functions are private) | compliant-tendon bench; `Muscle.setFiberLength(state, lN*lopt)`; `realizePosition`; `getActiveForceLengthMultiplier(state)`, `getPassiveForceMultiplier(state)` | `Thelen2003Muscle.calcActiveFiberForceAlongTendon(activation, fiberLength, fiberVelocity)` at lN = 1, divided by Fmax x activation x active multiplier x cos(pennation) | slider set so tendon length = slack length x (1 + strain) with the fibre at optimal length; `realizeDynamics`; `getTendonStrain(state)`, `getTendonForce(state)/Fmax` |
| `Millard2012EquilibriumMuscle` | `getActiveForceLengthCurve().calcValue(lN)`, `getFiberForceLengthCurve().calcValue(lN)` | `getForceVelocityCurve().calcValue(vN)` | `getTendonForceLengthCurve().calcValue(1 + strain)` |
| `DeGrooteFregly2016Muscle` | `calcActiveForceLengthMultiplier(lN)`, `calcPassiveForceMultiplier(lN)` | `calcForceVelocityMultiplier(vN)` | `calcTendonForceMultiplier(1 + strain)` |

Each curve is cross-checked through a second route (state getters on the bench, or for Thelen the velocity that the compliant-tendon force balance reports); the largest differences are in `metadata.json` under `self_checks.b_curves`.

**c. Isometric equilibrium** (`c_isometric_<class>_<tendon>.csv`). Every muscle gets the same activation with `Muscle.setActivation`; `Model.realizeVelocity`; `Muscle.computeEquilibrium(state)` per muscle (the loop inside `Model.equilibrateMuscles`, done per muscle so a failure is recorded against that muscle); `Model.realizeDynamics`; then `getFiberLength`, `getNormalizedFiberLength`, `getPennationAngle`, `getTendonLength`, `getTendonStrain`, `getTendonForce`, `getActiveFiberForce`, `getPassiveFiberForce`, the two `...AlongTendon` variants and `getFiberVelocity` (the equilibrium residual). Moment = `computeMomentArm` x `getTendonForce`.

- `rigid_tendon`: `set_ignore_tendon_compliance(True)` on every muscle before `initSystem`, then the same calls.
- `rigid_tendon_assembled` (Thelen only): OpenSim rejects the flag for `Thelen2003Muscle`. Fibre length and pennation come from `getPennationModel().calcFiberLength(musculotendon length, slack length)` and `calcPennationAngle`; active force along the tendon from `calcInextensibleTendonActiveFiberForce(state, activation)`; passive force from `setFiberLength` + `getPassiveForceMultiplier` x Fmax. The script adds active and passive on the tendon. Tendon length, strain and fibre velocity are slack length, 0 and 0 by construction.

**d. Maximal isometric moment** (`d_max_isometric_moment_<class>_<tendon>.csv` and `..._by_muscle.csv`). Muscles are flexors or extensors by the sign of their mean moment arm over the grid (recorded in `self_checks.d_max_moment`); muscles whose moment arm stays below 1e-9 m do not cross the joint and are left out. `max_flexion`: flexors at activation 1, the rest at `minimum_activation`; `max_extension`: the reverse. Then as part c, summed over muscles.

**e. Activation dynamics** (`e_activation_dynamics_<class>.csv`). All coordinates locked, activations set to `initial_activation`, the same excitation on every muscle through `Muscle.setControls` + `Model.setDefaultControls` (no `Controller`). `Manager` integrates to each sample time; a new `Manager` starts at each excitation change so no step straddles it. Where the class allows it the tendon is rigid, so activation is the only muscle state.

**f. Forward dynamics** (`f_forward_<scenario>.csv`). Scenario settings are in the profile and repeated per file in `metadata.json` under `forward_dynamics_runs`: locked coordinates, initial posture, excitations, optional point mass, optional flags, integrator, accuracy, gravity. Initial fibre states come from `Model.equilibrateMuscles` at the initial posture with zero speeds. The integrator (`RungeKuttaMerson`, accuracy 1e-12) is stopped at every sample time, so samples are integrator steps, not interpolations. A point mass is a `Body` with the given mass and zero inertia, welded (`WeldJoint`) to the named body at the given location in that body's frame; gravity acts on it. `generalized_force_<coordinate>_Nm_<muscle>` is `computeMomentArm` x `getTendonForce`; for a model without constraints this equals the generalized force OpenSim applies (`self_checks.generalized_force`).

**g. Model facts** (`g_model_facts.json`). `Body.getMass`, `getMassCenter`, `getInertia()` (about the mass centre, in body axes); joint frames from `PhysicalOffsetFrame.get_translation/get_orientation`; `CustomJoint.getSpatialTransform()` axes, coordinates and functions; coordinates; constraints; wrap objects per body; path points and path wraps per muscle; and every serialised property of each of these objects read with `Object.getPropertyByIndex` and `PropertyHelper.getValue*` at full precision. Display-only properties are left out.

## What the fixtures can decide

They are differential evidence: agreement shows the simulator computes what OpenSim 4.6 computes for the same model and settings. They do not show that either matches a measurement.

- Sampled domain: the grids in each profile. Nothing is claimed between or beyond grid points.
- Integration error of the reference itself: each time series is rerun with `RungeKuttaMerson` at 1e-10 and with `CPodes` at 1e-10; the largest differences are in `self_checks` (about 1e-7 rad or rad/s and 1e-4 N for Arm26). Test tolerances must be looser than these.
- Not examined: muscle paths outside the coordinate ranges, fibre lengths below the classes' clamps, scapulothoracic and clavicular moment arms, contact, ligaments, and any property of the bone geometry.

## OpenSim behaviours that affect the fixtures

- **`Thelen2003Muscle` has no rigid-tendon mode.** `Model.initSystem()` fails with "ignore_tendon_compliance flag is not currently implemented".
- **Moment arm and length derivative can disagree.** Where a path wraps, or a conditional via point switches on or off, `computeMomentArm` and the slope of `getLength` differ (Arm26 brachialis below 50 deg of elbow flexion: up to 1.5e-4 m; much more at wrap or via-point transitions in the larger models). Both columns are in the part a files; `self_checks.a_geometry` names the worst grid point. The no-wrap profile agrees to round-off.
- **Default-locked coordinates snap back.** A coordinate that is locked when the system is built is pinned by the model's assembly solver: unlocking it in the state and calling `Model.assemble` returns it to its default value without an error. The script therefore removes default locks before `initSystem()` for the coordinates it moves, and `metadata.json` lists them under `coordinate_locks`.
- **`DeGrooteFregly2016Muscle` with a compliant tendon is singular at zero activation.** Integration effectively stalls when excitation is 0. Part e therefore uses a rigid tendon for that class, and scenarios that disable muscle force also drop the muscle states.
- **Thelen force-velocity values carry about 1e-11 of solver noise**, because OpenSim inverts the curve iteratively.
- **Deprecated muscle classes** (`Schutte1993Muscle_Deprecated`, used by DAS3 and the wrist model) have no rigid-tendon mode in this script, and their equilibrium is loose: reported fibre velocity at "equilibrium" reaches 7e-2 m/s, and slack muscles can collapse to zero fibre length.
- **Python object lifetime.** A `Model` must outlive every object taken from it; a temporary model that is garbage-collected while its muscles are read crashes the interpreter.

## Adding a model

1. Put the model in its own new folder under `reference/_staging/opensim/models/<name>/` with its licence text, a `SOURCE.txt` and `SHA256SUMS`.
2. Copy a profile, set `model`, `out_dir`, `model_licence` (copied into `metadata.json`), the coordinate names, the neutral posture (every analysed coordinate must be named) and the grids. `isometric.coordinate` and `max_moment.coordinate` choose the joint for parts c and d.
3. Run with `--parts a` first and read `self_checks.a_geometry`: `largest_posture_assembly_error` must be near zero.

Optional profile keys: `model_edits` (`{"remove_wrapping": true}`), `muscle_model_variants`, `variant_properties`, `facts_variant`, and per forward-dynamics scenario `disable_muscles`, `rigid_tendon`, `ignore_activation_dynamics`, `stop_when_outside_range`, `duration_s`, `point_mass`, `remove_all_forces`.

## Licences

- **OpenSim** is under the Apache License 2.0. Read from two places: the installed conda package's metadata (`conda-meta/opensim-4.6-py312np24.json`, `"license": "Apache-2.0"`; the package ships no OpenSim licence text of its own), and `LICENSE.txt` and `NOTICE` of opensim-org/opensim-core at the build commit `4e5ffda9cea582597c1c21cc21570b5993753f89` ("Apache License, Version 2.0, January 2004"; "Copyright (c) 2005-2017 Stanford University and the Authors"). The package bundles Simbody (Apache 2.0, `simbody/share/doc/simbody/LICENSE.txt`) and Ipopt (Eclipse Public License 2.0, `ipopt/share/doc/ipopt/LICENSE`), among others. None of this is redistributed by the project: the environment is local and git-ignored.
- **Arm26** is CC BY 3.0 (statement inside the model's `<credits>` element).
- **Other models**: see `SOURCE.txt` beside each model and the report `docs/plans/accurate-arm-baseline/reports/r2-opensim-oracle.md`. A model's licence also governs fixtures that reproduce its parameters (part g in particular), so each profile carries a `model_licence` note into `metadata.json`.
- **Wrist model**: its licence is not established. `reference/_staging/opensim/.gitignore` keeps the model file and its fixture directory out of version control until that is settled.

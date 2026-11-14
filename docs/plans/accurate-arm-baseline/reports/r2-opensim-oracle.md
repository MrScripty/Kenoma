# R2 — OpenSim oracle tooling and upper-limb model sources

Date: 2026-11-13. Tooling: `tools/oracles/`. Fixtures and model files: `reference/_staging/opensim/`. Local install: `.tools/` (git-ignored). Nothing here is promoted; the plan owner reviews and promotes.

## Summary

- **OpenSim works as an oracle.** OpenSim 4.6 (official `opensim-org` conda package) runs from `.tools/opensim-env`, installed with a single-file micromamba and no system change. `tools/oracles/README.md` has copy-paste steps to rebuild it from a pinned package list.
- **Five fixture sets exist**, 91 files and 92,289 CSV rows in total, each with a `metadata.json` sidecar. All five were generated twice by the final script; every file is byte-identical between the two runs.
  - `arm26/`: parts a–g, with curves and isometric results repeated for Millard2012 and DeGrooteFregly2016 muscles.
  - `arm26-nowrap/`: the set added at the coordinator's request, Arm26 without wrapping and with DeGrooteFregly2016 muscles (parts a, c, d, f, g).
  - `thoracoscapular-seth2019/`, `das3/`, `wrist-gonzalez1997/`: parts a, c, d, g.
- **No model covering shoulder, elbow, forearm and wrist together could be obtained.** Holzbaur 2005 and MoBL-ARMS are both behind a SimTK login. MoBL-ARMS is also restricted to non-commercial use, so it cannot go into the Apache-2.0 repository. The three models that were obtained cover the limb only in pieces.
- **`Thelen2003Muscle` has no rigid-tendon mode in OpenSim.** Arm26's "rigid tendon" files for that class are assembled from public OpenSim calls and are labelled `rigid_tendon_assembled`.
- **OpenSim's moment arm and the slope of its own length curve disagree where paths wrap**: by up to 0.15 mm in Arm26's elbow sweep (brachialis, 1%), and by millimetres at wrap transitions. Both quantities are in the geometry files so a test can choose.
- **Decisions needed from the plan owner** are in section 8.

## 1. What is installed

| Item | Value |
|---|---|
| Installer | micromamba 2.10.0, `.tools/micromamba/bin/micromamba` (tarball SHA-256 `9a979762…fbd07b`) |
| Environment | `.tools/opensim-env`, 37 conda packages, 287 MB; package cache `.tools/mamba-root`, 887 MB (can be deleted) |
| OpenSim | `opensim 4.6`, build `py312np24`, build number 1, channel `opensim-org`, SHA-256 `8cb2774b…2cd3fc` |
| `opensim.GetVersionAndDate()` | `version 4.6-2026-03-27-4e5ffda9c, build date 19:17:38 Apr 13 2026` |
| Source commit | opensim-org/opensim-core `4e5ffda9cea582597c1c21cc21570b5993753f89` |
| Python, NumPy | 3.12.16, 2.4.6 (conda-forge) |
| Licence | Apache-2.0: package metadata says `Apache-2.0`; `LICENSE.txt` at the source commit is the Apache License 2.0 (SHA-256 `cfc7749b…523d30`), `NOTICE` reads "Copyright (c) 2005-2017 Stanford University and the Authors". The package ships no OpenSim licence text of its own. |

Commands that were run (from the repository root):

```bash
curl -Ls https://micro.mamba.pm/api/micromamba/linux-64/latest -o .tools/micromamba/micromamba.tar.bz2   # resolved to 2.10.0
tar -xjf .tools/micromamba/micromamba.tar.bz2 -C .tools/micromamba bin/micromamba
export MAMBA_ROOT_PREFIX="$PWD/.tools/mamba-root" CONDA_PKGS_DIRS="$PWD/.tools/mamba-root/pkgs"
.tools/micromamba/bin/micromamba create --no-rc -y -p "$PWD/.tools/opensim-env" \
    --override-channels -c opensim-org -c conda-forge "python=3.12" "opensim=4.6=py312np24" "numpy=2.4"
HOME="$PWD/.tools/home" .tools/micromamba/bin/micromamba env export --no-rc -p "$PWD/.tools/opensim-env" \
    --explicit --md5 > tools/oracles/opensim-env.explicit.txt
# the environment was then deleted and rebuilt from the pinned list, which is the documented recipe:
HOME="$PWD/.tools/home" .tools/micromamba/bin/micromamba create --no-rc -y -p "$PWD/.tools/opensim-env" \
    --file tools/oracles/opensim-env.explicit.txt
.tools/opensim-env/bin/python -I tools/oracles/verify_opensim_env.py        # prints coordinates and muscles, ends "OK"
```

The conda route worked at the first attempt, so the PyPI/`uv` fallback was not tried. The README pins the micromamba URL to `/linux-64/2.10.0`; that URL was fetched again and returns the same tarball.

**One side effect outside the repository, since undone.** The first `micromamba create` wrote `~/.conda/environments.txt` (one line, the environment path). Neither `~/.conda` nor that file existed before; both were removed again. Setting `HOME` to `.tools/home` for micromamba prevents it, and the rebuild from the pinned list confirmed nothing is written to the home directory.

## 2. Fixtures

Each directory holds the files below plus `metadata.json`, which records the OpenSim version, model SHA-256, script SHA-256 (`a698acce3fb1…`), profile SHA-256, UTC date, the profile verbatim, and per file the row count, SHA-256, columns with units, and the OpenSim calls used. Conventions (SI units, sign of moment arms, number format) are in `tools/oracles/README.md` and repeated in each `metadata.json`.

### `arm26/` — 46 files, 26,496 rows

Model `education/data/elbow-v1/sources/arm26.osim` (SHA-256 `e2224d00…3d41b9`), profile `tools/oracles/profiles/arm26.json`. `<class>` is `thelen2003` (as published), `millard2012`, `degroote2016`.

| File | Rows | Content |
|---|---|---|
| `a_geometry_elbow_sweep.csv` | 486 | elbow 0–130° step 5°, shoulder 0/45/90°, 6 muscles: length, both moment arms, −dL/dq |
| `a_geometry_shoulder_sweep.csv` | 990 | shoulder −90–180° step 5°, elbow 0/45/90° |
| `b_curves_<class>_active_force_length.csv` | 906 each | lN 0.30–1.80 step 0.01, per muscle |
| `b_curves_<class>_passive_force_length.csv` | 906 each | same grid |
| `b_curves_<class>_force_velocity.csv` | 2412 each | vN −1–+1 step 0.01 at activation 1.0 and 0.5, lN = 1 |
| `b_curves_<class>_tendon_force_strain.csv` | 1086 each | strain −0.01–0.08 step 0.0005 |
| `c_isometric_thelen2003_compliant_tendon.csv`, `c_isometric_thelen2003_rigid_tendon_assembled.csv` | 252 each | elbow 0–130° step 10°, activation 0.1/0.5/1.0, shoulder 0° |
| `c_isometric_millard2012_{compliant_tendon,rigid_tendon}.csv`, `c_isometric_degroote2016_{compliant_tendon,rigid_tendon}.csv` | 252 each | same grid |
| `d_max_isometric_moment_<class>_<tendon>.csv` (6 files) | 54 each | total flexion and extension moment, elbow 0–130° step 5° |
| `d_max_isometric_moment_<class>_<tendon>_by_muscle.csv` (6 files) | 324 each | per-muscle contributions |
| `e_activation_dynamics_<class>.csv` | 601 each | excitation 0→1 at 0 s, 1→0 at 0.3 s, 1 ms samples to 0.6 s |
| `f_forward_f0_rigid_body_pendulum.csv` … `f_forward_f6_two_dof_shoulder_free.csv` (7 files) | 501 each | 0.5 s at 1 ms; see section 4 |
| `g_model_facts.json` | — | 3 bodies, 3 joints, 2 coordinates, 6 muscles, 32 path points, 4 wrap objects, 3 markers |
| `models/arm26_millard2012.osim`, `models/arm26_degroote2016.osim`, `models/DERIVED.txt` | — | the derived models behind the variant files |

### `arm26-nowrap/` — 18 files, 6,220 rows (added at the coordinator's request)

Same model file, profile `tools/oracles/profiles/arm26_nowrap.json`. In memory: all 7 `PathWrap` entries and all 4 wrap objects removed, then every muscle replaced by a `DeGrooteFregly2016Muscle` with the same max isometric force, optimal fibre length, tendon slack length, pennation and max contraction velocity, and `activation_time_constant` 0.015 s, `deactivation_time_constant` 0.060 s, `activation_dynamics_smoothing` 0.1, `fiber_damping` 0 (these four equal the class defaults and are also set explicitly). The source `.osim` is untouched; the derived model is saved as `models/arm26_nowrap_degroote2016.osim` with `models/DERIVED.txt`.

| File | Rows | Content |
|---|---|---|
| `a_geometry_elbow_sweep.csv`, `a_geometry_shoulder_sweep.csv` | 486, 990 | same grids as `arm26/` |
| `c_isometric_degroote2016_compliant_tendon.csv`, `c_isometric_degroote2016_rigid_tendon.csv` | 252 each | same grid as `arm26/` |
| `d_max_isometric_moment_degroote2016_{compliant_tendon,rigid_tendon}.csv` | 54 each | totals |
| `d_max_isometric_moment_degroote2016_{compliant_tendon,rigid_tendon}_by_muscle.csv` | 324 each | per muscle |
| `f_forward_f0_no_muscle_force_elbow.csv` | 1001 | no muscle force, shoulder locked 0°, elbow from 60°, 1.0 s |
| `f_forward_f1_no_muscle_force_two_dof.csv` | 1001 | no muscle force, both free, from shoulder 30°, elbow 45°, 1.0 s |
| `f_forward_f2_rigid_tendon_constant_activation.csv` | 291 | **stopped at 0.290 s** (elbow left its range) |
| `f_forward_f3_rigid_tendon_activation_dynamics.csv` | 250 | **stopped at 0.249 s** |
| `f_forward_f4_compliant_tendon.csv` | 250 | **stopped at 0.249 s** |
| `f_forward_f5_compliant_tendon_two_dof.csv` | 190 | **stopped at 0.189 s** |
| `f_forward_f6_compliant_tendon_load_2kg.csv` | 501 | full 0.5 s |
| `g_model_facts.json` | — | facts of the derived model: 0 wrap objects, 6 DeGrooteFregly2016 muscles |
| `models/arm26_nowrap_degroote2016.osim`, `models/DERIVED.txt` | — | derived model and note |

Without wrapping, `computeMomentArm` and −dL/dq agree to 2.6e-10 m over both sweeps.

### `thoracoscapular-seth2019/` — 11 files, 10,959 rows

Seth et al. 2019, 17 coordinates, 33 `Millard2012EquilibriumMuscle`. Neutral posture: thorax, clavicle and scapula coordinates at the model defaults; `plane_elv`, `shoulder_elv`, `axial_rot`, `elbow_flexion`, `pro_sup` at 0. Moment arms about those five coordinates.

| File | Rows |
|---|---|
| `a_geometry_elbow_sweep.csv` (elbow 0–130° step 5°, shoulder elevation 0/45/90°) | 2673 |
| `a_geometry_shoulder_elevation_sweep.csv` (0–145° step 5°, plane of elevation 0/30/90°) | 2970 |
| `a_geometry_axial_rotation_sweep.csv` (−60–60° step 10°, elevation 30/90°) | 858 |
| `a_geometry_forearm_rotation_sweep.csv` (−90–90° step 10°, elbow 0/90°) | 1254 |
| `c_isometric_millard2012_compliant_tendon.csv`, `c_isometric_millard2012_rigid_tendon.csv` | 1386 each |
| `d_max_isometric_moment_millard2012_{compliant_tendon,rigid_tendon}.csv` | 54 each |
| `d_max_isometric_moment_millard2012_{compliant_tendon,rigid_tendon}_by_muscle.csv` | 162 each |
| `g_model_facts.json` (7 bodies, 7 joints, 17 coordinates, 1 constraint, 33 muscles, 78 path points, 10 wrap objects) | — |

### `das3/` — 8 files, 39,856 rows

DAS3 OpenSim 4.0 port, 11 coordinates, 138 `Schutte1993Muscle_Deprecated` elements. Neutral posture: the model's default values for every coordinate. The model's elbow range starts at 5°, so the grids start at 5° or 10°.

| File | Rows |
|---|---|
| `a_geometry_elbow_sweep.csv` (`EL_x` 5–130° step 5°, `GH_z` 0/45/80°) | 10764 |
| `a_geometry_shoulder_elevation_sweep.csv` (`GH_z` −30–80° step 5°, `EL_x` 5/45/90°) | 9522 |
| `a_geometry_axial_rotation_sweep.csv` (`GH_yy` −90–30° step 10°, `GH_z` 0/45°) | 3588 |
| `a_geometry_forearm_rotation_sweep.csv` (`PS_y` 5–160° step 5°, `EL_x` 5/90°) | 8832 |
| `c_isometric_schutte1993_compliant_tendon.csv` (`EL_x` 10–130° step 10°) | 5382 |
| `d_max_isometric_moment_schutte1993_compliant_tendon.csv` | 52 |
| `d_max_isometric_moment_schutte1993_compliant_tendon_by_muscle.csv` | 1716 |
| `g_model_facts.json` (13 bodies, 13 joints, 11 coordinates, 138 muscles, 281 path points, 12 wrap objects) | — |

### `wrist-gonzalez1997/` — 8 files, 8,758 rows (git-ignored, licence not established)

OpenSim wrist model, 14 coordinates (4 driven by coupler constraints), 25 `Schutte1993Muscle_Deprecated`. Neutral posture: all coordinates 0. Parts c and d are taken about wrist `flexion`, not the elbow, because this is a forearm and wrist model.

| File | Rows |
|---|---|
| `a_geometry_wrist_flexion_sweep.csv` (−70–70° step 5°, deviation −15/0/25°) | 2175 |
| `a_geometry_wrist_deviation_sweep.csv` (−25–35° step 5°, flexion −35/0/35°) | 975 |
| `a_geometry_forearm_rotation_sweep.csv` (−90–90° step 10°, elbow 0/90°) | 950 |
| `a_geometry_elbow_sweep.csv` (0–130° step 5°, pro/supination −45/0/45°) | 2025 |
| `c_isometric_schutte1993_compliant_tendon.csv` (wrist flexion −70–70° step 10°) | 1125 |
| `d_max_isometric_moment_schutte1993_compliant_tendon.csv` | 58 |
| `d_max_isometric_moment_schutte1993_compliant_tendon_by_muscle.csv` | 1450 |
| `g_model_facts.json` (28 bodies, 28 joints, 14 coordinates, 4 constraints, 25 muscles, 210 path points) | — |

## 3. OpenSim calls behind each quantity

Postures: `Coordinate.setValue(state, value, False)` for the named coordinates, speeds zero, then `Model.assemble(state)`.

| Part | Quantity | Calls |
|---|---|---|
| a | musculotendon length | `Model.realizePosition(state)`; `Muscle.getLength(state)` |
| a | moment arm | `Muscle.computeMomentArm(state, coordinate)` |
| a | −dL/dq column | central difference of `getLength` at ±1e-4 rad, formed by the script |
| b | Thelen active and passive curves | single-muscle bench, compliant tendon; `Muscle.setFiberLength(state, lN·lopt)`; `realizePosition`; `getActiveForceLengthMultiplier(state)`, `getPassiveForceMultiplier(state)` |
| b | Thelen force–velocity | `Thelen2003Muscle.calcActiveFiberForceAlongTendon(a, fiberLength, fiberVelocity)` ÷ (Fmax · a · active multiplier · cos pennation) |
| b | Thelen tendon | bench slider set for the requested strain; `realizeDynamics`; `getTendonStrain(state)`, `getTendonForce(state)/Fmax` |
| b | Millard curves | `getActiveForceLengthCurve().calcValue`, `getFiberForceLengthCurve().calcValue`, `getForceVelocityCurve().calcValue`, `getTendonForceLengthCurve().calcValue` |
| b | DeGroote–Fregly curves | `calcActiveForceLengthMultiplier`, `calcPassiveForceMultiplier`, `calcForceVelocityMultiplier`, `calcTendonForceMultiplier` |
| c, d | equilibrium | `Muscle.setActivation`; `Model.realizeVelocity`; `Muscle.computeEquilibrium(state)` per muscle; `Model.realizeDynamics` |
| c, d | reported values | `getFiberLength`, `getNormalizedFiberLength`, `getPennationAngle`, `getTendonLength`, `getTendonStrain`, `getTendonForce`, `getActiveFiberForce`, `getPassiveFiberForce`, `getActiveFiberForceAlongTendon`, `getPassiveFiberForceAlongTendon`, `getFiberVelocity`; moment = `computeMomentArm` × `getTendonForce` |
| c, d | rigid tendon (Millard, DeGroote–Fregly) | `set_ignore_tendon_compliance(True)` before `initSystem`, then as above |
| c, d | rigid tendon, Thelen (assembled) | `getPennationModel().calcFiberLength(L, slack)`, `calcPennationAngle`; `calcInextensibleTendonActiveFiberForce(state, a)`; `setFiberLength` + `getPassiveForceMultiplier` × Fmax; the sum on the tendon is formed by the script |
| e, f | excitations | `Muscle.setControls(Vector(1, u), controls)`; `Model.setDefaultControls(controls)`; no `Controller` |
| e, f | integration | `Manager(model)`; `setIntegratorMethod(RungeKuttaMerson)`; `setIntegratorAccuracy(1e-12)`; `initialize(state)`; `integrate(t_k)` for every sample time |
| f | initial fibre state | `Model.equilibrateMuscles(state)` at the initial posture, zero speeds |
| f | recorded | `Coordinate.getValue/getSpeedValue`; `Muscle.getExcitation`, `getActivation`, `getFiberLength`, `getTendonForce`, `getFiberVelocity`, `getLength`; generalized force per muscle and coordinate = `computeMomentArm` × `getTendonForce` |
| g | bodies | `Body.getMass`, `getMassCenter`, `getInertia().getMoments()/getProducts()` |
| g | joints | `Joint.getParentFrame/getChildFrame`; `PhysicalOffsetFrame.get_translation/get_orientation`; `CustomJoint.getSpatialTransform().getTransformAxis(k)` → `getAxis`, `getCoordinateNamesInArray`, `getFunction` |
| g | paths, wraps, parameters | `GeometryPath.getPathPointSet()`, `getWrapSet()`; `Body.getWrapObjectSet()`; every property via `Object.getPropertyByIndex` + `PropertyHelper.getValue*` |

Muscle-class replacement: for each muscle a new `Millard2012EquilibriumMuscle(name, Fmax, lopt, slack, pennation)` or `DeGrooteFregly2016Muscle` with those four values set, plus `max_contraction_velocity`, `min_control`, `max_control`, and `set_path(old.getPath())`; `ForceSet.remove(old)`; `Model.addForce(new)`; `Model.finalizeConnections()`. Every other property is the class default. `DeGrooteFregly2016Muscle.replaceMuscles` was not used because it also carries over Thelen's tendon strain and time constants.

## 4. Forward-dynamics runs: what was chosen

Common to all runs: gravity as in the model, (0, −9.8066, 0) m/s²; `RungeKuttaMerson` at accuracy 1e-12, stopped at every 1 ms sample; all speeds zero at t = 0; activations start at 0.01; initial fibre state from `Model.equilibrateMuscles`. Coordinates are locked with `Coordinate.setLocked(state, True)`. A point mass is a `Body` of that mass with zero inertia, joined by a `WeldJoint` to `r_ulna_radius_hand` at the stated point in that body's frame. Every run's settings are also in `metadata.json` under `forward_dynamics_runs`.

`arm26/` (Thelen muscles, wrapping as published). Flexors are BIClong, BICshort, BRA; extensors TRIlong, TRIlat, TRImed.

| File | Shoulder | Elbow at t = 0 | Excitations | Other |
|---|---|---|---|---|
| `f0_rigid_body_pendulum` | locked −60° | 20° | — | all forces except gravity removed |
| `f1_passive_minimum_activation` | locked −45° | 20° | all 0.01 | activation stays 0.01 |
| `f2_flexors_0p15` | locked 0° | 20° | flexors 0.15, extensors 0.01 | stays in range (ends at 104°) |
| `f3_flexors_0p3_exits_range` | locked 0° | 20° | flexors 0.3, extensors 0.01 | the task's example; elbow passes 130° at 0.335 s, so compare only before that |
| `f4_flexors_0p3_load_2kg` | locked 0° | 20° | flexors 0.3, extensors 0.01 | 2 kg at (0, −0.30, 0) m: chosen, on the forearm's long axis about 6 cm beyond the wrist |
| `f5_cocontraction_0p5_0p3` | locked 0° | 20° | flexors 0.5, extensors 0.3 | |
| `f6_two_dof_shoulder_free` | free, 0° | 20° | flexors 0.2, extensors 0.1 | |

`arm26-nowrap/` (DeGrooteFregly2016 muscles, no wrapping), as specified by the coordinator: f0 and f1 with `appliesForce` false on every muscle, 1.0 s; f2 rigid tendon with `ignore_activation_dynamics` true, activation 0.2 on the flexors and 0.01 on the triceps; f3 rigid tendon with activation dynamics, excitation 0.3 and 0.01; f4 as f3 with compliant tendons; f5 as f4 with both coordinates free; f6 as f4 with 2 kg welded at (0, −0.35, 0) m. Notes:

- f2–f5 end early because the elbow passes 130°; the first out-of-range sample is not written. f0 and f1 run the full second although the elbow passes 0° at 0.272 s and 0.265 s; with no muscle force the range has no effect on the dynamics.
- In f0 and f1 the disabled muscles are also given a rigid tendon and no activation dynamics, so they add no state variables. Otherwise OpenSim keeps integrating their fibre states, which is singular at zero excitation. The files hold coordinates, speeds, musculotendon lengths and lengthening speeds.
- OpenSim does not expose a per-muscle generalized force. The `generalized_force_*` columns are moment arm × tendon force, which equals the generalized force OpenSim applies to within 4e-14 N·m (section 5).

## 5. Self-checks

All in `metadata.json` under `self_checks`.

| Check | Result |
|---|---|
| Repeatability | 91 files identical between two full runs of all five profiles |
| Σ moment arm × tendon force against M·u̇ with gravity removed (Arm26, 6 samples) | max difference 2.1e-14 N·m (3.6e-14 without wrapping) |
| Thelen force–velocity, forward call against the compliant-tendon state | 7.5e-11 |
| Millard and DeGroote–Fregly curve functions against state getters | ≤ 1.1e-13 |
| Isometric equilibrium residual fibre velocity, Thelen / Millard / DeGroote–Fregly | ≤ 4e-8 m/s, no failed rows |
| Isometric equilibrium residual, Schutte1993 (DAS3, wrist) | up to 6.8e-2 m/s; 4232 of 5382 rows (DAS3) and 944 of 1125 (wrist) above 1e-6 m/s |
| Activation runs, against RKM at 1e-10 and CPodes at 1e-10 | ≤ 1e-9 |
| Arm26 forward runs, against RKM at 1e-10 and CPodes at 1e-10 | coordinates and speeds ≤ 2.1e-7; fibre lengths ≤ 2.1e-9 m; tendon forces ≤ 1.6e-4 N; generalized forces ≤ 6e-6 N·m |
| No-wrap forward runs, same comparison | coordinates and speeds ≤ 7e-8; tendon forces ≤ 6e-7 N |
| Posture actually reached after `assemble` | error ≤ 2e-10 rad in every set |

Moment arm against −dL/dq, largest difference per sweep:

| Set | Sweep | Largest difference | Where |
|---|---|---|---|
| arm26 | elbow | 1.5e-4 m | BRA at 0° (wraps the `TRI` cylinder below about 50°) |
| arm26 | shoulder | 8.6e-3 m | TRIlong at 105° shoulder elevation (wrap transition) |
| arm26-nowrap | both | 2.6e-10 m | — |
| thoracoscapular | elbow, forearm | 3.7e-9 m | — |
| thoracoscapular | shoulder elevation | 1.2 m | Infraspinatus_I at 30°, plane 90°: the length jumps by 0.24 mm between ±1e-4 rad |
| thoracoscapular | axial rotation | 2.8e-2 m | Infraspinatus_I at 60° |
| das3 | elbow / elevation / axial / forearm | 2.8e-3, 2.1e-3, 6.0e-4, 1.3e-2 m | at range ends and wrap transitions |
| wrist | wrist flexion | 75 m | FPL at 10°: a length jump of 15 mm where its conditional via point `FPL-P4` (active for flexion ≤ 10°) switches off |
| wrist | deviation | 5.9e-3 m | EDCI at 0° |

Large values mark discontinuities in OpenSim's path length, not errors in the fixture. Grid points where the two columns differ should not be used as tight tests of either quantity.

## 6. What did not work, and OpenSim behaviours found

1. **Thelen rigid tendon.** `Model.initSystem()` throws "Thelen2003Muscle::ignore_tendon_compliance flag is not currently implemented". The assembled substitute uses only public calls; its fibre lengths match the Millard and DeGroote–Fregly rigid-tendon files exactly, as they must.
2. **Default-locked coordinates.** Unlocking a coordinate in the state, setting it and calling `Model.assemble` silently returns it to its default if it was locked when the system was built. The first thoracoscapular run produced constant "elbow sweeps" this way; the posture check caught it. The script now removes default locks before `initSystem()` for the coordinates it moves (`elbow_flexion` and `pro_sup` in the thoracoscapular model) and records that in `metadata.json`.
3. **DeGrooteFregly2016 with a compliant tendon at zero activation.** The excitation-off phase of the activation run did not finish in three minutes. Activation dynamics do not depend on the tendon, so part e uses a rigid tendon for Millard and DeGroote–Fregly.
4. **The task's example run leaves the joint range.** Flexors at 0.3 with no load take the Arm26 elbow past 130° at 0.335 s and to 182° by 0.5 s. It is kept as `f3_…_exits_range`; `f2` (0.15) and `f4` (0.3 with 2 kg) stay in range.
5. **Thoracoscapular model and the elbow.** The published model locks `elbow_flexion` and `pro_sup`. Unlocked, TRIlong's elbow moment arm runs from −22 mm at 0° to +35 mm at 130°, so it is classed as a flexor and `max_extension` has no agonist. The elbow results are faithful OpenSim output for this model but not anatomy; its shoulder geometry is the useful part.
6. **Deprecated muscle class in DAS3 and the wrist model.** `Schutte1993Muscle_Deprecated` equilibria are loose (section 5), some slack muscles collapse to zero fibre length (DAS3 `supinator_1`), and passive force can be slightly negative from its damping term. No rigid-tendon files are written for it. Treat parts c and d of these two sets as low-confidence; parts a and g do not depend on the muscle class.
7. **Python binding hazards.** `updGeometryPath()` on a cloned muscle segfaults; a `Model` that is garbage-collected while its muscles or coordinates are in use aborts the interpreter; removing wrap objects needs `Model.finalizeFromProperties()` before `finalizeConnections()`. The integrator object is not wrapped, so step counts are not available.
8. **Not obtained:** the Holzbaur and MoBL-ARMS models (section 7), so there is no fixture set for a complete arm.

Not examined: moment arms about clavicular and scapular coordinates, muscle paths outside coordinate ranges, forward dynamics of the three larger models, Millard or DeGroote–Fregly forward dynamics on wrapped Arm26.

## 7. Upper-limb models: distribution and licence

Verdicts are a reading of the quoted words, not legal advice. Licence texts were read on 2026-11-13 from the "View License" text on each SimTK page, which is visible without logging in; verbatim copies are in `reference/_staging/opensim/models/licence-evidence/`. Every SimTK file download tested returns a page that redirects to `/account/login.php`.

| Model | Official distribution | Licence | May it go into an Apache-2.0 repository with attribution? | Obtained |
|---|---|---|---|---|
| Holzbaur, Murray, Delp 2005 (Stanford VA upper limb) | `https://simtk.org/projects/up-ext-model`, `UpperExtremityModel.zip` | BSD 3-Clause plus a citation condition | **Yes**, kept under BSD-3 with its notice | No: login |
| Saul et al. 2015, MoBL-ARMS | `https://simtk.org/projects/upexdyn` (OpenSim 4.1 release, 2021) | BSD 3-Clause text limited to non-commercial use | **No** | No: login |
| Seth et al. 2019, thoracoscapular shoulder | `https://simtk.org/projects/thoracoscapular`; copy in opensim-core tests | CC BY 4.0 | **Yes**, as a CC BY 4.0 file | Yes |
| DAS3, GitHub port | `https://github.com/dasproject/DAS3` | Apache-2.0 (repository `LICENSE`) | **Yes per the repository**, with a conflict to confirm | Yes |
| OpenSim wrist model (Gonzalez 1997) | `https://github.com/opensim-org/opensim-models`, `Models/WristModel` | none in the file or repository; two conflicting statements elsewhere | **Unclear** | Yes, local only |
| Arm26 | opensim-models, already in the repository | CC BY 3.0, stated in the file | Yes | already present |
| Seth et al. 2016, scapulothoracic joint | `https://simtk.org/projects/scapulothoracic` | CC BY-NC 3.0 (archive copy CC BY-NC-SA 3.0) | No | No |
| McFarland et al. 2023, ARMS hand and wrist | `https://simtk.org/projects/arms_hand_model` | BSD 3-Clause text limited to non-commercial use | No | No |
| Wu et al. 2016 shoulder | `https://simtk.org/projects/wu-shoulder` | CC BY-NC 3.0 | No | No |
| DAS3 (SimTK package), DSEM / CWRU upper limb | `https://simtk.org/projects/das`, `https://simtk.org/projects/dsem` | custom: no copying, non-commercial | No | No |
| Thoracoscapular variants (Belli et al. 2023) | `https://github.com/ComputationalBiomechanicsLab/rmr-solver` | CC BY 4.0 (`LICENSE_data`) | Yes | No: subject-scaled variants of a model already obtained |
| Lee et al. 2015 finger muscles; Nichols wrist-salvage (SIMM) | `https://simtk.org/projects/hand_muscle`, `…/wristsalvage` | MIT; CC BY 4.0 | Yes | No: login, and not a full arm |

The opensim-models repository has no licence file. The OpenSim documentation table (`https://opensimconfluence.atlassian.net/wiki/spaces/OpenSim/pages/53090607/Musculoskeletal+Models`, version of 2022-10-04) gives its own labels, which sometimes differ from the package terms: "Creative Commons CCBBY 3.0" for the Stanford VA model and the wrist model, "MIT" for the Upper Extremity Dynamic Model. Where they differ, the terms attached to the download are the ones quoted here.

### Holzbaur et al. 2005

- Terms (`https://simtk.org/frs/?group_id=324`): "The Stanford-VA upper limb model has been open sourced under the BSD 3-Clause License below. By downloading or using this software, (1) you accept the terms and conditions of the aforementioned open source license, (2) accept that use of the model software must be acknowledged in all publications, presentations, or documents describing work in which the Stanford-VA upper limb model is used by citing the following work: …" followed by "Copyright (c) 2005, Stanford University and VA Palo Alto Health Care System / All rights reserved." and the standard three BSD conditions.
- Redistribution with the copyright notice, conditions and disclaimer is permitted. The citation condition is an addition to stock BSD-3.
- To obtain: log in to SimTK, download `UpperExtremityModel.zip` (release of 25 July 2008, 2 MB). The release notes describe "joint, muscle, and bone files"; whether it contains an `.osim` or only SIMM files was not verified. The documentation table says the model has no inertial properties and is "inappropriate for dynamics analysis".
- Citation: Holzbaur KRS, Murray WM, Delp SL. Ann Biomed Eng 2005;33(6):829–840. doi:10.1007/s10439-005-3320-7.

### Saul et al. 2015, MoBL-ARMS

- Terms (`https://simtk.org/frs/?group_id=657`, identical for all releases): "The MoBL-ARMS upper limb model has been open sourced solely for non-commercial purposes (including research, academic, evaluation and personal uses) under the BSD 3-Clause License below. By downloading or using this software, (1) you accept the terms and conditions of the aforementioned open source license, (2) acknowledge that your use of this software is non-commercial and commercial use requires a commercial license, and (3) accept that use of the model software must be acknowledged in all publications, presentations, or documents …". Copyright "2014-present, North Carolina State University, Northwestern University, Rehabilitation Institute of Chicago, Valparaiso University, Wake Forest University, Stanford University and VA HCS."
- Not compatible with an Apache-2.0 repository: the grant is limited to non-commercial purposes. The same limit would follow fixtures that reproduce the model's parameters.
- An unofficial, modified copy of the OpenSim 3.3 tutorial model is public at `https://github.com/aikkala/O2MConverter` (commit `ad2599d5ecb2c18b44570b4d0b53e062ac9b82ae`, with a `license.txt` repeating the terms above). It was **not** downloaded: it is not the official distribution, taking it sidesteps the SimTK login, and the terms make the downloader state that the use is non-commercial, which is the owner's statement to make.
- To obtain: log in to SimTK, download `MobL_ARMS_OpenSim41_unimanual_tutorial.zip` (file 6322, 63 MB).
- Citations: Saul KR, et al. Comput Methods Biomech Biomed Engin 2015;18(13):1445–1458, doi:10.1080/10255842.2014.916698. McFarland DC, et al. J Biomech Eng 2019;141(5):051006, doi:10.1115/1.4043035.

### Seth et al. 2019, thoracoscapular shoulder (obtained)

- File: `reference/_staging/opensim/models/thoracoscapular-seth2019/ThoracoscapularShoulderModel.osim`, from opensim-core commit `963ab4b1d9a7c90df4b88367c573a1c1e9c3242a`, `OpenSim/Tests/shared/`. SHA-256 `892bd333…6271fe`. The official SimTK zip (196 MB) needs a login.
- Terms (`https://simtk.org/frs/?group_id=1708`): "Copyright (c) 2019, Stanford University and the authors. … This work is available under the Creative Commons Attribution 4.0 International Public License … Adapt — remix, transform, and build upon the material for any purpose, even commercially." The file has credits but no licence line; the copy used sits in the Apache-2.0 opensim-core repository.
- Scope: shoulder girdle and glenohumeral muscles, triceps long head, both biceps heads. No brachialis, forearm or wrist muscles.
- Citation: Seth A, Dong M, Matias R, Delp S. Front Neurorobot 2019;13:90. doi:10.3389/fnbot.2019.00090.

### DAS3, GitHub port (obtained)

- File: `reference/_staging/opensim/models/das3/das3.osim`, from `dasproject/DAS3` commit `d6f2ff0d49ada37bd6c3c1edbacc101ea8d9af92`. SHA-256 `65371c11…429e1a17`.
- Terms: the repository `LICENSE` is the Apache License 2.0 (appendix not filled in, no `NOTICE`). The README names the developers (van den Bogert, Blana, Chadwick). The model file has no licence line, and its credits element still holds OpenSim's template text.
- Conflict: the OpenSim 3.3 package of the same model on SimTK says "4. You may not copy or distribute this model. …" and "5. This model may be used only for non-commercial, academic work." The GitHub grant comes from the model's own developers and is later, but whether it was meant to cover the model data has not been confirmed with them.
- Scope: shoulder girdle, glenohumeral joint, elbow and forearm rotation. No wrist muscles.
- Citation: Chadwick EK, Blana D, Kirsch RF, van den Bogert AJ. IEEE Trans Biomed Eng 2014;61(7):1947–1956. doi:10.1109/TBME.2014.2309727.

### OpenSim wrist model (obtained, local only)

- File: `reference/_staging/opensim/models/wrist-gonzalez1997/wrist.osim`, from opensim-models commit `d9b05d470b1a481c222372c85b75772faf8f7792`. SHA-256 `66488a78…198c1996`.
- The file carries credits ("Gonzalez, R.V., Buchanan, T.S., Delp, S.L.") and no licence. The documentation table lists the copy "Included with OpenSim" as CC BY 3.0. The original SimTK project says "4. You may not copy or distribute this model." and "5. This model may be used only for non-commercial, academic work."
- Both the model file and its fixture directory are excluded by `reference/_staging/opensim/.gitignore` until this is settled.
- Citation: Gonzalez RV, Buchanan TS, Delp SL. J Biomech 1997;30(7):705–712. doi:10.1016/S0021-9290(97)00015-8.

Each obtained model folder has `SOURCE.txt`, the licence text or status note, and `SHA256SUMS`. Bone geometry was not downloaded for any model; the fixtures do not need it.

## 8. Decisions for the plan owner

1. **A complete arm model.** Options: (a) get the Holzbaur 2005 package from SimTK with a login; its BSD-3 terms allow it in the repository, but check that it contains an OpenSim file and note that it has no inertial properties; (b) use MoBL-ARMS locally only, in a git-ignored folder, if the project's use counts as non-commercial, and keep its fixtures out of the repository; (c) build the arm from the pieces obtained here plus published tables. Once a file is in `reference/_staging/opensim/models/<name>/`, a new profile and one command produce parts a, c, d and g.
2. **DAS3**: confirm with the developers that the Apache-2.0 licence covers the model data before it leaves staging.
3. **Wrist model**: ask the OpenSim team which licence applies to the copy shipped with OpenSim, or drop it.
4. **Which moment arm to test against** where `computeMomentArm` and −dL/dq differ. The first is what OpenSim's dynamics use; the second is what a geometrically exact path gives. The no-wrap set avoids the question.
5. **Attribution on promotion**: Arm26 fixtures are CC BY 3.0 material, thoracoscapular fixtures CC BY 4.0. Each `metadata.json` carries a `model.licence` note; `reference/sources.toml` entries are still to be written.

## 9. How this was checked

- The environment was deleted and rebuilt from the pinned list, then verified with `verify_opensim_env.py`.
- All five profiles were run twice with the final script; file hashes were compared.
- Licence searching was done by a web-search sub-agent, which saved the raw pages. Of its findings, the following were re-checked directly: the Holzbaur, MoBL-ARMS and thoracoscapular phrases against the raw SimTK pages; the wrist and upper-limb rows of the documentation table; the login redirect; and the extracted texts for the scapulothoracic, Wu, ARMS hand, DAS (SimTK), DSEM, finger-muscle and wrist-salvage packages. The DAS3 `LICENSE` and README, the thoracoscapular and wrist model files and the opensim-core `LICENSE.txt` and `NOTICE` were downloaded directly. Not re-checked: publication details, release dates and file sizes of models that were not obtained, and the contents of any SimTK zip.

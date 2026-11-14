# R1a — Hill-type muscle–tendon model definitions

Date: 2026-11-13. Data in `reference/_staging/muscle-models/`.

## Summary

Three formulations are transcribed with every equation and default tied to a fetched source: Thelen 2003 as coded in OpenSim `Thelen2003Muscle`, Millard 2013 as coded in `Millard2012EquilibriumMuscle`, and De Groote 2016 as published and as coded in `DeGrooteFregly2016Muscle`. All code is opensim-core at tag `4.6`.

The Thelen 2003 paper could not be obtained. Everything recorded as "Thelen" is what OpenSim's source contains, not what the paper says.

The checkpoint values in `checkpoints.csv` are **computed from the transcription with Python's standard library. They are not measurements and were not produced by running OpenSim.** As a separate check, the same quantities were evaluated with the OpenSim 4.6 binary installed under `.tools/opensim-env`; the transcription agrees with it to rounding error for curves and state equations and to OpenSim's solver tolerance for equilibria (section 6).

**Recommendation:** implement OpenSim's `Thelen2003Muscle` first (section 7).

## 1. What was fetched

| Source | Where from | Identity |
|---|---|---|
| opensim-core, tag `4.6` (36 source files, `LICENSE.txt`, `NOTICE`) | `https://raw.githubusercontent.com/opensim-org/opensim-core/4.6/<path>` | tag object `84b6ae9151ad135bab721fd2760b07d66ed1eac1`, commit `52094cc61c3e795552c658e34a73d083f4662c6b`, release published 2026-07-09, Apache-2.0 |
| opensim-core, tag `4.5.2` (the same 36 source files, comparison only) | `https://raw.githubusercontent.com/opensim-org/opensim-core/4.5.2/<path>` | commit `5bc7d3308eda742690f485ec060bfe725a349fa6` |
| Millard et al. 2013, publisher PDF | `https://nmbl.stanford.edu/publications/pdf/Millard2013.pdf` | 11 pages, SHA-256 `494d3280…daefcc` |
| De Groote et al. 2016, main text XML | NCBI efetch, PMC5043004 | CC BY 4.0, SHA-256 `cedd46e0…68db3` |
| De Groote et al. 2016, Online Supplement PDF | `static-content.springer.com/esm/…/10439_2016_1591_MOESM1_ESM.pdf` | 21 pages, SHA-256 `9f2ae2d6…3fd4b` |
| Hill 1938, scanned PDF | `https://math.nyu.edu/~peskin/eb_lecture_notes/Hill_AV_1938.pdf` | 60 pages, SHA-256 `e6d93a0a…5caa` |
| Arm26 model | already in the repository, `education/data/elbow-v1/sources/arm26.osim` | CC BY 3.0, SHA-256 `e2224d00…41b9` |
| Bibliographic records | Crossref, OpenAlex, NCBI ID converter | volume, pages, article numbers, access status |

Full URLs, per-file SHA-256 values, licences and what each source was used for are in `sources.toml`.

Tag choice. `4.6` is the newest release and is the version of the oracle installed locally. The 36 source files were also compared with `4.5.2`: 33 are byte-identical, and the three that differ (`Thelen2003Muscle.cpp`, `Millard2012EquilibriumMuscle.cpp`, `SmoothSegmentedFunction.cpp`) changed only in namespace qualification, braces and `constexpr`. No equation or constant changed, so the definitions hold for both releases; line numbers are for `4.6`.

The local oracle reports `version 4.6-2026-03-27-4e5ffda9c`. Its build commit is not the tagged commit. GitHub's comparison of `4e5ffda9c` with `4.6` lists 37 changed files, none of them one of the files transcribed here.

## 2. What could not be obtained

- **Thelen 2003 paper** (doi:10.1115/1.1531112). Closed access; OpenAlex reports no open copy. Not fetched. Consequence: equation numbers in the paper, the paper's own parameter values (including any young/old adult sets) and the paper's wording are absent. Statements such as "the paper reports etoe = 0.609e0" are OpenSim's comments about the paper.
- **PMC copy of Millard 2013** (PMC3705831). The PMC page returned a CAPTCHA, NCBI efetch returned metadata only ("The publisher of this article does not allow downloading of the full text in XML form"), and Europe PMC returned errors. The publisher PDF hosted by the authors' laboratory was used instead. Its page footer reads `021004-N`; Crossref gives article number 021005 for the DOI.
- **A numeric default tendon strain in the Millard paper.** The paper gives none; it only shows the default curve in Fig. 3(b). The value 0.049 is in the code.
- **Curve parameters in the Millard paper.** The paper has no parameter table for its four curves. All curve numbers come from the code.
- **The simtk.org project `optcntrlmuscle`.** OpenSim says its full-precision De Groote coefficients come from there. It was not fetched, so that provenance rests on OpenSim's comment.
- **Hill 1938 from the Royal Society site.** A university-hosted scan of the same article was used.

## 3. What was produced

In `reference/_staging/muscle-models/`:

| File | Content |
|---|---|
| `thelen2003.md` | `Thelen2003Muscle` equations and defaults, the deprecated class, Arm26 overrides, Hill 1938 equation and values |
| `millard2013.md` | Paper equations (1)–(15), (A1)–(A8); OpenSim defaults; the quintic Bézier construction rules with code quotes; control points of the default curves |
| `degroote2016.md` | Paper equations (1)–(7), supplement (S1)–(S4) and Table 1; OpenSim constants and curves; differences |
| `constants.toml` | 186 constants as `[formulation.name]` with value, unit, source_id, locator (and the verbatim quote for values read from code) |
| `sources.toml` | 11 sources and 38 file entries with URL, date, licence, SHA-256, use |
| `checkpoints.csv` | 592 rows in 51 groups (8–24 rows each): thelen2003 276, millard2013 146, degroote2016 170 |
| `compute_checkpoints.py` | Standard-library generator of `checkpoints.csv`; each function cites the lines it transcribes |
| `crosscheck_opensim.py`, `crosscheck_opensim_output.txt` | Differential check against an installed OpenSim, and its output on the local 4.6 binary |

The last three files were not in the requested list. The generator is included so the checkpoints can be regenerated and audited; the cross-check is evidence for section 6 and belongs with the oracle tooling once that exists.

`checkpoints.csv` columns: `formulation, curve, variant, x1_name, x1, x2_name, x2, x3_name, x3, y_name, y`. Values are printed with `repr`, so they round-trip exactly. Suggested test tolerances: 1e-12 absolute for curve and activation rows; 1e-7 for `static_equilibrium_*` rows, which are roots of the equilibrium equation and depend on a solver.

Quality checks run on the files: both TOML files parse; each of the 129 constants that carry a code quote has that quote at its stated line range in the fetched file; the 9 Arm26 values equal the numbers at their stated lines of the model file; all 211 code quotes in the three Markdown files occur verbatim in the fetched sources. The 42 constants taken from papers were read from the rendered pages or article XML; the 22 values of De Groote's Table 1 were also compared by script with the supplement's text layer, and the rest were checked by eye.

## 4. Where paper and code disagree

### Thelen (paper not available; these are OpenSim's own statements and internal inconsistencies)

Documented by OpenSim as changes from the paper (`Thelen2003Muscle.h` L79–103, `Thelen2003Muscle.cpp` L1278–1283):

1. Activation dynamics approach a minimum activation above zero (0.01 by default, and not allowed below 0.01).
2. The force–velocity relation is extrapolated linearly below zero force and above 0.95 of the lengthening asymptote, to make it invertible.
3. A lower bound on fibre length was added.
4. Tendon toe constants are computed exactly: toe strain `0.6086155…·e0` and linear stiffness `1.7118717…/e0`, where the comment says the paper rounds the first to `0.609`.
5. Defaults carry the comments "was 0.033" (`FmaxTendonStrain`, now 0.04) and "was 1.8" (`Flen`, now 1.4).

Documentation and code disagree inside OpenSim 4.6:

6. The class comment says the fibre is kept above 0.01 optimal fibre lengths. The code's minimum is `lopt·sin(α0)/sin(maximum pennation)`, which is **zero for an unpennated muscle**. Confirmed on the binary. Three of the six Arm26 muscles are unpennated.
7. The activation model comment says the lower bound applies to activation and excitation. The code clamps only activation; excitation is limited only by the actuator's control bounds.
8. The class comment prints the equilibrium equation with `− f_PE`; the code uses `+ fpe`.
9. Fibre potential energy is computed by passing a length in metres to a function written for normalised length. Force is unaffected; reported energy is.
10. `Thelen2003Muscle_Deprecated` (still shipped) differs from `Thelen2003Muscle` in every curve detail: constant time constants, `Vmax` scaled between 5 and 10 with activation, rounded tendon constants plus a 0.001 residual stiffness, a passive curve that is never zero and becomes linear above `1 + e0`, and a damping term 0.05 in the force–velocity relation. Arm26's property values equal this class's defaults but the model instantiates `Thelen2003Muscle`.

### Millard

1. **Activation dynamics.** The paper rescales activation, `â = (a − a_min)/(1 − a_min)`, in Eqs. (1)–(3). The code clamps `a` to `[a_min, 1]` and uses it directly. At `a = 0.5, u = 1` the rates are 40.65 /s (paper) and 40.0 /s (code).
2. **Initialisation.** The paper's Appendix shares muscle–tendon velocity between fibre and tendon. The code's default initialisation is static; velocity sharing happens only on explicit request.
3. **Minimum activation with damping.** The paper says the damped model can be fully deactivated, and the class comment says minimum activation is set to zero for the damped and rigid configurations. The code leaves it at 0.01. Confirmed on the binary.
4. **Fibre-length clamp.** The code also clamps whenever the fibre is below its minimum and treats zero velocity as clamped; the paper's Eq. (7) requires a negative candidate velocity.
5. **Inverse force–velocity curve.** In the default (damped) muscle the forward curve has end slopes 0 and the inverse curve has end slopes of half the near-vmax slopes. A code comment says they agree between the near-vmax points; they agree only at zero velocity (for example, inverse(forward(0.5)) = 0.523). The inverse only seeds the Newton iteration in this configuration, so results are unaffected.
6. **Curve numbers.** Only in the code (section 2).

### De Groote

1. **Active force–length.** The supplement's Eq. (S2) has an unsquared denominator; the code squares it and calls the supplement a typo. With Table 1 coefficients the printed form gives 1.2517 at optimal length, the squared form 0.9993. The squared form is the intended curve.
2. **Coefficients.** Table 1 gives three decimals. The code uses full-precision values, says `b11` was adjusted so that the active curve is exactly 1 at optimal length, and re-solves `d1` and `d4` so that the force–velocity curve passes through (−1, 0) and (0, 1). Table 1 values give `fv(−1) = 0.0121`, `fv(0) = 1.0023`.
3. **Inverse force–velocity.** Supplement Eq. (S13) omits `− d3`. The code has the correct inverse.
4. **Passive curve.** The supplement's curve is zero at optimal length and negative below it. The code shifts it to be zero at 0.2 optimal lengths, so it is 0.0182 at optimal length.
5. **Tendon.** Paper: `kT = 35`, `c2 = 0.995`, `c3 = 0.250`, which gives −0.0118 at slack length and unit force at 4.74% strain. Code: `c2 = 1.0`, `c3 = 0.200` and `kT` derived from a strain property, default 0.049 (`kT = 36.57`), which gives 0 at slack length.
6. **Sign.** Supplement Eqs. (S26) and (S31) print `− f_pas`; main-text Eq. (4) and the code have `+`.
7. **Additions in code.** Optional fibre damping (default 0) and an active-curve width scale (default 1). Only the tendon-force-state formulations (1 and 3) are implemented.
8. **Smoothing.** Paper and code default `b = 0.1`. The code recommends 10; with 0.1 the activation and deactivation branches are blended almost equally (18.9 /s instead of 26.7 /s at `a = 0.5, e = 1`).

## 5. Things an implementer must decide

1. **What "published definition" means for Thelen.** Until the paper is obtained, the only verifiable definition is OpenSim's code. Name the implementation after `Thelen2003Muscle` at 4.6 rather than after the paper.
2. **Parameter set.** OpenSim defaults and Arm26 values differ in seven properties (tendon strain 0.04 vs 0.033, `KshapeActive` 0.45 vs 0.5, `KshapePassive` 5 vs 4, `Af` 0.25 vs 0.3, `Flen` 1.4 vs 1.8, time constants 15/50 ms vs 10/40 ms). Arm26 does not set minimum activation, the extrapolation threshold or maximum pennation, so the defaults 0.01, 0.95 and acos(0.1) apply. Checkpoints exist for both sets.
3. **Minimum fibre length for unpennated muscles.** Follow the code (zero) to match OpenSim, or the documentation (0.01 optimal lengths).
4. **Excitation bounds.** OpenSim clamps activation inside the rate equation and leaves excitation to the control bounds (minimum control equals minimum activation). Decide whether the muscle or its caller enforces this.
5. **Thelen force–velocity kink.** The slope of velocity against force halves at zero velocity. This is in the definition; a smooth replacement would no longer match OpenSim.
6. **Equilibrium root.** On the descending limb the static equilibrium can have several roots, and OpenSim's answer depends on its Newton path from a tendon stretched 1%. The checkpoints only include states where a scan found one root. A different solver is fine there; elsewhere agreement with OpenSim is not guaranteed.
7. **Rigid tendon.** `Thelen2003Muscle` does not implement the rigid-tendon flag (it throws). For the first stage (muscle directly on bone) either compare curves and fibre force only, or use `Millard2012EquilibriumMuscle` with a rigid tendon as the oracle.
8. **Energy accounting against OpenSim's Thelen muscle.** Its fibre potential energy is unreliable (item 9 in section 4); integrate the passive curve instead of comparing with that output.
9. **Millard activation dynamics.** Paper form or code form. Only the code form matches OpenSim. Both are in the checkpoints.
10. **Millard configuration.** Choosing damping or a rigid tendon silently changes the active-curve minimum (0.1 or 0) and the force–velocity end slopes. An implementation needs the same rule or explicit parameters.
11. **Bézier evaluation.** Build control points in double precision from the construction rules; solve `x(u) = x` to about 1e-14. OpenSim's own tolerance is 100 machine epsilons.
12. **De Groote variant.** Paper as printed, paper with the squared denominator, or OpenSim's adjusted constants. Only the last matches OpenSim. All three are in the checkpoints.
13. **De Groote explicit mode with damping.** The code leaves the damping term out of the fibre-velocity solve but adds it to the reported fibre force. With damping zero this does not matter.
14. **Tendon strain at peak force.** 0.04 (Thelen default), 0.033 (Arm26), 0.049 (Millard and De Groote in OpenSim), 0.0474 (De Groote paper, computed). These are model defaults, not measurements.
15. **Using OpenSim as an oracle for De Groote activation dynamics.** In 4.6 the time constants and the smoothing constant are cached in function-local statics, so every `DeGrooteFregly2016Muscle` in a process uses the values of the first one evaluated (`DeGrooteFregly2016Muscle.cpp` L223–225; reproduced on the binary). Use one parameter set per process.

## 6. Cross-check against the OpenSim 4.6 binary

Run with `.tools/opensim-env/bin/python reference/_staging/muscle-models/crosscheck_opensim.py`; output saved in `crosscheck_opensim_output.txt`. The environment was used read-only. Largest absolute differences between the transcription and OpenSim:

| Quantity | Largest difference |
|---|---|
| Thelen active, passive, tendon curves, pennation, activation rate (checkpoint rows, both parameter sets) | ≤ 1.2e-14 |
| Thelen force-to-velocity function (checkpoint rows with positive force) | ≤ 9.8e-14 |
| Thelen fibre-velocity state equation at 2400 random states, three pennation angles | ≤ 6.0e-13 relative |
| Thelen velocity-to-force inverse (OpenSim iterates to 1e-6) | ≤ 6.7e-12 |
| Thelen static equilibrium rows | ≤ 4.5e-9 (OpenSim's solver tolerance is 1e-8 of peak force) |
| Millard active, force–velocity, inverse, passive, tendon curves and activation rate | ≤ 2.9e-14 |
| Millard damped equilibrium (paper Eq. 8) residual at OpenSim's fibre velocity, 600 random states | ≤ 9.5e-11 |
| Millard static equilibrium rows | ≤ 5.4e-9 |
| De Groote curves (OpenSim variant) | ≤ 2.3e-16 |
| De Groote activation rate, `b = 0.1` and `b = 10` (each in its own process) | ≤ 2.9e-14 |
| De Groote static equilibrium rows | ≤ 7.2e-11 |

Not covered by the binary, because OpenSim does not contain them: the Millard paper form of activation dynamics, the De Groote paper-coefficient variants, and the Thelen force-to-velocity rows with zero or negative force (the random-state check exercises that branch instead).

## 7. Recommendation

Implement **OpenSim's `Thelen2003Muscle` (tag 4.6) first**, with the Arm26 parameter values.

Reasons:

- The pinned Arm26 model consists of six `Thelen2003Muscle` actuators, and acceptance claim A1 asks for agreement with OpenSim on that model. No muscle conversion is needed, so a mismatch can only come from the implementation.
- Every curve is a short closed-form expression, and the fibre-length state equation is explicit: tendon force, then the force–velocity function, with no iteration. The whole definition fits in under a hundred lines (see the Thelen section of `compute_checkpoints.py`).
- Its transcription reproduces the OpenSim binary with the Arm26 parameter values themselves (rounding error for curves and the state equation, solver tolerance for static equilibrium), so the `arm26` checkpoints are a reliable target. The other two formulations were checked the same way, but only with their default parameters.

Costs to accept:

- It can only be called faithful to OpenSim, not to the 2003 paper, until the paper is obtained.
- It is the least smooth of the three: the slope breaks at zero fibre velocity, at tendon slack length and at optimal fibre length (passive curve), and the tendon curve is only once differentiable at the toe. It is also stiff at low activation, where activation is held at 0.01. That affects integrator choice, not correctness.
- It has no rigid-tendon mode in OpenSim (decision 7).

Second, `Millard2012EquilibriumMuscle` in its default damped configuration: it adds the Bézier machinery and a Newton solve per evaluation, and in return gives a rigid-tendon mode, C2 curves and no singularity at low activation. The control-point tables and checkpoints are ready for it.

Third, De Groote: the simplest smooth curves, but the paper and code disagree in eight places and OpenSim's activation dynamics have the caching behaviour above, so it is the weakest target for a differential test.

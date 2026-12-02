# Soft-tissue round ST8: why the front of the upper arm's section is stiff; the probe across the limb; the arm's own membranous layer

Soft-tissue lane, round ST8, 2026-12-01 to 2026-12-02. Base `feature/accurate-arm-baseline` at `eed7e9e2` (ST7 merged).
Brief: the lead's decisions on ST7 (the limb section is T-F3's reading of record; the staged forearm ratio becomes the
default after a staged curl); task 1, why UA_A's section is about twice as stiff as the trials; task 2, the probe moving
across the limb as in the trials; task 3, the arm's own layer slide (`add_layer_slide`) under the arm's real motions,
before the skin becomes a default; task 4, the staged forearm-ratio curl, only after tissue round T24 merges.

**Task 4 was not run: T24 had not merged into `feature/accurate-arm-baseline` at hand-back** (last checked at
`c8d67ea4`, own-mesh stage 7). The forearm ratio stays staged.

**Labels.**
- *Measured*: a number a source gives, or one this round's runs printed (logs in `tools/research/st8/out/`).
- *Derived*: computed from measured values.
- *Judged*: a reading no measurement decides.

Timings are at 45 W on a machine shared with another repository's builds and other lanes' workspace runs (cargo `-j 2`,
one run at a time). Costs are given by counts; wall times only show what was feasible.

## 1. Why the front of the upper arm's section is twice as stiff as the trials (task 1)

### 1.1 The candidates, one at a time (`out/ua_a.txt`)

UA_A's median trial on its limb section, ST7's defaults (plane strain, MULTIS's 14L5 face, the solver's muscle at the
trial's rate, the guard, the crossing read anywhere), each candidate changed alone. Fat + muscle, mm/MPa, against
591.0 ± 207.5 (the sexes weighted equally, 95 subjects).

| Case | Fat + muscle | Fat | Side / normal | Push at the peak (mm) | Against the trials |
|---|---|---|---|---|---|
| **default** (reproduces ST7) | **300.8** | 14.9 | 0.259 | 6.68 | −1.40 SD |
| the fascia's resting pressure 0 (built unstretched; `ST8_PRESSURE=0`) | 316.0 | 14.1 | 0.262 | 7.20 | −1.32 SD |
| no septa, the fascia kept (`ST8_SEPTA=off`) | **560.8** | 0.3 | 0.362 | 11.30 | −0.15 SD |
| no fascia and no septa (`ST5_FASCIA=off`) | 752.9 | 47.8 | 0.281 | 14.37 | +0.78 SD |
| no table under the far side (`ST8_TABLE=off`) | 405.4 | −12.0 | 0.370 | 8.05 | −0.89 SD |
| the flat open block (ST7, for comparison) | 525.4 | 47.5 | 0 | — | −0.32 SD |

- **The fascia's resting tension is not the cause.** Built unstretched, the section softens by 5 %. Its 8 mmHg is R14g2's
  composite of measured forearm compartment pressures (`reports/r14g2-fascia-fibres-prestress.md` section 2.2; the
  upper arm's 8 mmHg is marked provisional there, from one small study of the biceps). Nothing measured supports changing it, and it would not
  close the gap.
- **The septa with the fascia are.** Without the septa the section reads 561, inside the trials; without the fascia as
  well, 753. With both, the front compartment is closed: the humerus behind, the septa from its medial and lateral
  borders, the fascia in front.
- **The table matters through the same closure.** With the bone held and the far skin free, the section softens to 405:
  the whole closed section, not only the front compartment, gives way when it may change shape behind.

### 1.2 What the closure does in plane strain (derived, and judged)

The muscle is nearly incompressible (bulk 1.0 × 10⁸ Pa against a cross-fibre shear of 1–4 kPa). In plane strain the
section cannot change its area, and every cross-section is held where it is along the limb. A closed compartment whose
wall stretches little (the fascia's hoop stiffness, about 8 kN/m with its fibres at ±38°, and the septa's 1 mm sheets)
can then thin under the probe only by bulging elsewhere round the same section. In the arm the muscle under a probe
45 mm long can also flow along the limb, past the probe's ends, into the rest of a compartment about 25 cm long. Plane
strain forbids that path. On the open flat block it hardly matters (ST4: 3-D within −10 to +8 % of plane strain), because
the muscle there escapes sideways; in a closed section it is the main path left.

So the stiffness of UA_A's section is most likely a fault of the reading, not of the tissue: a closed compartment read
in plane strain. That is a judgement until a section in three dimensions confirms it.

### 1.3 The section in three dimensions (attempted)

`ST8_LIMB3D=on` builds the same section along the limb (the block's 3-D mesh, ends held along the limb at 2 bulk
thicknesses beyond the probe's ends; ST3–ST6's flat face, since the profile is a face across the limb). Against it, the
same flat face in plane strain on the same coarse mesh (1 mm at the probe's edges, 4 mm along) reads **219.8 mm/MPa**
(`out/ua_a_3d.txt`; ST7's 0.5 mm mesh: 251.2). The 3-D section has **44,520 nodes**; after **4 h 06 min** of a
single-threaded factorisation on the shared machine it had not reached its peak, and it was stopped (no reading). The
confirming run needs either a coarser 3-D mesh than is credible at the probe's edges, or the CUDA solver lane.

### 1.4 The muscle's state in MULTIS's posture

The trials' posture (`multis-wiki-invivo`: supine, arm abducted 45°, palm up, elbow straight) puts the biceps at a
normalised length of 1.345 and brachialis at 1.261 on the line model, and the block's fibres carry the passive
fibre law there (ST5). In plane strain the fibres run along the held direction, so their tension cannot resist the
probe; in three dimensions it would, as a stretched string does, and would make the section stiffer, not softer. No
instruction to relax and no EMG were recorded (`multis-wiki-invivo`), so any tone would also stiffen it. The muscle's
state cannot explain a section that is too stiff.

### 1.5 What was changed

Nothing in the model. No measurement supports removing the septa, unstretching the fascia or freeing the bone, and the
like-for-like change (a section in three dimensions) did not finish. Every candidate is now a sensitivity of the probe
block (`ST8_PRESSURE`, `ST8_SEPTA`, `ST8_TABLE`, `ST8_LIMB3D`), off by default. **UA_A's section stays the reading of
record and stays a failure: 301 against 591 ± 208 (−1.40 SD).**

## 2. The probe across the limb (task 2)

### 2.1 How MULTIS held the probe (read, not recalled)

| Source | What it says | Read |
|---|---|---|
| `multis-wiki-invivo` (Specifications/InVivoTesting, fetched 2026-12-01) | lines are drawn on the skin along the anterior and posterior humerus and radius; "place the probe along one of the lines"; "The 'vertical' marking on the probe will always be directed superior to the 'horizontal' marking on the probe"; the operator adjusts gain, depth and focus for "the best image from skin to bone"; the indentation trial at each central site follows its scan. No holder, guide or stop is named; the equipment list has none | full |
| `neumann2018` (methods and technical validation) | the instrumented probe "was aligned to the appropriate circumference using the ... centerline"; images "oriented along the length of the limbs"; "Forces and moments are represented in the probe coordinate system"; for the weight-compensation check "The probe was handheld and kept still" | full (methods) |
| `schimmoeller2019probe` | the title: "probe forces during freehand imaging" | abstract |
| `doherty2022` (MULTIS's own models of its in vitro indentations) | the probe's "freehand motion measured using motion sensors" (Optotrak, in vitro only); in the models "the ultrasound probe was positioned and displaced ... based on a linear fit from the probes starting position to its ending position ... assuming no rotation of the probe"; frictionless sliding contact; probe and bone rigid | full (methods) |

So the probe was held by hand, on a marked line, with nothing constraining it across the limb but the operator. In vivo
its path was not tracked (the Optotrak was used in vitro only, `multis-wiki-instrumented`).

### 2.2 Which of the probe's axes runs across the limb (`tools/research/st8/probe_frame.py`, `probe_axes.py`)

ST4 to ST7 compared the model's side force with `hypot(Fx, Fy)/Fz`, the side force in both directions, because MULTIS
does not name the probe's axes. Two readings, independent of each other, fix them:
- **MULTIS's registration meshes.** Beside each probe mesh MULTIS keeps a `.transformed.stl` (`multis-probe-stl`). In it
  the face lies at z ≈ 0 with the handle along −z, the array (47.6 mm of face) along **y** and the face's thin
  direction (10.9 mm) along **x** (`out/probe_frame.txt`): a frame at the probe's tip, z through the face. Read as the
  probe coordinate system of the loads (judged: the frame MULTIS placed its probes in).
- **The trials' moments.** A normal force off the probe's centre makes a moment about the axis square to the offset.
  Offsets along the 45 mm array are larger than across its 8–15 mm, so the axis across the limb carries the larger
  moment. Over the 379 trials the median |ΔMx| exceeds |ΔMy| at UA_A, UA_P and LA_A (15.0 / 9.1, 14.2 / 12.0,
  18.6 / 11.4 N·mm) and equals it at LA_P (25.3 / 26.0) (derived; `out/probe_axes.txt`). And the signed side force
  along x reverses between the front and the back of the forearm (−0.250 against +0.255), as an axis across the limb
  must when the subject turns from supine to prone with the probe's marking kept superior; an axis along the limb
  would not.

So **x is across the limb and y along it** (derived). The trials' side force across the limb, change from the first
analysed frame to the peak over the normal change (sexes weighted equally; `out/st8_probe_axes.csv`, derived from
the CC BY archive):

| Site | n (F/M) | \|Fx\|/Fz across: 10 / 50 / 90 % | Signed median across | \|Fy\|/Fz along (median) | ST7's both ways | Model, probe held on its line |
|---|---|---|---|---|---|---|
| UA_A | 95 (48/47) | 0.019 / **0.091** / 0.199 | −0.001 | 0.042 | 0.107 | **0.259** (5 % of trials as high) |
| UA_P | 95 (48/47) | 0.012 / **0.067** / 0.164 | −0.071 | 0.040 | 0.103 | −0.149 (16 %) |
| LA_A | 95 (48/47) | 0.122 / **0.250** / 0.362 | −0.250 | 0.050 | 0.265 | 0.272 (40 %) |
| LA_P | 94 (47/47) | 0.143 / **0.260** / 0.398 | +0.255 | 0.043 | 0.261 | 0.231 (62 %) |

- **On the forearm the model's side force is the trials'** (0.27 and 0.23 against medians of 0.25 and 0.26).
- **On the upper arm it is two to three times the trials'**: at UA_A only 5 % of trials pushed sideways as hard. The
  excess is a symptom of the same section that is too stiff (section 1); the skin's slope there is square to the probe
  (within 3° over ±8 mm, the volume's section), so it is not the probe's tilt.
- Which way +x points on the arm depends on how the probe's marking maps to its frame, which MULTIS does not state; the
  sign is therefore not compared (data request 1.ST8).

### 2.3 The probe free across the limb (`ST8_PROBE=free`, a sensitivity)

The profiled probe was given a place of its own across the limb (a node whose x is the probe's offset, coupled to every
skin node by the contact; held along the limb and in depth; never turned, as `doherty2022` moved it), its side force
held at a set share of its normal force above the preload (`ST8_SIDE`; 0 by default).
- **Free from the first touch, it slides off the limb**: at 0.5 mm of push the force falls to zero.
- **Free from the preload** (placed on the line and pressed there, as the operator does), **it still slides off**: on
  the first step of the ramp it moves 15 mm across, then 17, 19 and 20 mm, and the press fails (an element inverts).

A frictionless convex face pressed on a convex limb has no stable place without a hand, even in its own dimple: only the
operator kept MULTIS's probe on its line. **So the like-for-like probe is the one held on its line (the model's
default since ST4), and its side force is a reading to compare, not a load to impose.** The trials' own side force,
across the limb, is now the comparison: the forearm agrees, the upper arm's excess is part of section 1's fault. No
default changed. The free probe is kept as a documented sensitivity; it gives no reading.

## 3. The arm's own membranous layer (task 3)

### 3.1 The monitor

`SharedInterface::health` (new, `crates/biomech/src/tissue/interface.rs`) reads an interface against the surface it
lies on by a closest-point search with no reach: the points left unpaired, the drift of each held plane from the true
closest point, and the deepest point through the surface. It is ST7's block monitor moved into the solver (the probe
block now uses it), and `CoupledTissue::slide_health` reads every membrane and layer slide of the arm with it. The test
`tissue_soft.rs` (`membranous_health`) reads the sleeve's membranous layer both ways: the superficial fat's bottom
against the deep fat's top as the solver holds it, and the deep fat's top against the superficial fat's bottom (a
monitor never in the energy), with the largest slip across the layer (`SharedInterface::tractions`). A crossing over
ST7's 0.1 mm, or an unpaired point, is a fault. `SleeveFacts::faces` now records the ring mesh the monitor needs.

### 3.2 The held planes in the arm (`out/sweep_membranous.txt`)

`measure_the_skin_and_fat_on_a_passive_sweep`, `TISSUE_SOFT=skin` (ST4's sleeve: held planes, renewed at the start of
every solve, reach half a cube edge, one way), the tissue elbow at 8 mm cubes, resting activations, turned by hand.

| State | Largest slip | Held planes' drift | Unpaired | Crossed: superficial through deep | Crossed: deep through superficial |
|---|---|---|---|---|---|
| as built | 0 | 0 | 0 | 0 | 0 |
| **first balance** at 12° (the bodies pushed out of 3.6 mm of overlap with bone) | 6.29 mm | **1.93 mm** | 0 | **1.82 mm** | **2.86 mm** |
| one solve later, still at 12° | 7.15 mm | 0.73 mm | 0 | 0.36 mm | 2.64 mm |
| extended to 0° (seven solves of 2°) | 8.94 mm | 0.38 mm | 0 | 0.31 mm | **3.84 mm** |

**ST7's fault 1 is in the arm, and not only under motion: the first balance already crosses.** The membranous layer
slides 6–9 mm (the arm's skin and superficial fat bound at the sleeve's ends, the deep fat bonded to bodies that move),
the held planes drift up to 1.9 mm, and the deep fat passes up through the superficial fat by up to 3.8 mm. A sweep to
30° was stopped after 2 h 24 min (about 70 minutes a pose on the shared machine); the extension to 0° already shows the
fault growing with the motion.

### 3.3 ST7's fix in the arm (staged: `TISSUE_SOFT` items `membranous:searched`, `membranous:folds`, `membranous:unguarded`)

`CoupledTissue::add_searched_layer_slide` (new, `coupled/layers.rs`): the closest point searched in every evaluation
of the energy, never let go, never renewed between solves (`hold_slides` now skips such slides), with an optional
`LayerGuard`, the lower side's nodes kept out of the upper side by frictionless contact beyond 50 μm
(`tissue_soft::MEMBRANOUS_GUARD`, ST7's judged `LAYER_GUARD`). The sleeve takes it through the new
`SoftParts::membranous` ([`MembranousPairing`]); the default stays ST4's held planes.

| Pairing | First balance | Crossed (superficial through deep / deep through superficial) |
|---|---|---|
| searched, with the guard, no folds (`membranous:searched`) | **no balance**: 81 iterations, residual 10.0 N | — |
| searched, with the guard and the folds' stiffness (`membranous:folds`) | **no balance**: 71 iterations, residual 4.5 N | — |
| searched, no guard, folds (`membranous:unguarded`, a sensitivity) | balanced (905 s; held planes 460 s) | **0.004** / **2.87 mm** — fault |

- **Searched inside the energy, the tie holds**: the superficial fat no longer passes into the deep fat (0.004 mm against
  1.82).
- **But the tie is one-way**, as ST7 found on the probe block: the deep fat's folds pass up through the superficial fat
  by 2.9 mm.
- **With the guard, the arm's first balance is not found**, with or without the folds' stiffness. The first balance is
  the arm's largest settle (the bodies pushed out of 3.6 mm of bone), and the guard must push 2.9 mm of crossed fat back
  while the bodies move. ST7's block never started from such a settle.

So `folds` stays opt-in (it did not rescue the balance), and neither pairing is a default: the held planes cross,
and the fix does not yet balance in the arm.

### 3.4 Not run

- **The forearm's rotation** (`measure_the_membranous_layer_through_the_forearms_rotation`, new: the tissue arm with
  every joint held but the forearm's rotation, turned by hand from the reference to the coordinate's two ends and back,
  the membranous layer read at every solve). Not run: the held planes fail at the first balance, before any rotation,
  and the searched pairing with its guard has no first balance to start from; at about an hour a pose on the shared
  machine the time went to task 4.
- **The staged skin and fat curl.** With the membranous layer crossing at the first balance, a curl with
  `TISSUE_SOFT=skin` would rest on a fault, and no pairing that holds the layer apart balances yet. Its effect on the curl
  is therefore not reported: **the skin cannot become a default until the membranous layer balances without crossing.**

(sections 4 to 7 follow)

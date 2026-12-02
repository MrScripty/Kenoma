# Soft-tissue round ST8: why the front of the upper arm's section is stiff; the probe across the limb; the arm's own membranous layer

Soft-tissue lane, round ST8, 2026-12-01 to 2026-12-02. Base `feature/accurate-arm-baseline` at `eed7e9e2` (ST7 merged).
Brief: the lead's decisions on ST7 (the limb section is T-F3's reading of record; the staged forearm ratio becomes the
default after a staged curl); task 1, why UA_A's section is about twice as stiff as the trials; task 2, the probe moving
across the limb as in the trials; task 3, the arm's own layer slide (`add_layer_slide`) under the arm's real motions,
before the skin becomes a default; task 4, the staged forearm-ratio curl, only after tissue round T24 merges.

**Task 4 was run after T24 merged (`9bd13e9c`, merged here as `d2255330`): the staged curl met every check, and the
forearm's own cross-fibre ratio is now the default** (section 4).

**Labels.**
- *Measured*: a number a source gives, or one this round's runs printed (logs in `tools/research/st8/out/`).
- *Derived*: computed from measured values.
- *Judged*: a reading no measurement decides.

Timings are at 45 W on a machine shared with another repository's builds and other lanes' workspace runs (cargo `-j 2`,
one run at a time). Costs are given by counts; wall times only show what was feasible.

## Summary

| Task | Outcome |
|---|---|
| 1. UA_A's section twice as stiff | **Traced, not fixed.** The fascia's resting tension is not it (unstretched: 316 against 301). The septa with the fascia close the front compartment; in plane strain the nearly incompressible muscle cannot flow along the limb, so the closed section is stiff (no septa 561, inside; no fascia either 753). Judged a fault of the plane-strain reading; the 3-D section (44,520 nodes) did not finish in 4 h. Nothing measured supports a change; **UA_A stays a failure (301 against 591 ± 208)** |
| 2. The probe across the limb | MULTIS held the probe freehand on a marked line (`multis-wiki-invivo`, `neumann2018`, `doherty2022`). A free frictionless probe slides off the limb, from the first touch or from the preload: **the held probe is the like-for-like one**. The probe's own axes identified (x across the limb, from MULTIS's meshes and the trials' moments): the trials' side force across the limb is 0.09 / 0.07 / 0.25 / 0.26; the model's 0.26 / 0.15 / 0.27 / 0.23 (forearm matches, upper arm 2–3 ×) |
| 3. The arm's own layer slide | **Faulty in the arm, from the first balance**: held planes drift 1.9 mm, the layers cross by up to 3.8 mm (0° after extension). ST7's fix added to the solver (`add_searched_layer_slide`, `LayerGuard`) and staged in the sleeve: the searched tie holds one way, but **with the guard the arm's first balance is not found** (with or without `folds`, which stays opt-in). The rotation measurement is written, not run; the skin's curl not run. **The skin cannot become a default yet** |
| 4. The staged forearm-ratio curl | Run after T24: **met every check** (0.10° off, contacts 0.40 / 0.69 / 0.70 mm, work +0.0001 J, BA/BL 1.31, BR/BL 0.76). **The forearm ratio is now the default**, label kept; the default curl re-recorded with it |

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
`SoftParts::membranous` (`MembranousPairing`); the default stays ST4's held planes.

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
  The arm's default path does not build the sleeve, so nothing here changes it.

## 4. The staged forearm-ratio curl, and the default (task 4)

`tissue_lift.rs` `measure_the_tissue_elbow_curling_a_two_kilogram_weight`, `TISSUE_PATH=near,matrix-anisotropic:forearm`
(the items printed: the defaults with `matrix-anisotropic:forearm` in place of `matrix-anisotropic`), `TISSUE_VERBOSE=1`,
`RAYON_NUM_THREADS=6`, on the CPU, at `d2255330` (T24 merged), the recording written to a scratch file
(`TISSUE_RECORDING_OUT`). In the default tissue arm the option reaches brachioradialis, pronator teres, ECRL and ECRB.
Log: `out/staged_curl_full.txt`. *Measured*, against T24's recorded default:

| | T24 (recorded default) | **ST8, forearm ratio 0.61** |
|---|---|---|
| claim | MET, 0.09° off, peak 110.1° | **MET, 0.10° off, peak 110.1°** |
| stray: lead-in; from the move's start | 1.38°; 1.20° | **1.38°; 1.19°** |
| into bone; between kept pairs; surfaces' overlap (limit 1 mm) | 0.40; 0.68; 0.70 mm | **0.40; 0.69; 0.70 mm** (brachialis in the humerus at 0.33 s; ECRL in ECRB at 1.15 s) |
| work: tissue on the skeleton; line muscles; damping; skeleton gained (unaccounted) | 10.449; 0.648; 0.699; 10.398 J (+0.0001) | **10.439; 0.659; 0.699; 10.400 J (+0.0001)** |
| iterations; searches | 18,166; 1,027 | 18,904; 1,111 |
| assemblies; line-search trials | 19,193; 64,570 | 20,015; 69,019 |
| steps' wall time (45 W, heavily contended) | 11,149 s (32.8 s a step) | 14,636 s (43.1 s a step); whole run 15,548 s |
| end activation: BL, BS, BA, BR, PT, ECRL, ECRB | 0.363, 0.224, 0.475, 0.277, 0.080, 0.135, 0.034 | 0.376, 0.232, 0.492, 0.287, 0.083, 0.137, 0.034 |
| end ratios BA/BL; BR/BL (*derived*) | 1.31; 0.76 | **1.31; 0.76** |
| end pull: brachialis; BL; BR; PT; ECRL | 159.1; 66.9 N; –; –; – | 171.9; 52.9; 44.1; 18.7; 25.5 N |
| relaxed triceps at the end: lateral; long; medial | 46.3; 9.8; 7.3 N | 42.3; 9.2; 7.4 N |
| model-error estimate at 1.70 s | −14.7 N·m | −15.5 N·m |

- **Every check the default curl has is met**: the motion, the contacts (all under 1 mm), the work balance. The
  flexors' shares at the end are unchanged to the printed digits. The cost rises 4 % in iterations (the forearm bodies
  are stiffer across their fibres).
- **The other measured checks the ratio reaches** are unchanged or better: T-M-transverse reads only biceps and
  brachialis, which the option leaves alone (ST6); T-F3 at the posterior forearm passes at both ratios and at the
  anterior forearm's section only with this one (ST7). No measured check is broken.
- **So, by the brief and the owner's rule for an abstract-only value, the forearm ratio is the default**
  (`tissue_defaults::DEFAULT_ITEMS`: `matrix-anisotropic:forearm`; the item `matrix-anisotropic` restores 0.2696 for the
  forearm). The label stays: flexors derived from one abstract (`yin2018swe`), extensors an analogue, judged, on the
  gap list (`gaps.toml`, the register's `FOREARM_TRANSVERSE_RATIO`).
- **The default curl's recording** (`models/arm/recordings/elbow-curl.kenrun`) is replaced by this run's: the same base
  and the new default's items, so it is the new default curl (35 frames, 2,174,333 bytes). The probe block's muscles
  follow the arm's default (`ST6_FOREARM` now `staged` by default; `off` gives 0.2696).

## 5. Recommendation

1. **Keep the forearm's own ratio as the default** (done) with its label. Its weakest point is still one abstract;
   `yin2018swe`'s full text or a transverse SWE of the forearm's extensors in MULTIS's posture would replace it
   (data requests 1.R53a, 1.ST6).
2. **Keep UA_A's section as the reading of record, failing**, and settle its cause with the section in three dimensions.
   On the CPU at 44,520 nodes it did not reach its peak in four hours on the shared machine; the CUDA lane (GPU1–GPU3)
   is the way to run it. If the 3-D section reads inside the trials, plane strain is the fault of the section, and T-F3
   should be read in 3-D on the sections, or the sections' plane-strain readings labelled with the closure's bias.
3. **The probe stays held on its line.** Compare its side force across the limb with the trials' `|Fx|/Fz` (this
   round's axes), not with `hypot(Fx, Fy)`. A free probe is not a like-for-like option: it slides off.
4. **Do not make the skin a default yet.** Its membranous layer crosses from the arm's first balance. The next solver
   step is to make the guarded, searched tie balance at the arm's first settle, for example:
   - building the sleeve on the bodies' settled shapes, so that the first balance does not carry the 3.6 mm settle;
   - or bringing the guard in over a few solves (its depth from the crossing found down to 50 μm);
   - or the guard on held planes renewed each solve, searched only in the forward tie.
   Then the forearm rotation (`measure_the_membranous_layer_through_the_forearms_rotation`, ready) and the curl with
   `TISSUE_SOFT=skin`.

## 6. For the lead

1. **The forearm ratio is the default.** Its staged curl met every check (0.10° off at 110°, contacts 0.40 / 0.69 /
   0.70 mm, shares BA/BL 1.31 and BR/BL 0.76 unchanged); the label stays abstract-only / analogue on the gap list; the
   default curl's recording was replaced by this run's.
2. **UA_A's section is stiff because its compartment is closed and plane strain forbids flow along the limb** (septa
   off 561, fascia and septa off 753; the fascia's tension 5 %). Judged; the 3-D confirmation did not finish (4 h).
   Nothing changed; it stays a failure.
3. **MULTIS held the probe freehand on a marked line; a free frictionless probe slides off the limb**, so the held
   probe is like for like. The trials' side force across the limb is 0.07–0.09 on the upper arm and 0.25 on the
   forearm (x identified as across by MULTIS's meshes and the trials' moments); the model's matches on the forearm and
   is 2–3 × on the upper arm.
4. **The arm's membranous layer crosses** (held planes: drift 1.9 mm, crossing up to 3.8 mm, from the first balance).
   ST7's fix is staged in the arm (`membranous:searched`, `membranous:folds`), but with its guard the arm's first
   balance is not found. The skin cannot be a default until it is.
5. **Owner question:** should T-F3's sections be read in 3-D (GPU) before UA_A's failure is taken as the tissue's, or
   should the plane-strain section stay the record with the closure named as its known bias?

## 7. Checks

**Workspace tests:** measure profile, `--no-fail-fast`, `--test-threads=4`, `-j 2`, at `90c60fcc` (T24 merged and the
forearm ratio the default): **1,580 passed, 60 failed, 152 ignored**. The 60 failures are, by name, exactly T24's 56
plus the four its second merge brought (`atlas_forearm::the_biceps_path_length_is_continuous_past_the_radius_shafts_end`,
three `shoulder_sites` tests): **no test changed verdict** with this round's changes or with the new default. T24 counted
1,582 / 60 / 151 with `--features biomech/parallel`; the one more ignored is this round's new rotation measurement.
- **This round's soft-tissue failures, both honest and unchanged in verdict:**
  `soft_tissue_probe::the_probe_section_matches_each_sites_measured_compliance` (T-F3, plane strain), still outside only
  on LA_A's uncounted floor; with the forearm ratio the default it now reads LA_A 260.1 and LA_P 293.9 mm/MPa (was
  293.7 and 351.0), UA_A 525.4 and UA_P 1,002.5 unchanged; and ST4's `tissue_fat_pads` pads test.
- **Within the passing tests:** the replay, bone-strain and nerve tests that read the committed curl pass on the new
  recording.
- **New and passing:** none needed a new standing test: the monitor is exercised by the probe block's standing test
  (`Block::crossed_anywhere` now runs through `SharedInterface::health`), and the default item by
  `tissue_defaults`'s test (extended: the default's own form is replaced by a named item). **New, ignored:**
  `tissue_soft::measure_the_membranous_layer_through_the_forearms_rotation`.

After merging the base again (`5d0dcff8`: defaults D1, capsule C1; no default tissue file changed, D1 section 4) the
touched tests were re-run (`biomech_arm --lib`, `soft_tissue_probe`, `soft_tissue_slip`, `bone_strain`, `nerves`,
`tissue_soft`, `muscle_transverse_swe`): the same verdicts (the pads test, T-F3's plane-strain test and the two
Mihata nerve tests fail, as on the base; the recorded-curl tests pass). The full workspace was not run again.

**Other checks:**
- Clippy (`biomech`, `biomech_arm`, all targets, measure profile, `-D warnings`): clean (after a type alias in
  `tissue_soft.rs`). rustfmt on the changed files.
- `arm_builder --check` and `--volume --check`: pass.
- `sources.py check`: 2,651 ok.
- `./book/build.sh`: built (its warning is the generated `appendix/sources.md`'s, as before).
- `labcheck`: 113 laboratories, 0 failed.
- Proofs not touched.

## 8. Sources and files

No new registry entries. Cited, already registered: `multis-wiki-invivo`, `multis-wiki-instrumented`,
`multis-probe-stl`, `neumann2018`, `schimmoeller2019probe`, `doherty2022`, `yin2018swe`, `smith2023mre`,
`romano2021`, `gennisson2010`, `tubbs2009`. Data requests (listed, never sent): `data-requests.md` 1.ST8.

Files:
- `crates/biomech/src/tissue/interface.rs` (`SharedInterface::health`, `InterfaceHealth`);
  `crates/biomech/src/tissue/coupled/layers.rs` (`add_searched_layer_slide`, `LayerGuard`);
  `crates/biomech/src/tissue/coupled/membranes.rs` (`slide_health`, `group_positions`; held-plane renewal skips a
  searched slide); `crates/biomech/src/tissue/coupled.rs` (re-export);
- `crates/biomech_arm/src/tissue_soft.rs` (`MembranousPairing`, `MEMBRANOUS_GUARD`, `SleeveFacts::faces`);
  `crates/biomech_arm/src/tissue_defaults.rs` (the default item); `crates/biomech_arm/src/tissue_viscoelastic.rs` (docs);
- `crates/biomech_arm/tests/soft_tissue_block/mod.rs` (the free probe's node, `set_side_force`, the readout at its
  offset, the table switch, the shared monitor); `crates/biomech_arm/tests/soft_tissue_probe.rs` (`ST8_PRESSURE`,
  `ST8_SEPTA`, `ST8_TABLE`, `ST8_LIMB3D`, `ST8_PROBE`, `ST8_SIDE`; `ST6_FOREARM` default `staged`);
  `crates/biomech_arm/tests/tissue_soft.rs` (the membranous monitor in the sweep; the forearm-rotation measurement);
  `crates/biomech_arm/tests/soft_tissue_slip.rs` (the new field);
- `models/arm/recordings/elbow-curl.kenrun` (the new default curl); `models/arm/register/code.toml`, `gaps.toml`;
- `tools/research/st8/` (`probe_axes.py`, `probe_frame.py`, `run_cases.sh`; logs in `out/`: `ua_a.txt`,
  `ua_a_3d.txt`, `probe_axes.txt`, `probe_frame.txt`, `st8_probe_axes.csv`, `sweep_membranous.txt`,
  `staged_curl_full.txt`).

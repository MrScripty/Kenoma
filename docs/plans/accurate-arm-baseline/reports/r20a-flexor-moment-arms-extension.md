# R20a: the elbow flexors' moment arms near extension

Research round R20, topic a, 2026-11-19. Base `feature/accurate-arm-baseline` at `d4b9d12a`. No model value, test, registry or book file was changed. Every "computed here" number comes from `tools/research/r20a/r20a_moment_arms.py` (292 of 292 match) or `r20a_atlas_slices.py` (17 of 17); see that folder's README.

Labels as in R18 and R19:
- **derived**: from sourced values plus a stated assumption;
- **(judgement)**: an opinion;
- read depth is given per source; abstract-only numbers are leads, not inputs.

## Summary

**The question.** R19d found that the model holds 0.52 of `freylaw2012`'s men's elbow flexion moment at 15° and 0.74 at 40°, but 1.05–1.13 from 65° on. It traced the shortfall to the flexors' moment arms near a straight elbow. A moment arm is the lever: the perpendicular distance from the joint's axis to the line along which a muscle pulls. This round checks that diagnosis against measured moment arms.

**How the model was read.** I re-implemented the line model of `models/arm/arm.json` in standard-library Python (`r20a_lib.py`): the joint chain, the wrapping surfaces, the scaling to another person and the muscle's isometric balance with a stretching tendon. It reproduces the build report's moment-arm tables and its Frey-Law strength row (29.6, 46.8, 66.3, 68.2, 59.1 N·m) to the printed digit. A path can therefore be edited and its strength read without a cargo build.

**What sets the model's leverage near extension.**
- From 0° to 20–35° each flexor's path lies on its **elbow cylinder**: a wrapping surface centred on the elbow axis. While a cord lies on such a cylinder, its moment arm equals the radius. So the leverage there is set by the radius alone: biceps 15.5 mm, brachialis 11.5, brachioradialis 13.2, pronator teres 10.5 (computed here).
- Without the cylinders, the attachments alone would give only −0.5 to 14 mm at 0–15°.
- The builder takes each radius as 0.98 of the closest approach of the atlas muscle's centreline to the axis (`crates/arm_builder/src/muscles.rs`).
- That faithfully follows the atlas. At the axis's level the atlas draws the centroid of brachialis's cross-section 11.4 mm in front of the axis and the biceps long head's 16.3 mm. But it draws brachialis only **3.5 mm thick in front of the humerus** there (computed here).

**What was measured.** Only cadaver tendon-excursion studies reach near extension. Tendon excursion means measuring how far a tendon slides per degree of joint rotation; the slope is the moment arm.
- `murray1995`: two alcohol-preserved arms (a 90-year-old man, an 82-year-old woman), forearm neutral, from 20–25°. Read here from the figure.
- `murray2000`: ten arms, 20–120°, peaks and averages with SDs.
- `snoeck2021`: biceps 15 mm at 9° (7 fresh arms, lacertus intact).
- No in vivo (MRI or ultrasound) moment arm of the elbow flexors below 50° was found. `akagi2012` measured 50, 80 and 110° and is closed (Access needed).

**Model against measurement**, forearm neutral. The z-score is the difference in standard deviations. Near extension the SD is a proxy (derived): the larger of the two arms' spread and `murray2000`'s between-arm CV at the peak.

| Muscle | 25°: model / cadavers (mm), z | 40° | Peak vs `murray2000` (n 10) | Average 20–120° vs `murray2000` |
|---|---|---|---|---|
| Biceps (long head) | 17.9 / 20.3, **−0.96** | 26.9 / 26.9, 0.02 | 45.9 / 47 (4), −0.3 | 36.7 / 37 (3), −0.1 |
| Brachialis | 11.4 / 15.6, **−1.85** | 14.1 / 16.9, −1.41 | 28.2 / 26 (3), +0.7 | 21.4 / 21 (3), +0.1 |
| Brachioradialis | 20.8 / 10.3, **+2.25** | 30.8 / 20.3, +1.23 | 52.0 / 77 (7), **−3.6** | 41.6 / 54 (6), −2.1 |
| Pronator teres | 10.3 / 8.1, +0.32 | 10.3 / 10.2, 0.02 | 10.5 / 17 (3), −2.2 | 9.0 / 12 (2), −1.5 |

**So the leverage near extension is not too small, except brachialis's (by about 4 mm).**
- Biceps sits at the cadaver values. Brachioradialis is *above* them near extension (its attachments, issue I9, already put its path off the cylinder by 25°).
- To give `freylaw2012`'s 56.4 N·m at 15°, every flexor's moment arm would have to be 1.96 times the model's at the same tensions: a mean of 30 mm against the model's 15. No measurement found supports that. The cadaver biceps is 20 mm at 25°.

**Path corrections from anatomy** (strength at `freylaw2012`'s size, computed here):
- **Brachialis: elbow cylinder radius 11.5 → 15.6 mm.** 15.6 mm is the mean of `murray1995`'s two arms at 25°; the slack length is re-set so the fibres stay 1.23 of optimal at 10°.
  - At 15°: 29.6 → **33.1 N·m** (z −1.98 → −1.73).
  - At 40°: 46.8 → **48.5 N·m** (−1.09 → −0.97).
  - Elsewhere: within 0.8 N·m.
  - At 17.2 mm (the woman's arm): 34.5 and 50.2 N·m.
  - Each millimetre of brachialis leverage at 15° is worth 0.79 N·m.
- **Brachioradialis:** not changed. At the cadavers' leverage it would *lose* about 1.3 N·m at 15°. `murray1995` say their wires probably underestimated it.
- **Biceps and pronator teres:** no change is supported. The biceps's tendon of origin over the humeral head (its sphere) does not enter the elbow moment arm. In supination its arm rises from 15.5 mm at 0° to 20–22 at 15°, as `murray1995` found supination moves the biceps peak towards extension.

**Conclusion.** The anatomical correction closes about 13 % of the 26.8 N·m gap at 15° (3.5 N·m). The rest is not leverage on present evidence. The remaining causes are:
1. `freylaw2012`'s unusually flat curve: 0.94 of the 90° moment at 15°. To explain it by the dynamometer reading less than the joint angle, the offset would have to be about 37°.
2. Larger in vivo leverage under contraction, which `akagi2012` reports at 50–110° but nobody has measured near extension.
3. The flexors' force–length operating range.

The register finding `elbow-flexion-near-extension` should be updated to say so.

**Open questions for the owner.**
1. Adopt the brachialis radius of 15.6 mm (a cadaver-based, derived value)? It moves the A3 margin at 15° from 1.98 to 1.73 SD and adds about 1.2 kg near the start of the curl lab (derived: 3.5 N·m × 1/1.313 / 2.24 N·m per kg, from R19d).
2. Should the builder's radius rule measure each muscle where it crosses the joint, not at its closest centreline point anywhere? For brachialis both give the same 11.4 mm here, because the atlas brachialis is thin at the joint. So the rule change alone would not help without a measured thickness.
3. Obtain `akagi2012` and an in vivo near-extension study (Access needed) before deciding whether the remaining gap is the model's or `freylaw2012`'s.

## 1. The model's moment arms, re-implemented

### 1.1 The re-implementation

`tools/research/r20a/r20a_lib.py` evaluates any muscle of `arm.json` at any joint coordinates. It re-implements:
- **The chain** (`crates/biomech_arm/src/lib.rs`): each body turns about its joint axes, written in the reference pose, by the coordinate less its reference angle.
- **The obstacles** (`crates/biomech/src/wrap.rs`):
  - a sphere;
  - a cylinder or spool, with its sense (the side it winds round), its `least_turn`, its finite ends and the `held` option;
  - several obstacles on one span, by alternating sweeps until the contact points stop moving.
- **The moment arm:** minus the derivative of the path length with respect to the angle. This equals the unit-tension generalised force the model computes.
- **The scaling** of `scaling.rs`: lengths × s, forces × m, fibres kept, the tendon taking the rest.
- **The strength test** of `crates/biomech_arm/tests/common/mod.rs`:
  - the muscles that flex are fully active, the others at 0.01 activation;
  - each muscle in isometric balance with its stretching tendon (`MuscleUnit::equilibrium`, the De Groote 2016 curves);
  - the posture is shoulder 25° flexed and forearm at −75° (supinated), as `elbow_strength_compared_with_frey_law_2012`.

**Checks** (computed here, section 1 of the script):
- the build report's biceps, brachialis and brachioradialis moment arms at 0–130° and at two forearm positions, to 0.1 mm;
- the strength row at `freylaw2012`'s size, 29.6, 46.8, 66.3, 68.2 and 59.1 N·m, to 0.1 N·m.

### 1.2 Moment arms against elbow angle (atlas size, mm; computed here)

Forearm neutral (pronation 0), every other joint at zero, as `murray1995` and `murray2000` measured:

| Muscle | 0° | 10° | 15° | 20° | 25° | 30° | 40° | 60° | 90° | 120° |
|---|---|---|---|---|---|---|---|---|---|---|
| biceps long head | 15.4 | 15.4 | 15.4 | 15.4 | 17.9 | 21.0 | 26.9 | 36.9 | 45.5 | 42.5 |
| biceps short head | 15.4 | 15.4 | 15.4 | 15.8 | 19.1 | 22.2 | 28.2 | 38.0 | 45.8 | 41.8 |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 20.3 | 26.8 | 27.7 |
| brachioradialis | 13.0 | 13.0 | 13.7 | 17.3 | 20.8 | 24.2 | 30.8 | 41.9 | 51.4 | 48.2 |
| pronator teres | 10.3 | 10.3 | 10.3 | 10.3 | 10.3 | 10.3 | 10.3 | 10.5 | 8.5 | 3.9 |

In `freylaw2012`'s posture (shoulder flexed 25°, forearm −75°, supinated):

| Muscle | 0° | 10° | 15° | 20° | 25° | 30° | 40° | 60° | 90° | 120° |
|---|---|---|---|---|---|---|---|---|---|---|
| biceps long head | 15.5 | 16.8 | 20.1 | 23.3 | 26.4 | 29.3 | 34.8 | 43.4 | 48.0 | 39.3 |
| biceps short head | 15.4 | 18.2 | 21.5 | 24.7 | 27.7 | 30.7 | 36.0 | 44.1 | 47.7 | 37.7 |
| brachialis | 11.4 | 11.4 | 11.4 | 11.4 | 11.4 | 11.4 | 14.1 | 20.3 | 26.8 | 27.7 |
| brachioradialis | 13.1 | 13.1 | 13.1 | 13.1 | 15.9 | 19.5 | 26.5 | 38.8 | 51.0 | 51.4 |
| pronator teres | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.1 | 10.2 | 9.1 | 5.2 |

### 1.3 What sets the values near extension

**The elbow cylinders.** Every flat run of the tables above is a path lying on its elbow cylinder:

| Muscle | Cylinder radius (mm) | Wrapped (neutral) |
|---|---|---|
| biceps | 15.47 | 0–~22° |
| brachialis | 11.50 | 0–~33° |
| brachioradialis | 13.16 | 0–~14° |
| pronator teres | 10.46 | 0–~45° |

**The attachments alone.** With the cylinder removed, a straight line runs from the last point above the elbow to the insertion. That gives (neutral, computed here):

| Muscle | 0° | 10° | 15° | 20° | 25° |
|---|---|---|---|---|---|
| biceps long head | 1.3 | 8.0 | 11.4 | 14.7 | 17.9 |
| brachialis | −0.5 | 3.3 | 5.2 | 7.0 | 8.8 |
| brachioradialis | 2.6 | 10.1 | 13.7 | 17.3 | 20.8 |
| pronator teres | 6.4 | 7.7 | 8.2 | 8.7 | 9.2 |

So the cylinders are what give the flexors any leverage near a straight elbow. Their radii are the only path parameters that matter at 0–20°.

**How the radii are chosen.** In `crates/arm_builder/src/muscles.rs` (the `ElbowFront` wrap), the radius is 0.98 × the least distance of the atlas muscle's centreline from the elbow axis. It is capped at 0.98 × each end point's least distance over the joints' ranges. For brachialis the cap does not bind: the insertion is 28.6 mm from the axis, on the ulnar tuberosity (computed here).

**Where the atlas draws the muscles.** `r20a_atlas_slices.py` cuts the atlas surfaces across the humerus at the axis's level (atlas pose, elbow 11.9°; computed here):

| Surface | Centroid of the cut, in front of the axis (mm) | Front-most point (mm) |
|---|---|---|
| brachialis FJ1486 | 11.4 (10.0 at 10 mm above, 11.8 at 10 mm below) | 15.1 |
| biceps long head FJ1478 | 16.3 | 18.9 |
| brachioradialis FJ1487 | 15.5 (24 mm lateral along the axis) | 28.2 |
| pronator teres FJ1474 | 14.7 | 19.8 |
| humerus FJ3368 | — | 11.6 |

Reading the table:
- The line model's 11.4 mm brachialis and 15.4 mm biceps are where the atlas puts those muscles' centres at the joint.
- The atlas brachialis is **3.5 mm thick** in front of the humerus at the axis's level, and its centroid lies **inside the bone's anterior extent**.
- No measured thickness of brachialis at the joint line is registered **(judgement: the atlas is thin here; the cadaver moment arms below suggest a line 3–6 mm further forward)**.

### 1.4 The tissue model's effective levers

P18 (`reports/p18-volume-moment.md`, the curl at 19.37°, atlas pose) gives where each body's insertion force acts. The line model at the same state is computed here.

| Muscle | Tissue, atlas surfaces | Tissue, volume surfaces | Line model |
|---|---|---|---|
| biceps long head | 21.6 mm | 19.3 mm | 23.0 mm |
| brachialis | 10.0 mm | 11.7 mm | 11.4 mm |
| brachioradialis | 16.6 mm | 21.3 mm | 13.1 mm |

The tissue model gives the same leverage near extension to within 1–8 mm: it inherits the atlas geometry. So the conclusions below hold for it too.

## 2. Measured moment arms

### 2.1 What exists, by method

| Source | Method | Subjects | Range | Near extension? | Read |
|---|---|---|---|---|---|
| `murray1995` | Tendon excursion (wire sewn to the belly, 7.5 N, position transducer, goniometer; 4th-order polynomial fit of displacement, R² > 0.995). Biceps long head only; brachialis held to the humerus by a U-bolt; brachioradialis and pronator teres through holes at their origins | 2 alcohol-preserved right arms: man 90 y (humerus 33.0, radius 24.0 cm), woman 82 y (28.5, 21.0 cm) | 25–120° reported (data 0–180°) | from 20–25° | full (figure read off the rendered page, ±1 mm) |
| `murray1995` (their SIMM model) | Computer model | — | 0–130° | yes (a model) | full |
| `murray2000` | Tendon excursion, forearm neutral, electrogoniometer, 15 Hz | 10 unembalmed (fresh-frozen) arms, 9 cadavers, both sexes | 20–120° | no (peak and average only) | full (registered) |
| `murray2002` | Same specimens; peak ∝ distance of the nearer attachment from the axis | 10 | peaks | no | full (registered) |
| `snoeck2021` | Stereophotogrammetry (Vicon) with CT; lever = distance from the action line to the mean helical axis; biceps loaded 40 N | 7 fresh arms (4 M, 3 F; 65 ± 18 y) | 9–59° | biceps 15 mm at 9° | full (R10a) |
| `miller2025` | Elbow simulator, tendon excursion, lacertus intact or cut | 10 fresh-frozen | not in abstract | the abstract says the intact lacertus increases biceps's arm below 40° | abstract |
| `ettema1998` | Elastic strings, length polynomial | 3 embalmed arms | 70–120° (angle direction ambiguous) | no | full (registered) |
| `akagi2012` | Sagittal MRI, centre-of-rotation method, at rest and at 20 and 60 % MVC | 10 young men | 50, 80, 110° | no | abstract |
| `kuxhaus2009` | Elbow simulator, tendon excursion, three forearm positions | 3 cadaver elbows | about 30–130° | no | abstract (repository copy blocked to automated access) |
| `mechtenberg2022` | Ultrasound of the biceps myotendinous junction; lever from a 2-D landmark model, **not measured** | 3 shown of 5 | 0–90° | no measured value | full (CC BY) |

Also not read: `amis1979` (computed flexion moment arms "over a full range of flexion angles", per `murray1995`'s introduction), `an1981`, `vanzuylen1988` and `pigeon1996`. `pigeon1996` is a polynomial compilation of earlier curves. All are closed (Access needed).

### 2.2 `murray1995`'s two arms, read off Fig. 4 (cm; forearm neutral)

| Muscle | Arm | 20° | 25° | 40° | 60° | 90° | 120° |
|---|---|---|---|---|---|---|---|
| Brachioradialis | man | 0.90 | 1.36 | 2.63 | 3.97 | 5.21 | 5.58 |
| | woman | — | 0.70 | 1.43 | 2.78 | 4.68 | 4.96 |
| Biceps (long head) | man | 2.05 | 2.20 | 2.85 | 3.38 | 3.75 | 3.33 |
| | woman | — | 1.85 | 2.52 | 3.35 | 3.94 | ~2.8 |
| Brachialis | man | 1.29 | 1.40 | 1.69 | 2.19 | 2.90 | ~3.4 |
| | woman | — | 1.72 | 1.68 | 2.08 | 2.42 | (1.5 at 110°) |
| Pronator teres | man | 1.29 | 1.30 | 1.56 | 1.85 | 2.20 | ~2.75 |
| | woman | — | 0.32 | 0.47 | 0.75 | 1.10 | 1.56 |

Notes:
- The man's brachioradialis starts at 0.3 cm at 14° and 0.5 at 16°.
- The authors' SIMM model at 0°: biceps 1.30, brachialis 0.90, brachioradialis 1.45, pronator teres 0.20 cm; at 15°: 1.75, 1.28, 2.20, 0.40; at 25°: 2.02, 1.55, 2.65, 0.54.

`murray1995`'s text adds:
- Supination raises the peak biceps flexion moment arm by 5 mm (man) and 7 mm (woman), and moves the peak 15–20° towards extension.
- Their wires "probably underestimated" brachioradialis's moment arm, because a wire does not have the thickness of the muscle belly.

### 2.3 Method effects (what differs between cadaver and living arms)

**Tendon excursion in cadavers**, as `murray1995` and `murray2000` did it:
- It measures the derivative of the length of a wire's path. The wire follows the tendon and the constraints the experimenters gave it (the bicipital groove, a U-bolt, a hole at the origin).
- It does not include the bulk of a contracting belly.
- The tissue is passive and lightly loaded (7.5 N).
- The donors were old (82 and 90 years) and the 1995 arms alcohol-preserved.
- The skin and fascia above the elbow were removed. That may let tendons sit closer to the joint than in a living arm **(judgement)**.

**MRI in living arms** (`akagi2012`, `sugisaki2010`):
- It takes the perpendicular distance from an estimated centre of rotation to the tendon's line, in one image.
- It includes the living bulk, and it changes with contraction. `akagi2012` (abstract) found the flexors' moment arms grew with isometric contraction, "especially evident in the flexed elbow positions", attributed to the bellies thickening.
- For the triceps, where a comparison exists:
  - In vivo, `sugisaki2010` (18 subjects): 23.9 (1.4) mm at 30° and 17.4 (1.3) at 110°.
  - Cadaver, `murray2000`: a peak of 23 (3) mm near 44°; `murray1995`: about 25 mm in the first 40°.
  - So the two methods agree there within about 1 SD.
- No such comparison exists for the flexors near extension.

**The lacertus fibrosus**, the biceps's fascial band into the forearm:
- `miller2025` (abstract) finds it increases biceps's flexion arm below 40° and decreases it above 80°.
- `snoeck2021` finds that cutting it lowers the arm to 72 % of intact on average.
- The model has no lacertus. Its biceps near extension (15.4 mm at 9°) nevertheless matches `snoeck2021`'s intact 15 mm.

**Best-informed composite near extension (derived):**
- The cadaver means at 25° are biceps 20.3, brachialis 15.6, brachioradialis 10.3 and pronator teres 8.1 mm.
- Living, contracting values are probably no smaller **(judgement, from `akagi2012`'s direction of change)**. How much larger is unknown.

## 3. Comparison, muscle by muscle

The SD is a proxy (derived). With two arms only, I use the larger of:
- their spread (|man − woman| / √2);
- `murray2000`'s between-arm CV at the peak (biceps 0.085, brachialis 0.115, brachioradialis 0.091, pronator teres 0.176) times the mean.

All computed here; model forearm neutral.

| Muscle | Angle | Cadaver mean (mm) | SD used | Model | z |
|---|---|---|---|---|---|
| biceps long head | 25° | 20.3 | 2.5 | 17.9 | −0.96 |
| | 40° | 26.9 | 2.3 | 26.9 | 0.02 |
| | 60° | 33.7 | 2.9 | 36.9 | 1.15 |
| | 90° | 38.5 | 3.3 | 45.5 | 2.14 |
| brachialis | 25° | 15.6 | 2.3 | 11.4 | **−1.85** |
| | 40° | 16.9 | 1.9 | 14.1 | −1.41 |
| | 60° | 21.4 | 2.5 | 20.3 | −0.41 |
| | 90° | 26.6 | 3.4 | 26.8 | 0.07 |
| brachioradialis | 25° | 10.3 | 4.7 | 20.8 | **+2.25** |
| | 40° | 20.3 | 8.5 | 30.8 | 1.23 |
| | 60° | 33.8 | 8.4 | 41.9 | 0.96 |
| | 90° | 49.5 | 4.5 | 51.4 | 0.44 |
| pronator teres | 25° | 8.1 | 6.9 | 10.3 | 0.32 |
| | 40° | 10.2 | 7.7 | 10.3 | 0.02 |
| | 60° | 13.0 | 7.8 | 10.5 | −0.32 |
| | 90° | 16.5 | 7.8 | 8.5 | −1.03 |

At 90° the two old arms' biceps (38.5 mm) is below `murray2000`'s ten (peak 47 (4)). The model's 45.5 sits with the ten.

**Which path makes the leverage too small near extension.**
- **Brachialis**, through its elbow cylinder radius (11.5 mm). That radius follows the atlas's thin brachialis at the joint.
- **Not biceps.** At 25° (neutral) it is 1 SD below the old arms. At 9° it matches `snoeck2021`. In supination it rises faster, as measured.
- **Not brachioradialis.** It is above the cadavers near extension because its origin and insertion, kept from the atlas (issue I9), give it 21 mm by 25° without the cylinder. It is far below them at its peak (−3.6 SD).
- **Not pronator teres.** It is within the two arms' wide spread near extension. It is low at its peak, again its atlas attachments (I9).

**The biceps's path over the humeral head.**
- The sphere wrap (radius 22.9 mm) lies on the span from the origin to the groove point. The elbow moment arm depends only on the span from the groove point to the radius, so the sphere does not change the elbow leverage.
- Changing the shoulder from 0 to 25° of flexion changes the elbow arm by 0.00 mm for the long head (held in the groove) and at most 0.24 mm for the short head at 0–40° (forearm −75°; computed here).
- `murray1995` routed their wire through the bicipital groove, as the model's held point does.

**The brachialis's wrap behaves as a pulley until about 33°.** The measured curves rise steadily from 20–25° (man 12.9 mm at 20° to 16.9 at 40°; woman flat at about 17 mm from 25 to 45°). The model's is flat at 11.4 mm to about 33°, then rises. The shape near extension is close to the woman's; the level is about 4 mm low.

## 4. Strength: where the moment at 15° comes from

### 4.1 Muscle by muscle

At `freylaw2012`'s size and posture (computed here). The tension is each muscle's tendon force at full activation.

| Muscle | 15°: arm (mm), tension (N) | 40°: arm, tension | N·m per mm of arm at 15° |
|---|---|---|---|
| brachialis | 12.0, 787 | 14.8, 873 | 0.79 |
| biceps long head | 21.0, 390 | 36.4, 354 | 0.39 |
| biceps short head | 22.5, 267 | 37.7, 245 | 0.27 |
| brachioradialis | 13.8, 133 | 27.7, 138 | 0.13 |
| pronator teres | 10.6, 220 | 10.5, 264 | 0.22 |
| the five | 27.8 N·m of 29.6 | 41.6 N·m of 46.8 | |

### 4.2 How far leverage could close the gap

- The gap at 15° is 56.4 − 29.6 = **26.8 N·m**.
- At the same tensions (1798 N), closing it needs the five flexors' moment arms **1.96 times** as long: a tension-weighted mean of 30.3 mm, against the model's 15.5 and the cadavers' 10–20 mm at 25°.
- No measurement found supports that.

### 4.3 An angle offset instead?

If `freylaw2012`'s "15°" were a larger joint angle (the arm compressing on the pad under maximal effort), the model would match it only at about 52° (computed: 32.3 N·m at 20°, 35.4 at 25°, 38.3 at 30°, 46.8 at 40°, 66.3 at 65°). That is an offset of about 37°: not plausible **(judgement)**.

## 5. Proposed corrections and their gains

All at `freylaw2012`'s size; z against `freylaw2012`'s men; computed here. Each variant re-sets the tendon slack length so the fibres are as long as before at the builder's calibration pose: every joint at zero, elbow 10° (brachioradialis 0°).

| Variant | 15° (N·m, z) | 40° | 65° | 90° | 110° |
|---|---|---|---|---|---|
| As built | 29.6, −1.98 | 46.8, −1.09 | 66.3, 0.26 | 68.2, 0.62 | 59.1, 0.19 |
| Brachialis elbow radius 15.6 mm | **33.1, −1.73** | **48.5, −0.97** | 66.5, 0.27 | 67.5, 0.57 | 58.3, 0.14 |
| Brachialis elbow radius 17.2 mm | 34.5, −1.62 | 50.2, −0.86 | 66.5, 0.27 | 67.2, 0.54 | 57.9, 0.11 |
| `freylaw2012` men (SD) | 56.4 (13.5) | 62.9 (14.8) | 63.0 (12.9) | 60.3 (12.6) | 56.4 (14.0) |

**Proposal 1: brachialis elbow radius 15.6 mm** (derived; for a modelling round).
- **Basis:**
  - the mean of `murray1995`'s two arms at 25° (14.0 and 17.2 mm);
  - consistent with `murray1995`'s SIMM model (15.5 mm at 25°);
  - with the radius as the moment arm while the path is wrapped (15.5 mm at 25 and 40°, computed here).
  - Anatomically, it puts brachialis's line 4 mm in front of the humerus at the joint line, where the atlas draws the muscle 3.5 mm thick **(judgement: a living brachialis is thicker there; no measurement of its thickness at the joint line is registered)**.
- **Effect:**
  - brachialis z near extension goes from −1.85 to about 0;
  - strength at 15° rises by 3.5 N·m and at 40° by 1.7;
  - from 65° on it falls by up to 0.8 N·m (fibres a little shorter in flexion).
  - The ratio of the model's moment at 15° to its own at 90° goes from 0.43 to 0.49.
- **How:** in `spec.toml`, give brachialis's `elbow_front` wrap a measured radius instead of the centreline rule (a `radius` key, or a rule that measures the muscle where it crosses the joint plus a stated thickness). The tendon slack length then follows from the existing calibration.

**Proposal 2: no change to biceps, brachioradialis or pronator teres.**
- Biceps sits at the measurements.
- Brachioradialis near extension is above the cadavers. At their leverage it would lose 1.3 N·m at 15° (computed here, at the same tension), and the wire method underestimates it.
- Pronator teres is within their spread.
- Their peak deficits (brachioradialis −3.6 SD, pronator teres −2.2) are the attachment question of issue I9, not this one.

**Proposal 3: record the remaining gap as a measured disagreement with a changed cause.** Proposed text for the register finding `elbow-flexion-near-extension`:

> Leverage near extension accounts for at most 3.5 of the 26.8 N·m at 15° (brachialis's elbow radius, R20a). The other flexors' moment arms near extension are at or above the only measurements reaching there (`murray1995`, two cadaver arms from 20–25°; `snoeck2021`, biceps at 9°). To reach `freylaw2012`'s 56.4 N·m, every flexor moment arm would have to double. The remaining shortfall is either `freylaw2012`'s flat curve (0.94 of the 90° moment at 15°) or a living, contracting leverage near extension that no study has measured.

**What it means for the curl lab.**
- Near the start, the model's capacity rises by about 3.5/1.313 = 2.7 N·m at the atlas size (derived, from the 15° gain).
- At R19d's 2.24 N·m per kg, that allows about 1.2 kg more near the start (derived).
- The mid-move limit (26.9 N·m needed at 9 kg, 56°) is barely changed: brachialis is off its cylinder by 56° at either radius, so there it is changed only through its fibre length. The lab's measured limit of 8.5 kg (R19d) is unaffected.

## Proposed CSV rows

For a new file `reference/measurements/a_murray1995_fig4_flexion_moment_arms.csv` (read off the figure; ±0.1 cm):

```
specimen,muscle,elbow_flexion_deg,moment_arm_cm,moment_arm_m,forearm,method,subjects,locator,read_method,source_id
male,brachioradialis,25,1.36,0.0136,neutral,tendon excursion (wire 7.5 N) dL/dtheta of 4th-order fit,right arm alcohol-preserved 90 y; humerus 33.0 cm radius 24.0 cm,"Fig. 4, p. 519",read off rendered page 300 dpi,murray1995
male,brachioradialis,40,2.63,0.0263,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,biceps brachii long head,25,2.20,0.0220,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,biceps brachii long head,40,2.85,0.0285,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,brachialis,20,1.29,0.0129,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,brachialis,25,1.40,0.0140,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,brachialis,40,1.69,0.0169,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,pronator teres,25,1.30,0.0130,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
male,pronator teres,40,1.56,0.0156,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,brachioradialis,25,0.70,0.0070,neutral,as above,right arm alcohol-preserved 82 y; humerus 28.5 cm radius 21.0 cm,"Fig. 4, p. 519",as above,murray1995
female,brachioradialis,40,1.43,0.0143,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,biceps brachii long head,25,1.85,0.0185,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,biceps brachii long head,40,2.52,0.0252,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,brachialis,25,1.72,0.0172,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,brachialis,40,1.68,0.0168,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,pronator teres,25,0.32,0.0032,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
female,pronator teres,40,0.47,0.0047,neutral,as above,as above,"Fig. 4, p. 519",as above,murray1995
```

The 60°, 90° and 120° values of section 2.2 follow the same pattern. The SIMM-model values belong in a separate model file (`b_`), not with the measurements.

## Proposed book sections

1. **"Leverage near a straight elbow"** (muscle-paths chapter, after wrapping surfaces).
   - Principle: a cord lying on a cylinder centred on the joint axis has a moment arm equal to the radius, whatever the angle. So near extension the elbow flexors' leverage is set by how far in front of the joint the muscles lie, not by where they attach.
   - It shows the model's flat runs, the cadaver curves, and the 3.5 mm-thick atlas brachialis.
   - Prerequisites: moment arm as −dL/dθ, wrapping surfaces.
2. **"Is it the lever or the measurement?"** (whole-arm-1d, after "Speed costs strength").
   - Principle: a disagreement between a model and a strength curve can be traced muscle by muscle. Here leverage accounts for 13 % of it, and the rest points at the measured curve or at unmeasured living leverage.
   - Prerequisites: strength test, R19d's curl capacity.

## Proposed labs

1. **"Move the brachialis's pulley"**
   - A slider sets the elbow cylinder's radius (8–20 mm).
   - Plots: brachialis's moment arm against angle with `murray1995`'s two arms; the flexion moment at 15° and 40° against `freylaw2012`'s mean ± SD.
   - Compute: about 30 path evaluations per redraw (one cylinder each), well under 1 ms in WASM.
2. **"Cylinder or no cylinder"**
   - A toggle removes each flexor's elbow cylinder. The reader sees the leverage at 0–20° collapse to the attachments' 0–14 mm.
   - Compute: the same.

## Proposed Lean statements

**Provable:**
1. A taut cord wrapped on a circle of radius r centred on the joint axis has length L(θ) = c − rθ while the wrap persists, so its moment arm −dL/dθ equals r exactly. This is the reason the model's tables are flat.
2. The moment arm of a single straight segment pulling on the distal body is at most the perpendicular distance of its distal end from the axis.
3. At fixed tensions, the joint moment is linear in each moment arm: ΔM = F Δr.

**Must be tested:**
- that tension is unchanged when the radius changes (it is not: fibre length moves; section 5 computes it);
- that the cadaver curves represent living, contracting arms.

## Sources

| Proposed id | Citation | URL / DOI | Licence | Read depth |
|---|---|---|---|---|
| `murray1995` (registered) | Murray WM, Delp SL, Buchanan TS (1995). Variation of muscle moment arms with elbow and forearm position. J Biomech 28:513–525. | doi:10.1016/0021-9290(94)00114-J; authors' copy (research.me.udel.edu) | closed | full (methods p. 513–514; Fig. 4 read off the rendered page at 300 dpi, axes from the tick marks) |
| `murray2000` (registered) | Murray WM, Buchanan TS, Delp SL (2000). The isometric functional capacity of muscles that cross the elbow. J Biomech 33:943–952. | doi:10.1016/S0021-9290(00)00051-8 | closed | full (methods re-read: 10 unembalmed arms, 20–120°, forearm neutral) |
| `murray2002` (registered) | Murray WM, Buchanan TS, Delp SL (2002). J Biomech 35:19–26. | doi:10.1016/S0021-9290(01)00173-7 | closed | as registered |
| `snoeck2021` (registered) | Snoeck O, Coupier J, Beyer B, et al. (2021). The biomechanical role of the lacertus fibrosus of the biceps brachii muscle. Surg Radiol Anat 43:1587–1594. | doi:10.1007/s00276-021-02739-0 | unknown | as registered (full in R10a) |
| `miller2025` (registered) | Miller MC, Schimoler PJ, et al. (2025). The lacertus fibrosus substantially alters flexion and supination moment arms. J Biomech 187:112760. | doi:10.1016/j.jbiomech.2025.112760 | CC BY-NC-ND 4.0 | abstract (Europe PMC: not open access) |
| `akagi2012` (registered) | Akagi R, Iwanuma S, Hashizume S, Kanehisa H, Yanai T, Kawakami Y (2012). In vivo measurements of moment arm lengths of three elbow flexors at rest and during isometric contractions. J Appl Biomech 28:63–69. | doi:10.1123/jab.28.1.63 | closed | abstract |
| `sugisaki2010` (registered) | Sugisaki N, et al. (2010). J Biomech 43:2844–2847. | doi:10.1016/j.jbiomech.2010.06.013 | closed | abstract (as registered) |
| `ettema1998` (registered) | Ettema GJC, Styles G, Kippers V (1998). Hum Mov Sci 17:201–220. | doi:10.1016/S0167-9457(97)00030-4 | closed | as registered |
| `freylaw2012` (registered) | Frey-Law LA, et al. (2012). J Appl Biomech 28:726–737. | doi:10.1123/jab.28.6.726 | closed (author manuscript) | as registered |
| `kamineni2015-brachialis`, `cage1995` (registered) | brachialis ulnar footprint | as registered | | as registered |
| `kuxhaus2009` | Schimoler PJ, Kuxhaus L, Miller MC, Vipperman JS (2009). Validation of a feedback-controlled elbow simulator design: elbow muscle moment arm measurement. J Med Devices (2009). | https://d-scholarship.pitt.edu/35339/ | "Copyright not evaluated" | abstract (repository record) |
| `mechtenberg2022` | Mechtenberg M, Grimmelsmann N, Meyer HG, Schneider A (2022). Manual and semi-automatic determination of elbow angle-independent parameters for a model of the biceps brachii distal tendon based on ultrasonic imaging. PLoS ONE 17:e0275128. | doi:10.1371/journal.pone.0275128; PMC9536606 | CC BY 4.0 | partial (first 100,000 characters; the lever is modelled, not measured) |
| `pigeon1996` | Pigeon P, Yahia LH, Feldman AG (1996). Moment arms and lengths of human upper limb muscles as functions of joint angles. J Biomech 29:1365–1370. | doi:10.1016/0021-9290(96)00031-0 | closed | not read (lead) |
| `amis1979` (registered) | Amis AA, Dowson D, Wright V (1979). Muscle strengths and musculo-skeletal geometry of the upper limb. Eng Med 8:41–48. | doi:10.1243/emed_jour_1979_008_010_02 | closed | not read (lead) |
| `an1981` (registered) | An KN, Hui FC, Morrey BF, Linscheid RL, Chao EY (1981). J Biomech 14:659–669. | doi:10.1016/0021-9290(81)90048-8 | closed | not read (lead) |
| `vanzuylen1988` | Van Zuylen EJ, van Velzen A, Denier van der Gon JJ (1988). A biomechanical model for flexion torques of human arm muscles as a function of elbow angle. J Biomech 21:183–190. | (DOI not checked) | closed | not read (lead; compiled in `murray1995` Table 4) |
| `kawakami1994` | Kawakami Y, Nakazawa K, Fujimoto T, et al. (1994). Specific tension of elbow flexor and extensor muscles based on magnetic resonance imaging. Eur J Appl Physiol 68:139–147. | PMID 8194543 | closed | not read (lead: MRI moment arms) |
| BodyParts3D 4.0 (registered `bodyparts3d-2009`) | FJ1486, FJ1478, FJ1487, FJ1474, FJ3368 | committed | CC BY 4.0 | geometry, computed here |

## Access needed

| Citation | DOI / URL | What it would give | Who to ask |
|---|---|---|---|
| Akagi et al. 2012, J Appl Biomech 28:63 | 10.1123/jab.28.1.63 | living biceps, brachialis and brachioradialis moment arms at 50°, rest and contracted: the size of the living-versus-cadaver and rest-versus-contraction effect | library; or the authors (Akagi, Shibaura Institute of Technology) |
| Amis, Dowson & Wright 1979, Eng Med 8:41 | 10.1243/emed_jour_1979_008_010_02 | flexion moment arms over the full range, including 0–20° | library |
| Pigeon, Yahia & Feldman 1996, J Biomech 29:1365 | 10.1016/0021-9290(96)00031-0 | polynomial moment arm curves of 13 arm muscles from 0° (a compilation; would show which source reaches extension) | library |
| Miller et al. 2025, J Biomech 187:112760 (CC BY-NC-ND) | 10.1016/j.jbiomech.2025.112760 | biceps moment arm at small angles, lacertus intact and cut, 10 fresh arms; derived values may feed the model under the licence policy | publisher page (blocked to automated access); the authors (Allegheny General Hospital) |
| Kuxhaus/Schimoler et al. 2009 (Pitt repository) | d-scholarship.pitt.edu/35339 | brachialis, biceps and pronator teres arms from about 30° in a simulator | open repository; blocked to automated download, a manual download would do |
| Van Zuylen et al. 1988; An et al. 1981; Kawakami et al. 1994 | see Sources | further cadaver or MRI moment arms, possibly near extension | library |
| Any in vivo (MRI or ultrasound) elbow-flexor moment arm at 0–30°, contracted | none found | whether living leverage near extension exceeds the cadaver values: the remaining candidate cause of the 15° gap | a literature round, or a measurement request (an MRI group such as Akagi's or Sugisaki's) |
| A measured thickness of brachialis in front of the joint at the joint line (MRI or ultrasound, elbow extended) | none registered (`tagliafico2013` has ultrasound of the distal brachialis) | an anatomical basis for brachialis's elbow radius independent of moment-arm studies | a literature round |

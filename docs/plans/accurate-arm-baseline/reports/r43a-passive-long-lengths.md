# R43a: passive muscle force at long lengths, the finger extensors' operating lengths, and Frey-Law's 15°

Written 2026-11-29 by research lane R43a on `worktree-agent-a5c4207c74de55dcb`, from `feature/accurate-arm-baseline` at `dc2af0ef` (equal to GitHub's `main` after the 2026-11-29 rewrite).

**The brief.** The line muscles use `persad2021`'s passive curve (shape 9.86, strain 0.50 at F0). Its measured range ends at a normalised fibre length l ≈ 1.34. Beyond that the curve is extrapolated, and two tests fail (`passive-m1.md` sections 6.1 and 7):
- the grasp tenodesis test: `extensor_indicis` goes beyond 1.34 and needs over 5 F0;
- `freylaw2012`'s elbow flexion at 15°: −2.03 SD.

The lead's decision is that passive force beyond the measured range is unmeasured. It is flagged and data are requested; nothing is tuned. Three questions:
1. What measured human passive force–length exists beyond l = 1.3, especially for the forearm and elbow muscles?
2. What are the finger extensors' measured operating lengths at full wrist and finger flexion? Does extensor indicis reach l > 1.34 in the tenodesis posture?
3. Is the Frey-Law comparison at 15° like for like, and what else is measured near full extension?

**How it was done.**
- One research helper read the Frey-Law protocol and the near-extension literature (question 3). Its readings are marked "(helper)", and its downloads are in `local/research-data/r43a-helper/`. The lane re-read the two decisive passages itself: Frey-Law's processing sentence and `pinter2010`'s Table 1.
- The lane's own downloads are in `local/research-data/r43a/`. Nothing from either directory is committed, and nothing in them was run.
- The arithmetic is in `tools/research/r43a/r43a_passive.py` (`python3 -I`, 5 of 5 checks, under a second). Its output is in `out_r43a_passive.txt`.
- No cargo, build, test or simulation was run (low-resource mode). No model value, test or default was changed.
- The full book build (`./book/build.sh`) and labcheck were not run.

**Labels.**
- *Measured*: a printed value, with its registry id. New ids are in `reference/sources/r43a.toml`.
- *Derived*: our arithmetic, with how it was done.
- *Judged*: a reading of the evidence that no number states.

**Words.**
- **l**: the model's normalised fibre length, fibre length over optimal fibre length. For a measured sarcomere length it is that length over 2.7 µm, the model's rule (`spec.toml`; R29a section 1.1).
- **F0**: a muscle's peak isometric force, PCSA × 58.7 N/cm². So 1 F0 of passive force is a stress of 587 kPa.
- **Whole muscle, fascicle, fibre**: three scales of passive test. A fascicle is a bundle of fibres in its connective-tissue sheath. Passive stiffness does not scale between them (`bindermarkey2021`, `ward2020`), so only whole-muscle data are like for like with a line muscle.
- **Laser diffraction, microendoscopy**: two ways to measure sarcomere length in a living muscle. Laser diffraction is done during surgery. Microendoscopy (second-harmonic imaging) uses a needle-sized probe through the skin.
- **Tenodesis**: the passive coupling of wrist and fingers. Flexing the wrist stretches the finger extensors and opens the hand; extending it closes the hand.
- **Set angle, real angle**: the angle a dynamometer is set to, and the joint's actual angle during a contraction. Straps and soft tissue let the joint move.

## Summary

| Question | Answer | Label |
|---|---|---|
| 1. Measured passive force beyond l = 1.3 | **No human whole-muscle passive force has been measured beyond l = 1.344**, for any muscle; for arm muscles there is none at any length on the model's axes. `persad2021`'s gracilis ends at 3.63 ± 0.07 µm (l 1.344, n 11). The nearest data beyond it are FCU fascicles to 4.0 µm (l 1.48; `debruin2014`, 10 controls, 20 °C): fascicle scale, so not like for like. | measured (absence: searched) |
| What the nearest data say about the extrapolation | Two independent signs that the exponential overshoots beyond l ≈ 1.4. (a) Between 3.5 and 4.0 µm, FCU fascicle stress rises at 3.2 per unit of l, against the curve's 19.7. At l 1.48 the curve gives 0.69 F0 against the fascicles' 0.25. (b) A spastic FCU at full wrist extension carried 0.7–18 % of its maximum active force (`smeulders2004jor`, 14 patients). Normal FCU sits at l 1.54–1.56 there (`lieber1997fcu`, `lieber1996fcu`), where the curve gives 2.2–3.5 F0. | derived numbers; judged reading (both are unlike) |
| Do real arm muscles reach l > 1.34? | **Yes, at ordinary joint limits, measured during surgery:**<br>- ECRB 1.41–1.43 (`ljung1999`, `lieber1997acta`);<br>- brachioradialis 1.42 at full extension (pooled, n 19);<br>- transferred muscles 1.40 (`friden1998`, n 22);<br>- FCU 1.54–1.56 at full wrist extension (n 5).<br>The flagged domain therefore covers real postures, not only modelling artefacts. | measured; l derived |
| 2. Extensor indicis and the finger extensors | **No extensor indicis sarcomere length has been measured in any posture.** Extensor digitorum, in vivo with the fingers fully flexed (wrist braced, angle not stated), is 3.15–3.39 µm, l 1.21 (`llewellyn2008`, 3 adults). From fingers extended to fully flexed it changes only 0.15 µm (0.057 of l). The line's 7.4 mm MCP lever alone gives 0.20 of extensor indicis's L0 per 90° of MCP flexion. ECRB in vivo at 45° of wrist flexion is l 1.33 (`cromie2013`, n 7). | measured; derived; whether the real EI exceeds 1.34 at 60° of wrist flexion with the fingers closed is **judged plausible (about 1.3–1.45), and 1.58 is judged unlikely** |
| Tenodesis, joint level | Measured: with the wrist flexed 60° and the MCP near its flexion limit, the multi-joint (extrinsic) tissues carry a median 88 % of the passive MCP moment (`knutson2000`, 8 subjects; abstract only). The extensors' passive pull is real in that posture; it is measured as a moment, which the model can be tested against once the full text is read. | measured (abstract) |
| 3. Frey-Law at 15° | **The comparison is probably not like for like, and passive force is not the cause.**<br>- Frey-Law subtracted each angle's relaxed torque ("Angle-specific passive torque was subtracted", re-read), so passive tissue is not in the measured 56.4 N·m at all.<br>- The model's relaxed moment there is about 0.5 N·m; the shortfall is 27.4 N·m.<br>- Frey-Law's angles are set angles. The only elbow study that measured both found a set 10° to be a real 32 ± 3° (SEM) during flexion MVCs, and a set 20° a real 38° (`pinter2010`, 11 adults).<br>- Frey-Law's 15° is 0.90 of the peak; Pinter's real 32° is 0.52 of the peak (derived). | measured; derived; judged transfer of Pinter's angle shift |
| Like-for-like tests | No test is loosened. Additions:<br>- the model's relaxed moment subtracted per angle, as Frey-Law did;<br>- a printed comparison at the Pinter-mapped real angle (about 35°: −1.04 SD, judged);<br>- a `pinter2010` normalised torque–angle test against real angles;<br>- a `knutson2000` extrinsic MCP-moment test for tenodesis, once read in full. | proposals |
| Correction | `passive-m1.md` section 2 prints f(1.34) = 0.084. The curve gives **0.043** there (0.084 is at l 1.374). f(1.344) = 0.046 F0 = 27.1 kPa reproduces `persad2021`'s JC4, 27.8 kPa. | derived |

## 1. The curve and its measured range

`crates/biomech/src/muscle/curves.rs`, with k = 9.86 and e0 = 0.50 (`passive-m1.md` section 2):

```
f(l) = (exp(k (l − 1) / e0) − exp(k (0.2 − 1) / e0)) / (exp(k) − exp(k (0.2 − 1) / e0))
```

| l | 1.20 | 1.31 | 1.34 | 1.344 | 1.40 | 1.42 | 1.44 | 1.48 | 1.50 | 1.54 | 1.56 | 1.58 | 1.60 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| f, F0 | 0.0027 | 0.024 | 0.043 | 0.046 | 0.139 | 0.207 | 0.306 | 0.674 | 1.00 | 2.20 | 3.26 | 4.84 | 7.19 |

Computed in the script, section 1 (derived).
- **Where the measured range ends.** `persad2021`'s longest configuration, JC4, is 3.63 ± 0.07 µm, l 1.344. Whether the ± is an SD or an SE is not stated (registry note). So the per-patient maxima may reach somewhat further, but they are in figure images only (data request).
- **Where the tests fail.** 5 F0, the stretchy tendon's search limit, is reached at l 1.582. 1 F0 is reached at 1.500. Both lie well past the last measured point.
- **The rate.** From JC1 to JC4 the measured stress rises at 19.8 per unit of l. The curve's is k/e0 = 19.7 (derived; check 3). Nothing measures whether that rate holds beyond JC4.

## 2. Question 1: measured passive force–length beyond l = 1.3

### 2.1 What exists

| Source (read) | Scale, muscle | n, sex, age | Method | Normalisation | Range reached | Like for like with the model's l and F0? |
|---|---|---|---|---|---|---|
| `persad2021` (full) | whole gracilis, in vivo | 11 (10 M, 1 F), 33 ± 12 y; brachial plexus injury, the gracilis healthy | buckle transducer on the distal tendon, 4 joint configurations; sarcomere length from one proximal biopsy | stress over PCSA (6.8 cm²); sarcomere length | to 3.63 µm, **l 1.344**, 27.8 kPa | **yes**, the only one: one leg muscle, one sarcomere site |
| `persad2023` (abstract, new); `lieber2025` (full) | the same cohort | as above | models tested against the measured passive force and fibre length | — | as above | context: subject-specific Hill models still err by up to 37 % in passive force. The gracilis's measured MTU slack length is 81 % of the modelled value, and its optimal fibre length 46 % (`lieber2025`) |
| `debruin2014` (full) | FCU fibres and fascicles, biopsies | 10 controls (3 M, 7 F, 21–62 y) | relaxing solution, **20 °C**, 4-min stress relaxation | stress; sarcomere length | **to 4.0 µm, l 1.48**: fascicles about 37, 81, 147 kPa at 3.0, 3.5, 4.0 µm (Fig. 2A, approximate) | no: fascicle scale and cold. Shape only |
| `friden2003` (abstract, new) | single fibres, upper-extremity surgery | 35 normal fibres, 15 spastic | isolated fibre segments | sarcomere length | normal fibres slack at 2.20 µm; modulus 28 kPa (range not in the abstract) | no (fibre scale) |
| `lieber2003` (abstract) | fibre bundles, upper limb | 21 normal, 9 spastic patients | bundle tangent moduli | sarcomere length | moduli only | no (bundle scale) |
| `smeulders2004jor` (abstract, new); `smeulders2004` (method) | **whole FCU, intraoperative** | 14 with cerebral palsy | stimulation and a force transducer; wrist fully flexed and extended | force as a fraction of maximum active force; **no sarcomere length** | full wrist extension: passive 0.7–18 % of maximum active, active still over 80 % | no: spastic muscle, and no length axis. An order-of-magnitude bound only |
| `eby2015` (full) | biceps long head, in vivo, shear-wave elastography | 45 adults of 20–29 y | relaxation by eye | elbow angle | shear modulus 16.13 ± 4.51 kPa at full extension, 5.23 ± 1.86 at 90° | no: a modulus, not a force. Calibrating modulus to force needs a force measurement (`koo2013`, ex vivo chicken) |
| `ellis2023` (full) | biceps elastography against passive elbow torque | 9 stroke survivors, 57 ± 10 y | 1-DOF device, shoulder abducted 90° | angle | 90°–30° of flexion only; non-paretic arm 0.82 ± 0.88 N·m | no: stroke, and not near extension |
| `ward2020`, `winters2011` (abstracts) | rabbit, all scales | — | — | — | — | no; they show why scale matters |

**Searched and not found** (Europe PMC queries for intraoperative passive tension, microendoscopy, elastography with force, and passive force against sarcomere length in forearm, wrist and elbow muscles):
- a passive force of any normally innervated human arm muscle against sarcomere length;
- any human whole-muscle passive force beyond 3.63 µm;
- an elastography study of the forearm extensors or flexors through full wrist flexion that is calibrated to force.

### 2.2 What the nearest data say about the extrapolation (derived numbers, judged reading)

1. **Shape.** Script section 2.
   - The FCU fascicles' passive stress rises at 4.2 per unit of l from 3.0 to 3.5 µm, and at 3.2 from 3.5 to 4.0 µm. The persad curve rises at 19.7.
   - So the fascicles are stiffer than the curve at moderate lengths (0.138 F0 against 0.018 at l 1.30) but rise five to six times more slowly. The curve passes them near l 1.42; at l 1.48 it gives 0.69 F0 against their 0.25.
   - *(judgement)* A fascicle is not a whole muscle, and 20 °C is not 37 °C. `bindermarkey2021` puts the human muscle:fascicle ratio of exponential stiffness at 7.2. Yet the whole gracilis at 3.63 µm (27.8 kPa) carries less stress than FCU fascicles at 3.5 µm (81 kPa). The two scales are not ordered as the ratio says, so neither can set the other's level. What the fascicles do show is a human forearm tissue whose rate of rise falls with length, rather than holding steady as an exponential does.
2. **Level at the end of the wrist's range.** Script section 5.
   - Normally innervated FCU sits at 4.16 ± 0.15 µm (SEM, n 5) with the wrist fully extended (`lieber1997fcu`), and at 4.22 ± 0.24 µm with the fingers flexed too (`lieber1996fcu`). That is l 1.54 and 1.56, where the curve gives 2.2 and 3.5 F0.
   - The one whole-muscle passive force at that posture is spastic FCU's 0.007–0.18 of maximum active force (`smeulders2004jor`). Spastic muscle is if anything stiffer (`friden2003`, `lieber2003`), and spastic FCU sits longer than normal FCU (`lieber2002`).
   - *(judgement)* The two populations differ and the 2004 paper gives no sarcomere length, so this is not a test. But a factor of more than ten between the extrapolation and the only measurement at that posture is strong evidence that the exponential overshoots beyond l ≈ 1.45.
3. **The domain is real.** Script section 3. Measured operating lengths beyond 1.344:
   - ECRB 3.81–3.85 µm intraoperatively (l 1.41–1.43);
   - brachioradialis 3.83 µm at full extension (1.42);
   - muscles at tendon-transfer attachment 3.78 ± 0.52 µm (1.40);
   - FCU 4.16–4.22 µm (1.54–1.56).

   So the 31 model muscles that exceed 1.34 somewhere (`passive-m1.md` section 7) are not all artefacts of the model's slack lengths. Real muscles go there, and their passive force there is unmeasured.

### 2.3 How the model should use it

| Item | Use | Label |
|---|---|---|
| The curve's measured domain, l ≤ 1.344 (3.63 µm) | Record it as the curve's measured bound. Flag every pose and test that puts a muscle beyond it, with the muscle, its l and its force, as the lead decided | measured |
| The curve beyond 1.344 | Unchanged. Not capped, not refitted, not given a linear tail: none is measured | — |
| FCU fascicle rates, the spastic FCU bound | Evidence for the flag and for the data request; never inputs | judged |
| Measured operating lengths beyond 1.344 (ECRB, brachioradialis, FCU) | Already inputs where they are like for like (ECRB, brachioradialis). They are the list of real postures the flag will reach | measured |
| The correction f(1.34) = 0.043 | Fix the number in the next book or report pass that quotes `passive-m1.md` section 2 | derived |

## 3. Question 2: the finger extensors' operating lengths, and the tenodesis posture

### 3.1 How the model sets extensor indicis

- `extensor_indicis` takes `operating = "middle"` (`spec.toml`): its fibres are 1.00 at the middle of its range of length. The fibre lengths come from `holzbaur2005` (L0 59 mm, pennation 6°).
- That rule is **assumed**, on lower-limb evidence (`ward2009`; the `[operating.middle]` note).
- The build's range (0.64–1.36) is taken over the wrist alone, "finger joints are not modelled" for the line. The grasp then adds the hand tendon's levers: MCP 7.4 mm (`lee2015-finger`), with the PIP and DIP on the bony floor.
- So in the tenodesis test the finger closure adds excursion that the middle-of-range rule never saw. The failure is at 60° of wrist flexion with the fingers at the bisection's bound.

### 3.2 Measured lengths

| Muscle | Source (read) | n, sex, age | Method | Posture | Sarcomere length | l (derived) |
|---|---|---|---|---|---|---|
| extensor indicis | none found (Europe PMC: sarcomere length with intraoperative, microendoscopy, transfer; the WALANT excursion series of Zukawa et al. 2026 (a lead, section 7) gives excursion distances, not lengths) | — | — | — | — | **missing** |
| extensor digitorum, proximal | `llewellyn2008` (full, R37a) | 3 healthy adults (sex, age not reported) | microendoscopy | forearm and wrist braced (angles not stated); fingers fully flexed / fully extended | 3.15, 3.39, 3.25 / 2.97, 3.24, 3.12 µm (SEM over trials) | **1.21 / 1.15** |
| ECRB | `cromie2013` (full) | 7 (4 M, 3 F), 33 ± 13 y | microendoscopy | elbow about 45°, pronated; wrist flexed 45° / extended 45° | 3.58 ± 0.19 / 2.93 ± 0.29 µm | **1.33** / 1.09 |
| ECRB | `ljung1999` (full); `lieber1997acta` (full) | 7; 13 (8 M), 53 ± 8 y | intraoperative laser diffraction | elbow 20°, forearm neutral; wrist neutral at four elbow angles | 3.85 ± 0.07; 3.34–3.81 µm | 1.43; 1.24–1.41 |
| FCU (an antagonist, for the wrist's range) | `lieber1997fcu`, `lieber1996fcu` (abstracts) | 5 radial-palsy patients each | intraoperative | full wrist extension (fingers flexed in 1996) | 4.16 ± 0.15; 4.22 ± 0.24 µm (SEM) | 1.54; 1.56 |
| EDC, EIP, FDS, FDP in cadavers | `lieber1992` (full) | 154 muscles | laser diffraction, fixed with elbow 90°, wrist neutral | fixed posture only | normalisation constants, not operating lengths | — |

**Excursion: sarcomeres against the line.** Script section 4.
- In `llewellyn2008`'s three adults, the extensor digitorum's sarcomeres lengthen 0.15 µm from fingers extended to fully flexed: **0.057 of l** (derived).
- The model's 7.4 mm MCP lever alone gives 11.6 mm per 90° of MCP flexion: **0.20 of extensor indicis's 59 mm L0** (derived; tendon stretch ignored). The PIP and DIP add to that.
- ECRB's measured change over 90° of wrist motion is 0.24 of l (`cromie2013`).
- *(judgement)* Several things weaken the comparison:
  - three subjects;
  - finger postures that are not quantified;
  - a probe site whose finger slip is not stated;
  - intertendinous connections between the slips.

  Even so, the measured sarcomere excursion for full finger flexion is a quarter or less of what the rigid-tendon line gives the fibres. That is the same direction as R29b's fascicle shares (triceps 0.75, brachialis 0.65), and larger. The line model gives all of the tendon unit's excursion to its fibres; the living extensor does not.

### 3.3 Does the real extensor indicis pass l = 1.34 in the tenodesis posture?

- **Not measured.** No extensor indicis length exists, and no extensor digitorum length exists with the wrist and fingers flexed together.
- **Bounds** *(judgement)*:
  - The extensor digitorum is at 1.21 with the fingers flexed and the wrist braced (probably near neutral).
  - ECRB, a wrist extensor, reaches 1.33 at 45° of wrist flexion.
  - Adding 60° of wrist flexion to the flexed fingers would plausibly carry the finger extensors to about 1.3–1.45.
  - So the real muscle may well enter the unmeasured domain, but **reaching 1.58 (5 F0) looks unlikely**, given how little the measured sarcomeres move with the fingers.
- **What is measured at joint level:**
  - With the wrist flexed 60° and the MCP near its flexion limit, the extrinsic tissues carry a median 88 % of the passive MCP moment; with the wrist extended 60°, 40 % (`knutson2000`, 8 subjects, seven wrist angles; abstract).
  - Relaxed hands open from wrist extension to 60° of wrist flexion: MCP 63 → 27°, PIP 70 → 19°, DIP 31 → 12° (`su2005`, 50 adults; abstract).
  - So the extensors' passive restraint in that posture is real, and its size is measured as an MCP moment. The full text is needed for the N·m.

### 3.4 How the model should use it

| Item | Use | Label |
|---|---|---|
| Extensor indicis's operating length | Stays `middle`, assumed; flagged as the input under the tenodesis failure. Not re-chosen to pass | assumed (unchanged) |
| `llewellyn2008`'s excursion share (0.057 of l for full finger flexion) | A recorded disagreement with the rigid-tendon line, beside R29b's fascicle shares. It belongs to the open question of fibre-versus-series excursion (stretchy tendons, aponeurosis), not to a parameter | measured; judged reading |
| The tenodesis test | It fails by a thrown error at the bisection's bound, not by a measured comparison. Per the lead's decision, the probe posture is reported as beyond the curve's measured domain (muscle, l, force); the 5 F0 limit is not raised | flag |
| `knutson2000`, `su2005` | The like-for-like tenodesis checks: the extrinsic MCP moment at seven wrist angles, and the resting finger angles from 60° of extension to 60° of flexion. Both need full texts before they can be acceptance targets (README rule) | measured (abstracts) |

## 4. Question 3: Frey-Law's 15°

### 4.1 What Frey-Law did (`freylaw2012`, re-read in full; helper, two passages re-read by the lane)

- **Setup:** Biodex System 3 in the "manufacturer's recommended positioning", seated with Velcro straps. The "lateral epicondyle … aligned with the torque dynamometer center of rotation".
- **Posture:** the shoulder at "approximately 25°" of flexion and the forearm "supinated" (no degree given).
- **Angles:** "Range of motion (ROM) was set from full extension (0°) to 125°". So each subject's 0° is their own full extension, set on the dynamometer. No goniometer was used and no angle was measured during contraction.
- **Contractions:** five angles in three block-randomised orders. At each angle, eight 3-s maximal contractions alternating flexion and extension (four each), with 1-min rests. Warm-up was 8–10 curls with 5 lb.
- **Processing:** "Angle-specific passive torque was subtracted from the respective peak torques (isometric and isokinetic) to account for gravitational effects. Maximum values were extracted from all trials". So the value is the best instantaneous peak of four. **Gravity and relaxed-tissue torque at each angle are both removed.**
- **Not stated:** the arm tested, dominance, the torque unit, and how the relaxed torque was recorded.
- The authors note that coefficients of variation rise "at the extreme ROMs".

### 4.2 Why the comparison is probably unlike

| Factor | Evidence | Effect on the 15° comparison | Label |
|---|---|---|---|
| **Set angle versus real angle** | `pinter2010` (full; 11 adults, 6 M 5 F, 22–44 y; Biodex, humerus at 90° elevation, forearm neutral, real angles from photographs): set 10° → **real 32 ± 3°**, set 20° → 38 ± 2°, set 30° → 42 ± 2° (mean ± SEM) during flexion MVCs. The set and real angles converge by 90°. Knee analogues: about 19° (`tsaopoulos2011`, 6 men, X-ray video), and significant in `arampatzis2004knee` (27) | The model is posed at 15°, while Frey-Law's men were probably contracting about 20° more flexed. Interpolating Pinter's table, a set 15° is a real ≈ 35°. The model at 35°, interpolated between its own 15° and 40° values, would be about 42.4 N·m, **−1.04 SD** (derived). The model is not yet run there | measured (another posture); the transfer is judged |
| **Passive torque** | Frey-Law subtracted it. In living elbows it is small near 15°: `chen1986` 1.0 N·m at full extension (beyond it, 10 men); the model's relaxed moment at 0° is +0.47 N·m (`passive-m1.md` 5.2); `ellis2023` 0.82 N·m mean over 90°–30° in non-paretic arms | **Passive force cannot explain a 27.4 N·m shortfall.** Like for like, the model should subtract its own relaxed moment at each angle, which widens the gap by under 1 N·m (judged from M1's survey) | measured; judged size |
| **Peak of four** | the best instantaneous peak, not a mean over a window (Pinter used the best 0.5-s mean) | biases the measurement up a little at every angle; it cannot make 15° special | judged |
| **The profile itself** | Frey-Law's men at 15° are **0.895 of their peak** (0.998 at 40°). Pinter at real 32° is 0.52 of peak (helper's reading of Table 2's signs; derived). Brondino's 31 subjects "never fell below 70 % of the peak" over 30–120° (`brondino2002`, abstract). The model is at **0.42** at 15° and 0.66 at 40° | Frey-Law's near-extension curve is flatter than the other dataset that used real angles. That fits a real angle more flexed than the set one | derived; judged |
| **Activation near extension** | Voluntary activation does not fall towards extension (`prasartwuth2006`, 8, abstract; `brondino2002`). The evoked biceps force–length rises towards extension (`leedham1995`, 8, abstract) | the model's constant 0.96 activation is not what weakens it at 15° | measured (abstracts); judged |
| **Forearm and shoulder** | Frey-Law: forearm supinated, shoulder about 25° flexed. The model: pronation −75°, shoulder flexion 25° (`atlas_arm.rs`). The biceps' measured operating length (`adkins2021pnas`) is at 85° of abduction and mid-rotation, carried to Frey-Law's posture by the model's paths | a judged posture transfer, as in M1. No measurement says it is wrong | judged |

**Reading** *(judgement)*.
- The 15° failure is mainly a question of joint angle and of the active force–length of the long elbow flexors. It is not a passive question.
- The model's biceps sits at l ≈ 1.31 at 25° in a different shoulder posture. Near extension, in a model with a rigid-tendon line, it is on the steep descending limb; brachioradialis is at 1.42.
- A living elbow contracting at a set 15° is probably at 30–35°, with its fibres shortened by tendon stretch. Its torque there is 0.9 of peak in Frey-Law's data, and about 0.5–0.7 in the others.
- None of this justifies changing the test or its window. It does mean the model is posed at an angle the men probably were not at.

### 4.3 Like-for-like tests to add (no test is loosened)

1. **Frey-Law's processing in the model.** Subtract the model's relaxed moment at each angle and posture from its maximal torque before the comparison, as Frey-Law did. The test, its five angles and its 2-SD rule stay as they are.
2. **A printout at the mapped angle.** Print the model at Pinter's real angle for each set angle (15 → ≈35°, 40 → ≈52°; interpolated from Table 1, flexion row), labelled as a transfer from another posture. It is printed, not asserted.
3. **A new `pinter2010` test.** The model's flexion torque normalised to its own peak, against Pinter's normalised curve at real angles, in Pinter's posture: humerus elevated 90°, horizontal adduction 20°, forearm neutral. This needs Table 2's coefficients with their signs from the published version (the PDF text lost them; data request). Like for like in angle definition, posture and normalisation.
4. **`tsunoda1993`** (18 M, 15 F, down to 15° of flexion; abstract): a third near-extension point, once the full text is read.
5. **For tenodesis, `knutson2000`'s extrinsic MCP moment at seven wrist angles** (section 3.4), once read in full.

## 5. Ranked plan for the implementation round

1. **Flag, do not fit** (lead's decision). Record `persad2021`'s bound, l 1.344 at 3.63 µm, with the curve. Report each muscle beyond it in every test that does so: muscle, l and force. The tenodesis test reports its probe posture as beyond the measured domain rather than raising the 5 F0 search limit.
2. **Frey-Law like for like:** subtract the model's relaxed moment per angle (4.3 item 1), and add the mapped-angle printout (item 2). Re-run `elbow_strength_compared_with_frey_law_2012` and report the z found.
3. **Correct the record:** f(1.34) = 0.043, not 0.084 (section 1 here). After the merge with the W6 book lane, the wrong value stands in four places:
   - `passive-m1.md` section 2;
   - `book/src/muscle/force-length.md`, line 84 (the table);
   - `book/src/joints/passive-elbow.md`, line 126;
   - `book-pass-numbers.md`, line 2433.

   This lane did not edit the chapters: a chapter number must come from a merged report, so the fix belongs to the next book pass, once this report is merged.
4. **A probe, when cargo is allowed:** print `extensor_indicis`'s l against wrist and grasp angle, and the share of its tendon unit's excursion that its fibres take. Set that beside `llewellyn2008`'s 0.057 (section 3.2). This gives the size of the fibre-excursion disagreement without changing anything.
5. **Read before testing:** `knutson2000`, `su2005`, `pinter2010`'s Table 2 signs, `tsunoda1993`, and `smeulders2004jor` in full (data requests).

**Not to do:**
- choose a cap, a linear tail or a new strain at F0 for the curve beyond 1.344;
- re-choose extensor indicis's operating length to pass the tenodesis test;
- re-fit the `elbow_flexors` calibration to Frey-Law's 15°. That remains the owner's open question from M1, section 9, item 2.

## 6. Data requests (listed in `data-requests.md`, sections 1.R43a, 4 and 5; none sent)

- **Papers:**
  - `knutson2000` full text: the passive MCP moment–angle at seven wrist angles, 8 subjects, with its intrinsic/extrinsic split;
  - `su2005` full text: the relaxed finger angles across wrist angles, 50 adults;
  - `pinter2010` published Table 2, with signs;
  - `tsunoda1993` (torque at 15°);
  - `smeulders2004jor` (the passive forces, muscle lengths and patients' ages);
  - `lieber1996fcu` and `lieber1997fcu` full texts (SDs and finger posture);
  - `persad2023` and `bindermarkey2023` per-subject passive data at the four configurations;
  - `friden2003` (normal fibres' passive stress against sarcomere length).
- **Researchers:**
  - the Lieber and Fridén groups: any intraoperative passive tension recorded with sarcomere length in normally innervated forearm donors (ECRL, FCU, brachioradialis), beyond 3.6 µm;
  - the Murray laboratory: microendoscopy of extensor digitorum or indicis at combined wrist and finger flexion.
- **New measurement:**
  - in vivo sarcomere length of extensor indicis and extensor digitorum (microendoscopy) at wrist 0, 30 and 60° of flexion, each with the fingers extended and fully flexed, young adults of both sexes, EMG-quiet;
  - maximal isometric elbow flexion torque with the real elbow angle measured (motion capture or imaging) at set 10–30°, in Frey-Law's posture (shoulder 25° flexed, forearm supinated), both sexes.
  - The existing high-priority request for human whole-muscle passive force beyond 3.6 µm (`passive-m1.md`) stands. Its row now names the forearm transfer donors as the likeliest route.

## 7. Sources

- **New, in `reference/sources/r43a.toml` (10):** `smeulders2004jor`, `persad2023`, `friden2003`, `goislard2020` (a lead: in vivo ECR/EDC force–length, active), `pinter2010` (full), `tsaopoulos2011`, `arampatzis2004knee`, `leedham1995`, `prasartwuth2006`, `brondino2002`.
- **Used as registered:**
  - the curve: `persad2021`, `lieber2025`, `bindermarkey2021`, `bindermarkey2023`, `debruin2014`, `lieber2003`, `ward2020`, `winters2011`, `eby2015`, `koo2013`, `ellis2023`, `lacourpaille2013`;
  - lengths: `llewellyn2008`, `cromie2013`, `ljung1999`, `lieber1997acta`, `lieber1997fcu`, `lieber1996fcu`, `lieber2002`, `friden1998`, `murray2005isb`, `lieber2005br`, `adkins2021pnas`, `sanchez2015`, `lieber1992`, `holzbaur2005`, `ward2009`, `lee2015-finger`;
  - tenodesis: `knutson2000`, `su2005`, `kuo2012`, `bindermarkey2017`;
  - the elbow: `freylaw2012`, `chen1986`, `wiegner1986`, `tsunoda1993`, `smeulders2004`.
- **Leads, not registered:** Zukawa et al. 2026 (Plast Reconstr Surg 157:231e; WALANT passive stretch and active excursion of 148 tendon units, extensor indicis among them; CC BY-NC-ND, abstract); Guenzkofer 2012, Kulig 1984, van Zuylen 1988, Doheny 2008 (not reached, helper); Chen et al. 2026 (Front Physiol, 60–105° only, helper).

## 8. Checks

- `python3 -I tools/research/r43a/r43a_passive.py`: 5 of 5.
- `python3 tools/book/sources.py check`: passing (see the ledger entry).
- `mdbook build book`: run (see the ledger entry). No chapter was changed.
- **Not run:** the full book build (`./book/build.sh`), labcheck, and any cargo build, test or simulation. The lead runs them later.
- No model, spec, Rust, test, book, lab or proof file was touched.

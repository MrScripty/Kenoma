# Joint round 19: CT joint spaces corrected for their bias, the relaxed muscles' passive tension, pronator quadratus's heads

Written on 2026-11-28 by one delegated implementation task (lane J), on branch `worktree-agent-afa62e4d5576c2432`. The base was `feature/accurate-arm-baseline` at `a9cbfb6f` (joint round 18 merged). `a379fbce` (R26b, R28a, hand H2f) was merged before the final checks.

Sources:
- the lead's brief of 2026-11-28 (decisions 1–4);
- `joint-round18.md`, `joint-round17.md`, `joint-round15.md` sections 7–9, `ownmesh-stage1.md`;
- `tools/research/jr15/`–`jr18/`.

One research helper read the literature (its readings are marked "(helper)"). It wrote no files and did not fork.

**Labels.**
- **Measured** numbers come from this round's runs.
- **Computed here** marks `tools/research/jr19/` (outputs committed as `out_*`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

No timings are compared (the CPU limit was 45 W throughout).

## Summary

1. **The DRUJ seat (decision 1).** Unchanged. It waits for bones reshaped from CT. The atlas seat and the 2.23 mm clearance stand, and both are documented as interim.
2. **The CT joint spaces are corrected for their bias (decision 2).**
   - **Can the model be read with the CT's edge rule?** No. The model's bones are atlas polygon surfaces with no intensities, and the CT wrists' segmentation cannot be replayed: it was semi-automatic, with no threshold stated (`trentadue2024`). So the CT readings are corrected instead.
   - **The correction** (`jr19/ct_bias.py`, derived) is measured like for like, on the fit's own CT surfaces. A joint's bias is the cartilage measured on both sides less the three wrists' mean space.
     - The carpal layers are new: `moore2011carpal` (micro-CT), `podolsky2019`, `koff2003`.
     - The bias ranges from +0.42 mm (scaphoid–lunate) to +1.30 mm (trapezium–trapezoid). It is +0.76 / +0.46 mm at the radiocarpal joint and +1.07 mm at the DRUJ.
     - Joints with one side unmeasured take the intercarpal joints' mean, +0.98 ± 0.30 mm. The wide spaces take twice the radiocarpal per-surface bias, +0.61 ± 0.26 mm.
     - Each target's SD carries the bias's uncertainty.
   - **What moves** (`joint_fit.py --ct-bias`):
     - The built model's misfit rises from 22.4 to **318.5** against the corrected targets. Only 3 of its 18 spaces are inside their corrected windows (14 of 18 inside the raw ones).
     - **Re-seating the carpus alone** against the built ulna (decision 1) gives a misfit of **84.6**, 45 of it the held DRUJ (−6.7 SD). The carpals move up to 4.5 mm (pisiform), 3.2 mm (trapezium) and 2.6 mm (hamate). 10 of 18 spaces are inside their corrected windows.
     - Letting the ulna move as well gives a misfit of 58.3, with the head unseated by 0.75 mm.
     - **Not adopted.** This is a real trade-off for the owner (section 6). The atlas carpals are 0.88 of the CT bones' volume, about what a 0.3 mm outward CT edge predicts.
3. **The relaxed muscles' passive tension in the elbow's balance (decision 3)** is built: `RelaxedMuscles::Passive`, an option of `ElbowOptions`.
   - **The model with passive tension against `chen1986`** (two-sided): 2.49 / 3.77 / 6.07 N·m at 5 / 10 / 15° beyond straight, against 3.66 ± 2.03, 7.08 ± 4.86 and 12.16 ± 9.65. **Passes.**
   - **Rest angle** (`wiegner1986`): 72.8° against 73 ± 10°. **Passes.**
   - **Stiffness about rest: 2.66 N·m/rad, against 0.96 ± 0.40 (`wiegner1986`) and 1.20 ± 0.17 (`howell1993`). FAILS.** The line model's passive force–length rule (strain 0.6 at F0) is too stiff in mid-range. The register's finding `muscle-constants-assumed` already says this, and the muscle parameters are R26b's.
   - **So it stays an option (default `Slack`).** One of the three measured properties fails.
   - **The cadaver rigs** stay muscle-free (`Slack`), like for like: their specimens were stripped of muscle. With passive tension forced on, the misfit goes from 44.31 to 207.33 and T6h passes only 2 of 12.
   - **The curl** already carried passive tension, through the model's own muscle dynamics and its start balance. Its claims are unchanged by construction.
   - **The anterior capsule:** no readable elbow capsule tensile data exist. Stanescu's thesis is blocked again, and only a snippet of it was seen. It stays on the glenohumeral analogue, labelled as such.
4. **Pronator quadratus's heads (decision 4).** No measured per-head attachments are open: `hinds2015pq`, `choung2016pq` and Thomas 2021 give the whole muscle only. Stuart 1996, Sakamoto 2015 and Johnson & Shrewsbury 1976 are closed (data requests). **The muscle stays one head.**

## 1. The CT joint spaces against their bias (decision 2)

### 1.1 Can the model's surfaces be read like the CT's?

No:
- The atlas bones are polygon surfaces; there is no intensity to threshold.
- A synthetic CT of them would need the PCD-CT's point-spread function and the CT wrists' segmentation rule. That rule was semi-automatic (Analyze Pro, marching cubes, 3 Laplacian iterations; `trentadue2024`), and no threshold is stated.
- A blurred uniform bone at half maximum reads planar edges unbiased. So a synthetic CT would not reproduce the measured bias, which comes from the real bone and cartilage interface.

So the CT readings are corrected, from bias measured on the same surfaces.

### 1.2 The bias, measured on the fit's own CT spaces (`ct_bias.py`, `out_ct_bias.txt`; derived)

A joint's bias is the sum of the cartilage measured on both facing bones less the three wrists' mean least space (`ct_relations.json`, the values the fit weighs). Its uncertainty combines the standard errors of the layers' means and of the three wrists' mean. A judged layer takes its whole SD.

| Layer | Thickness (mm) | Specimens | Source (read) |
|---|---|---|---|
| Radius: scaphoid / lunate fossa, sigmoid notch | 0.70 ± 0.18 / 0.75 ± 0.17 / 0.64 ± 0.13 | 17 cadaver wrists, CT | `miyamura2020` |
| Scaphoid, lunate, trapezoid, triquetrum (whole bone) | 0.847 ± 0.174, 0.855 ± 0.136, 0.658 ± 0.163, 0.717 ± 0.119 | 2 cadaver wrists (F, 58 and 69 y), micro-CT 10 µm | `moore2011carpal` (full, helper) |
| Hamate (distal surface) | 0.73 ± 0.08 | 6 cadavers, 79 y, laser scan before and after dissolving | `podolsky2019` (full, helper) |
| Trapezium (metacarpal facet) | 0.8 ± 0.2 | 104 cadaver joints, stereophotogrammetry | `koff2003` (abstract) |
| Ulnar head | 0.64 ± 0.13 | judged equal to the notch | `buck2010druj` closed (403 again) |
| Capitate, pisiform | not found | – | – |

- **(judgement)** No per-facet value was found, so each bone's whole-bone mean stands for every facet. The hamate's and trapezium's values come from their metacarpal surfaces.

| Pair | CT (mm) | Cartilage sum | Bias (uncertainty) | Rule |
|---|---|---|---|---|
| Scaphoid–radius | 0.78 | 1.55 | +0.76 (0.16) | own |
| Lunate–radius | 1.15 | 1.60 | +0.46 (0.25) | own |
| Distal radio-ulnar | 0.22 | 1.28 | +1.07 (0.14) | own (head judged) |
| Scaphoid–lunate | 1.28 | 1.70 | +0.42 (0.47) | own |
| Scaphoid–trapezium / –trapezoid | 0.60 / 0.40 | 1.65 / 1.50 | +1.05 (0.16) / +1.11 (0.19) | own |
| Lunate–triquetrum | 0.63 | 1.57 | +0.94 (0.15) | own |
| Triquetrum–hamate | 0.41 | 1.45 | +1.03 (0.09) | own |
| Trapezium–trapezoid | 0.16 | 1.46 | +1.30 (0.12) | own |
| Scaphoid–, lunate–, trapezoid–capitate, capitate–hamate, triquetrum–pisiform | 0.18–0.75 | – | **+0.98 (0.30)** | the six intercarpal joints' mean |
| Lunate–ulna, lunate–hamate, triquetrum–capitate, pisiform–hamate (2.3–4.8 mm) | – | – | **+0.61 (0.26)** | twice the radiocarpal per-surface bias (0.31) |

- **Why the wide spaces take less.** CT resolves the radiocarpal spaces (0.8–1.2 mm, above the 0.7–0.9 mm `prevrhal1999` finds unresolved). Their bias is the edge's outward displacement of each surface only. The narrow intercarpal joints also close under the blur.
- **Beside it** (helper):
  - `moore2011carpal`'s clinical CT (0.3 × 0.3 × 1 mm, threshold not given) put the scaphoid, lunate and capitate surfaces 0.36 ± 0.10 mm *inside* micro-CT's, the opposite sign. A CT edge's displacement depends on its rule, so only the same surfaces' bias is like for like.
  - `burghardt2013`'s HR-pQCT (82 µm, 40 % threshold) reads living controls' least radiolunate space at 1.07 ± 0.22 mm, radioscaphoid 0.98 ± 0.22 and DRUJ 0.82 ± 0.08 (n 3). The CT wrists read 1.15, 0.78 and 0.22.
- **Are the atlas bones bone-sized?** (`bone_sizes.py`, `out_bone_sizes.txt`)
  - The atlas carpals are 0.725–0.992 (mean **0.88**) of the CT carpals' volume, the CT scaled to the atlas radius.
  - A CT surface 0.31 mm outward would read +13–21 % (a ratio of about 0.85).
  - **(judgement)** This is consistent with atlas surfaces that stand for bone, against inflated CT surfaces. It cannot separate that from the persons' own sizes.

### 1.3 The fit against the corrected targets (`joint_fit.py --ct-bias ../jr19/out_ct_bias.json`)

New options in `joint_fit.py`:
- `--ct-bias FILE`: each CT space relation's mean is shifted, and its SD widened in quadrature;
- `--hold-built`: the unknowns that are not free stay at the built fit's values;
- `--out FILE`.

| Candidate | Misfit (56 relations) | AIC | Unknowns moved |
|---|---|---|---|
| The built model (joint round 16's fit), raw targets | 22.4 | – | – |
| The built model, corrected targets | 318.5 | – | – |
| **Re-seat the carpus, the built ulna held** (`out_joint_fit_bias_carpus.*`) | **84.6** | 132.6 | carpus only |
| Shorten the ulna + seat the head + olecranon + carpus (`out_joint_fit_bias.*`) | 58.3 | 114.3 | c 4.71 (was 3.91), dr 1.58 (2.34), dv 0.68 (0.81), o 3.71 (3.56) |

**Carpus alone** (residuals in SD; value):
- **Spaces.**
  - Every carpal space is within 1.2 SD but lunate–radius, −2.0 (0.71 mm against 1.60).
  - Scaphoid–capitate and capitate–hamate are −1.2 each; scaphoid–radius is −0.8 (1.38 against 1.55).
- **Places on the radius.** The hamate's rises to +2.0 / +1.5 SD (x / z; was +0.6 / +0.7), the capitate's z to +1.7 and the triquetrum's x to +1.5.
- **The DRUJ** stays at 0.11 mm against 1.28 (−6.7 SD, 45 of the misfit), held by decision 1.
- **Moves** from carpus round 1's seat (RCS, mm):

  | Bone | Move |
  |---|---|
  | Pisiform | (−0.47, −0.96, −4.51) |
  | Trapezium | (1.69, 2.58, 3.17) |
  | Hamate | (0.68, 2.60, 2.08) |
  | Triquetrum | (0.92, −2.02, −1.65) |
  | Trapezoid | (−0.04, −1.47, 0.94) |
  | Scaphoid | (−0.31, 0.92, 0.68) |
  | Capitate | (0.65, −0.29, 0.63) |
  | Lunate | (−0.39, −0.06, −0.74) |

  The built seat's moves were 0.1–2.7 mm.

**Ulna free as well:**
- The seat opens: dr falls 0.75 mm, and the DRUJ reads 0.95 mm (−1.9 SD).
- The ulnar head's radial place goes to +4.3 SD.
- The variance becomes −2.51 mm (−0.9 SD).

**Against the windows** (`spaces_in_windows.py`, `out_spaces_in_windows.txt`; closest-surface gap; the windows are the three wrists' range, raw and shifted by each pair's bias):

| Model | Inside the raw windows | Inside the corrected windows |
|---|---|---|
| Built | 14 of 18 | **3 of 18** |
| Carpus re-seated | 4 of 18 | **10 of 18** |
| Ulna and carpus | 4 of 18 | 11 of 18 |

- Outside the corrected windows for the carpus re-seat:
  - scaphoid–capitate 1.05, scaphoid–radius 1.37, lunate–capitate 1.50, lunate–radius 0.71;
  - lunate–ulna 5.68, trapezium–trapezoid 1.56, capitate–hamate 0.85, DRUJ 0.02 mm.

**Reading (judgement).**
- Corrected for its bias, the CT asks for a carpus spread by about 1 mm at every narrow joint.
- The atlas bones can take most of that only by moving up to 4.5 mm. That costs the centroid relations up to 2 SD and leaves the radiolunate joint 0.9 mm short.
- The correction rests on whole-bone cartilage means from 2 wrists, with judged layers for the ulnar head and every facet. It moves the hand and the wrist's moment arms.
- So it is not adopted in this round. `out_joint_fit.json`, the seating and the builder are unchanged (section 6, item 1).

## 2. The DRUJ seat (decision 1)

Kept: the atlas seat (`ULNAR_HEAD_SEAT`, joint round 15/16's fit) and the contact's clearance of 2.23 mm (joint round 18, the layers meeting at their closest through the range). They are interim until own-mesh stages 2 and 3 reshape the bones from CT.

With the bias correction, the CT DRUJ target becomes the 1.28 mm of cartilage, the same relation joint round 18 weighed. In the fits above it is held where the seat is (−6.7 SD) and is not chased.

## 3. The relaxed muscles' passive tension (decision 3)

### 3.1 Built

`crates/biomech_arm/src/real_elbow.rs`:
- `RelaxedMuscles::{Passive, Slack}` and `ElbowOptions::relaxed_muscles` (default `Slack`).
- `RealElbow::passive_tensions`.
- With `Passive`, a balance given no muscle tensions (`Loads::muscle_tensions` empty) gives each muscle its passive tension at its path's length.
  - The parameters are the line model's own: fibre lengths, tendon slack lengths, the passive curve (strain 0.6 at F0).
  - A rigid tendon stays at slack length; a stretchy one is balanced against the fibres (`MuscleParameters::equilibrium`).
  - A path too short for its tendon carries nothing.
- Given tensions are each tendon's whole tension, as before.

The rig tests (rounds 3, 4 and 9) take `Slack` explicitly. `RELAXED_MUSCLES=passive|slack` (`tests/common/relaxed.rs`) switches them.

### 3.2 Against living elbows (`real_elbow_round19`, measured; the shoulder flexed 90°, the forearm pronated 45° (judged), no gravity, every loose coordinate free)

**Postures.**
- `chen1986` (full thesis, helper): the upper arm horizontal in a plane 59° from straight ahead (the shoulder's "maximum laxity"), the forearm pronated "to face the ground", zero at the subject's own full extension. The model's two shoulder coordinates give 90° of flexion and, as the other bound, 90° of abduction.
- `wiegner1986` (full, scanned, helper): seated, the upper arm on a table at shoulder height, the hand semi-pronated.

| Quantity | Model, slack (round 18) | **Model, passive** | Measured | Verdict |
|---|---|---|---|---|
| Moment at 5° beyond straight | 0.07 N·m | **2.49** | 3.66 ± 2.03 (`chen1986`, 10 men) | pass (−0.6 SD) |
| at 10° | 0.13 | **3.77** | 7.08 ± 4.86 | pass (−0.7 SD) |
| at 15° | 0.77 | **6.07** | 12.16 ± 9.65 | pass (−0.6 SD) |
| at 0° | 0.03 | 1.95 | 1.01 ± 1.15 | (not tested; +0.8 SD) |
| Rest angle, no moment | none: nothing holds mid-range, so the elbow stays where it starts (4° here) | **72.8°** | 73 ± 10° (`wiegner1986`, 19 adults) | pass |
| Stiffness about rest (±30°) | – | **2.66 N·m/rad** | 0.96 ± 0.40 (`wiegner1986`); 1.20 ± 0.17 (`howell1993`, 13) | **FAIL (+4.3 SD)** |

**Survey** (`out_real_elbow_round19.txt`):

| Variant | Rest (flexion) | Stiffness | 5 / 10 / 15° beyond straight |
|---|---|---|---|
| Stretchy tendons | 74.4° | 2.51 N·m/rad | 2.38 / 3.64 / 5.90 N·m |
| Upper arm to the side | 81.3° | 4.01 | 3.74 / 5.27 / 7.67 |
| Arm hanging | 100.3° | 2.77 | 3.49 / 4.99 / 7.35 |
| Weightless posture (shoulder flexed 36°, abducted 49°) | 87.8° | 3.45 | – |

- The weightless posture's measured elbow is 58° (`kim2019nbp`; NASA-STD-3000: 122 ± 24° between upper arm and forearm), and about 69° in `mount2003nbp`'s six crew. The model's 87.8° is +1.2 SD.

**Who carries it** (the hinge's passive moment with the loose coordinates at zero; chen1986's posture):
- At 0° the total is +1.73 N·m:
  - brachialis 79 N (+1.23 N·m);
  - brachioradialis 43 N (+0.60);
  - biceps long head 18 N (+0.27);
  - pronator teres 13 N (+0.17);
  - against them, triceps long head 13 N (−0.29).
- At 30° it is +1.17 N·m. At −15° it is +2.52 N·m (brachialis 108 N).

**Reading (judgement).**
- With the muscles' passive tension the model meets `chen1986` and the rest angle. The shortfall joint round 18 found was the muscles'.
- But the muscles are 2.8 times as stiff as living elbows about rest. Agonists and antagonists both carry 10–80 N in mid-range, on the 0.6-strain curve (1.8 % of F0 at optimal length, rising sixfold per unit strain).
- So the end-range agreement comes from mid-range tension that is too high, while the joint's own stiffening near the end (the capsule) is still soft. `chen1986`'s curve rises 5× from 0 to 15°; the model's rises 3×.
- Passive tension is anatomy, but it fails one of its three measured checks. So it is staged as an option, and the stiffness is an item for R26b's muscle parameters (the registry's `muscle-constants-assumed`).

### 3.3 The rigs and the curl

- **Rigs** (`../jr17/rigs.py contact`; `out_rigs_passive.txt`, a sensitivity):

  | Reading | Slack (the rigs' condition) | Passive forced on |
  |---|---|---|
  | Misfit | 44.31 | 207.33 |
  | T4h | 69.3 % | 55.3 % |
  | T6h | 10 of 12 | 2 of 12 |
  | T4k | 63.2 % | 53.6 % |
  | Markolf | 15.7 / 73.1 / 75.3 | 1.8 / 78.9 / 76.8 |
  | Roth secants | 1.37 / 0.68 | 1.60 / 0.84 |
  | Solitro neutral zone | 1.67° | 0.02° |
  | Biewener | 1.49 / 0.70 / 1.60 | 1.46 / 0.66 / 1.53 |
  | T5m | 0.99 / 0.64 | 0.99 / 0.64 |

  - The rigs' specimens were stripped of muscle: `smithson2021` ("skin, fat and muscle removed"), `biewener2019` ("stripped"), `pfaeffle2005` (dissected to the interosseous ligament). So `Slack` is like for like, and the rigs' verdicts are as in joint round 18.
- **The curl** (`real_elbow`) gives its muscles' whole tensions, which come from the model's own muscle state, passive fibre force included. Its start balance and its dynamics already carried passive tension, so its claims are unchanged by construction. The workspace run confirms it (section 5).

### 3.4 The anterior capsule's stiffness

- **No readable elbow capsule tensile data** (helper).
  - Stanescu's thesis (`stanescu2004`; snippet only: 17.7 MPa, 5.8 N/mm) was blocked again.
  - `cohen2007` (now read in full) measured thickness only: controls 0.6 ± 0.2 mm (7 cadavers, light microscopy), against `fukai2022`'s 1.3 ± 0.4 (20, micro-CT).
  - `gallay1993` gives a pressure–volume compliance, not a tensile property.
  - Hip capsule ligaments read 37–286 MPa (snippets).
- So the anterior capsule keeps the glenohumeral analogue, E 2.97 MPa (`moore2010`), labelled as an analogue in `elbow-spec.toml`. `chen1986` stays the test, not a fit.
- The capsule's thickness conflict is an owner item (section 6).

## 4. Pronator quadratus's heads (decision 4)

| Source | What it measures | Read |
|---|---|---|
| `johnson1976pq` | the heads' sizes (superficial 5.1 × 4.5 × 0.2 cm, deep 4.0 × 3.2 × 0.4 cm), fibre directions | abstract; full text closed |
| `hinds2015pq` | whole muscle: 3.8 × 4.6 × 0.6 cm; its distal border 1.2 cm from either styloid; 4 of 25 double-bundled | full (helper) |
| `choung2016pq` | whole muscle from the ulnar styloid's line: ulnar origin 6.0–1.2 cm, radial insertion 5.2–0.5 cm (20 forearms) | full (helper) |
| Thomas 2021, Indian J Plast Surg 54:63 | both heads in every specimen, the deep one thicker; no per-head attachments | full (helper; not registered) |
| `sakamoto2015pq`, `stuart1996` | the heads' attachments (trichrome staining; the heads' roles) | closed |

No per-head origin, insertion, fibre angle or moment arm (beyond `haugstvedt2001`) is open. The muscle stays one head. The data-request row now lists Johnson & Shrewsbury's and Sakamoto's full texts as well as Stuart's. Joint round 18's `pq_two_heads_attempt.diff` is kept for when they arrive.

## 5. Checks

See section 7, after the merge of `a379fbce`.

## 6. For the owner

1. **Adopt the bias-corrected carpal seat?** Corrected like for like, the CT asks for every narrow carpal joint to open about 1 mm. The carpus re-seated alone reaches 10 of 18 corrected windows (misfit 84.6). The cost:
   - moves up to 4.5 mm;
   - centroid residuals up to +2.0 SD;
   - the radiolunate joint 0.9 mm short.

   The layers are whole-bone means from 2 wrists (`moore2011carpal`), and the facets are judged. Should the seat be adopted now (the builder, wrist moment arms and hand re-checked), or wait for the own-mesh stage-2 carpal shapes or per-facet cartilage (data request)?
2. **The passive muscles are 2.8× too stiff about rest** (2.66 against 0.96 ± 0.40 N·m/rad). Should R26b's passive-curve item (`muscle-constants-assumed`) take `wiegner1986` and `howell1993` as its tests, so that `RelaxedMuscles::Passive` can become the default?
3. **The anterior capsule's thickness:** `fukai2022` 1.3 ± 0.4 mm (micro-CT, 20) against `cohen2007` 0.6 ± 0.2 mm (light microscopy, 7). Pool them n-weighted (1.12 mm), or keep micro-CT's?
4. **Data requests** (listed, not sent):
   - per-facet carpal cartilage (new row);
   - the pronator quadratus heads (row updated: Stuart, Sakamoto, Johnson & Shrewsbury);
   - Buck 2010 and Stanescu 2004 as before.

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered before | `andreassen2026data`, `trentadue2024`, `miyamura2020`, `prevrhal1999`, `buck2010druj`, `chen1986`, `engin1987`, `moore2010`, `stanescu2004`, `fukai2022`, `gallay1993`, `smithson2021`, `biewener2019`, `pfaeffle2005`, `haugstvedt2001`, `johnson1976pq`, `stuart1996`, `zeybek2025` | as registry |
| `wiegner1986` (read raised to full) | Wiegner AW, Watts RL (1986). J Neurol Neurosurg Psychiatry 49:1171 | full (scanned pages, helper) |
| `cohen2007` (read raised to full) | Cohen MS et al. (2007). J Shoulder Elbow Surg 16:484 | full (helper) |
| `moore2011carpal` (new) | Moore DC et al. (2011). J Biomech 44:2516 | full (helper) |
| `marai2006` (new) | Marai GE et al. (2006). IEEE EMBS 2006:2079 | full (helper) |
| `koff2003` (new) | Koff MF et al. (2003). J Hand Surg Am 28:597 | abstract |
| `podolsky2019` (new) | Podolsky DJ et al. (2019). Plast Surg 27:211 | full (helper) |
| `burghardt2013` (new) | Burghardt AJ et al. (2013). Ann Biomed Eng 41:2553 | full (helper) |
| `howell1993` (new) | Howell JN et al. (1993). J Physiol 464:183 | full (scanned, helper) |
| `mount2003nbp` (new) | Mount FE et al. (2003). NASA/TM-2003-104805 | full (helper) |
| `kim2019nbp` (new) | Kim KH et al. (2019). HFES 63:992 | slides (helper) |
| `hinds2015pq` (new) | Hinds RM et al. (2015). J Wrist Surg 4:183 | full (helper) |
| `choung2016pq` (new) | Choung PW et al. (2016). Ann Rehabil Med 40:496 (CC BY-NC) | full (helper) |
| `sakamoto2015pq` (new) | Sakamoto K et al. (2015). Anat Sci Int 90:82 | abstract |
| Leads, not registered | Thomas BP et al. 2021 (Indian J Plast Surg 54:63, CC BY-NC-ND); Kodek & Munih 2003 (passive elbow, figures only); Yoshida 2022 (upright CT, elbow 15.5° with the palms on the thighs); Taguchi 2021 and Mandl 2015 (joint-space phantoms and ultrasound) | (helper) |

## 7. Checks

All after merging `a379fbce` (R26b, R28a, hand H2f).

**Workspace** (measure profile, `--no-fail-fast`): 1,427 passed, 34 failed, 117 ignored.
- **One of the 34 is this round's, and it is deliberate:** `real_elbow_round19`'s `the_relaxed_elbow_is_as_stiff_as_living_elbows_about_its_rest` (2.66 against 0.96 ± 0.40 N·m/rad). It is a measured, like-for-like disagreement of the line model's passive curve (section 3.2), not loosened. The round's other three tests pass.
- **33 are the base's:**
  - round 18's 32: `atlas_forearm` ×4, `atlas_shoulder` ×1, `grasp` ×2, `hand_h2` ×2, `hand_h2_grip` ×1, `tissue_muscles` ×1; `biomech_labs` `arm` ×1, `arm_catchup` ×3, `arm_part` ×10, `interfaces_remesh` ×1, `joints` ×6;
  - **`real_elbow`'s curl quotes**, moved by R26b's pronator teres fibre length. The hinged arm moved the same way: 8.555 → 8.593 J, as R26b's report gives for `atlas_lift`. The real elbow went 8.650 → 8.684 J and 2039 → 2074 steps. The curl meets its own claims (tracking error 0.025°, ends at 110.00°). Only the quoted digits differ, so it is left for the book pass and R26b rather than re-pinned here.
- The new option changes no default. The rig tests (rounds 3, 4 and 9) take `Slack` explicitly and fail in the same functions as on the base.

**Tools.**
- `cargo clippy --profile measure --workspace --all-targets -D warnings`: clean.
- `rustfmt` on the changed Rust files: clean.
- `cargo run -p arm_builder -- --check`: passes. No model file was regenerated: the seating, the elbow and the arm are unchanged.
- `python3 tools/book/sources.py check`: 2,238 sources ok.
- `./book/build.sh`: built.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- Proofs: not touched.

**Runs** (one long run at a time, `nice -n 10`):
- the joint fit, `--only 1,12` and `--only 1`;
- the rigs with `RELAXED_MUSCLES=passive`;
- the workspace.

**Disk.** Only the measure profile was built (`target/` 11 GB, 9.9 GB of it `measure`). 44 GB free at the lowest.

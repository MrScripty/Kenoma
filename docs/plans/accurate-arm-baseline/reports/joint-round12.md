# Joint round 12: the ring counted once, the restrained forearm as the default, and the atlas's ulnar variance

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a22d017d57ff59c14`. The base was `feature/accurate-arm-baseline` at `35c96987` (joint round 11 merged). It follows `joint-round11.md` (the source), `joint-round10.md`, `r16-pb-footprints-annular.md` and `r21d-radial-share.md`.

**Labels.**
- **Measured** numbers come from this round's runs. The logs are in this worktree's `tmp/runs/` and are not committed.
- **Computed here** marks `tools/research/jr12/`.
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

One helper agent did the ulnar-variance literature (section 3.1). Every run used `RADIAL_PLAY=r17`, the seated default, and the notch at its fitted width.

## Summary

1. **The double count is the ring spring against the forearm's fibres, not the annular capture.** R16's ring spring is `biewener2019`'s whole-joint secant, and Biewener's specimens kept the forearm's ligaments. With the fibres also built as rods, they carried 15.6 N of the 40 N anterior load in the model's Biewener rig: the membrane's two rods 7.6 N, the dorsal oblique accessory cord 4.8 N, the distal oblique bundle 3.1 N. The annular capture carried 0.1–0.2 N. So anterior travel fell to 1.24 mm.
2. **The ring is now fitted net of the fibres** (`RingNet`, `RING_NET_RESTRAINED`; section 1). Each sense is fitted to its own measured travel, with the fibres built. The values are anterior 16.8, posterior 24.1 and lateral 52.6 N/mm, against the whole joint's 25.8 / 25.8 / 57.1. Biewener now reads **1.50 / 0.70 / 1.60 mm** against 1.5 / 0.7 / 1.6 (all pass). The band of the test is unchanged.
3. **`ForearmPaths::RESTRAINED` (with the net ring) is the seated elbow's default** (section 2). On the like-for-like tests it does as well as the rigid forearm or better:
   - T4k: 50.4 % against 44.6 %. Kahmann's mean is 57.2.
   - Solitro intact 1.79 and cut 0.99 N·m/° on both.
   - Roth with the slides free: secant 1.38 (pass) against 1.50 (FAIL).
   - T1 in Kahmann's rig: 17.1° against 18.2° (both pass).
   - Biewener: 1.50 / 0.70 / 1.60 against 1.50 / 0.69 / 1.50 (both pass).
   - **T4h fails either way:** 73.8 % against 30.0 % (Smithson 44.8–70.8). It is recorded as a known model disagreement (section 2.3).
4. **The atlas's ulnar variance is outside the healthy range** (section 3).
   - Under every variant of joint round 11's rule the atlas reads +4.1 to +5.0 mm. That is 5.0 to 6.5 mm more ulna-positive than Andreassen's three wrists measured the same way.
   - Healthy adults read +0.2 ± 1.6 mm on neutral radiographs (pooled, judgement) and −1.6 ± 1.5 mm on cone-beam CT (men −1.9). The atlas lies above the mean + 2 SD of every series, and above the largest 3-D value reported (+2.4 mm).
   - **Corrected** in what this lane owns: the wrist's ulnar path now enters the ulna where a wrist of the measured mean variance (−0.89 mm, same rule) has its head, 5.15 mm towards the elbow (`ULNAR_VARIANCE_CORRECTION`).
   - That moves no force today, because the move is along the axis. Section 3.4 says what the correction would change in the bones' meshes, which are the arm builder's.
5. **MULTIS CT:** the automated reading at the wrist did not give a usable number, and none is used (section 3.2).
6. **`yamazaki2024`, `christensen1968` and an adult annular-ligament pull-out test** are in `data-requests.md`.

## 1. The ring counted once (task item 1)

### 1.1 Where the 0.26 mm went

Biewener's rig in the model (`radial_head_under_40_n_against_biewener`): the radial head off the capitellum, every ligament cut, the ulna held, the radius free in its play only, 40 N on the head at 90° flexion in neutral rotation. The test now prints what else holds the head (measured):

| Variant | Anterior travel (1.5 ± 0.15) | Ring's share of 40 N | Fibres in tension |
|---|---|---|---|
| Paths off | 1.50 mm | 38.7 N | none |
| `MEASURED` | 1.42 mm | 36.6 N | membrane rods 4.5 + 4.3 N |
| `RESTRAINED`, ring whole (joint round 11) | **1.24 mm FAIL** | 32.1 N | membrane 3.9 + 3.7 N, dorsal oblique accessory cord 4.8 N, distal oblique bundle 3.1 N, annular capture 0.1 N |
| restraints without the membrane | 1.27 mm FAIL | 32.8 N | accessory cord 6.4 N, distal bundle 3.2 N, capture 0.1 N |
| `RESTRAINED` (joint round 12, net ring) | **1.50 mm pass** | 25.1 N | membrane 4.5 + 4.4 N, accessory cord 13.9 N, distal bundle 4.9 N, capture 0.2 N |

Posteriorly the fibres carry about 0.1 N. Laterally only the membrane takes part (6.5–6.9 N).

**Reading.**
- **The annular capture is not the double count.** It is a rod on the rotation axis, so a head moving square to the axis stretches it by only δ²/2L (0.06 mm at 1.5 mm) inside its 0.5 mm toe.
- **Nor is it double-counted along the axis.** The radio-ulnar spring's compression side comes from `shepard2001jor`, where the radius was pushed towards the elbow with the membrane cut. The annular ligament gives no elastic resistance that way, because the head rides up out of its ring towards the capitellum.
  - Gray's description (`gray1918`, p. 324, read here) has the ligament encircle the head and retain it against the notch. From its lower border, only "a thin loose membrane" and the quadrate ligament pass to the neck of the radius.
  - So the capture (distal pull) and the spring's tension side (the TFCC and the distal radio-ulnar ligaments) are different structures.
  - The module's earlier line, that the residual spring includes the annular ligament, is corrected.
- **The double count is the ring spring.** R16 took 40 N over the measured travel as the ring's stiffness and said in so many words that these are whole-joint values. They include the head's seat in the notch, the quadrate ligament and the membrane (R16 section 2.2).
  - Biewener's preparation was "stripped to the proximal radio-ulnar joint and the forearm ligaments" (R16, `biewener2019`, full), so the membrane and the oblique fibres were in the measured secant.
  - Once the model builds those fibres, the ring must carry only what they do not.
- **Why distal fibres hold a proximal load (judgement).** The play moves the whole radius, its distal end with it (`radial_play.rs`). A fibre at 10 % of the radius therefore moves as far as the head.
  - In Biewener's rig the distal radio-ulnar joint held the radius's lower end, so such a fibre would move perhaps a tenth as far.
  - The model's fibres thus take more of the head's load than the specimens' did. Fitting the ring in the model's own kinematics keeps the joint's total right.
  - Giving the play a pivot at the distal radio-ulnar joint would let each fibre take its anatomical part. That is a larger change, listed for the owner.

### 1.2 The net ring

`forearm_paths::RingNet` and `RING_NET_RESTRAINED` (derived). Each sense is fitted to its own Biewener measurement, with the fibres of `RESTRAINED` built: k = (40 N − what the fibres carry at the measured travel) / that travel.

| Sense | Measured travel (`biewener2019`) | Whole joint (R16, mean of anterior and posterior) | Net of the fibres | Fibres' share at the measured travel |
|---|---|---|---|---|
| Anterior | 1.5 ± 1.08 mm | 25.8 N/mm | **16.8 N/mm** | 14.9 N (37 %) |
| Posterior | 1.6 ± 1.57 mm | 25.8 N/mm | **24.1 N/mm** | 1.4 N |
| Lateral (away from the notch) | 0.7 ± 1.28 mm | 57.1 N/mm | **52.6 N/mm** | 3.2 N |
| Medial (into the notch) | not measured | 57.1 N/mm | 57.1 N/mm (kept) | – |

- Fitted in two iterations (20.3 → 1.39 mm, then 16.8 → 1.50 mm).
- R16 fitted anterior and posterior with one mean value. Each sense now has its own: posterior is fitted to its own 1.6 mm, not the mean's 1.55 mm (constructed).
- **The model.** `AnnularSpring::signed` takes a stiffness for each sense of each slide. The energy ½ k(s) s² keeps a continuous first derivative at s = 0.
  - `ForearmPaths::ring` carries the net values. `RESTRAINED` has them; joint round 11's version is kept as `RESTRAINED_JR11` (`FOREARM_PATHS=restrained-jr11`).
  - With `ring` off, the spring is built exactly as before.
- **What it moves** (round 3, measured):
  - T1 at 11.9° and 100 N reads 17.0° (joint round 11's restrained: 18.3°).
  - T5m's head travel at 10–40 N under the default play: 0.82–0.87 mm (both are leads).
  - The other round 3–5 verdicts are as joint round 11's restrained ones.

## 2. The restrained forearm as the default (task item 2)

### 2.1 The like-for-like tests

Measured. The left column is the default until this round. The right column is the new default, `RESTRAINED` with the net ring.

| Test (band) | Rigid forearm (old default) | `RESTRAINED` (new default) |
|---|---|---|
| T4k, Kahmann's potted rig, 60° pronation, 1,000 N (39.0–75.4; mean 57.2) | 44.6 % pass | **50.4 % pass** |
| T1 in Kahmann's rig at 1,000 N (≤ 20°) | 18.2° pass | 17.1° pass |
| Solitro intact slope (1.01–2.03) | 1.79 pass | 1.79 pass |
| Solitro anterior band cut (0.94–1.58) | 0.99 pass | 0.99 pass |
| Roth intact, slides free: secant (1.25–1.42), torque at 5° (6.2–7.1 N·m) | 1.50 FAIL, 7.50 FAIL | **1.38 pass, 6.91 pass** |
| Roth anterior bundle released, slides free: secant (0.38–0.66) | 0.58 pass | 0.65 pass |
| T1 at 11.9°, 100 N (≤ 20°) | 6.9° pass | 17.0° pass |
| Biewener 40 N anterior / lateral / posterior (1.5 / 0.7 / 1.6 ± 0.15) | 1.50 / 0.69 / 1.50 pass | **1.50 / 0.70 / 1.60 pass** |
| T4h, hand-loaded, mean of 12 (44.8–70.8; mean 57.8) | 30.0 % FAIL | 73.8 % FAIL |

The restrained forearm passes every like-for-like test the rigid one passes, plus Roth. It sits nearer Kahmann's mean, and nearer Smithson's mean (16.0 points above it, where the rigid forearm is 27.8 below). **So it is the default** for the seated elbow (`ElbowOptions::forearm` is now `Option<ForearmPaths>`; `None` takes `ElbowOptions::default_forearm`). The unseated atlas elbow, whose paths were never placed, keeps none. The labs build the atlas elbow and are unchanged.

**Printed only, not like for like or not judged:**
- T4, the ulna-loaded statics check: 36.5 % → 21.5 % (band 30.5–55.6). With the slide on, the ulna-loaded rig no longer describes a forearm (joint round 9's reading); T4h is its like-for-like copy.
- Markolf's alignments: varus 22.8 % (pass), neutral 77.6 % (73–77), free 73.0 % (88–93). These are as in joint round 11.
- Shepard's gap test: 95 / 33 N (89 / 25).

**The suites' verdict counts** (pass / FAIL, measured):

| Suite | Rigid forearm | `RESTRAINED` |
|---|---|---|
| Round 3 | 39 / 33 | 32 / 40 |
| Round 4 | 17 / 32 | 16 / 33 |
| Round 5 | 7 / 24 | 7 / 24 |
| Round 8 | 2 tests pass | 2 tests pass |

- Round 3's seven extra FAIL verdicts are the ulna-loaded T2 and T4 bearings and shares, as in joint round 11.
- Round 4's one is a T5m head-travel verdict (a lead).
- The failing test functions are the same in both columns (rounds 3, 4, 5 and 9); each holds known failing verdicts.

### 2.2 What changed in the code and tests

- `real_elbow.rs`:
  - `ElbowOptions::forearm: Option<ForearmPaths>` and `ElbowOptions::default_forearm`.
  - `RealElbow::forearm` records the paths built.
  - The ring's signed stiffness is set from `ForearmPaths::ring`.
- `radial_play.rs`: `AnnularSpring::signed`.
- `forearm_paths.rs`:
  - `RingNet`, `RING_NET_RESTRAINED`, `RESTRAINED` with it, and `RESTRAINED_JR11`;
  - the ulnar-variance constants and `ulnar_head_corrected` (section 3).
- `tests/common/forearm_variant.rs`: `FOREARM_PATHS` unset, empty or `default` now means the model's default. Parts build on every path off (as before, since the old default was off). New keys: `restrained-jr11`, `ring`, `whole-ring`.
- `real_elbow_round9.rs`:
  - the variants are named for what they are;
  - joint round 11's restrained forearm is kept beside the new one;
  - T4h's verdict judges the model's default;
  - the structural test checks that the default builds the restrained forearm with its net ring.
- `real_elbow_round3.rs`: Biewener's test prints the ring's share and every fibre in tension.

### 2.3 T4h: a known model disagreement

Measured (`RESTRAINED`, the 12 cells): 58.6–93.3 %, mean 73.8 %, against Smithson's 57.8 ± 13.0 % with no effect of flexion or rotation.

| Flexion | 45° supination | Neutral | 45° pronation |
|---|---|---|---|
| 0° | 69.4 % | **93.3 %** | 79.7 % |
| 30° | 64.4 % | 87.2 % | 76.2 % |
| 60° | 60.9 % | 77.2 % | 75.0 % |
| 90° | 58.6 % | 71.5 % | 72.0 % |
| Membrane's share of the load (Pfaeffle 19 % at neutral) | 4.9–8.8 % | 2.6–8.8 % | 2.0–2.8 % |

**Why it overshoots (brief investigation).**
- **The membrane carries too little.**
  - In the model, 94 % of the hand load enters the radius, and the membrane hands back only 2–9 % before the head bears.
  - `pfaeffle2005` measured 19 % at neutral alignment, so the proximal radius carried 75 % of the load, not 85–91 %.
  - The radius rides up a fraction of a millimetre before its head bears: the head sits seated on the capitellum (the in-vivo seat). That travel lies inside the band's 1 mm toe, so the rods are barely stretched (joint round 10's reading).
- **Set by the starting gap.**

  | Seat | T4h mean (measured) |
  |---|---|
  | as built | 73.8 % |
  | 1 mm lower (`FOREARM_PATHS=restrained+seat:-1`) | 68.8 % (pass; T6h 11 of 12) |
  | 2 mm lower (`seat:-2`) | 62.7 % (pass; T6h 10 of 12) |

  The cadavers' radiocapitellar gap on MULTIS CT is 1.1–2.7 mm larger than their ulnotrochlear gap (joint round 10). A rig whose radial head starts that low makes the radius ride up into the band's linear region, and the membrane takes its share. So the likely cause is a cadaver's starting state, which the model does not copy because Smithson does not describe it.
- **Flexion.** The share falls 22 points from 0° to 90° in neutral, where Smithson found no effect. At full extension in neutral the head meets the capitellum square-on, and the trochlear notch's coronoid half is unloaded **(judgement)**. A wrist extended to 90° in Smithson's rig may also route the load differently through the carpus. Neither can be settled without Smithson's per-condition data (`data-requests.md`).
- **Not changed:** a rig-specific lower seat would pass T4h but fail T4k and Markolf (joint round 10). Smithson's mounting is not stated, so no rig choice is made.

## 3. Ulnar variance (task item 3)

### 3.1 The healthy distribution (helper; sources read as abstracts unless "full")

Neutral-rotation posteroanterior radiographs (method of perpendiculars unless noted):

| Study | n, subjects | Mean ± SD (range), mm | Read |
|---|---|---|---|
| Hulten 1928 (as quoted) | Swedish | −0.06 | second-hand |
| Freedman 1998, CORR 354:153 | 100 US volunteers (42 M), 32 ± 9 y | L −0.13 ± 1.5, R −0.29 ± 1.6; no effect of age, sex or race; ≥ 1 mm left–right difference in 37 % | abstract |
| Jung 2001, JBJS Br 83:1029 | 120 Korean volunteers | +0.74 ± 1.46; men lower than women; 26 % negative | abstract |
| Larsen 1992, Acta Radiol | 75 Danish | −0.03 ± 1.56 (−5 to +5) | abstract |
| De Smet 1994, Acta Orthop Scand | 125 Belgian controls | −0.4 ± 1.5 (−4 to +2.5) | second-hand |
| Afshar 2013, JHS Eur | 400 Iranian | +0.7 ± 1.5 | abstract |
| Sayit 2018, OTSR | 600 Turkish (300 M) | men median 0.4 (−3.8 to +5.1), women 0.85 (−4.8 to +5.7); no age effect | abstract |
| Sharma 2022, JMCJMS 10:55 | 120 Nepalese (50 M), 18–67 y | +0.73 ± 1.62; men +0.36 ± 1.75; rises with age (+0.32 at 18–27 y, +1.90 at 58–67 y) | full |
| Altamimi 2024, BMC MSK | 385 Jordanian | −0.3 ± 2.0 (−5.8 to +4.1); no sex difference | full |
| Chen & Shih 1990, CORR | 1,000 Taiwanese | +0.31; 6 % at or below −2 mm | abstract |
| Chen & Wang 2008, JHS Eur | 864, followed 17–22 y | no change with age | abstract |
| Nakamura 1991, JHS Br 16:84 | 325 Japanese | +0.20 (−4 to +5); rises with age; men lower | abstract |
| Sanderson 1997, JHS Br | 1,023 UK (555 M), 13–109 y | +0.6 ± 1.2 (as quoted); negative variance rarer with age | abstract |
| Gelberman 1975, JBJS Am | US Black and White | +0.7 and +0.27 (as quoted) | abstract |

3-D imaging:

| Study | n | Rule | Mean ± SD (range), mm | Read |
|---|---|---|---|---|
| Waris 2023, Acta Radiol | 121 (69 M), 38 y | cone-beam CT, automated, neutral | −1.6 ± 1.5 (−5.3 to +2.4); men −1.9, women −1.1; 85 % negative | abstract |
| İsmailoğlu 2026, Sci Rep | 103 radii | 3-D CT | −2.0 ± 2.2 | abstract |
| Teule 2026, JHS Eur | 59 (25 M), 31 y | 3-D Steyers–Blair: the ulnar dome (styloid removed) against the sigmoid notch's most distal point, along the long axis; the closest to this model's rule | neutral median −0.4 (the table prints +0.4, the discussion −0.4); range over rotation, median 1.1 mm | full |
| Zhan 2025, JOSR | 84 | MRI, mid-coronal | men +0.32 ± 1.45, women +0.89 ± 1.77 | full |
| Yoshioka 2007, JMRI | 29 healthy | MRI | +0.26 (−4.59 to +3.71) | abstract |
| `andreassen2026data` (computed in joint round 11) | 3 (1 M), 29–39 y | static CT, this model's rule | −0.51, −0.71, −1.46; mean −0.89 | data |

**Rotation, grip and method.**
- **Rotation.** On radiographs, variance rises in pronation by a few tenths of a millimetre (Yeh 2001; Jung 2001: relaxed supination +0.19, pronated grip +1.52 ± 1.56). On 3-D CT the rise is mostly a projection artefact: Kawanishi 2014 found no mean change, and 12 of 15 wrists fell in pronation (`teule2026`: range 1.1 mm).
- **Grip** raises variance by about 1.3 mm at 11 kg and 2 mm at full grip (Friedman 1993).
- **Method.** 3-D CT reads 1–2 mm more negative than neutral radiographs, and no validated conversion exists **(judgement)**. Laino 2012 (8 cadavers) found every modality underestimates the true value, by 0.5–1.0 mm.

**Composite (judgement).**
- Neutral radiographs: +0.2 ± 1.6 mm, men about 0 ± 1.6, so mean + 2 SD ≈ +3.2 to +3.4 mm.
- 3-D CT: men −1.9 ± 1.5 mm, so mean + 2 SD ≈ +1.1 mm.
- No study reports the fraction above +4 mm. A normal approximation gives about 1 % on radiographs and essentially none on 3-D CT, where the largest of 121 wrists was +2.4 mm.

### 3.2 The atlas and the CT wrists under the rule's variants (computed here)

`tools/research/jr12/variance_sensitivity.py` re-reads joint round 11's three CT wrists and the seated atlas. It varies the styloid cut (4/6/8 mm) and the reach of the notch's rim (6/8/10 mm):

| Rule (cut, reach) | Andreassen 1 / 2 / 3 | Atlas | Atlas minus the wrists' mean |
|---|---|---|---|
| 4, 6 | +0.20 / −1.86 / −1.43 | +5.02 | +6.05 |
| 6, 8 (joint round 11) | −0.51 / −0.71 / −1.46 | **+4.26** | +5.15 |
| 8, 10 | −1.15 / −1.13 / −1.82 | +4.06 | +5.42 |
| all nine | – | +4.06 to +5.02 | +4.95 to +6.53 |

The atlas is 5–6.5 mm more ulna-positive than the healthy wrists under every variant. The arm builder's rougher rule (the fitted head sphere's distal point, `elbow-seated-report.md`) reads +1.2 / +1.3 mm. Its sphere stops short of the dome, so it is not comparable with the measured series **(judgement)**.

**MULTIS CT (attempted; no number used).** `multis_ulnar_variance.py` fetched every slice (0.6 mm) over each donor's distal forearm and carpus into the main checkout's git-ignored `local/research-data/multis-ct-jr12/` (164 MB). It thresholds at 300 HU and follows each bone slice by slice, with the forearm's axis taken from joint round 11's shaft volume. It did not give a usable reading:
- **Donor 005:** the radius's track reached the slab's end, so the slab is too short distally.
- **Donor 006:** the head's dome was not found.
- **Donor 007:** −4.8 mm at 300 HU, −4.3 at 400 HU and −7.8 at 200 HU. The cadaver's low-density distal ends fall under the threshold, and at 200 HU the radius's track leaks into the carpus.
- `wrist_view.py`'s reslice of 007 shows the ulnar dome level with the radius's ulnar corner to about a millimetre **(judgement, by eye)**.

So the check on the MULTIS donors is **not done**. A proper segmentation of the distal ends (a lower threshold with a carpal mask) is listed in section 5.

### 3.3 The correction

**The atlas lies outside the measured range** on every rule and every imaging method: above mean + 2 SD on radiographs, about 4 SD above the men's mean on 3-D CT, and beyond the largest 3-D value reported. Research beats the atlas. **The default is the measured mean by the same rule: −0.89 mm** (`MEASURED_ULNAR_VARIANCE`; Andreassen's three wrists). It lies between Teule's −0.4 (the nearest rule) and Waris's −1.6. The correction is +4.26 − (−0.89) = **5.15 mm**: the ulnar head moves towards the elbow relative to the radius (`ULNAR_VARIANCE_CORRECTION`).

**Implemented (this lane's files).**
- `ForearmPathsDefinition::ulnar_head_corrected` puts the wrist's ulnar path's entry point (the radio-ulnar spring's point and the prescribed split's point) 5.15 mm towards the elbow.
- **The move is along the forearm's axis, along which both forces act**, so no force or moment changes (measured: every suite reading is as in section 2).
- Unit test `the_ulnar_head_moves_towards_the_elbow_by_the_variance_correction`.

**Not implemented: the bones.** The variance belongs to the bones' meshes and their placement, which the arm builder writes.
- **Which bone is off is not settled (judgement).** The atlas's radius/ulna length ratio along the axis is 0.921 (234.3 / 254.3 mm), a usual adult ratio, so the 5 mm may lie in how the radius is placed along the ulna, not in a length.
- The radius is seated on the capitellum at the elbow (joint round 11), so moving it would unseat the head. Shortening the ulna's distal end, or lengthening the radius's distal 5 mm, are the options.
- Either moves the wrist centre, the carpus and the muscle attachments at the wrist. That is the owner's decision (section 5).

### 3.4 What the correction changes

- **The wrist's load split.**
  - The model's split is prescribed: 6 % to the ulna, from hand-loaded rigs on wrists of ordinary variance (`pfaeffle2005`, `markolf1998`, `shepard2001jbjs`). So nothing moves today.
  - If the split were made geometric on the atlas's bones, its 5.15 mm excess would raise the ulnar share steeply. `palmer1984` (as quoted, full in Akhbari 2021): 18 % at neutral variance, about 42 % at +2.5 mm, about 4 % at −2.5 mm, roughly 9.4 points per mm.
  - Across different arms, `werner1992` (abstract, 58 forearms) found only a weak correlation (r = 0.44), because the TFCC is thicker in more negative wrists. So the split follows each wrist's departure from its own TFCC-matched neutral **(judgement)**.
  - The correction removes an inconsistency that would put the ulnar share far outside every rig's 3–7 %.
- **The TFCC.**
  - The disc is thinner the more positive the variance: Palmer, Glisson & Werner 1984; Yoshioka 2007, r = −0.71, mean 1.11 mm; Zhan 2025, −0.162 mm per mm.
  - At the measured variance the disc would be about 0.8 mm thicker than at the atlas's.
  - The model's TFCC is the radio-ulnar spring's tension side, with no geometry, so its stiffness is unchanged.
- **The distal radio-ulnar joint.**
  - The atlas's least DRUJ bone gap is 1.26 mm against 0.12–0.28 mm in the CT wrists (joint round 11). With its head 5 mm too far distal, the atlas's ulnar head meets the sigmoid notch partly beyond the notch's rim.
  - At the measured variance the head sits within the notch's height.
  - The model has no DRUJ contact (the radius's slide is a spring), and the forearm's rotation axis runs through the ulnar head along the same line. So no element moves.
  - A future DRUJ contact (R18d) must use corrected bones.

## 4. Re-runs (task item 5)

**Elbow suites (rounds 3, 4, 5, 8 and 9):** section 2's tables. Every non-ignored elbow test passes. The ignored suites' failing test functions are those of joint round 11. Each holds known failing verdicts; T4h is judged on the new default and fails (section 2.3).

**Workspace** (measure profile, without `kenoma_desktop`, after merging `556b43eb`): **1,154 passed and 18 failed**. The 18 are the base's own: tissue round 17 reports 18 at `556b43eb`.
- `atlas_forearm` 4: wrist strength ×3, palmaris longus fibre length.
- `atlas_shoulder` 3: supraspinatus fibre length, and shoulder strength ×2.
- `tissue_muscles` 1: the triceps body.
- The labs: `arm_part` 8, `arm_catchup` 1 and `joints` 1. These are chapter quotes that moved with the brachioradialis's new attachments, for example its moment arm of 73.6 against 51.4 mm. They build the unseated atlas elbow, whose default paths are none, so this round does not touch them.

Before the held-rotation fix, the run on the unmerged branch also failed the three `real_elbow_seating` tests (section 4); they pass now.

**Clippy:** clean (workspace without `kenoma_desktop`, all targets, `-D warnings`). **`./book/build.sh`:** built. **Labcheck:** 109 laboratories, 0 failed.

**The seating suite** (`real_elbow_seating.rs`, its ignored tests on the new default): 4 pass and 2 fail, the carrying angle (−0.6°) and the axis angle's least distance (1.8 mm). Both are reference-pose geometry, which the forearm's paths do not touch. The three non-ignored seating tests hold `forearm_pronation`. They first failed with the new default (`UnknownBody`), because the seat's rotation dependence needed that coordinate. Now a held rotation keeps the reference pose's rest, and the rods take their zero-load length in the held pose; all three pass.

## 5. For the owner

1. **The bones' ulnar variance.** Correct the meshes in the arm builder, by shortening the ulna's distal 5.15 mm or by lengthening or re-placing the radius? It moves the wrist centre and the wrist's attachments.
   - The measured length ratio does not say which bone is off.
   - A proper MULTIS reading of the donors' distal ends (with a carpal mask) would add three cadaver values before that.
2. **The play's pivot.** The radius's play moves the whole radius. Pivoting it on the distal radio-ulnar joint would let each forearm fibre take its anatomical part of a head load, and the ring could then be the anatomical one, nearer R16's whole joint less the membrane.
3. **T4h** stays a known disagreement until Smithson's mounting and per-condition data are known (`data-requests.md`, Smithson 2021, Figure 2).

## Sources

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| Registered | `biewener2019`, `gray1918`, `kahmann2023`, `smithson2021`, `solitro2021`, `roth2021`, `pfaeffle2005`, `markolf1998`, `shepard2001jbjs`, `shepard2001jor`, `carrillo2020`, `noda2009`, `andreassen2026data`, `multis-simtk`, `palmer1984`, `meadows2024` | as registered | – | as registry |
| `freedman1998uv` | Freedman DM, Edwards GS Jr, Willems MJ, Meals RA (1998). Right versus left symmetry of ulnar variance. CORR 354:153–158 | 10.1097/00003086-199809000-00018 | closed | abstract |
| `jung2001uv` | Jung JM, Baek GH, Kim JH, Lee YH, Chung MS (2001). Changes in ulnar variance in relation to forearm rotation and grip. JBJS Br 83:1029–1033 | 10.1302/0301-620x.83b7.11062 | closed | abstract |
| `afshar2013uv` | Afshar A et al. (2013). JHS Eur | 10.1177/1753193412469173 | closed | abstract |
| `larsen1992uv` | Larsen et al. (1992). Acta Radiol | 10.1080/02841859209173176 | closed | abstract |
| `desmet1994uv` | De Smet L (1994). Acta Orthop Scand | 10.3109/17453679408994617 | closed | second-hand |
| `sharma2022uv` | Sharma et al. (2022). JMCJMS 10:55 | – | open | full |
| `altamimi2024uv` | Altamimi et al. (2024). BMC Musculoskelet Disord | 10.1186/s12891-024-07647-z | CC BY | full |
| `sayit2018uv` | Sayit E et al. (2018). Orthop Traumatol Surg Res | 10.1016/j.otsr.2018.01.011 | closed | abstract |
| `chen1990uv` | Chen WS, Shih CH (1990). CORR | 10.1097/00003086-199006000-00017 | closed | abstract |
| `chen2008uv` | Chen WS, Wang JW (2008). JHS Eur | 10.1177/1753193408096019 | closed | abstract |
| `nakamura1991uv` | Nakamura R et al. (1991). JHS Br 16:84 | 10.1016/0266-7681(91)90136-c | closed | abstract |
| `sanderson1997uv` | Sanderson PL et al. (1997). JHS Br | 10.1016/s0266-7681(97)80007-1 | closed | abstract |
| `gelberman1975uv` | Gelberman RH et al. (1975). JBJS Am | 10.2106/00004623-197557050-00017 | closed | abstract |
| `waris2023uv` | Waris et al. (2023). Acta Radiol | 10.1177/02841851231204875 | closed | abstract |
| `ismailoglu2026uv` | İsmailoğlu et al. (2026). Sci Rep | 10.1038/s41598-026-35123-2 | CC BY | abstract |
| `teule2026uv` | Teule et al. (2026). JHS Eur | 10.1177/17531934251397297 | – | full |
| `zhan2025uv` | Zhan et al. (2025). J Orthop Surg Res | 10.1186/s13018-025-05618-1 | CC BY | full |
| `yoshioka2007uv` | Yoshioka H et al. (2007). JMRI | 10.1002/jmri.21084 | closed | abstract |
| `kawanishi2014uv` | Kawanishi Y et al. (2014). JHS Eur | 10.1177/1753193413516238 | closed | abstract |
| `yeh2001uv` | Yeh GL et al. (2001). J Hand Surg Am | 10.1053/jhsu.2001.26657 | closed | abstract |
| `friedman1993uv` | Friedman SL, Palmer AK et al. (1993). J Hand Surg Am | 10.1016/0363-5023(93)90325-w | closed | abstract |
| `steyers1989uv` | Steyers CM, Blair WF (1989). J Hand Surg Am | 10.1016/0363-5023(89)90175-5 | closed | abstract |
| `werner1992uv` | Werner FW et al. (1992). J Hand Surg Am | 10.1016/0363-5023(92)90342-m | closed | abstract |
| `palmer1984tfcc` | Palmer AK, Glisson RR, Werner FW (1984). J Hand Surg Am | 10.1016/s0363-5023(84)80013-1 | closed | abstract |
| `akhbari2021` | Akhbari et al. (2021), quoting Palmer & Werner 1984's split | PMC8169167 | open | full |

The ids above are proposals for the registry; the registry was not edited.

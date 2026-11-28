# Joint round 18: the DRUJ seat against its cartilage, the anterior capsule, pronator quadratus in two heads

Written on 2026-11-28 by one delegated implementation task (lane J), on branch `worktree-agent-a37ae466978c481c6`. The base was `feature/accurate-arm-baseline` at `fe4a5081` (joint round 17 merged); `c353515e` (R26a, H2e, the book lanes) was merged before the final checks.

Sources:
- the lead's brief of 2026-11-28 (decisions 1–4);
- `joint-round17.md`, `joint-round16.md`, `joint-round15.md` sections 7–9;
- `tools/research/jr15/`–`jr17/`.

One research helper read the literature (its readings are marked "(helper)"); it wrote no files and did not fork.

**Labels.**
- **Measured** numbers come from this round's runs.
- **Computed here** marks `tools/research/jr18/` (outputs committed as `out_*`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

Timings are not compared in this report (the CPU limit was 45 W throughout).

## Summary

1. **The DRUJ seat (decision 1).**
   - **Which measurement is like for like.** None of the three is the bone space where the joint's cartilage meets.
     - `li2026druj`'s 1.3 mm is a point distance on coronal images, from the head's most radial point to the notch (0–4.5 mm; full text, helper). It is not a closest-surface space, and not the space that holds the cartilage.
     - The CT wrists' 0.12–0.28 mm (`andreassen2026data`) is a true closest-surface space. It was taken prone, arms overhead, forearms pronated, unloaded, at 0.2 mm voxels (`trentadue2024`, helper). It is not a smoothing artefact: raw and smoothed meshes agree within 0.05 mm. Its closest point lies mid-patch, not at the rim.
     - **CT surfaces read joint spaces below the cartilage between them** (the bias test, section 1.2). On MULTIS's nine cadaver elbows the humeroulnar space reads 1.50 ± 0.23 mm (25th percentile, half-maximum edges), against about 2.3 mm of measured cartilage. The reading moves 0.8 mm between 200 and 400 HU. The CT radiocarpal spaces (0.76 and 1.11 mm at their least) leave 0.0–0.4 mm for the carpal layer over the radius's 0.70–0.75 mm.
     - **(judgement)** So the CT's DRUJ number is a closest-point space on biased surfaces. It is not weighed against the cartilage.
   - **In the joint fit** (`joint_fit.py --druj-seat`, `jr18/druj_seat.py`). The CT DRUJ space is replaced by:
     - the least bone space through the range, against the cartilage, 1.28 ± 0.18 mm (derived; the head's layer is judged);
     - `matsuki2010`'s offset as a relation (and, selectably, its translation and the spread);
     - the forearm axis's distal point as two more unknowns.
   - **Not adopted: the atlas bones cannot be seated there.** Every variant trades the measured relations away (section 1.4):
     - the best (AIC 136.2) leaves the seat 0.67 mm (−3.3 SD);
     - it moves the axis 1.0 mm *volar* of the head (`matsuki2010` −4.1 SD), which reverses the head's glide;
     - it moves the head off the CT heads' place (+3.6 SD).
   - **The contact's clearance is re-derived like for like.** The two layers just meet where the cartilage comes closest through the range, unloaded: **2.23 mm** (was 2.22 from li2026druj's gap). It now stands for the bones' shape mismatch, not a living gap.
2. **The anterior capsule is in the default elbow (decision 2).**
   - Its three lines keep their measured geometry (`kamineni2015`, `fukai2022`, `shimura2016`/`cage1995`) and the glenohumeral analogue modulus. No elbow capsule tensile test is open.
   - **Checked against living elbows** beyond full extension (`chen1986`, full; 10 men).
     - Measured: 3.7, 7.1, 12.2 N·m at 5, 10, 15°.
     - The joint's own structures carry 0, 0.13 and 0.77 N·m. The new test (an upper bound) passes.
     - **The shortfall, about 10×, is not the capsule's.** At the analogue's stiffness it adds about 1° of stiffness, and at the lead's 17.7 MPa about 1.5°. The relaxed muscles' passive tension is not in the model's balance (section 2).
   - **Rigs**: unchanged in every verdict (misfit 44.19 → 44.31).
3. **Pronator quadratus in two heads (decision 3): built, measured, not adopted.**
   - The heads take `johnson1976pq`'s measured volumes (2.6 / 2.5 cm³), and the superficial head lies over the deep head's 4 mm.
   - The superficial head read 6.5 mm at neutral against `haugstvedt2001`'s 9.3, and it *supinated* in full pronation (−4.6 mm).
   - The heads' separate attachments were not found measured. The build is kept as a diff.
   - **The DRUJ load** is still 45–64 % of the muscle's pull against `gordon2006`'s 2–10 %. That comparison is not like for like until the full text gives the posture and load direction (data request).
4. **The ulnar head's cartilage (decision 4).** Only Buck 2010 (MRI arthrography, 10 cadavers) measured it; it is closed (publisher 403). It is listed in data-requests (not sent). The head's layer stays **judged** equal to the notch's 0.64 mm.

Every rig verdict is as on the base; no measured band was loosened (section 4).

## 1. The DRUJ seat against its cartilage (decision 1)

### 1.1 The three numbers

| Number | What it is | Source (read) |
|---|---|---|
| 0.12–0.28 mm (CT wrists' DRUJ space; this round 0.17 ± 0.08 on the smoothed meshes, 0.13 raw) | The least distance between the radius's and the ulna's CT surfaces, anywhere. In vivo, prone, arms overhead, forearms pronated, unloaded. Photon-counting CT at 0.2 mm; semi-automatic segmentation, marching cubes, 3 Laplacian iterations | `andreassen2026data`; posture and scanner from the cohort's papers (`trentadue2024`, full, helper; inferred, not confirmed by the record) |
| 1.3 mm (0–4.5), 2.0 mm clenched | On coronal images, from the most radial point of the ulnar head to the adjacent notch cortex. Slice, rotation and voxel size not stated | `li2026druj` (full, helper) |
| 1.28 ± 0.18 mm | The cartilage between the bones: notch 0.64 ± 0.13 (`miyamura2020`) + head, judged equal | derived |

### 1.2 The bias test (computed here)

**Andreassen's own surfaces** (`ct_gaps.py`, `out_ct_gaps.txt`; three wrists, mean (SD), mm). Each row reads the radius's facing surface from the other bone:

| Joint | Least | Space under 10 / 25 / 50 / 75 mm² | Mean over the nearest 50 mm² | Cartilage measured |
|---|---|---|---|---|
| Radius–ulna (DRUJ) | 0.17 (0.08) | 0.38 / 0.64 / 1.07 / 1.52 | 0.62 | notch 0.64 + head (not measured) |
| Radius–lunate | 1.11 (0.40) | 1.37 / 1.49 / 1.64 / 1.78 | 1.47 | lunate fossa 0.75 ± 0.17 (`miyamura2020`), 0.6 (`pollock2013`) + lunate (not found) |
| Radius–scaphoid | 0.76 (0.15) | 0.92 / 1.01 / 1.17 / 1.35 | 1.00 | scaphoid fossa 0.70 ± 0.18, 0.7 + scaphoid (not found) |

- Raw and smoothed meshes agree within 0.05 mm in every quantile. The raw meshes' "least" is spoiled by mis-signed vertices of their open regions.
- The DRUJ's closest point lies within 0.2 of the patch's half-length from its middle. It is not at the rim.
- **Reading.** If each carpal bone's layer equals the radius's (judgement), the CT reads the radiocarpal joint 0.4 (lunate) and 0.6 mm (scaphoid) under its cartilage at the closest point. It reads the DRUJ 1.1 mm under.
- By the area quantiles, li2026druj's 1.3 mm lies near the space under 50–75 mm² of the notch. That is a typical gap, not the least.

**MULTIS's nine cadaver arms** (`multis_gaps.py`, `out_multis_gaps.txt`; 0.31 × 0.31 × 0.6 mm CT, intensity profiles across each joint; mean (SD) over the donors of the 5th / 25th percentile, mm):

| Joint | 200 HU | 300 HU | 400 HU | Half-maximum | Cartilage measured |
|---|---|---|---|---|---|
| Humeroulnar | 0.14 / 0.81 | 0.74 / 1.32 | 1.15 / 1.63 | 0.95 / 1.50 (0.23) | humerus 1.27 ± 0.17 (`miyamura2019`) + proximal ulna about 1.05 (`miyake2026`), about 2.3 |
| Humeroradial | 1.43 / 1.83 | 1.86 / 2.21 | 2.14 / 2.41 | 1.55 / 1.95 | capitellum + radial head 1.0–1.2 each (`miyake2026`); not in contact in the straight cadaver elbow |
| Radiocarpal | 0.79 / 1.33 | 1.35 / 1.76 | 1.67 / 2.06 | 1.45 / 1.91 | as above |
| Distal radio-ulnar | 0.00 / 0.00 | 0.00 / 0.27 | 0.10 / 0.51 | 0.00 / 0.13 | – |

- **The threshold moves the reading by about 0.8 mm** between 200 and 400 HU at every joint. A CT joint space is only as good as its surface rule.
- Even at each profile's own half-maximum, the humeroulnar joint reads about 0.8 mm under its cartilage. That fits `prevrhal1999` (widths under 0.7–0.9 mm are not resolved) and `turmezei2018` (joint-space bias and precision 0.13 / 0.32 mm, after deconvolution).
- At the DRUJ, R24b's watershed splits the radius from the ulna slice by slice. The two labels touch, so this test reads no space there; it is uninformative for that joint.
- **(judgement)** The CT's closest-surface spaces read the cartilage short by 0.4–0.9 mm, and the DRUJ's by 1.1 mm. Some of the DRUJ's extra shortfall may be a thinner head layer at the contact (unmeasured) or the pronated posture. So the CT DRUJ space is not a like-for-like target for a seat that must hold cartilage. The 17 carpal spaces of the joint fit are read on the same surfaces (section 7).

### 1.3 In the joint fit

`tools/research/jr15/joint_fit.py --druj-seat` (`tools/research/jr18/druj_seat.py`):
- **Frame.** The seated elbow's DRUJ is carried into the fit's atlas frame (the radius slid by `radius_slide`). It is moved by the change of the fit's ulnar correction `u` from the built one, and the axis's distal point moves with the head, as the builder places it.
- **Relations.**
  - `matsuki2010`'s offset, 1.9 ± 0.7 mm dorsal.
  - Its translation, 3.9 ± 1.5 mm.
  - The spread of the least bone space through the range, 0 ± 0.45 mm (joint round 17, derived).
  - The least bone space through the range, 1.28 ± 0.18 mm.
  - The CT space is printed, not weighed.
- **Unknowns.** Besides c, dr, dv, o and the carpus, `ad` and `ar`: the axis's distal point moved dorsally and radially.
- **Derivatives.** Finite differences, 0.05 mm.
- **A double count found.** For a rigid turn the head's translation in the notch is its centre's offset from the axis carried through the arc, about 2 × offset × sin 81° (`matsuki2010`'s 1.9 mm gives 3.75 against its 3.9). So weighing both counts one measurement twice. `--druj-relations` selects them.

### 1.4 The candidates (computed here)

| Relations weighed | Misfit (AIC) | c, dr, dv, o (mm) | ad, ar (mm) | Least space | Axis offset | Head's glide | CT head place, x | Lunate–ulna |
|---|---|---|---|---|---|---|---|---|
| Built model (joint round 16's fit, round 17's axis), these relations | – | 3.91, 2.34, 0.81, 3.56 | 0, 0 | −1.55 mm (−15.7 SD) | +0.42 (−2.1 SD) | +0.88 | +2.8 SD | +1.5 SD |
| All four, axis held | 110.1 (166.1) | 5.63, 0.72, 0.40, 3.91 | – | – | – | – | – | – |
| All four, axis free | 89.9 (149.9) | 5.32, 1.74, 0.48, 3.86 | −1.42, −0.49 | +0.84 (−2.4) | −1.00 (−4.1) | −1.95 (−3.9) | +4.0 | +2.5 |
| Offset, spread, seat | **76.2 (136.2)** | 5.33, 1.92, 0.51, 3.85 | −1.42, −0.50 | +0.67 (−3.3) | −1.00 (−4.1) | −1.96 | +3.6 | +2.5 |
| Offset, seat | 200.6 (260.6) | 3.71, 3.43, 1.04, 3.51 | +1.10, −3.91 | −1.25 (−13.8) | +1.52 (−0.5) | +2.78 | +0.7 | +1.4 |

(`out_joint_fit_druj_all4.txt`, `out_joint_fit_druj_offset_spread_seat.txt`, `out_joint_fit_druj_offset_seat.txt`.)

- **Reading.**
  - With the spread weighed, the fit opens the joint by moving the head 0.4–0.6 mm away from the radius and shortening the ulna to 5.3 mm (variance −3.1 mm, −1.4 SD).
  - It turns the axis volar of the head, so the head glides volarly in pronation. `matsuki2010`, `li2026druj` and `olerud1988` all measure it dorsally.
  - Without the spread, the optimiser stalls with the joint still overlapping.
  - **(judgement)** The atlas notch and head are not shaped so that a radius turning about an axis 1.9 mm dorsal of the head keeps an even cartilage space. Only reshaping the bones from CT, or the own-mesh bones (stage 1, MULTIS), can seat it. No candidate is adopted; `out_joint_fit.json` and the seat are unchanged.
- **The clearance** (`druj_contact.py`, `out_druj_contact.txt`): re-derived so that the two cartilage layers just meet where the bones come closest through the range, unloaded.
  - The least revolution-seat space is −0.95 mm, at −15° to −10°; plus the 1.28 mm of layers, that gives **2.23 mm**.
  - li2026druj's rule gave 2.22 at neutral, a near coincidence. It is kept as `--relaxed-gap`.
  - The contact's behaviour is as in joint round 17: at most a touch mid-range.

## 2. The anterior capsule (decision 2)

**Built.**
- `elbow-spec.toml` `[seated.capsule] anterior_default = true`.
- The builder puts `capsule_anterior_1..3` in the default elbow (`seating.rs`), each replaced by `capsule_lead` when that group is asked for. The posterior lines stay in the `capsule` group.

| Quantity | Model | Measured |
|---|---|---|
| Humeral attachment over the coronoid / radial fossae | 11.6 / 13.5 mm above the transepicondylar line (unchanged) | 11.6 ± 3.2 / 13.5 ± 3.3 mm, 22 elbows (`kamineni2015`, full, helper re-read) |
| Coronoid attachment | about 6 mm below the tip (unchanged) | 6.4 mm (`cage1995`); 6.1 / 11.9 mm ulnar / radial (`shimura2016`; abstracts) |
| Thickness | 1.3 mm | 1.3 ± 0.4 mm, micro-CT, 20 elbows (`fukai2022`, full) |
| Stiffness | 1.7–2.1 N/mm per line, 5.7 N/mm in all (E 2.97 MPa, the glenohumeral analogue `moore2010`) | no open elbow capsule tensile test; Stanescu's thesis is blocked (data request); `morrey1983`: 85 % of the resistance to distraction in extension (abstract) |
| Taut from | 0° (just taut straight) | constructed (R14l) |

**Against living elbows beyond full extension.** `chen1986` (the thesis behind `engin1987`; full text, helper): ten men, relaxed, forearm pronated. The moment is f(a) = 1.010 + 0.510 a − 0.00187 a² + 0.00116 a³ N·m, with a in degrees beyond full extension. Its SD is derived from the coefficients' variances (covariances not given).

Model (`real_elbow_round18 passive_hyperextension_survey`; forearm at 45° of pronation (judged), every loose coordinate free, relaxed):

| Beyond straight | `chen1986` | Default (stop + anterior capsule) | `capsule_lead` (17.7 MPa) |
|---|---|---|---|
| 0° | 1.01 ± 1.15 N·m | 0 | 0 |
| 5° | 3.66 ± 2.03 | 0 | 0 |
| 10° | 7.08 ± 4.86 | 0.13 | 0.23 |
| 15° | 12.16 ± 9.65 | 0.77 | 1.16 |

- The model reaches 9.6° beyond straight at 0.1 N·m, 13.6° at 0.5, 16.2° at 1 and 22.2° at 3 N·m. Adding the posterior capsule changes nothing.
- **Test** (`the_elbows_own_structures_resist_hyperextension_no_more_than_living_arms`): the joint's own structures stay under the living arm's mean + 2 SD at 5, 10 and 15°. It passes.
  - **(judgement)** This is like for like only as an upper bound. The living moment includes the flexors' passive stretch and the skin, and the model's balance carries no passive muscle tension.
- **The olecranon's stop** now first carries force at **−3.6°** (was −5.2°): +0.05 SD within `cdc-normal-rom`'s 3.85 ± 4.85°. It passes. The change comes with the anterior capsule and with the scan's new start; the two were not separated.
  - The scan in `real_elbow_round17` now starts each pose from the last balance. It accepts 10 µN of imbalance: at −2.8° the balance stalled at 1.5 µN against the default 1 µN, with the capsule just taut.
- **(judgement)** The anterior capsule is anatomy, measured in its geometry and thickness. Its stiffness is an analogue, and it is too soft to matter at this modulus. The 10× shortfall in hyperextension is the relaxed muscles' passive tension and a possibly stiffer capsule. Both are owner items (section 7).

## 3. Pronator quadratus in two heads (decision 3)

**What was measured** (helper):

| Head | Size (cm) | Thickness | Volume | Fibres | Source |
|---|---|---|---|---|---|
| Superficial | 5.1 × 4.5 | 0.2 cm | 2.6 cm³ | transverse | `johnson1976pq` (abstract, 15 forearms) |
| Deep | 4.0 × 3.2 | 0.4 cm | 2.5 cm³ | oblique, proximal ulna to distal radius | same |
| Moment arm at neutral | superficial 9.3, deep 5.5 mm | | | | `haugstvedt2001` (full, figure) |
| Roles | superficial the prime mover, deep a DRUJ stabiliser | | | | `stuart1996` (abstract; full text closed) |

The heads' separate attachments, pennation and depths were not found measured. Only `zeybek2025` (whole muscle) and Uğuz Gençer 2025 (whole muscle) were read.

**Built and measured** (`tools/research/jr18/pq_two_heads_attempt.diff`).
- **The build.** A `head` option in the muscle spec takes a share of the surface's volume, and a shaft wrap lies `beneath_mm` further out. `pronator_quadratus` became the deep head (share 0.49) and `pronator_quadratus_superficial` was added (0.51, over 4 mm). The forearm's mass counts the surface once.
- **Results:**
  - deep head 5.3 mm at neutral (`haugstvedt2001` 5.5), 1.9 at full supination (2.0);
  - **superficial head 6.5 mm at neutral (9.3)**, 4.6 mm at full supination (1.8), **−4.6 mm at full pronation** (+1.5, pronating);
  - whole muscle by peak force 5.9 mm at neutral, against `ettema1998`'s 6.2–9.7 (inside its 3 mm widening); 3.6 at 30° (4.6–9.5).
- **Not adopted.** A layer over the same attachments cannot give the superficial head its leverage, and it turns the wrong way in pronation. Its own insertion further round the radius would be needed. The spec, builder and tests were reverted.
- **(judgement)** A two-head pronator quadratus needs its heads' attachments measured (`stuart1996`, Sakamoto 2015; data request).

**Its DRUJ load** (`real_elbow_round17 druj_contact_under_one_rotator`, the final model): the share is **45–64 %** of its pull at −45° and 0°, and 19–45 % at +45°, as in joint round 17.

| Muscle | Model (share of the pull) | `gordon2006` |
|---|---|---|
| Pronator quadratus | 45–64 % | 2–10 % |
| Supinator | 8–14 % | 4–9 % |
| Pronator teres | 0–3 % | 6–19 % |
| Biceps | 0 | 8–33 % |

- `gordon2006` (abstract, helper): 7 specimens in a simulator; the forearm held in pronation, neutral and supination; the pronator quadratus loaded at 10–50 N; a strain-gauged ulnar-head implant.
- The abstract does not say which component the implant read, nor the elbow's angle. The model's single line pulls the radius onto the ulna nearly square to the notch.
- **(judgement)** The comparison stays a survey until the full text gives the posture and the measured direction (data request).

## 4. The rigs, before and after (`../jr17/rigs.py contact`)

| Reading (band) | Joint round 17 (base) | + anterior capsule | **Final** (+ clearance 2.23 mm) |
|---|---|---|---|
| T4h mean (44.8–70.8 %) | 69.3 pass | 69.3 pass | **69.3 pass** |
| T6h (44–110 mm² each) | 10 of 12 | 10 of 12 (0° at 45° supination 42.4) | **10 of 12** |
| T4k (39.0–75.4 %) | 63.4 | 63.2 | **63.2** |
| Markolf varus / neutral / free | 15.7 / 73.1 / 75.3 FAIL | same | **15.7 / 73.1 / 75.3 FAIL** |
| Roth intact / released secant | 1.37 / 0.68 FAIL | same | **1.37 / 0.68 FAIL** |
| Solitro slopes; neutral zone; secant | 1.81, 1.00; 1.67 FAIL; 0.44 FAIL | same | **same** |
| Biewener | 1.49 / 0.70 / 1.60 | same | **same** |
| T5m 0 N / 10 N (`kim2011` 0.61–1.73) | 1.01 / 0.65 | 0.99 / 0.64 | **0.99 / 0.64** |
| Weighted misfit | 44.19 | 44.31 | **44.31** |

(`tools/research/jr17/out_rigs_final.txt`, `jr18/out_rigs_capsule.txt`, `jr18/out_rigs_final.txt`.)

- Every verdict is as on the base. No measured band was loosened.
- `real_elbow_round17`: the head's dorsal glide is 2.52 mm (`matsuki2010` 3.9 ± 1.5, pass). The stop meets at −3.6° (pass).

## 5. The joint fit's other relations (the lead's addition of 2026-11-28)

Own-mesh stage 1 (`reports/ownmesh-stage1.md`) segmented the nine MULTIS donors' whole bones. R24b's wrist slabs had cut off the radial styloid in donors 005 and 006.
- **Updated in `joint_fit.py`** (reported, not weighed):
  - the radial styloid beyond the distal rim is now **7.92 ± 1.79 mm** (was 7.23 ± 1.60);
  - MULTIS's own ulna − radius, **17.40 ± 2.48 mm** (was 18.05), is noted.
  - The `difference` relation keeps `hong2021`'s SD, 3.17 mm (n 132 against MULTIS's 9).
  - The round's `out_joint_fit_druj_*.txt` were printed before this update: their radial-styloid row reads the old 7.23.
- **`head_coronoid` on whole bones reads −2.35 mm**, against the fit's 0.57 ± 0.74 target (`doornberg2006`, `vanriet2007`). This is the conflict R24b found, and it still waits on Doornberg's full text.

## 6. Checks

The checks are listed in section 8, after the merge of `900cfe3b` (own-mesh stage 1).

## 7. For the owner

1. **The DRUJ cannot be seated on its cartilage with the atlas bones.** Should the seat wait for bones reshaped from CT (the own-mesh lane's MULTIS bones), with the clearance (2.23 mm, now derived from the layers) standing for the mismatch until then?
2. **The CT's carpal spaces.** The same bias test says CT surfaces read joint spaces 0.4–0.9 mm under their cartilage. The joint fit weighs 17 carpal spaces from those surfaces. Should those targets carry a bias, or should they be replaced by cartilage relations where the cartilage is measured?
3. **Hyperextension is 10× too compliant.** The relaxed muscles' passive tension is not in the elbow's balance. Should a passive-muscle round add it, so that `chen1986`'s curve becomes a two-sided test?
4. **Pronator quadratus's heads** need their own attachments (`stuart1996`, Sakamoto 2015). Its DRUJ load needs `gordon2006`'s full text.
5. **Data requests (listed, not sent):** Buck 2010 (the head's cartilage), Stanescu 2004 (the capsule's modulus, re-blocked), `gordon2006`, `stuart1996`.

## Sources

| Id | Citation | Read |
|---|---|---|
| Registered before | `andreassen2026data`, `andreassen2026`, `li2026druj`, `matsuki2010`, `miyamura2020`, `miyamura2019`, `miyake2026`, `kamineni2015`, `fukai2022`, `shimura2016`, `cage1995`, `moore2010`, `morrey1983`, `stanescu2004`, `cdc-normal-rom`, `haugstvedt2001`, `ettema1998`, `zeybek2025`, `gordon2006`, `gordon2006jb`, `lamas2023`, `olerud1988`, `multis-simtk` | as registry |
| `chen1986` (new) | Chen SM (1986), PhD thesis, Ohio State | full (helper) |
| `engin1987` (new) | Engin AE, Chen SM (1987). J Biomech Eng 109:318 | abstract |
| `johnson1976pq` (new) | Johnson RK, Shrewsbury MM (1976). J Hand Surg Am 1:205 | abstract |
| `stuart1996` (new) | Stuart PR (1996). J Hand Surg Br 21:714 | abstract |
| `trentadue2024` (new) | Trentadue TP et al. (2024), J Orthop Res (PMC12042604) | full (helper) |
| `prevrhal1999` (new) | Prevrhal S et al. (1999). Phys Med Biol 44:751 | abstract |
| `turmezei2018` (new) | Turmezei TD et al. (2018). Sci Rep 8:9280 (CC BY) | full (helper) |
| `pollock2013` (new) | Pollock J et al. (2013). J Hand Surg Am 38:1477 | abstract |
| `buck2010druj` (new) | Buck FM et al. (2010). AJR 194:W202 | abstract; full text closed |

## 8. Checks

**Workspace** (measure profile, `--no-fail-fast`, after merging `c353515e`): 1,425 passed, 34 failed, 116 ignored.
- **Two of the 34 were this round's.** Both are fixed and pass on re-run:
  - `real_elbow`'s curl quotes, re-pinned with their earlier values in a comment. They moved with R26a's fibre lengths (the hinged arm too: 8.582 → 8.555 J) and with the anterior capsule (real elbow 8.676 → 8.650 J, 2146 → 2039 steps).
  - `real_elbow_seating`'s ligament count: the default seated elbow now holds the capsule's three anterior lines.
- **That leaves 32, none of them this round's.** They are the base's:
  - `atlas_forearm` ×4 (wrist strength ×3, fibre ranges);
  - `atlas_shoulder` ×1 (fibre ranges);
  - `grasp` ×2; `hand_h2` ×2 and `hand_h2_grip` ×1;
  - `tissue_muscles` ×1 (tissue round 20's long triceps);
  - `biomech_labs`: `arm` ×1 (weight curl), `arm_catchup` ×3, `arm_part` ×10, `interfaces_remesh` ×1, `joints` ×6 (these read the atlas elbow, not the seated one).
- `real_elbow_round17`: 5 of 5 with `--include-ignored`, after the stop's scan was made to start from the last balance.
- `real_elbow_round18`: 2 of 2.

**After merging `900cfe3b`** (own-mesh stage 1; append conflicts in the ledger and book-pass list, both sides kept):
- `arm_builder --check` passes.
- `cargo clippy --profile measure --workspace --all-targets -D warnings` is clean.
- `python3 tools/book/sources.py check`: 2,198 sources ok.
- `./book/build.sh` builds.
- `node tools/labcheck/labcheck.mjs`: 112 laboratories, 0 failed.
- The workspace was not re-run after this second merge (it brought meshes, a report and docs, no code the tests read).
- Proofs: not touched.

**Disk.** Only the `measure` profile was built: `target/` is 11 GB, all of it `target/measure`, with no `target/debug` to remove. 52 GB free at the end.

# R47a: skin pre-tension on the arm, the two fat layers, the elbow's pads and fossa fat, and a like-for-like probe model

Research lane R47a. Written on 2026-11-30 from `feature/accurate-arm-baseline` (fast-forwarded before work). **Low-resource lane: no cargo, build, test or tissue run.** Nothing in the model, tests or book was changed.

**Why this was asked.** Soft-tissue rounds ST2 and ST3 (`soft-tissue-st2-st3.md`) built a staged skin membrane on a prism fat layer at the elbow. They left four gaps that need measurement before ST4:
1. The judged pre-stretch (1.05 along the fibres, 1.08 across) holds 22 N/m, against leads of 5–20 N/m.
2. T-F7 fails: the model's fat moves at 0.985 of the skin's slide where living fat moves at 0.1–0.3 (`yamada2024`). Living fat slips inside itself.
3. T-F6 fails: the pads are 1.99 cm³ against 3.23 ± 0.65, and the fossa fat is 7.97 cm³ against 2.9–4.1.
4. The solver's indentation section is only 0.44–0.60 times as compliant as R25b's, so the fat's stiffness could not be refitted there.

**What was done.**
- Read ST2/ST3, R39a, R25a, R25b, R27a, R9b's fat-layer table and `data-requests.md` 1.ST3.
- Searched Europe PMC, Crossref and the Auckland repository. Read full texts where open: `marsidi2023`, `zahouani2024`, `nagle2023`, `broderick2026`, `matsumoto2025vein`, `pirri2024lymph` and `yang2024` (re-read), plus the local copies of `yamada2024` and Deroy 2016.
- One research helper surveyed the pads and the fossae (section 3).
- Wrote two scripts (standard library, `python3 -I`):
  - `tools/research/r47a/r47a_checks.py`: 36 checks, 0 mismatches; output in `out_r47a_checks.txt`.
  - `tools/research/r47a/probe_forces.py`: reads the 752 MULTIS trial XMLs already in `local/`; output in `out_probe_forces.txt`.
- Registered 19 sources in `reference/sources/r47a.toml`. Listed the data requests in `data-requests.md` 1.R47a.

**Labels** (as R39a):
- **measured**: from a source or data read in full;
- **lead**: from an abstract or a partial reading; not an acceptance target;
- **derived**: arithmetic or a model on measured values (script section given);
- **judged**: a reading no source states.

**Jargon.**
- *Pre-tension*: the membrane force per unit length (N/m) that skin carries at rest in the body.
- *Pre-stretch*: how far that skin is stretched beyond its unloaded size.
- *Excision retraction*: how much a cut-out piece of skin shrinks once it is free. A shrink of s means the skin was stretched by 1/(1 − s) in the body.
- *SAT and DAT*: superficial and deep adipose (fat) tissue.
- *Membranous layer*: the superficial fascia, a thin fibrous sheet that separates SAT from DAT.
- *Plane strain*: a 2-D section in which nothing moves along the third axis.
- *Compliance*: thinning per unit pressure (mm/MPa).

## Summary

1. **Skin pre-tension: no direct arm tension can be read in full text, and the measurements that exist disagree with each other through the model's law.**
   - *Tension leads (abstracts):*
     - `flynn2011`: 5.6 N/m on the posterior upper arm, 6.2 on the lower anterior forearm, 11.4 on the upper anterior forearm.
     - `flynn2011b` (same data, other laws): pre-stresses of 28–92 kPa. Spread over the MULTIS skin thickness that is 36–130 N/m (derived, A).
     - `diridollou2000`: 17.6–19.0 N/m.
     - So the leads span 5.6–130 N/m. The model's 22 N/m lies inside that span, not above it.
   - *Measured excision retraction:*
     - In surgical specimens it is 14–18 % in length and 9.5–18 % in width (`bagirov2024` 401 specimens, `blascomorente2015` 111, `dauendorffer2009` 82; abstracts). Most of it happens within 5 min of excision. It is greater on the limbs (Dauendorffer) and independent of sex.
     - Ridge & Wright (as quoted) found 9 % along Langer's lines and 5 % across.
     - These imply in-body stretches of 1.05–1.22 (derived, A).
   - *Through R39a's law the two kinds of data cannot both hold:*
     - the tension leads of 5.6–11.4 N/m need only 1.016–1.032 of stretch;
     - the retraction stretches give 35–103 N/m.
   - **The model's split is reversed.** Retraction is larger along Langer's lines than across them (Ridge & Wright; Langer's own ellipses). The model stretches less along its fibres (1.05) than across (1.08).
   - **Posture changes the state** (`marsidi2023`, full, 30 young adults, 28 of them women): the forearm's least-force direction moved from 90° to 45° between extension and flexion. `gahagnon2012` and `jacquet2008` say the same in their abstracts.
   - The model's reference posture is the atlas pose (arm straight, as the sleeve is built). Only MULTIS, `yamada2024` and Marsidi's extension rows were taken in that posture.
2. **The two fat layers: no study measures SAT and DAT thickness separately on the arm** (R9b's finding stands; confirmed again in `pirri2024lymph`, which reports the subcutis as one layer).
   - **Derived from `yamada2024` Table 2.** In the four lean men, the cephalic vein's top lies 1.5–2.2 mm below the skin surface and moves with the skin (0.8–1.1). Its bottom, at 4.4–5.5 mm, does not (0.1–0.3 in three of them). The vein runs in the membranous layer (`abuhijleh2006`).
     - So the superficial fat above the slip zone is 0.24–0.94 mm (mean 0.69 mm). That is about 0.13 of a 5.31 mm forearm fat layer.
     - The slip zone is the 2.6–3.4 mm band the vein occupies (B).
   - **Venipuncture ultrasound** (`matsumoto2025vein`, 96 young adults, full) puts the elbow's superficial veins 1.54–1.91 mm below the skin surface. This is consistent, but the veins were chosen for being visible, so the values are biased shallow.
   - **MULTIS's thickness files cannot separate the layers.** All 752 indentation XMLs carry only skin, fat and muscle.
     - The archive's ultrasound cine files (`.IMA`, 21–26 MB each, not fetched) could. Pirri saw the membranous layer at all 8 arm sites at 6–15 MHz, and MULTIS used 9L4 and 14L5 linear probes.
     - The analysis overview images show echogenic lines inside the fat band, but they are too small to read.
3. **Pads and fossa fat.**
   - No study other than MULTIS measures elbow pad volume, and none quantifies cubital fossa fat (helper, Crossref-checked).
   - **New: the bony fossae.** `yang2024` measured them on 3-D CT in 80 adults (45 M, 35 F): olecranon 1.61 ± 0.40 cm³ and coronoid 0.39 ± 0.17 cm³. With the sexes weighted equally the two together hold **1.98 cm³**, which is **ST2's built 1.99 cm³ to within 1 %**.
   - The nine donors' pads are 1.64 times the fossae's volume. So most of the anterior pad (1.28–2.72 cm³ against a 0.38 cm³ coronoid fossa) lies outside the fossae. **The built pads fill the fossae and lose the rest** (derived, C; judged reading).
   - No independent fossa-fat measure exists. T-F6's fossa half can only be made like for like by measuring the built body with R25b M3's own rule.
4. **The probe model.**
   - The solver's section is stiffer than R25b's mainly for two reasons, both derived from numbers already on file:
     - **(a)** R25b's grid is linear and small-strain, so its 6.33 kPa is a linear modulus. In the solver's finite-strain neo-Hookean law the same μ is 1.21–1.38 times stiffer at the trials' peak fat strains (R25b section 4), giving ×0.72–0.83.
     - **(b)** The pre-stretch: ×0.81–0.90, measured by ST3.
   - Together they give ×0.58–0.75 of the observed ×0.44–0.60. The rest is judged to be the layers' thinning under a 20–28 % bulk strain and the mesh.
   - The skin's in-plane stiffness across the limb is not a cause: 218 N/m in the solver at the pre-stretch against 225 N/m in R25b's skin layer (A).
   - The pre-tension's direct pull carries only 0.06–0.10 of the probe's load (D, order of magnitude). That is consistent with the pre-stretch's measured share.
   - **New measured boundary condition** (`probe_forces.py`): at peak, the hand-held probe pushed sideways with 0.26–0.27 of its normal force on the forearm and 0.10–0.11 on the upper arm (medians, sexes equal). It already carried 0.9–1.1 N at the first analysed frame.
   - Section 4.4 gives the 3-D model to build. **The fit must be made against the MULTIS trials in the solver's own finite-strain law, not against R25b's linear grid.**

## 1. Skin pre-tension in vivo on the arm and forearm

### 1.1 What is measured

| Source | Site | Quantity | Value | Subjects, method, posture | Depth |
|---|---|---|---|---|---|
| `flynn2011` | anterior lower forearm, anterior upper forearm, posterior upper arm | largest in vivo tension, from an Ogden + QLV fit with an orthogonal initial stress | 6.2, 11.4, 5.6 N/m | the 20 volunteers of `flynn2011mep` (sex and age not in the abstracts); micro-robot in-plane deformations; "the response of the upper arm skin is very dependent on the orientation of the arm" | lead |
| `flynn2011b` | anterior forearm, posterior upper arm | pre-stress, Ogden or Tong–Fung + QLV | 28–92 kPa; × MULTIS h 1.30–1.41 mm = **36–130 N/m** (derived, A, assuming the stress acts over the whole skin) | same data | lead |
| `diridollou2000` | volar forearm | pre-stress from a taut-membrane fit to suction | 13.5 ± 5 kPa; × h = 17.6–19.0 N/m (R39a B6) | 10 men | lead |
| `bagirov2024` | mixed sites | shrinkage right after excision, medians | length 17.0 % (IQR 4.3–25.0), width 14.0 % (11.1–28.6) | 401 specimens, 324 patients; greater in the young and on the trunk and lower limbs | lead |
| `blascomorente2015` | mixed | in vivo to 5 min (82–92 % of in vivo to fixed) | length 13.9 %, width 8.8 % (of 17.0 / 9.5 %) | 111 patients; no sex or age effect | lead |
| `dauendorffer2009` | mixed, limbs called out | in vivo to fixed (all at excision) | length 16 %, width 18 %; length greater on the limbs (p 0.048) | 82 specimens; no age or sex effect | lead |
| `ridge1966` (as quoted by R14h) | — | excision shrinkage | 9 % along Langer's lines, 5 % across | — | second-hand |
| `reihsner1996` | 8 sites (arm not confirmed) | in vivo stress, found by restoring a 30 mm excised circle in a biaxial tester | highest at the patella and back; values in full text | 6 cadavers, 30–80 y | lead |
| `marsidi2023` | forearm, upper arm | compressiometer reaction force (N) over 30 mm, four directions | forearm least force 1.4 ± 0.29 N extended, 1.0 ± 0.17 flexed; direction 90° → 45° (p < 0.01). Upper arm 1.16 → 1.21 N, direction 45° both | 30 (28 F, 2 M), 23.9 y | **full**; not convertible to N/m |
| `ayadh2023` | volar forearm | main direction of natural tension by Rayleigh waves | 30–50° from the limb's axis | 42 women, two age groups | lead |
| `zahouani2024` | anterior and posterior upper arm, forearm | dimensionless tension indices from skin relief | e.g. anterior arm, young, IC_x 0.054 ± 0.03, IC_y 0.125 ± 0.1 | 42 women | full; indices only |
| `jacquet2008`, `alexander1977`, `bush2008`, `nagle2023`, `broderick2026` | — | methods: extensometry by arm position; a pretension device (upper back, 23 men; not the arm); small punch wounds shrink, not gape; wave speeds; the stress difference from wave speeds | no arm tensions | — | leads and methods |

Not found anywhere:
- an arm tension in N/m read in full text;
- an arm-specific excision retraction by direction;
- any of these split by sex (the specimen studies found no sex effect, so the sexes cannot be weighted separately);
- any in vivo tension at the elbow itself.

### 1.2 What the measurements mean through the model's law (derived, A)

`r47a_checks.py` A uses ST3's law: R39a's constants, the reference thickness taken as the built thickness times the pre-stretch, and 1.41 mm built.

| Case | Stretch (along / across) | Model tension (N/m) |
|---|---|---|
| The judged default | 1.05 fibres / 1.08 across | 22.3 / 22.2 |
| `flynn2011` 5.6 / mean 7.7 / 11.4 N/m | equibiaxial 1.016 / 1.021 / 1.032 | (the targets) |
| `diridollou2000` 18.3 N/m | 1.052 | (target) |
| Ridge & Wright retraction, fibres along Langer's lines | 1.099 / 1.053 | 35 / 21 |
| `blascomorente2015`, to 5 min | 1.162 / 1.096 | 66 / 35 |
| `bagirov2024`, immediately | 1.205 / 1.163 | 103 / 54 |
| `dauendorffer2009` | 1.190 / 1.220 | 99 / 64 |

**Reading.**
- *(a) The tension leads and the retraction cannot both hold under R39a's law.* Small tensions with large retractions mean a softer toe region at small biaxial strain than μ 40 kPa (judged).
  - Two caveats point the other way. Specimen shrinkage includes a curl of the dermis, and the excision is often made after local anaesthetic is injected (judged). Both make retraction an upper bound on the elastic pre-stretch.
  - The tension leads are model-dependent: one data set gave 5.6–11.4 N/m with Ogden and 28–92 kPa (36–130 N/m) with another law.
  - So the 5–20 N/m "composite" (R14h, R39a) is narrower than the evidence. **The model's 22 N/m is not shown to be too high.**
- *(b) The direction is measured, the magnitude is not.* Retraction is larger along Langer's lines (Ridge & Wright 9 against 5 %; Langer's ellipses are long along the lines). Langer's lines follow the stiff fibre direction on the forearm (`lakhani2021`'s stiff direction matched Kraissl's lines). **The model's split (1.05 along the fibres, 1.08 across) is the wrong way round** (judged from second-hand and lead values; Ridge & Wright's full text is requested).
- *(c) Posture.* The sleeve is built at the atlas pose, arm straight (`tissue_soft.rs`).
  - At that posture: MULTIS (arm straight, relaxed), `yamada2024` (supine, arm extended) and Marsidi's extension rows (direction only, in N of reaction force).
  - Not at that posture: `lakhani2021` (elbow about 90°). For `elouneg2025`, Flynn and Diridollou the posture is not stated.
  - Marsidi's forearm turned its least-force direction by 45° with flexion. So any pre-tension adopted must carry its posture, and the sleeve's pre-stretch is a statement about the straight arm only.
- *(d) Pooling.* No source splits tension by sex, and none gives n per site with sex. A sexes-equal pool cannot be formed. The span stays a range: tension 5.6–130 N/m (leads), stretch 1.05–1.22 (leads).

### 1.3 Recommendation for ST4 (pre-tension)

- Keep the magnitude judged.
- Turn the split so that the larger stretch lies along the fibres, as the direction data say (judged, pending Ridge & Wright's full text).
- Run three brackets and report every gated check under each:
  - low: equibiaxial 1.021, which holds 7.7 N/m on average, `flynn2011`'s mean;
  - mid: 1.08 along / 1.05 across, which holds 28.8 / 18.8 N/m;
  - high: Ridge & Wright's 1.10 / 1.05, which holds 35 / 21 N/m.
- Do not tune the pre-stretch to T-S11 or T-A5.

## 2. The two layers of subcutaneous fat

### 2.1 What is known on the arm

| Quantity | Value | Subjects, method | Depth | Source |
|---|---|---|---|---|
| Membranous layer present between SAT and DAT | at all 8 arm and forearm sites; doubled over the posterior arm; merges with the deep fascia toward the wrist | 30 (14 M, 16 F), 33 y, 6–15 MHz | full (R9b) | `pirri2022` |
| Membranous layer thickness (ultrasound) | arm anterior 0.40, posterior 0.53, forearm about 0.40 mm | same | full | `pirri2022` |
| Fibrous bands within the lateral upper arm's fat | 2.07 ± 0.67 bands per column, 0.48 ± 0.09 mm thick | 25 (16 F, 9 M), 28.6 y | full (R9b) | `li2011` |
| Arm membranous layer structure | two or three components; splits round the major subcutaneous veins | 6 cadavers | lead | `abuhijleh2006` |
| SAT and DAT thickness, arm or forearm | **not measured** (Pirri's lymphedema study, 2024, also reports the subcutis as one layer) | — | full | `pirri2024lymph` |
| Superficial fascia stiffness (trunk, ex vivo) | E 1.61–3.19 MPa abdomen, 12.8–24.9 MPa back, by direction; 37 % of stress left after 300 s | 4 donors, 85 y | full (analogue) | `berardo2024` |
| DAT character | loose, hyaluronan-rich, few septa; lets the superficial and deep fasciae move independently | review | full | `fede2025` |
| Superficial fascia against muscle (thigh) | 0.72 ± 0.81 mm against 5.70 ± 2.43 mm in passive motion | — | full (analogue) | `wilke2020` |

### 2.2 Derived from `yamada2024` and the vein studies (B)

`yamada2024` Table 2 (5 men, early 20s, volar forearm over the cephalic vein, supine, arm extended; depths from the skin surface at a bed height of 0):

| Subject (BMI) | Vein top–bottom (mm) | Top moves (× skin) | Bottom moves |
|---|---|---|---|
| S1 (22) | 2.1–4.7 | 0.9–1.0 | 0.7 |
| S2 (19) | 2.2–5.5 | 0.9–1.0 | 0.1–0.3 |
| S3 (17) | 1.5–4.4 | 0.8–1.0 | < 0.2 |
| S4 (26) | 3.6–6.5 | 0.5 | 0.3–0.5 |
| S5 (22) | 2.0–5.4 | 0.8–1.1 | 0.1 |

- With the skin at MULTIS's volar forearm median of 1.26 mm, the fat above the vein in the four lean men is **0.24–0.94 mm (mean 0.69)**, and 2.34 mm in S4 (derived).
- The slip occurs across the vein's own 2.6–3.4 mm band, where the membranous layer splits round it (`abuhijleh2006`, judged).
- Over a 5.31 mm forearm fat layer, **the part that moves with the skin is about 0.13 of the fat** (derived). The rest, below the slip, moves at 0.1–0.3 of the skin.
- `matsumoto2025vein` (96: 15 M, 81 F; seated, no tourniquet) puts the elbow's superficial veins at 1.54 (cephalic), 1.61 (basilic) and 1.91 mm (median cubital) below the surface. With 1.1–1.3 mm of skin, the superficial fat there is a few tenths of a millimetre (derived; biased shallow, because the veins were chosen as visible). `mukai2020` (20 volunteers) agrees qualitatively.
- **Caveat (judged):** both are measured at a vein. Away from veins the membranous layer's depth is unmeasured on the arm. The superficial fraction may differ by site and be larger in the posterior arm, where the layer is doubled.

### 2.3 Can MULTIS separate the layers?

- **Not from the data in `local/`.** Every manual-thickness XML carries `Skin`, `Fat` and `Muscle` only (all 752 trial files checked by `probe_forces.py`'s parser). The testing notes mention "bright fascia" only as a false bone boundary.
- **Possibly from the archive's images.**
  - Each subject's `Ultrasound/` folder holds the cine loops (`.IMA`, 21–26 MB each, about 300 frames, 9L4 or 14L5).
  - The `DataOverview/` PNGs (about 300 KB each, CC BY) show four frames of each trial too small to read. In two checked here, echogenic lines run inside the fat band.
  - A pilot is a data request (section 3 of `data-requests.md`):
    - 8 cine files (two subjects of each sex, the four central arm sites; about 200 MB);
    - read the membranous layer at the first and the peak frame;
    - if it is resolvable, all 95 subjects' central arm trials (about 380 files, about 9.5 GB; needs the owner's approval for size).
  - That would give SAT and DAT thickness by site and sex in the model's own cohort, and **each layer's compliance under the probe** (T-F3 per layer).

### 2.4 Proposed two-layer design numbers (for ST4)

| Item | Value | Label |
|---|---|---|
| Superficial share of the fat (forearm) | 0.13 (0.05–0.45 over Yamada's subjects including S4) | derived (B) |
| Superficial share (upper arm) | as the forearm until MULTIS images are read | judged |
| SAT bond | bonded to the skin (shared nodes) | measured qualitatively (`li2011`, `fede2025`) |
| SAT–DAT interface (the membranous layer) | S T1, R14i's prior, then k_t and τ_max fitted to `choi2023` only (T-S5) | derived |
| DAT–deep fascia | bonded (Yamada's bottom moves 0.1–0.3), with S T1 as the bracket | judged |
| DAT μ | as SAT (no layer-specific value); 0.5× as a sensitivity (DAT is looser, `fede2025`) | judged |
| Membranous layer in plane | optional membrane, E × t of 0.64–13 kN/m (trunk E × arm thickness; analogue), off by default | analogue |

The gate is T-F7 at 2 mm and 4.5 mm with τ_max untouched, then T-S5, T-S11 and T-A5.

## 3. The elbow's fat pads and the cubital fossa fat

### 3.1 What exists beyond R39a and R25b (helper; DOIs checked against Crossref)

| Source | What it gives | Depth | Use |
|---|---|---|---|
| `yang2024` (registered by R18h) | 3-D CT, 80 adults (45 M, 35 F), 38 y: olecranon fossa 1,613 ± 402 mm³ (men 1,759, women 1,426), coronoid fossa 388 ± 166 mm³ (429 / 336). Radial fossa not measured; how the fossa's opening was capped is not stated | full (re-read here) | bounds the pads' part inside the bone |
| `blumberg2011` | anterior pad's apical angle to the humerus on a lateral radiograph, 14.7 ± 3.3° when normal | lead (children, trauma) | shape check only |
| `odwyer2004` | pads displaced 5–15 mm (anterior) and 1–6 mm (posterior) by effusions | lead (abnormal) | none |
| `demaeseneer1998` | in extension the anterior pad is pressed into its fossa and the olecranon lifts the posterior pad | lead (3 cadavers) | posture effect on M3's extended donors |
| `mercer2007` (registered) | pads in all 28 dissected elbows, "deformable space fillers" | lead | none |
| Haemophilia ultrasound (Sheth 2026, Mesleh Shayeb 2021) | olecranon-fossa pad area in haemophilic elbows | not like for like | not registered |
| Cubital fossa fat | **no area, volume or thickness measured anywhere** | — | — |
| Elbow pad stiffness | **none** (R39a's Hoffa analogue stands) | — | — |

### 3.2 Pads against the fossae (derived, C)

- The two fossae together hold **1.98 cm³** (sexes equal: olecranon 1.59, coronoid 0.38), against:
  - ST2's built pads, **1.99 cm³** (ratio 1.007);
  - the nine donors' pads, 3.24 cm³ (sexes equal), which is 1.64 times the fossae.
- The donors' anterior pads (1.28–2.72 cm³) are 3–7 times the coronoid fossa. **So most of the anterior pad lies on the humerus's front above and beside the fossae, under brachialis** (judged, consistent with its radiographic "sail").
- The donors' posterior pads (0.82–1.84) are about the olecranon fossa's volume, although the extended arm's olecranon enters the fossa and lifts the pad (`demaeseneer1998`).
- **Reading (judged):** ST2's offset layers, grown from the humerus's face and capped at 9.6 mm, fill the fossae and miss the parts lying on the flat bone round them. ST2's own diagnosis ("prism layers offset along the voxel faces' normals do not hold these shapes") agrees. The match to the fossae' volume is a symptom, not a success.

### 3.3 The fossa fat

- No new measure exists. R25b M3 stays the only one: 2.9 ± 1.3 cm³ (4 mm envelope, a lower bound) to 4.1 ± 1.5 cm³ (12 mm); sexes equal 2.85 / 3.96. It was contoured semi-automatically with a judged envelope, because the deep fascia is not visible on CT.
- The built 7.97 cm³ is 2–2.8 times that.
- **Like for like** means measuring the built body with M3's own rule on the model's voxels:
  - subfascial fat in front of the epicondylar line;
  - humerus fractions 0.92–1.12;
  - outside the pads;
  - the 4 mm and 12 mm envelopes.
- Comparing the label's whole volume with a contour defined differently is not like for like.

## 4. A like-for-like 3-D probe model of R25b's indentation trials

### 4.1 The trials' conditions (derived from R25b's trial table, D; sexes weighted equally, the mean of the two sexes' medians)

| Site | Probe face (mm) | Skin / fat / muscle / bulk (mm) | Peak force (N) / pressure (kPa) | Bulk thinning at peak (mm) | Fat thinning (mm) | Ramp (s) / rate (mm/s) | Posture |
|---|---|---|---|---|---|---|---|
| UA_A | 45 × 8 (14L5) | 1.08 / 4.43 / 25.8 / 30.6 | 5.50 / 15.3 | 8.50 | 0.59 | 1.02 / 7.9 | supine, arm straight, relaxed |
| UA_P | 45 × 15 (9L4) | 1.48 / 9.64 / 27.0 / 39.7 | 6.72 / 10.0 | 8.00 | 1.66 | 1.11 / 7.7 | prone |
| LA_A | 45 × 8 | 1.21 / 5.47 / 11.3 / 18.6 | 5.35 / 14.6 | 4.40 | 1.01 | 1.04 / 4.2 | supine |
| LA_P | 45 × 8 | 1.20 / 2.70 / 13.8 / 18.5 | 6.50 / 17.8 | 4.14 | 0.43 | 1.04 / 3.9 | prone |

The probe's long axis lies along the limb (R25b): the image plane is along the limb and the 8–15 mm width spans across it. The central level of each segment is used. Each subject's limb circumferences are in the configuration XMLs (`r25b_subjects.csv`).

### 4.2 The probe's force direction (measured, `probe_forces.py`)

| Site | Tangential / normal at peak, median (IQR) | Normal at peak (N) | Force at the first analysed frame (N) |
|---|---|---|---|
| UA_A | 0.11 (0.07–0.18) | 5.45 | 0.91 |
| UA_P | 0.10 (0.05–0.16) | 6.66 | 0.98 |
| LA_A | 0.27 (0.20–0.32) | 5.21 | 1.11 |
| LA_P | 0.26 (0.18–0.36) | 6.15 | 1.07 |

(Sexes equal; each sex's own medians are in `out_probe_forces.txt`. They differ by at most 0.04.)

- Through gel a flat face cannot carry a quarter of its normal force sideways. On the narrow, curved forearm the probe is tilted or rocks on the surface (judged).
- R25b's pressure used |F − F0|, so it includes the tangential part (3–6 % of the magnitude on the forearm).
- The trials start with about 1 N already on the probe: the first analysed frame is where the force's rise passes 1 N/s. A model must read its thinning from that preloaded state, not from zero.

### 4.3 Why the solver's section is 0.44–0.60 as compliant as R25b's (derived where marked)

| Factor | Size | Basis |
|---|---|---|
| **Finite strain against linear.** R25b's grid is linear and small-strain; 6.33 kPa is a linear modulus. In the solver's neo-Hookean law the same μ has a secant stiffness 1.21–1.38 times the linear one at the trials' median peak fat strains (0.11–0.18). R25b section 4 already said a neo-Hookean fit would need about 4.8–5.5 kPa | ×0.72–0.83 | derived (R25b's closed form) |
| **The pre-stretch.** ST3 built the skin unstretched and pre-stretched | ×0.81–0.90 | measured by ST3 (×1.11–1.23) |
| Product | ×0.58–0.75 against the observed ×0.44–0.60 | derived |
| The rest: the layers thin by 20–28 % (bulk) at peak, and a squeezed layer's stiffness rises as it thins (as h⁻³ in R25b's thin-layer limit), while the linear grid holds the built thickness; the mesh | ×0.6–1.0 | judged |
| **Not a cause:** the skin's in-plane stiffness across the limb | 218 N/m (solver, at the pre-stretch, fibres at 39.4°) against 225 N/m (R25b's bonded 1.30 mm layer at E 0.13 MPa, plane strain) | derived (A) |
| **Not a cause:** plane strain and the held far edge | common to both sections | — |

The pre-tension's direct vertical pull, 2T sin θ at the probe's edges with the skin's slope over a run of the soft tissue's thickness, carries 0.06–0.10 of the probe's load at each site's median thinning. That holds whether the extra stretch spreads over the held width or over the slope alone, since the model's tension rises only from 22 to 27–43 N/m for 2–10 % more strain across the limb (D; order of magnitude, judged geometry). This matches the pre-stretch's measured share.

**What follows.**
- The two sections were never the same model. R25b fitted a linear modulus; the solver uses a finite-strain one.
- ST3's "defect-corrected" refit diverged (6.68 → 3.27 → 19.4 kPa). In the solver's section the fat's thinning is set mostly by the skin and the layer's geometry, and little by μ_fat. It cannot converge on a factor taken from another model's grid.
- **The like-for-like target is the measured compliance itself, not R25b's grid.**
- A 3-D model removes plane strain's over-constraint, which R25b bounded at ×1.12–1.27 (the finite face carries 0.79–0.89 of a strip's squeeze pressure). That moves the solver toward the data, not toward R25b's linear section.

### 4.4 The model ST4 should build (specification)

| Item | Specification | Basis |
|---|---|---|
| Body | Stage A: a 3-D layered block, bone rigid and bonded. Length along the limb ≥ 45 mm + 8 × bulk; width ≥ 8a + 4 × bulk (as ST3). Stage B (like for like): a layered cylinder of the subject's measured circumference with the bone at the measured depth, resting on a rigid table opposite the probe with friction 0.5 (skin on a surface, R25a) | judged geometry; MULTIS circumferences |
| Layers | skin membrane (R39a's law, fibres 39.4°), SAT and DAT prisms (section 2.4) or one fat layer, muscle (relaxed, the solver's law, fibres along the limb), at each site's median thickness and its 10th and 90th percentiles | `r25b_indent_trials.csv` |
| Skin edges | two brackets: held (as ST3) and a dead-load tension equal to the pre-tension (the skin free to draw in). In stage B the sleeve is closed | judged |
| Pre-stretch | section 1.3's three brackets, and unstretched | section 1 |
| Probe | rigid, flat, 45 × 8 or 45 × 15 mm, long axis along the limb, edge radius about 1 mm (judged), frictionless (gel) | `schimmoeller2020` |
| Load | force-controlled: first to the first frame's preload (0.9–1.1 N), then to each trial's peak force over its ramp (about 1 s), quasi-static. A tangential load of 0.26–0.27 × normal on the forearm and 0.10–0.11 on the upper arm, as a sensitivity (or as a tilt in stage B) | measured, 4.2 |
| Readout | the thinning of skin, fat (SAT and DAT separately when built) and muscle on the probe's central axis (the image's centre column), from the preload frame, regressed through zero on pressure (force over face) up to peak, exactly as `indent_table.py` | R25b, `neumann2023` |
| Fit | μ_fat and one μ_muscle per site, in the solver's finite-strain law, on the odd-numbered subjects with each trial weighted N / (2 N_sex); check on the even half. Report the objective's profile in μ_fat (its flatness is the identifiability question) | R25b, ST3 |
| Pass | per site, the fat's and the bulk's compliance within each site's measured mean ± SD, sexes equal (T-F3) | R25a T-F3 |
| Mesh | ≤ 0.5 mm under the probe and its edges and ends; convergence shown at 0.25 mm | ST3 3.2, R25b 4 |
| Cost (judged) | a 3-D block of about 60 × 100 × 40 mm at 0.5 mm under the probe, coarsened away: of order 10⁵ nodes per site; 379 trials × 8 steps. Run the four site medians first, then the halves | judged |

## 5. Proposed ST4 build steps

| Step | Work | Label | Gate |
|---|---|---|---|
| 0 | **The 3-D probe model** (4.4, stage A, then B), standalone in `crates/biomech/tests/`. Fit μ_fat and μ_muscle in the solver's law against the MULTIS trials (not R25b's grid), halves, sexes equal. Replace `ARM_FAT_SHEAR_MODULUS` only if T-F3 passes on the check half | derived | T-F3 per site |
| 1 | **Skin pre-stretch:** turn the split so the larger stretch is along the fibres. Run section 1.3's three brackets; no tuning to T-S11 or T-A5 | direction measured (second-hand), magnitude judged | report all brackets |
| 2 | **Two-layer fat:** SAT (share 0.13 forearm, judged the same on the upper arm) bonded to the skin; S T1 at the membranous layer (k_t and τ_max fitted to `choi2023` only); DAT bonded to the fascia, with S T1 as the bracket | derived (B) / judged | **T-F7** at 2 and 4.5 mm without refitting; T-S5 (calibration), T-S6 when rotation exists |
| 2a | **Data lane:** the MULTIS cine pilot (8 files, about 200 MB). If the membranous layer is visible, SAT and DAT by site and sex for all subjects (about 9.5 GB, the owner's approval), and each layer's compliance | measured (to come) | replaces step 2's judged shares |
| 3 | **Pads from closed surfaces:** build them from the volume's closed `elbow_fat_pads` surfaces on their own 2 mm cubes (ST2's item 3; a builder change after tissue round 22). Diagnostic: the part inside the fossae ≈ 1.59 + 0.38 cm³ (`yang2024`), the rest on the bone outside | measured (fossae), derived (split) | **T-F6** 3.23 ± 0.65 (sexes equal 3.24); T-F4, T-F5 |
| 4 | **Fossa fat by M3's rule:** build from the label's closed surface, cut by the deep fascia; measure the built body with R25b M3's own envelopes on the model's voxels | measured (R25b) | T-F6 fossa: 2.85–3.96 cm³ (sexes equal) |
| 5 | The integrated measurements (ST3 5.2: T-A5, T-S11, T-B1, T-A6, passive moment) and the staged curl, with the run permission | — | R27a's order |

The default stays off until every gated check passes, or fails honestly with the cause known.

## 6. What is missing, said plainly

- **Skin:**
  - any arm tension in N/m in full text (Flynn's three papers, his thesis, Jacquet, Reihsner);
  - excision retraction on the arm by direction;
  - anything by sex;
  - the elbow's tension at 0° and 90°.
- **Fat:**
  - SAT and DAT thickness on the arm or forearm, away from veins;
  - each layer's stiffness;
  - the membranous layer's in-plane stiffness on a limb (trunk only, 85-year-old donors).
- **Pads:**
  - any living volume;
  - a radial fossa volume;
  - pad volume against elbow angle;
  - any stiffness.
- **Fossa fat:** no measure but R25b's judged envelope.
- **Indentation:**
  - the probe's tilt;
  - where on the image the manual thickness was read (judged: the centre column).

## 7. For the lead

1. **The pre-stretch split.** The direction data (retraction larger along Langer's lines) say the model's 1.05 along / 1.08 across is reversed. Turn it now, keeping the magnitude judged and running the three brackets? Or wait for Ridge & Wright's full text?
2. **The MULTIS cine pilot.** About 200 MB is within a lane's limit. The full read (about 9.5 GB) needs the owner's approval for its size. Without it, ST4's two-layer fat rests on one forearm study at a vein.
3. **T-F3's reference.** This report recommends that T-F3 in the solver compare with the measured compliances directly, with μ_fat refitted in the solver's finite-strain law. That would retire the defect correction against R25b's linear grid, and `ARM_FAT_SHEAR_MODULUS` would change only if that fit's check half passes.

## Data requests

Listed in `data-requests.md` 1.R47a; nothing was sent. Also corrected there: R39a's row describes Alexander & Cook (1977) as forearm and back; the abstract says upper backs of 23 men.

## Sources

New in `reference/sources/r47a.toml` (19):

| Id | Read | Use |
|---|---|---|
| `marsidi2023` | full, CC BY | posture changes the arm skin's least-force direction |
| `bagirov2024`, `blascomorente2015`, `dauendorffer2009` | abstract | excision retraction |
| `ridge1966` | registry (values second-hand via R14h) | retraction by direction |
| `ayadh2023` | abstract | women's forearm tension direction |
| `zahouani2024` | full, CC BY-NC-ND | tension indices (not convertible) |
| `nagle2023`, `broderick2026` | full, CC BY | wave-speed route to in vivo tension |
| `bush2008`, `reihsner1996`, `alexander1977`, `jacquet2008`, `flynn2011mep` | abstract | methods and leads |
| `matsumoto2025vein` | full, CC BY | superficial vein depth at the elbow |
| `pirri2024lymph` | full, CC BY | the subcutis reported as one layer (gap confirmed) |
| `blumberg2011`, `odwyer2004`, `demaeseneer1998` | abstract (helper) | pad shape and posture leads |

Already registered and used: `flynn2011`, `flynn2011b`, `diridollou2000`, `lakhani2021`, `elouneg2025`, `gahagnon2012`, `yamada2024`, `abuhijleh2006`, `pirri2022`, `li2011`, `berardo2024`, `fede2025`, `wilke2020`, `mukai2020`, `choi2023`, `yang2024`, `mercer2007`, `yamamoto2026`, `kato2025`, `neumann2018`, `neumann2023`, `schimmoeller2020`, `multis-simtk`.

**Access note.** The Auckland repository holds Flynn's 2011 BMMB and ABME papers as restricted-access items. Their extracted text appears to be served publicly. It was **not** read, because the items are marked restricted. The papers are listed as a library request in `data-requests.md` 1.R47a (listed, not sent).

## Checks

- `python3 -I tools/research/r47a/r47a_checks.py`: 0 mismatches.
- `python3 -I tools/research/r47a/probe_forces.py <local MULTIS>`: 752 trials read, 0 missing.
- `python3 tools/book/sources.py check`: passes.
- Nothing else was built or run (research lane).

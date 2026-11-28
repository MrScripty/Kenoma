# R25b: the arm's fat stiffness from the MULTIS indentation trials, and the fat measured on nine donors

Research round R25b. Written on 2026-11-28 on branch `worktree-agent-a41a0f3a6bd869159`, from `feature/accurate-arm-baseline` at `9912f9a1`. **Research only: no Rust, solver or `crates/arm_volume` code was changed.**

**Why this was asked.** R25a designed the arm's subcutaneous fat as one layer of prism elements under a skin membrane (round ST3) and left its stiffness unmeasured: the only fat moduli on file were abdominal and ex vivo. Its target T-F3 compares the layer with the MULTIS in vivo indentation trials. The lead decided, by the owner's rules:
1. the fat is built as the prism layer, not a spring foundation, because only the prism layer can be validated against indentation;
2. the arm's fat stiffness default is fitted on **all** MULTIS in vivo subjects (the mean of the measured distribution), with the subgroups (sex, age band, BMI band, activity) fitted and recorded for later personalisation only.

R25b was asked to fetch and process the trials, derive the prism layer's constants for T-F3, measure R25a's M1–M3 on the nine MULTIS cadaver arms, and fix two rounding errors R25a found.

**Labels.** As R25a: **measured** (from a source or data read in full), **lead** (abstract or partial reading; not an acceptance target), **derived** (no source gives it: obtained by a model or arithmetic on measured values), **judged** (a reading of the evidence no source states), **computed here** (this round's arithmetic, in `tools/research/r25b/`).

**Jargon used below.**
- *Indentation trial*: an instrumented ultrasound probe pressed by hand into the skin while the force and the ultrasound image are recorded, so that each layer's thinning can be read against the force.
- *Compliance*: thinning per unit pressure (mm per MPa); the inverse of a stiffness.
- *Shear modulus μ*: the stiffness of a material against change of shape; for a nearly incompressible solid the small-strain Young's modulus is 3μ.
- *Plane strain*: a 2-D model of a section in which nothing moves along the third axis (here the probe's 45 mm length).
- *Prism layer*: R25a's planned fat body: one layer of six-node wedges through the fat's thickness, between the skin and a sliding inner face.

## Summary

1. **Data fetched** (CC BY 4.0, use terms read; no images, no raw force streams):
   - MULTIS in vivo (`neumann2018`): the indentation trials of all 100 subjects: 2,197 files, 50.05 MB;
   - MULTIS in vitro (`schimmoeller2020`): the configuration, ultrasound/CT/MR thickness and indentation files of the nine donors: 1,513 files, 27.16 MB.
   - Manifests with URL, size and sha256: `tools/research/r25b/manifest_invivo.tsv`, `manifest_invitro.tsv`.
2. **The processing reproduces the published results** (like for like):
   - `neumann2023` Table 1, the 16 location coefficients of the fat and muscle compliance model, within 1 % (LL_A fat within 5 %);
   - `neumann2019stiff`'s two published mean stiffnesses within +6.2 % (posterior forearm, 4.13 × 10⁻³ against 3.89 × 10⁻³ MPa/mm) and +2.9 % (posterior thigh).
3. **The arm's fat shear modulus, fitted on all 95 subjects with data: μ_fat = 6.68 kPa** (derived; SE ×/1.05):
   - one μ_fat for the four arm sites, one muscle modulus per site, fitted to each trial's fat and muscle compliance under the probe through a per-trial plane-strain model;
   - for the like-for-like conditions of the trials: a hand-held probe (45 × 15 or 45 × 8 mm), loaded over about 1 s to 5–7 N (10–18 kPa), arm straight, relaxed, supine for the anterior and prone for the posterior sites;
   - range by the model's judged conditions: 6.68–7.74 kPa with the probe's finite length; 4.32–8.38 kPa over the skin's modulus 0.657–0.05 MPa; 4.76 kPa if the fat were bonded to the muscle.
4. **This is 16 times R25a's placeholder** (0.42 kPa, abdominal, relaxed) and **11 times the abdominal fat's** effective modulus over the same 1 s ramp (0.59 kPa, `calvogallego2018`). The arm's in vivo fat is far stiffer than excised abdominal fat at the same rate. The cadaver arms give 4.95 kPa.
5. **Subgroups** (recorded, not the default): women 6.16, men 9.25 kPa; 18–35 y 6.00, 36–55 y 6.65, 56+ 8.57; BMI under 25 6.84, 25–30 5.89, 30+ 6.96; sedentary 5.48, moderately active 6.96, active 6.86; young lean men (the thickness default's group, 11 subjects) 10.0 (SE ×/1.48).
6. **One modulus does not fit every site**: per site 6.39 (anterior upper arm), 3.30 (posterior upper arm), 7.41 (anterior forearm), 7.90 kPa (posterior forearm). On the check half, the default predicts the bulk compliance within −20 to +4 % per site and the fat's within −38 to +62 %.
7. **The prism layer's constants for T-F3** (derived):
   - μ_fat 6.68 kPa as fitted, nearly incompressible (bulk/shear 500);
   - one prism through the fat matches the resolved layer within 3.4 % at 0.25 mm in-plane spacing under the probe, and within 10.4 % at 1 mm;
   - at the solver-like spacing of the probe's half-width (4–7.5 mm) its fat compliance is 10–21 % too low, and it would need μ × 0.65–0.86 to match. **T-F3 therefore needs the layer refined to 1 mm or finer under the probe** (F0's local refinement), not a softer μ;
   - neo-Hookean, not linear: at the trials' median peak fat strains (0.11–0.18) the neo-Hookean secant is 1.21–1.38 times the linear one, so a neo-Hookean layer fitted over the same force range would need about 4.8–5.5 kPa. T-F3 should do that final fit in the solver's own law.
8. **M1–M3 on the nine cadaver arms** (4 F / 5 M, 39–65 y, BMI 19–25). These were done on the CT slabs already on disk, because R24b's whole-arm volumes had not arrived:
   - fat by site (the archive's manual reads): upper arm 11.0 mm on CT and 9.1 mm on ultrasound; forearm 4.3 and 4.1 mm;
   - the elbow profile: the fat thins to 0.38 mm over the olecranon (0.0–1.5 mm by donor) but not over the medial epicondyle (5.4 mm). The lateral side cannot be measured (sensor incisions);
   - the filler over the shaft: 0.048 of the subfascial section (0.015–0.086 by method), against the volume's 0.062;
   - the three fat pads: 3.23 ± 0.65 cm³ against the volume's 3.42 cm³. The cubital fossa fat is 2.9–4.1 cm³ (judged envelope). The volume's 19.7 cm³ `elbow_fat` label has no like-for-like measure.
9. **Rounding errors fixed**: R14e's 18 N is 17.45 N; R14h's 78 and 1,560 MPa are 76 and 1,532 MPa. **No model value used either.**

## 1. Data and use terms

| Archive | Licence (read 2026-11-28) | What was fetched | Files | Size | Where |
|---|---|---|---|---|---|
| http://archive.simtk.org/multis/ (in vivo, `neumann2018`, DOI 10.18735/S5R97F) | index page: "This data is made available under a Creative Commons Attribution 4.0 International License"; `license.txt`: "Operation MULTIS by https://simtk.org/projects/multis is licensed under a Creative Commons Attribution 4.0 International License"; `acknowledgements.txt` asks for the US Army MRMC award W81XWH-15-1-0232 disclaimer | each subject's `Configuration/<id>.xml` (age, sex, height, mass, activity, limb lengths and circumferences); every indentation trial's (`_I-`) manual thickness XML (skin, fat and muscle thickness with the synchronised probe force and moment at every analysed ultrasound frame of the loading ramp) and `State.cfg` (names the probe); the `TA_inclusion.xml` naming the analysed trial per site; readmes and testing notes | 2,197 | 50.05 MB | main checkout `local/research-data/multis-invivo-indent-r25b/` |
| http://archive.simtk.org/multisgamma/ (in vitro, `schimmoeller2020`, DOI 10.18735/JHE9-JH38) | same wording and files | each donor's configuration XML and cfg; every TissueThickness XML (ultrasound, CT and MR manual thickness at the probe, 24 sites per limb, and the indentation trials); the indentation trials' `State.cfg`; the probe positions in the image frame (`Registration/*/USPositions`) | 1,513 | 27.16 MB | `local/research-data/multis-invitro-r25b/` |

- **Sizes were listed first** (`fetch_multis.py plan-*`, from the archive's directory listings: 50.0 and 27.1 MB), both under the 200 MB a lane may fetch.
- **Not fetched:**
  - the ultrasound images (`.IMA`, about 25 MB each);
  - the PNG overviews;
  - the raw `.tdms` force streams (about 2.1 MB per trial; 921 in vivo indentation trials, so about 1.9 GB). The XMLs carry the compensated force at every analysed frame, which is what `neumann2023` used;
  - the whole-arm CT and MRI (round R24b's).
- **Untrusted data:** nothing was run from inside the downloads. The XMLs were parsed by pattern, not by an XML parser, with `python3 -I`.
- The in vitro configuration XML holds a tissue-bank donor identifier; it is not copied into any committed file.

## 2. Processing the trials

**Method** (`indent_table.py`, as `neumann2023` describes it):
- For each subject and each of the eight central anterior and posterior sites, the trial `TA_inclusion.xml` names (all 752 in vivo and 72 in vitro trials were named there).
- Force reset to zero at the first analysed frame (the start of indentation, which MULTIS set where the force's rise passes 1 N/s), magnitude |F − F₀|.
- Pressure = force / probe face: 9L4 45 × 15 mm, 14L5 45 × 8 mm (`schimmoeller2020`); the probe of each trial is named in its `State.cfg`.
- Displacement = the change of the bulk (skin + fat + muscle) thickness on the image; frames up to the peak force; slopes by least squares through zero.
- New here: each layer's **compliance**, its thinning regressed on the pressure through zero. The fat thins little (its median share of the bulk thinning is 0.063 on the anterior upper arm, 0.25 posterior, 0.23 on the anterior forearm and 0.12 posterior), often within the reading's repeatability (`neumann2018`: intra-observer fat 0.49 ± 1.19 mm). A per-trial "fat modulus" (pressure over fat strain) is then dominated by trials whose fat barely moved (in vivo site means 68–366 kPa with SDs of 213–2,276 kPa). Compliance takes such a trial at its measured value.

**The like-for-like conditions of the arm trials** (in vivo, medians; computed here; `out/r25b_summary.txt`):

| Site | n | Probe | Peak force (N) | Peak pressure (kPa) | Ramp to peak (s) | Fat at start (mm, mean) | Peak fat strain | Posture |
|---|---|---|---|---|---|---|---|---|
| Upper arm anterior (UA_A) | 95 | 14L5 (94) | 5.57 | 15.5 | 1.02 | 5.05 | 0.112 | supine |
| Upper arm posterior (UA_P) | 95 | 9L4 (95) | 6.72 | 9.95 | 1.12 | 10.5 | 0.180 | prone |
| Forearm anterior (LA_A) | 95 | 14L5 (93) | 5.44 | 15.1 | 1.03 | 5.64 | 0.181 | supine |
| Forearm posterior (LA_P) | 94 | 14L5 (92) | 6.42 | 17.7 | 1.05 | 2.91 | 0.151 | prone |

- Central level of each segment, arm straight and relaxed (`neumann2018`); manual loading, so the rate varies (bulk 4–8 mm/s median).
- 95 subjects (47 men, 48 women) have arm trials, matching `neumann2023`'s 95 with complete data; 379 arm trials in all.

**Against the published values** (computed here; `out/r25b_summary.txt` section B):

| Quantity | Computed here | Published | Source (depth) |
|---|---|---|---|
| Mean surface stiffness, posterior forearm | 4.13 × 10⁻³ MPa/mm (n 94) | 3.89 × 10⁻³ (+6.2 %) | `neumann2019stiff` (abstract) |
| Mean surface stiffness, posterior thigh | 1.01 × 10⁻³ MPa/mm (n 91) | 0.98 × 10⁻³ (+2.9 %) | `neumann2019stiff` (abstract) |
| Compliance model A/k = t_m/E_m + t_f/E_f, fat coefficient (1/MPa), UA_A, UA_P, LA_A, LA_P | 27.29, 38.23, 27.21, 45.30 | 27.21, 38.13, 26.94, 44.96 | `neumann2023` Table 1 (full) |
| the same, muscle | 17.09, 18.73, 13.34, 8.51 | 17.03, 18.75, 13.36, 8.49 | `neumann2023` Table 1 |
| the legs' eight coefficients | within 1 % but LL_A fat 12.89 against 12.29 (5 %) | | `neumann2023` Table 1 |

So the trials are read as MULTIS read them. `neumann2019stiff`'s other sites and its spreads are behind a paywall (still requested).

**Why `neumann2023`'s moduli cannot be the model's.** Its "fat modulus" 1/27.2 MPa⁻¹ = 37 kPa is an *apparent* modulus: pressure over the fat's strain under a wide probe. A thin, nearly incompressible layer pressed by a probe 2–4 times wider than its thickness has to flow sideways to thin, so its apparent modulus is many times 3μ (computed here: the lubrication limit is 4μ(a/h)² for a layer bonded on both faces). The muscle's apparent modulus is inflated the other way, by the stress spreading with depth. The model needs μ, so each trial's geometry must be modelled.

## 3. The fat's and muscle's moduli

### 3.1 The model (`layer_indent_fe.py`; derived)

- Plane strain across the probe's narrow width (the probe is 3–5.6 times longer than wide), half model:
  - rigid bone below, bonded;
  - muscle, fat and skin at the trial's own starting thicknesses;
  - a rigid, flat, frictionless probe (ultrasound gel) of the trial's half-width (7.5 or 4 mm), in full contact.
- Linear, small strain, nearly incompressible (bulk 500 μ), with the solver's mean-dilatation split (B-bar Q4).
- **Judged conditions:**
  - the fat **slides** on the muscle (tied normal, free slip): the design's S T1 deep face once saturated, which it is under the probe (R25a's τ_max 300 Pa is far below the probe's shear);
  - the skin is a bonded layer with E = 0.13 MPa across the limb (`khatyr2004` E₂, lead), the direction the probe's width spans; no pre-tension.
- **Self-checks** (`python -I layer_indent_fe.py`):
  - a free block in frictionless compression gives E′ = 4.00 μ (exact: 4);
  - a thin bonded layer approaches lubrication theory's 4μ(a/h)² (×1.44, 1.19, 1.04 at a/h = 4, 8, 16);
  - 2 against 4 elements per mm agree within 0.2 %.
- The grid of moduli each trial is solved on (`grid_responses.py`) is interpolated within 0.7 % of direct solves (`out/r25b_grid_check.txt`).
- **Finite length:** in the thin-layer limit a 45 × 15 mm face carries 0.79 of an infinite strip's squeeze pressure, and a 45 × 8 mm face 0.89 (`rect_factor`, checked against the square's torsion constant 0.4217). Plane strain therefore over-constrains the flow, and the true μ lies between the plane-strain value and that value over the factor.

### 3.2 The pooled fit (`pooled_fit.py`)

- One μ_fat for the group and one μ_muscle per site.
- Least squares on every trial's fat and muscle compliance, each scaled by its site's spread, as `neumann2023` regressed compliance.
- **The pooled fit over all subjects is the default.** It gives the moduli of the measured distribution's mean response, the owner's rule. The per-trial two-equation fits (341 of 379 trials have one) are recorded for their spread: percentiles 10/25/50/75/90 of 2.45, 4.51, 8.97, 19.1 and 41.9 kPa. Their mean is not used, for the reason given in section 2.

| Fit (in vivo unless stated) | Subjects | μ_fat (kPa) | μ_muscle UA_A / UA_P / LA_A / LA_P (kPa) |
|---|---|---|---|
| **Default: all subjects, sliding, skin 0.13 MPa** | 95 | **6.68** (SE ×/1.05) | 2.93 / 2.96 / 3.68 / 5.57 |
| with the probe's finite length (upper bound) | 95 | 7.74 | — |
| skin 0.05 MPa | 95 | 8.38 | 2.99 / 3.00 / 3.76 / 5.70 |
| skin 0.657 MPa (`khatyr2004` E₁) | 95 | 4.32 | 2.72 / 2.79 / 3.33 / 4.92 |
| fat bonded to the muscle | 95 | 4.76 | 2.89 / 2.93 / 3.92 / 5.55 |
| μ_fat per site | 95 | 6.39 / 3.30 / 7.41 / 7.90 | 2.95 / 3.24 / 3.62 / 5.48 |
| fit half (odd subject numbers) | 47 | 7.04 | |
| check half (even) | 48 | 6.40 | |
| in vitro (nine cadaver arms, same probes, fixture) | 9 | 4.95 | 5.77 / 4.49 / 8.69 / 4.46 |

**Fit and check halves** (R25a T-F3: fit on half, check on the other; `out/r25b_pooled_fit.txt`):
- The two halves give 7.04 and 6.40 kPa.
- Fitted on the odd half and predicting the even half, the bulk compliance per site is +4.3, −13.3, −13.1 and +2.3 % off the measured mean (UA_A, UA_P, LA_A, LA_P). The fat's compliance is +19, −38, +1.8 and +26 % off.
- The other way round: bulk −3.8, −19.8, −5.8, −13.7 %; fat +62, −28, +20, +16 %.
- **Reading:** one μ_fat carries the bulk response to within 20 %. The fat's own thinning differs by site more than one modulus allows: the posterior upper arm's thick fat (10.5 mm, prone) is softer (3.3 kPa) than the rest (6.4–7.9). Whether that is the fat, the prone posture or the model's flat geometry is not known; T-F3 should be judged per site against each site's measured spread.

**Subgroups** (recorded for personalisation; not the default; pooled fits, sliding):

| Group | Subjects | μ_fat (kPa) |
|---|---|---|
| Women / men | 48 / 47 | 6.16 / 9.25 |
| Age 18–35 / 36–55 / 56+ | 46 / 29 / 20 | 6.00 / 6.65 / 8.57 |
| BMI < 25 / 25–30 / 30+ | 38 / 28 / 29 | 6.84 / 5.89 / 6.96 |
| Sedentary / moderately active / active | 13 / 50 / 32 | 5.48 / 6.96 / 6.86 |
| Men 18–35 y, BMI 18.5–25 (the thickness default's group) | 11 | 10.0 (SE ×/1.48) |

Per-subject metadata (age, sex, height, mass, BMI, activity, segment lengths and circumferences) are in `out/r25b_subjects.csv`, and per-trial values in `out/r25b_indent_trials.csv` and `out/r25b_trial_fit.csv`.

### 3.3 Against other values (judged comparisons, not targets)

- **Abdominal fat ex vivo** (`calvogallego2018`, one woman, 57 y; QLV medians at 50 %/s: μ₀ 4.78 kPa, g 0.654/0.222/0.049/0.024/0.023 at τ 0.01–100 s, g∞ 0.018). Averaged over a 1 s ramp its relaxation function is 0.123, so its effective μ is 0.59 kPa (computed here). The arm's in vivo 6.68 kPa is 11 times that.
- The fat's own septa (retinacula cutis), intact only in vivo, and the absence of freezing are plausible reasons (judged).
- The relaxed muscle across its fibres comes out at 2.9–5.6 kPa. That lies between `gennisson2010`'s in vivo brachialis across (1.58 kPa) and along (5.86 kPa) its fibres, and below `eby2015`'s biceps along its fibres in full extension (16.1 kPa). A plausibility check only: the indentation compresses across the fibres with the arm straight.
- The cadaver arms (4.95 kPa, 39–65 y, fresh-frozen and thawed) are softer than the living (6.68 kPa).

## 4. The prism layer's constants for T-F3 (derived)

`prism_layer.py` uses each arm site's median geometry and probe and the default moduli. It compares the fat's compliance of the resolved layer (4 elements per mm, 0.25 mm across) with that of one or two elements through the fat (the prism layer's 2-D analogue, mean dilatation) at several in-plane spacings. For each it solves for the μ_fat the coarse layer needs to give the resolved layer's compliance (`out/r25b_prism_layer.txt`).

| Site (fat mm, probe half-width) | 1 element, 0.25 mm | 1 element, 1 mm | 1 element, spacing = half-width | 2 elements, 0.25 mm |
|---|---|---|---|---|
| UA_A (4.2, 4 mm) | ×1.034 | ×0.979 | ×0.738 | ×0.993 |
| UA_P (9.1, 7.5 mm) | ×1.029 | (0.75 mm: ×1.017) | ×0.757 | ×0.983 |
| LA_A (5.3, 4 mm) | ×1.006 | ×0.962 | ×0.858 | ×0.985 |
| LA_P (2.7, 4 mm) | ×0.972 | ×0.896 | ×0.653 | ×0.993 |

(× = the μ_fat the coarse layer needs over the resolved μ.)

**Constants for T-F3** (all derived; for the like-for-like conditions of section 2):

| Constant | Value | Basis |
|---|---|---|
| μ_fat (default, all subjects) | 6.68 kPa (range 4.3–8.4 over the judged conditions; 6.68–7.74 with the finite probe) | section 3.2 |
| bulk modulus | 500 μ (nearly incompressible, as the fit) | judged, as R25a 3.3 |
| through-thickness | one prism suffices (within 3.4 %) when the fat slides on its inner face | section 4 table |
| in-plane spacing under the probe | 1 mm or finer (μ within 10.4 %); at 4–7.5 mm the fat's compliance is 10–21 % low (μ would need × 0.65–0.86) | section 4 table |
| law | neo-Hookean in the solver: about 4.8–5.5 kPa at the trials' median peak strains (μ_fat over the secant factor 1.21–1.38), to be refitted in the solver | closed form, plane-strain incompressible compression |
| rate | the trials load in about 1 s, so this is the short-time modulus for movements of that speed; a 50 s hold would relax it (no arm relaxation data; R25a 3.3's Prony terms are abdominal) | section 2 |
| deep face | sliding (S T1 saturated under the probe); bonded gives 4.76 kPa | judged |
| skin across the limb | E 0.13 MPa (lead) | `khatyr2004` |

**What T-F3 should do (recommended):**
- run the trials' geometry per site (median, and the 10th and 90th percentiles of fat thickness) with the probe's footprint, a frictionless contact, the arm supported supine or prone and relaxed muscle;
- refine the prism layer to 1 mm or finer under the probe (F0's refinement);
- fit μ_fat in the solver's neo-Hookean law on the odd-numbered subjects and check on the even (both halves are in `out/r25b_indent_trials.csv`);
- pass if the bulk and fat compliance per site lie within each site's measured spread.

The fat's in-plane role in the curl is unaffected: at 6.68 kPa its membrane stiffness 3μh is still about 110 N/m against the skin's 926 N/m (computed here with the young men's 5.46 mm).

## 5. Fat on the nine MULTIS cadaver arms (M1–M3)

**Data.** The whole-arm CT and MRI that round R24b is downloading (`multis-ct-full/`, `multis-mri-full/`) were **absent** at the start and at the end of this round, so the round did not wait for them. The measures use what was already on disk:
- each donor's elbow CT slab (200 contiguous 0.6 mm slices: donors 005–007 from earlier rounds, 004 and 008–012 from R24b);
- every 8th slice (4.8 mm) of each whole-arm CT (bone round 2);
- the archive's manual thickness reads fetched here (section 1).

The round's helper did this work. The scripts and outputs are in `tools/research/r25b/ct/`, and `ct/check_ct.py` re-checks 277 reported values (all agree). The check images (`/tmp/r25b-ct/`) are not committed.

**Donors** (`schimmoeller2020`; age, sex and BMI from each configuration file):

| Donor | Age (y) | Sex | BMI |
|---|---|---|---|
| 004 | 56 | F | 23.8 |
| 005 | 65 | M | 24.0 |
| 006 | 55 | M | 24.4 |
| 007 | 55 | F | 24.9 |
| 008 | 62 | F | 20.9 |
| 009 | 44 | M | 19.2 |
| 010 | 44 | F | 21.4 |
| 011 | 46 | M | 25.0 |
| 012 | 39 | M | 23.1 |

All are fresh-frozen right arms, straight in the neutral fixture and lying on the back, so the posterior soft tissue is flattened.

**Windows and landmarks** (judged unless stated):
- **CT windows:** fat −190 to −30 HU, muscle 0 to 100 HU, bone above 200 HU (closed with a 2.5 mm disk and filled, so marrow counts as bone).
- **Deep fascia:** taken as the edge of the muscle compartment's envelope. Tissue above −30 HU is opened by 2 mm, kept if over 2 cm², closed by 4 mm and filled, and the outer 1.3 mm of skin is removed.
  - This replaces R25a's "first fat run" rule, which stopped at the first septum. Donor 007's fat is heavily septated, so R25a's 6.4 mm for 007 was an under-read (the archive's CT read is 13.2 mm).
- **Elbow level:** the slice where the humerus is widest (the epicondylar width, 53–73 mm).
- **Position along the humerus:** a fraction from 0 (head centre) to 1 (epicondylar level); the length is 230–324 mm.

### 5.1 M1: subcutaneous fat by site (measured: the MULTIS analysts' manual reads)

| Modality (24 sites × 9 donors) | Upper arm fat, mean ± SD over donors (mm) | Forearm fat (mm) | Skin (mm) |
|---|---|---|---|
| Ultrasound (probe on the skin) | 9.14 ± 3.13 | 4.05 ± 1.40 | 1.09 |
| CT | 11.00 ± 3.74 | 4.30 ± 1.44 | 1.30 |
| MR | 11.57 ± 3.61 | 4.81 ± 1.69 | 1.46 |

- **Paired differences** (n 215–216): fat CT − US +1.05 mm (SD 3.41), MR − US +1.62 (3.57), CT − MR −0.56 (1.45). The ultrasound reads lowest against CT at the posterior upper arm (distal posterior +5.1 mm), as a probe compressing the fat would (judged).
- **Donors' means on CT** (upper arm / forearm, mm):

  | Donor | Upper arm | Forearm |
  |---|---|---|
  | 004 | 16.6 | 6.1 |
  | 005 | 13.0 | 5.6 |
  | 006 | 8.7 | 5.1 |
  | 007 | 13.2 | 4.1 |
  | 008 | 10.4 | 3.1 |
  | 009 | 5.0 | 1.6 |
  | 010 | 15.1 | 5.3 |
  | 011 | 8.7 | 3.3 |
  | 012 | 8.2 | 4.5 |

  Per site and modality: `ct/out/m1_site_thickness.csv`, `m1_site_summary.csv`.
- **The automatic CT method against the manual CT reads** at the archive's probe positions: −0.46 ± 2.17 mm, r 0.93, n 176. Another 40 sites, mostly posterior where the arm lay flattened, were excluded because the probe point was over 5 mm from the CT outline.

### 5.2 M1: the elbow fat profile (T-F2; measured with the automatic method)

Rays every 5°, levels every 3 mm over ±39 mm of the epicondylar level. The lateral 120° sector is left out: every donor's lateral elbow carries sensor incisions, flaps or a sensor post, so **the lateral epicondyle cannot be measured**. Fat thinner than about 1 mm reads 0.

| Donor | Mean over ±39 mm | At the elbow level | Thinnest level (mm from it) | Over the olecranon | Medial epicondyle | Cubital fossa (anterior) |
|---|---|---|---|---|---|---|
| 004 | 8.3 | 6.7 | 6.3 (−6) | 0.8 | 9.0 | 6.0 |
| 005 | 6.4 | 5.3 | 4.3 (−39) | 0.1 | 6.8 | 5.0 |
| 006 | 4.0 | 2.4 | 2.0 (−12) | 0.1 | 2.9 | 2.6 |
| 007 | 6.4 | 7.1 | 3.1 (−12) | 0.0 | 5.3 | 8.7 |
| 008 | 5.8 | 5.0 | 3.4 (−21) | 0.1 | 8.1 | 6.2 |
| 009 | 2.0 | 1.0 | 0.2 (−12) | 0.1 | 2.3 | 0.5 |
| 010 | 9.6 | 7.5 | 5.8 (−6) | 1.5 | 9.1 | 9.5 |
| 011 | 3.7 | 3.4 | 1.4 (−12) | 0.7 | 2.4 | 3.1 |
| 012 | 3.0 | 1.8 | 1.5 (−3) | 0.0 | 2.3 | 2.3 |

(All values in mm.)

- **Cohort means:** over the olecranon 0.38 mm, over the medial epicondyle 5.4 mm, at the cubital fossa 4.9 mm. The thinnest level is on average 0.25 of the donor's upper-arm mean.
- **For T-F2 (the shape target):**
  - the fat thins to nothing over the olecranon in every donor (0.0–1.5 mm), but not over the medial epicondyle (2.3–9.1 mm);
  - the volume's interpolated elbow fat should be replaced by this profile, scaled by each donor's upper-arm mean as R25a's T-F2 says.
- **Caveats:**
  - the anterior value can include the cubital fossa's own fat, because the deep fascia that roofs the fossa is not visible on CT;
  - opening by 1.5 mm instead of 2 mm moves the profile by −0.29 mm on average (at most 0.52);
  - R25a's rule reads 0.74 mm thinner.

  Per level and direction: `ct/out/m1_elbow_profile.csv`.
- **Whole arm** (every 4.8 mm):
  - the upper-arm mean (fractions 0.25–0.85) agrees with the manual CT reads (ratio 1.00 on average, 0.67–1.26 by donor);
  - the forearm 40–150 mm below the elbow reads 0.3–5.8 mm.

### 5.3 M2: the filler by level (T-I1; derived from CT windows)

M2 measures the share of the subfascial section that is neither muscle nor bone, in three versions:
- **best estimate** (judged): fat + gas + half the −30 to 0 HU pixels + the 100–200 HU pixels more than 1 mm from bone;
- **strict:** every non-muscle, non-bone pixel;
- **loose:** fat and gas only.

Means over the nine donors:

| Level (humerus fraction) | Best estimate | Strict | Loose |
|---|---|---|---|
| 0.25 | 0.072 | 0.103 | 0.043 |
| 0.36 | 0.055 | 0.086 | 0.030 |
| 0.50 | 0.052 | 0.083 | 0.026 |
| 0.63 | 0.046 | 0.075 | 0.020 |
| 0.75 | 0.042 | 0.070 | 0.015 |
| 0.82 | 0.046 | 0.075 | 0.015 |
| 0.90 | 0.057 | 0.090 | 0.019 |
| 0.95 | 0.127 | 0.163 | 0.072 |
| 1.00 | 0.058 | 0.099 | 0.032 |

- **Over the shaft (0.36–0.82): 0.048 against the volume's 0.062** (R14f's range is 0.043–0.081).
- **Per donor** over the shaft: 0.024–0.091 (004 .049, 005 .052, 006 .036, 007 .091, 008 .044, 009 .035, 010 .061, 011 .024, 012 .044).
- The SD of the best estimate is about 0.02. At 0.95 it is 0.039: that is the supracondylar level, where the fossa fat begins.
- **Uncertainty:**
  - partial volume dominates: strict and loose differ 3–5 times;
  - vessels and nerves fall in the muscle window;
  - one sensor plug was missed (009 at 0.90);
  - the slices are axial, and the humerus is tilted 7–17° to them.
- **Reading (judged):** the volume's 6.2 % lies inside the measured spread but above the nine donors' best estimate.
- **Recommended:** keep 6.2 % (R14f's sourced value) until a better-resolved count exists. Record 0.048 (0.015–0.086 by method) as the cadaver CT measure for T-I1, not as a new default.

### 5.4 M3: the fat pads and the cubital fossa fat (T-F6; semi-automatic, judged on check images)

How the regions were contoured:
- **Fat pads:** the fat connected to seeds in the fossae (seeds within 3 mm of bone, between the pillars), within 10 mm of bone (the fossa-to-capsule depth, `yamamoto2026`), from 10 mm above to 45 mm below the elbow level.
- **Cubital fossa fat:** the subfascial fat in front of the epicondylar line at fractions 0.92–1.12, outside the pads.

| Donor | Pads, total (anterior / posterior), cm³ | Cubital fossa, 4 mm / 12 mm envelope, cm³ | Posterior subcutaneous fat, same levels, cm³ |
|---|---|---|---|
| 004 | 2.58 (1.49 / 1.09) | 1.4 / 2.0 | 34.1 |
| 005 | 3.20 (2.04 / 1.16) | 2.1 / 3.2 | 25.0 |
| 006 | 2.32 (1.50 / 0.82) | 2.7 / 4.0 | 8.5 |
| 007 | 2.66 (1.28 / 1.37) | 1.4 / 2.4 | 8.0 |
| 008 | 4.37 (2.52 / 1.84) | 3.0 / 3.9 | 30.8 |
| 009 | 3.48 (2.28 / 1.20) | 2.9 / 3.9 | 7.8 |
| 010 | 3.52 (2.08 / 1.44) | 2.9 / 4.4 | 23.6 |
| 011 | 3.16 (1.84 / 1.31) | 5.1 / 6.5 | 11.1 |
| 012 | 3.79 (2.72 / 1.07) | 4.8 / 6.1 | 11.5 |

- **Pads: 3.23 ± 0.65 cm³** (measured, semi-automatic) **against the volume's 3.42 cm³** (derived): the volume's pads are within 6 % of the nine donors' mean.
  - With a 7 or 13 mm reach the mean is 3.19 or 3.25 cm³.
  - The sagittal check images show the pads sitting in the fossae.
  - The split of the anterior pad into coronoid and radial parts is judged (`ct/out/m3_fat_volumes.csv`).
- **Cubital fossa fat: 2.9 ± 1.3 cm³** (4 mm envelope, a lower bound) **to 4.1 ± 1.5 cm³** (12 mm envelope), judged: the fascia that roofs the fossa is not visible on CT.
- **The volume's `elbow_fat` (19.7 cm³) has no like-for-like check:**
  - the label also holds the fat round the olecranon outside the fascia;
  - the donors' fossa fat plus their posterior subcutaneous fat at the same levels is 9.4–35.5 cm³, but the label's posterior part is not defined by the fascia line, so this sum does not test the 19.7 cm³;
  - the fossa fat alone, 2.9–4.1 cm³, is the measure for ST2's fossa body. It is about a fifth of the label (judged), so the design's "about 540 bricks at 4 mm" for the fossa body (R25a 3.3) should be re-estimated from it at build.
- **Why it worked this time:** R25a's automatic try on MRI gave 0.0–0.5 cm³ per pad and was dropped. On CT the cortex separates the pads from the marrow, and seeded contours work.

## 6. The two rounding errors (task 4)

| Where | Printed | Corrected | Also changed |
|---|---|---|---|
| R14e 4.1, squeeze-film force, R 10 mm, h 30 µm, η 0.01 Pa·s | 18 N | **17.45 N** | `r14e-bursae.md` table; `tools/research/r14/r14e_arithmetic.py` checks 17.45 (tolerance 0.005) |
| R14h 10.2, the skin fibre's tangent dσ/dλ at stretch 1.3 and 1.4, k₁ 0.13 MPa, k₂ 5 | 78 and 1,560 MPa | **76 and 1,532 MPa** | `r14h-skin.md` row "Fibre k₂"; `tools/research/r14/r14h_arithmetic.py` now uses the default k₁ 0.13 (the old check used the unrounded 0.13175, which gives 77 and 1,553) |

- Also updated: `tools/research/r25a/r25a_checks.py` (tight checks of the corrected values), `tools/research/r14/README.md` and `reports/reproducibility-r13-r14.md`.
- Searched for both values in `book/src`, `models/`, `reference/` and `crates/`: **no chapter, registry entry or model value used either.** The skin and the bursae are not yet built, so no parameter depends on them. R25a's report keeps both in its Corrections table as history, and `book-pass-numbers.md` already lists them.

## 7. What is missing and requested

- `neumann2019stiff` full text (closed): its per-site means and spreads by sex and activity, the published form of T-F3 (still requested).
- The arm's fat relaxation in vivo (no source): needed to carry the 1 s modulus to slow holds.
- A measured skin modulus across the arm's limb axis (only `khatyr2004`'s abstract): it moves μ_fat by −35 % to +26 % (0.657–0.05 MPa).
- The raw `.tdms` force streams (1.9 GB, over a lane's 200 MB) are not needed for T-F3: the XMLs carry the synchronised force.

## Sources

| Id | Use here | Read |
|---|---|---|
| `neumann2018` | in vivo data set, protocol, repeatability | full (registered) |
| `neumann2023` | processing; Table 1 reproduced | full (registered) |
| `neumann2019stiff` | two published means compared | abstract (registered by R25a) |
| `schimmoeller2020` | in vitro data set; probe faces 45 × 15 and 45 × 8 mm | full (registered) |
| `multis-simtk` | both archives, licence | full (registered; note extended) |
| `schimmoeller2019probe` | the probe's instrumentation | abstract (**new**, `reference/sources/soft-tissue-design.toml`; CC BY-NC-ND, cited in our words) |
| `khatyr2004` | skin moduli E₁, E₂ | abstract (registered) |
| `calvogallego2018` | abdominal fat QLV constants | full (registered) |
| `gennisson2010`, `eby2015` | muscle shear moduli (plausibility) | full (registered) |

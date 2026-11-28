# R25a: the remaining soft tissues in the 3-D tissue solver — filler, fat, skin and bursae (design)

Research-and-design round R25a. Written on 2026-11-28 on branch `worktree-agent-acea7636c807a723a`, from `feature/accurate-arm-baseline` at `30e637fb`. **Design only: no model, solver or volume code was changed.**

**Why this was asked.** These tissues come next in the order of building: steps 3, 4 and 6 of `complete-arm-roadmap.md`. They are:
- the intermuscular filler;
- the fat (subcutaneous, axillary, the elbow's fat pads and the cubital fossa);
- the skin;
- the bursae.

All four are researched (R14e, R14f, R14h, R14i) and present as volume labels. None is simulated. The lead asked for a design ready to build as soon as the forearm lane's F0 features land (`r22b` section 7.4):
- sheet bodies;
- per-body (local) lattice refinement;
- body-to-line coupling;
- per-pair interface laws.

**What was done.**
- Read the roadmap, R14e, R14f, R14h and R14i in full. Read R14g/R14g2 and tissue rounds 15–18 for how the nine elbow bodies and the fascia membranes were built, validated and timed; one helper digested the tissue rounds, r22a, r22b and the solver code.
- **Measured on the MULTIS MRI on disk** (donors 005–007, CC BY): subcutaneous fat thickness and its share of the section every 15 mm along the whole arm (section 2.2). An automatic measure of the elbow's fat pads was tried and **dropped as unreliable** (section 2.2).
- Recomputed every upstream value the design takes over, and computed the design's own numbers and cost estimates, in `tools/research/r25a/r25a_checks.py` (57 values, all agree; one upstream rounding is noted in the Corrections).
- Read the MULTIS indentation paper again (`neumann2023`) and searched for arm-shape and soft-tissue-artefact targets.
- Registered 11 sources in `reference/sources/soft-tissue-design.toml`: one new; ten cited by R14e/f/h but never registered, now with their details confirmed on Crossref.
- Added data requests and an execution-ledger entry.

**Labels.**

| Label | Meaning |
|---|---|
| **measured** | taken from a source read in full |
| **lead** | from an abstract, a search record or a partial reading; not an acceptance target |
| **derived** | no source gives it; obtained from simulation or arithmetic on known values |
| **judged** | a reading of the evidence that no source states |
| **computed here** | this round's arithmetic, in `tools/research/r25a/` |

## Summary

1. **The filler is mostly an interface, not a body.**
   - Along the humeral shaft the real filler is 3–6 % of the section, in layers 0.1–0.5 mm thick (R14f 1.3). An 8 mm, 5 mm or even 2 mm lattice cannot hold it.
   - So the shaft's filler should be built as F0's **per-pair interface law S T1**: tied normal, saturating shear, k_t 2 × 10⁶ Pa/m (derived), τ_max 300 Pa (derived) (R14i), on every muscle pair that anatomy says slides. Septa and fleshy origins stay **bonded**.
   - Only the real voids become **solids**:
     - the cubital fossa fat (19.7 cm³ in the volume);
     - the three elbow fat pads (3.4 cm³);
     - later the axillary fat (118.6 cm³), outside the solver's region today.
   - These solids need F0's local refinement: 4 mm for the fossa, 2–3 mm for the pads.
2. **Fat and skin: one layered sleeve, with a sliding deep face.**
   - The skin slides 19–79 mm over the elbow (`choi2023`). A 5.46 mm fat layer bonded to the fascia would have to shear γ ≈ 14.5 (computed here). So the slip must be at the fat–fascia face, as R13c and R14h said.
   - Skin is 130 times stiffer in its plane than the fat layer: E₁h ≈ 926 N/m against 3μh ≈ 6.9 N/m (computed here). So the skin carries the in-plane load and the fat carries pressure and shear across the layer.
   - Recommended build:
     - skin as a pre-stretched, GOH-fibred, tension-field membrane (F0's sheet body with a new fibre law);
     - fat as **one layer of prism elements** between the skin and a sliding inner face (a new "layer body");
     - S T1 (fitted) on the fascia, bonded at the creases and epicondyles, frictionless over the olecranon bursa.
   - Fat as a lattice solid is not viable: about 12,800 bricks at 4 mm, which is 3.8 times today's 3,399 (computed here).
3. **The bursae are interface laws on existing pairs.**
   - Olecranon (skin and fat on bone) and subtendinous triceps: S T0, frictionless sliding.
   - Bicipitoradial: unilateral contact, as now (R14e).
   - No bursa body and no bursa label are needed.
4. **Measured this round (MULTIS MRI, three cadaver arms, straight, lying on the fixture):**
   - Mean subcutaneous fat over the upper arm: 12.9, 7.7 and 6.4 mm (fat 49 %, 23 % and 27 % of the section).
   - Over the forearm: 4.8, 2.5 and 4.2 mm.
   - At the elbow: 2.2–5.2 mm on average, thinning to nothing over the bony points.
   - These fit the MULTIS in vivo regression for a 52-year-old with BMI 23 (men 4.5 and 2.6 mm, women 9.8 and 4.3 mm; per-donor sex is not on disk).
   - **No MULTIS in vivo site lies at the elbow**, so the volume's fat there is interpolated. The nine-donor whole-arm set (R24b, arriving) should measure it.
5. **Validation is like for like** (section 4):
   - thickness at the MULTIS sites and at the elbow on the nine donors;
   - indentation against MULTIS's own in vivo trials (`neumann2018`, `neumann2023`; 95 subjects, central anterior and posterior sites);
   - skin slide (`choi2023`) and rotation slide (`kulesh2015`);
   - volar forearm strain (`maiti2016`);
   - the fat pad's direction of motion (`kato2025`);
   - compartment pressure (R14g2);
   - the filler's area per level against the nine donors.
   
   Not measured anywhere: the elbow skin's strain map in full (Obropta's six subjects are a lead), arm-skin tether stiffness, elbow fat-pad mechanics, any arm bursa's friction, and the arm's outer shape and volume change in a curl.
6. **Cost to the 2 kg curl** (15–25 min today; computed here, with the judged iteration factors stated in section 6):

   | Part | Extra time on the curl |
   |---|---|
   | Filler interfaces | ×1.0–1.5 |
   | Fossa fat and pads | ×1.3–2.3 |
   | Skin with prism fat | ×2.9–4.0 (43–99 min) |
   | Bursae | about ×1.0–1.2 |

   Together on today's bodies: about 1–6 h. The forearm bodies (×2–3.5, r22b) come on top.
7. **Before F0 lands** (section 7): the nine-donor measurement round; processing the MULTIS indentation trials; the constants as a sourced spec table; and standalone closed-form checks of the skin law, the prism layer and indentation, all outside `crates/arm_volume` and `crates/biomech/src/tissue/`.

## 1. Starting point

**Geometry already in the volume** (`models/arm/volume/arm-surfaces.json`, built by `crates/arm_volume` from `volume-rules.toml`; 1 mm voxels):

| Label | Volume (cm³) | Rule | Source of the rule |
|---|---|---|---|
| `intermuscular_filler` | 82.6 | grow-to-budget, 6.2 % of the subfascial section (0.043–0.081) | `gallagher2014`; R14f 1.3 |
| `neurovascular_bundles` | 18.7 | around the repaired atlas vessels and R18a's nerves, 0.5 mm sheath (assumed) | `fisse2021`; tissue rounds 17–18 |
| `elbow_fat` (cubital fossa and round the olecranon) | 19.7 | fill the void at levels 0.92–1.12 | `konschake2017` |
| `elbow_fat_pads` | 3.42 | near-bone, reach 9.6 mm | `mercer2007`, `yamamoto2026` |
| `axillary_fat` | 118.6 | fill, levels −1.0–0.20 | `gray1918` |
| `deep_fascia` | 229.6 | layer 0.60–0.80 mm (upper arm), 0.71 (forearm) | `pirri2021` |
| `subcutaneous_fat` | 1,398 | layer, MULTIS young lean men by side and level | `neumann2018` |
| `skin` | 415 | layer, MULTIS men by side and level | `neumann2018` |

The solver's `tissue-volume.json` holds only the nine muscles and four bones, one of which is the olecranon fossa's fat pad as a rigid obstacle. **There is no bursa label anywhere, and none is needed** (section 3.8).

**Solver capabilities today** (`crates/biomech/src/tissue/`):
- **Bodies:** 8 mm embedded-lattice bricks (McAdams 2011), mean dilatation, neo-Hookean ground plus fibre laws, Prony viscoelasticity.
- **Membranes:** on their own nodes (`membrane_body`). The sheet law is a neo-Hookean matrix plus tension-only fibre families with no toe; `FreeTriangle::prestretch`.
- **Slides:** `add_slide` with `InterfaceLaw::{Bonded, Sliding(Free|Saturating), Touching}`.
- **Other couplings:** augmented-Lagrangian frictionless contact (all 36 body pairs kept apart since tissue round 18), ties.
- **Not available:** Coulomb friction, an IPC barrier, an Ogden law, a fat body, a skin body.

**F0's features** (r22b 7.4):
- per-body cube size;
- an octree refinement to 4 or 2 mm with hanging-node ties (the largest piece of new code);
- body-to-line coupling;
- membrane sheet bodies with active fibres;
- per-pair interface laws (B, S T1, S T0, SB) on permanent interfaces in place of contact.

**How the nine bodies and the fascia were accepted** (tissue rounds 15–18):
- each body against its line muscle (pull ratio 0.85–1.0);
- the curl's claim (peak, end error, stray under 2°);
- contact checks (under 1 mm into bone and between pairs);
- the energy account;
- for the sleeve, a measured pressure (resting 1–4.5 mmHg against 8; 23–42 mmHg in the curl against 30–49).

A feature becomes the default only if the curl is met **and** its checks pass. "Met by its claim only" (the forearm fascia, area binding) was not adopted. The same rule is proposed here.

## 2. Computed this round

### 2.1 The composite young man's fat and skin (MULTIS in vivo, `neumann2018`)

From the committed table `g_multi_arm_fat_thickness_open_data_r9b.csv` (computed here; these are the volume's own layer rules):

| Layer | Upper arm, mean of 12 sites | Forearm, mean of 12 sites | Group (n) |
|---|---|---|---|
| Subcutaneous fat | **5.46 mm** (sites 2.26–8.69) | **2.59 mm** (1.63–3.45) | men 18–35 y, BMI 18.5–25 (13) |
| Skin (epidermis + dermis) | **1.41 mm** (1.06–1.95) | **1.30 mm** (1.00–1.41) | all men (50); the young subgroup is not tabulated for skin |

The regression on age, sex and BMI (R9b) predicts 3.97 mm on the upper arm for the model's man (22 y, BMI 21.7). That is below the subgroup's measured 5.46 mm. **The default stays the measured subgroup mean** (owner rule: the mean of the measured distribution). The regression is recorded for personalisation, not for the default.

### 2.2 Subcutaneous fat on the MULTIS MRI (three cadaver arms)

**Method** (`mri_soft_tissue.py`; computed here):
- T1 slices every 15 mm along the whole arm.
- Rays every 5° from the section's centroid. On each ray: the skin surface, then the first fat run (T1 above the muscle–fat midpoint, gaps under 0.6 mm closed), ended by muscle, bone, tendon or fascia.
- Levels are measured from each donor's flexion-axis slice (refit/brachialis_mri.py).
- Check images confirm that the runs end on the muscle boundary.
- **Donor caveats:** fresh-frozen cadavers, arm straight in a neutral fixture, lying on its back, so the posterior fat is flattened. Cohort: 4 F / 5 M, 39–65 y, BMI 19–25 (`schimmoeller2020`). Per-donor sex, age and BMI are in the archive's configuration files, not on disk.

| Donor | Upper arm fat, mean (mm) | Share of section | Forearm fat (mm) | Share | Elbow ±20 mm, mean (min) | Skin (coarse) upper / forearm |
|---|---|---|---|---|---|---|
| 005 | 12.92 | 0.494 | 4.85 | 0.257 | 5.2 (0) | 1.5 / 1.3 mm |
| 006 | 7.66 | 0.233 | 2.55 | 0.105 | 2.2 (0) | 1.8 / 1.6 mm |
| 007 | 6.37 | 0.267 | 4.18 | 0.277 | 3.4 (0) | 2.1 / 1.4 mm |
| MULTIS regression at 51.6 y, BMI 23 | men 4.45; women 9.84 | men 0.238, women 0.454 (in vivo, central level, all ages) | men 2.55; women 4.27 | men 0.160, women 0.259 | no in vivo site | men 1.41 / 1.30 (in vivo) |

Upper arm is 60–200 mm above the axis and forearm 40–180 mm below it. Per-slice values are in `tools/research/r25a/out/r25a_mri_overview.csv`.

**Reading (judgement).**
- 005 reads like a woman's arm, 006 like a man's, and 007 lies between. All three fall within the MULTIS in vivo spread for their sex at the cohort's age and BMI.
- The MRI skin values are over-read: at 0.47 mm pixels the dermis is 3–4 pixels with partial volume at both edges. They are not a skin measurement.
- **At the elbow the fat thins to nothing over the olecranon and epicondyles in all three donors.** No MULTIS in vivo site is at the elbow (its levels are the proximal, central and distal thirds of each segment). So the volume's fat at the elbow is interpolated between the distal upper-arm and proximal forearm sites. This is the layer the skin slides on over the olecranon bursa (section 3.8), and it should be measured, not interpolated (section 7).

**The fat pads, tried and dropped.**
- Rays were cast from the humerus into the olecranon, coronoid and radial fossae on the 3 mm elbow slabs. They gave 0.0–0.5 cm³ per pad.
- The check images show why: at the joint, marrow is as bright as fat, and the cadaver joints have gas and signal loss. The rays did not delineate the pads.
- **No pad volume is reported.** The volume's 3.42 cm³ for the three pads stays a derived output.
- The pads need contours on the whole-arm CT (fat −190 to −30 HU; the cortex parts the pad from marrow) with the MRI as a check (section 7).

### 2.3 Design numbers (computed here)

| Quantity | Value | Meaning |
|---|---|---|
| Fat shear strain if the skin's 79 mm slide (`choi2023`, full flexion) were taken by a bonded 5.46 mm fat layer | γ ≈ 14.5 | Impossible for fat (failure near stretch 1.21, `sommer2013fat`). The slide must be at the fat–fascia face (R13c row 16), with the fat moving with the skin |
| Fat's shear stiffness per area μ/h (0.42 kPa over 5.46 mm) | 7.7 × 10⁴ Pa/m | 26 times softer than the loose-tissue interface's k_t (2 × 10⁶): small slips go into the fat's shear first |
| Skin membrane stiffness E₁h (657 kPa × 1.41 mm, `khatyr2004`, lead) | 926 N/m | The skin carries the sleeve's in-plane tension |
| Fat's in-plane stiffness as a membrane, 3μh | 6.9 N/m | The fat adds nothing in plane. It matters only across its thickness (pressure, indentation, shear) |

## 3. Design by tissue

Each part gives the geometry source, the law with constants (default = mean of the measured distribution, with subject metadata), the interfaces, and the solver features needed. "F0" marks a feature F0 brings; "new" marks one this design adds.

### 3.1 Intermuscular filler (loose areolar tissue with intermuscular fat)

**Geometry.**
- *Along the shaft:* no body. The filler is the shared surfaces between bodies. The volume already grows the muscles into the false void until 6.2 % filler remains (R14f option a). The remaining `intermuscular_filler` voxels lie mostly in layers under 2 mm, below any lattice.
- *Thick pockets* (where the label is thicker than about 4 mm, for example between brachioradialis, brachialis and the lateral septum near the elbow) join the cubital fossa fat body (3.3).
- **Check (planned):** the filler's area per level against the nine MULTIS donors' subfascial non-muscle, non-bone area (section 7, M2).

**Law (as an interface, per pair; R14i 5.1).**

| Parameter | Value | Status | Basis |
|---|---|---|---|
| Normal | tied (no separation) | judged | R13c |
| k_t | 2 × 10⁶ Pa/m (5 × 10⁵ – 10⁷) | derived | geometric mean of four estimates: `iatridis2003` (rat), `osamura2007` (human SSCT, 5 cadavers, abstract), `bernabei2016` (rat), an MRE bound |
| τ_max passive | 300 Pa (30–1000) | derived | `tian2012`, `diong2019`, rat passive |
| Activation term τ_a | 3 kPa (1–10), off by default | judged | `bernabei2016`, `finni2017` |
| Slow anchor relaxation | τ 30–110 s, off for the curl | derived | `iatridis2003` |

**Interfaces.**
- *S T1:* biceps–brachialis, brachioradialis–brachialis, the triceps heads with each other (where not tied by the common tendon), brachialis–capsule, pronator teres–brachialis.
- *Bonded:* origins on the septa and bone (already bound), the sleeve on the septa.
- Pairs the atlas leaves more than about 2 mm apart keep contact until the volume surfaces close them (r22b 7.2).

**Solver features.** F0's per-pair interface laws, with permanent shared interfaces. `Tangential::Saturating` exists in `interface.rs`. The new part is wiring it per pair on the tissue arm's default path in place of "kept apart" contact. No new DOF.

**Expected effect.**
- Passive moment under 12 mN·m (R14f 3.3, rechecked).
- At τ_max, 0.46 % of the biceps' force on its 40 cm² face with brachialis (R14i, rechecked).

### 3.2 Neurovascular channels (the filler round the bundles)

**Geometry.** The volume's `neurovascular_bundles` label, 18.7 cm³ round the repaired vessels and nerves.

**Law.** A compressible soft solid: μ about 1 kPa, bulk modulus calibrated so the channel loses the veins' 50–70 % of its area at about 1 kPa outside pressure (derived, R14f row 9). Veins are channels whose outside pressure is the compartment pressure (R18b; `vessels-round2.md` section 5).

**Features.** These are thin tubes (2–6 mm). As a lattice solid they would need 2 mm cubes along about 1 m of bundle, about 12,000 bricks, which is not viable. **They wait for vessels round 3's channels** (the artery rod's channel, carried by the tissue solution, plus a tube law for the veins), not for F0. Until then the bundles stay filler voxels, and the S T1 interfaces of 3.1 run through them.

**Nerves.** The nerve lines (nerves round 1) read the tissue's motion. With 3.1 built, their bed is the S T1 face they lie in. A bed with its own shear waits for a measurement (roadmap step 10).

### 3.3 Cubital fossa fat (`elbow_fat`)

**Geometry.** The volume label, 19.7 cm³ at levels 0.92–1.12: round the biceps tendon, brachial artery and median nerve, under the lacertus (`konschake2017`). It includes the fat round the olecranon outside the fascia line (to be split from it at build, judged).

**Law.**
- Nearly incompressible neo-Hookean, μ **0.42 kPa** relaxed (range 0.1–3 kPa), bulk as for muscle.
- Basis: `calvogallego2018` (human abdomen, one woman, 57 y, 138 specimens, 37 °C) and `sommer2013fat` (9 donors, 49 y, BMI 28; c 0.3 kPa); R9b's composite 0.37–0.47.
- Instantaneous μ about 4.8 kPa and Prony g about 0.6 at 1 s, 0.25 at 50 s, for the dynamic solve.
- Loss tangent 0.36 (`FAT_LOSS_TANGENT`, `geerligs2010`; already in `tissue_damping.rs`).
- The arm's own μ_fat is to be fitted to MULTIS indentation (section 4, T-F3): **derived, arm-specific**, replacing the abdominal value.

**Interfaces.**
- Bonded to the lacertus's deep face (when the forearm fascia toggle is on) and to the fascia.
- S T1 against the biceps tendon, brachialis and brachioradialis.
- Touching against the bundles' channel (3.2).

**Features.** F0 per-body cube size at 4 mm. The pocket's walls are other bodies, so contact pairs rise by about 5. 4 mm cubes give about 540 bricks (computed here from its volume).

### 3.4 The elbow's fat pads (olecranon, coronoid, radial fossae)

**Geometry.** The volume label (3.42 cm³ for all three; derived) replaces the rigid `olecranon_fossa_fat_pad` obstacle (0.56 cm³). The bound is the fossa-to-capsule distance, 8.9 ± 1.1 mm supinated and 9.6 ± 1.1 mm pronated at 90° (`yamamoto2026`, 10 elbows, full). The pad volume should be measured on the nine donors (M3).

**Law.** The subcutaneous-fat law (3.3) with a **10× sensitivity case** (judged, R14f 2.2): no elbow pad has been tested. Fibro-adipose knee pads reach a compressive modulus of 35–84 kPa at large strain (`pettenuzzo2025`, abstract, osteoarthritic knees).

**Interfaces.**
- Bonded to bone on the fossa floor.
- S T0 (frictionless sliding) against the triceps' deep face (posterior) and brachialis (anterior), through the capsule. There is no capsule body, so the capsule's line is the pad's outer face (judged).

**Features.** F0 local refinement at 2–3 mm. Pads under 1 cm³ need several cubes across their 5–10 mm depth. At 8 mm they would be 2–7 cubes, as rigid as the obstacle they replace.

**Why build them.** They are the triceps's floor over the fossa. P22 and volume round 2 traced curl failures to the medial head pressing into the fossa. They also have a measured motion (`kato2025`, 40 living elbows, full; CC BY-NC-SA, so cited in our words): during active extension from 90° the posterior pad glides first into the fossa, then proximally between triceps and humerus.

### 3.5 Subcutaneous fat

**Geometry.** The volume's `subcutaneous_fat` layer (MULTIS young lean men by side and level: 5.46 mm upper arm, 2.59 mm forearm means), between the deep fascia and the skin.
- **At the elbow it is interpolated** and should be replaced by the nine donors' measured profile (2.2; M1).
- The deep face is the fascia sleeve's outer surface. The outer face is the skin.

**Law.** As 3.3 (μ 0.42 kPa default; indentation-fitted later), nearly incompressible.

**Body: a new "layer body"** (recommended).
- One layer of 6-node prisms (wedges) between the skin triangulation and an inner face offset by the local measured thickness. Mean dilatation as in the bricks.
- Nodes: two layers of the skin's about 1,440 nodes over the solver's region (computed here: the sleeve's 736 nodes plus the forearm fascia's 515, scaled to the skin's radius).
- A two-layer case is the convergence check, as tissue round 18's 5 mm cubes were for the triceps.
- *Why not a lattice:* the layer is 2.6–5.5 mm thick. At 4 mm cubes the shell is about 12,800 bricks (3.8 times today's 3,399); at 2 mm about 80,900 (computed here). At 8 mm it is less than one cube.
- *Why not a foundation* (springs from the skin to the fascia, no fat nodes): it is cheaper (×2.2–2.6 on the curl against ×2.9–4.0) but has no lateral flow under a load. It cannot be compared like for like with indentation (T-F3) or with the fat's thickness change in flexion. **A genuine trade-off, put to the owner in section 8.**

**Interfaces.**
- *Skin:* bonded, shared nodes (R13c row 17).
- *Deep fascia (inner face):* S T1 with its own k_t and τ_max. These are **derived** by fitting `choi2023`'s slide (T-S5) because no tether stiffness is measured (R14h 7.1). The upper bound is a tie at the creases and epicondyles; the lower is the olecranon (S T0, the bursa).
- *Crease lines* (cubital, `francalancia2026` preprint): bonded along the line (judged).
- *Over bony points with no fat* (olecranon, epicondyles, 2.2): the layer thins to zero. The skin lies on the bone's surface through the bursa law (3.8).

### 3.6 Axillary fat

The volume label is 118.6 cm³, at levels −1.0–0.20. It lies outside the solver's region (the bodies start below the axilla) and **waits for the 3-D shoulder muscles** (roadmap step 8). Its law is 3.3's. Its use is the space round the axillary bundles and the short head and coracobrachialis origins.

### 3.7 Skin (stage S1 of R14h)

**Geometry.** The volume's `skin` layer's outer surface (MULTIS men, 1.41 / 1.30 mm), triangulated at the sleeve's spacing. BodyParts3D FJ2810 (whole-body skin, CC BY, not downloaded) is only a cross-check: the volume's offset rule is built from measurement and takes precedence.

**Law: a membrane, GOH matrix plus one dispersed fibre family, tension-field.**

| Parameter | Default | Range | Status, basis (subjects) |
|---|---|---|---|
| Thickness h | MULTIS by site (1.0–1.95 mm) | ±0.3 | measured, `neumann2018` (50 men) |
| Matrix μ | 40 kPa | 10–200 | derived from `khatyr2004` E₂ (abstract, 63 people, various ages), `feng2022oce`, `niannaidh2012b` |
| Fibre direction | limb axis on the forearm; elsewhere the major principal direction of the pre-stretch solution | ±15° | `khatyr2004` (lead), `laiacona2019` (lead) |
| Dispersion κ | 0.14 | 0.10–0.17 | measured, `niannaidh2012b` (12 back samples, 81 F and 89 M) |
| k₁ | 0.13 MPa | 0.05–0.5 | derived, (E₁ − E₂)/4 from `khatyr2004` (lead) |
| k₂ | 5 | 3–10 | derived. Its tangent dσ/dλ is 76 MPa at stretch 1.3 and 1,532 at 1.4 (computed here; R14h printed 78 and 1,560), bracketing the ex vivo 40–160 MPa near 1.3 |
| Pre-stretch λ₀ | 1.05 along the fibres, 1.08 across | 1.02–1.12 | judged composite, R14h 4. In vivo tension 5–20 N/m (`flynn2011`, lead; `diridollou2000`, lead) |
| Compression | none (tension field) | — | R14h 7.2: cubital skin is compressed to 0.45–0.57 of its length |
| Rest shape | built at mid-flexion (60–90°), λ₀ → 1 over the olecranon so that full extension is slack | — | judged, R14h 10.3 |
| Viscosity | none for the curl; two Prony terms later | — | derived, R14h 5 |
| Failure flag | stretch over 1.4 from the unstressed state | 1.4–1.7 | measured ex vivo, `niannaidh2012`, `ottenio2015` |

The fibre constants rest on an abstract (`khatyr2004`). They are on the gap list until Flynn 2011 (listed) or Khatyr's full text replaces them. Subject metadata for personalisation: MULTIS skin by sex, age and BMI (R14h 1.2: −0.003 mm per year, −0.16 female, +0.012 per kg/m², upper arm).

**Interfaces.**
- Bonded to the fat's outer face.
- Unilateral outside contact with Coulomb friction μ_s 0.5, μ_d 0.45 dry (×1.8 wet) (`derler2012`, review, full; `gerhardt2008`, 22 adults).
- Skin-on-skin in deep flexion: μ 0.5, unmeasured (sensitivity 0.3–1.0).

**Features.**
- F0's sheet body (`membrane_body` with `FreeTriangle::prestretch`, already there).
- *New:* an exponential, dispersed fibre law in the sheet law (today's families have no toe).
- *New:* tension-field relaxation (zero stiffness in compression) so the membrane does not buckle numerically.
- *New and only for outside contact* (stage S2 of this design): Coulomb friction (R18g's "one new law") and an IPC barrier.

### 3.8 Bursae (R14e section 6)

| Bursa | Law | Parameters (healthy) | Pair | Waits for |
|---|---|---|---|---|
| Subcutaneous olecranon | S T0 (`Sliding(Tangential::Free)`), tied normal | g₀ = 0 (healthy gap ≤ 0.2 mm, derived); sensitivity: Coulomb μ 0.03 (0.01–0.1, judged), tensile cutoff 100 kPa (derived) | skin + fat layer on the olecranon's bone surface | 3.5, 3.7 |
| Subtendinous triceps | S T0 over the tendon's deep face within 10 mm of the olecranon tip (judged patch); bonded over the footprint | as above | triceps long head body (carrying the common tendon) on the ulna | a body-to-bone slide (new, small: today bodies meet bone through frictionless unilateral distance grids) |
| Bicipitoradial | unilateral frictionless contact, as now | none | biceps body on radius and ulna | forearm rotation in the tissue runs, for its target |
| Joint cavity | cartilage contact as now | — | — | — |
| Pathology option | SB as a volume-constrained gap, one pressure per bursa | V 0.1–4 ml | — | not for the healthy default |

**No bursa body and no bursa label** (R14e: no healthy elbow bursa has a visible gap). The olecranon bursa's area is derived from the S T0 run: the skin region whose slip exceeds its surroundings' by over 5 mm (R14e 6).

## 4. Validation targets (like for like)

Acceptance targets come from sources read in full. Leads are marked and do not decide a default. "Pass" windows are the measured spread unless stated. Never loosened.

| Id | Tissue | Model output | Measured target | Source (depth; subjects) | Like-for-like conditions |
|---|---|---|---|---|---|
| T-F1 | fat | layer thickness at the 24 MULTIS sites | per site, men 18–35, BMI 18.5–25 | `neumann2018` (full; 13) | identity at build; within 1 SD after the curl's start pose is reached (the solve must not thin it) |
| T-F2 | fat | thickness profile across the elbow, ±40 mm of the axis | per-donor profiles, nine donors (M1) | `multis-simtk`, `schimmoeller2020` (full data; 9 cadavers) | the model straightened and laid as the donors lay. Cadaver and older (39–65 y): **shape** of the profile (thinning over the olecranon and epicondyles) is the target, thickness scaled by each donor's upper-arm mean |
| T-F3 | fat, skin, muscle | force against bulk-thickness change under the probe, central anterior and posterior upper arm and forearm | each subject's trial; site means and spreads | `neumann2018` raw `_I-` trials (data, full); `neumann2023` (full; 95: 47 M, 48 F) as the cross-check | the probe's footprint and force range, the model's arm supported as in the trials (supine/prone), relaxed muscle. **The fit of μ_fat on half the subjects, the check on the other half** |
| T-F4 | fat pads | direction and order of the posterior pad's motion in active extension from 90° | into the fossa, then proximally between triceps and humerus | `kato2025` (full; 40, 20 y) | active extension in the model, not passive. Speed 0.4–0.7 cm/s is the study's (summarised in our words; CC BY-NC-SA) |
| T-F5 | fat pads | pad depth at 90° | fossa to posterior capsule 8.9 ± 1.1 (supinated), 9.6 ± 1.1 mm (pronated) | `yamamoto2026` (full; 10 elbows, 5 volunteers) | 90° flexion, the stated forearm rotation |
| T-F6 | fat pads | pad volume | nine donors' CT contours (M3) | `multis-simtk` | extended arm only |
| T-I1 | filler | filler area per level inside the fascia | nine donors' subfascial non-muscle, non-bone area by level (M2) | `multis-simtk` | same levels as fractions of the humerus; cadaver |
| T-I2 | filler | change of passive elbow moment, filler interfaces on against off | under 1 % (R14f 3.3 bound, computed) | derived | a model check, not a measurement |
| T-I3 | filler | sleeve pressure, rest and curl | 8 mmHg (2–15) rest; 30–49 mmHg under the flexors | R14g2 (as tissue round 18) | unchanged from tissue round 18's pass |
| T-I4 | filler | brachialis shear modulus change with passive pronation at elbow 100° and 160° | brachialis softer as biceps lengthens, strongest distally at 160° | `yoshitake2018` (**lead**, abstract; 13 young men) | needs forearm rotation in the tissue runs; numbers behind a paywall |
| T-S1 | skin | membrane thickness at the 24 sites | MULTIS men | `neumann2018` (full; 50) | identity at build |
| T-S4 | skin | volar forearm strain, elbow 90°→180° | E₁ 26.1 ± 2.3 %, Eyy 23.3 ± 2.2 %, Exx −5.6 ± 1.0 % | `maiti2016` (full; 1 man, 38 y) | the same 5.9 cm² patch, reference at 90°; n = 1, so within 2 SD |
| T-S5 | skin | skin slip relative to the elbow axis at ¼, ½, ¾ and full flexion | 19, 34, 51, 79 mm | `choi2023` (full; 40; CC BY-NC, values as cited facts) | **calibrates** the fat–fascia τ_max: not an independent check |
| T-S6 | skin | dorsal proximal skin against the radius in pronation; ulnar border | 31, 62, 81 mm at 10, 30, 70°; 1–4 mm | `kulesh2015` (full; cadavers) | cadaver, pins in bone: the independent check of T-S5's fit. Needs forearm rotation |
| T-S3 | skin | principal Green strain over the elbow at 90° | −0.34 to −0.49 and +0.36 to +0.60; olecranon E₁ ≈ 0.5, E₂ ≈ 0.3 | `obropta2020patent` (**lead**; 6, 23 y) | reference at full extension. An acceptance target only once the patent PDF or the MIT thesis is read in full |
| T-S7 | skin | rest tension at mid-flexion | 5–20 N/m | `flynn2011`, `diridollou2000` (**leads**) | the judged composite |
| T-S8 | skin | passive elbow moment with and without skin, 0–135° | skin adds under 5 % in mid-range; end-range stiffening ≤ 0.2 N·m (judged) | `johnswright1962` (**lead**, cat) | — |
| T-S10 | skin | volar forearm indentation, 5 mm sphere, 0.5–2 g | E* 8 kPa to 16–25 kPa apparent | `zahouani2009` (lead), `junker2023` (full; 5 men) | the device's geometry |
| T-B1 | bursae | largest gap at each S T0 point, 0–140° | under 0.2 mm | derived (R14e 2) | — |
| T-B2 | bursae | radioulnar clearance at the tuberosity in pronation | 4.6 ± 1.3 mm at 90° radial rotation | `matsuki2020` (**lead**, abstract; living) | active pronation |
| T-B3 | bursae | joint moment change, S T0 against μ 0.1 | under 1 % | computed (R14e 3) | a model check |
| T-A1 | arm shape | section area and perimeter by level, straight arm | per donor (2.2 now; nine donors later) | `multis-simtk` | straight, supported, the posterior flattening modelled or the comparison limited to the front half. Cadaver |
| T-A2 | arm shape | mid-arm and forearm circumferences at the three MULTIS levels | per-subject tape measures | `neumann2018` (full) | the young lean men's subgroup, arm relaxed and straight |
| T-A3 | arm shape in a curl | the anterior skin surface over biceps at 0, 30, 60, 90° with and without load | the probe's surface track in OpenArm 2.0's volumes | `openarm_simtk` (on disk, CC BY; 9 subjects) | **to be measured** (M5). Probe pressure compresses the surface, and the segmentation scatter is 12–17 % (import report) |
| T-A4 | arm volume | total tissue volume change over the curl | under 0.5 % (judged) | — | a conservation check, not a measurement |

**Not available like for like, said plainly:**
- the arm's circumference or outer shape change in an elbow curl. Searches found protocols and an unsourced 1–3 cm "flexed minus relaxed" girth. That is maximal contraction, not a 2 kg curl;
- the skin's strain map read in full;
- any arm bursa's friction;
- elbow fat-pad mechanics;
- the skin–fascia tether stiffness.

`cutti2005` (registered) measured skin-marker artefact over the humerus with elbow flexion: a lead for T-S5's direction of slip over the humerus, numbers behind a paywall.

## 5. What is missing

**Values with no measurement** (each has a derived or judged default above):

| Value | Default | Status | How it would be settled |
|---|---|---|---|
| Arm fat μ (all arm fat is unmeasured; abdominal values used) | 0.42 kPa | derived from abdomen | T-F3 fit on MULTIS indentation (M4) |
| Elbow fat-pad constants | fat law, 10× case | judged | none planned; `pettenuzzo2025` (CC BY per Crossref) for the large-strain analogue |
| Fat pad and cubital fossa fat volumes | 3.42 and 19.7 cm³ | derived (volume rules) | M3 on nine donors |
| Fat thickness at the elbow | interpolated | derived | M1 on nine donors |
| Skin fibre k₁, k₂ in vivo on the arm | 0.13 MPa, 5 | derived from an abstract | Flynn 2011 (listed), Khatyr 2004 full text |
| Skin pre-stretch on the arm | 1.05 / 1.08 | judged | no arm excision study; T-S7 leads |
| Skin–fascia tether k_t, τ_max | fitted to T-S5 | derived | T-S6 as the check |
| Interface k_t, τ_max between muscles | 2 × 10⁶ Pa/m, 300 Pa | derived | listed study (R14i section 6) |
| Bursa friction | 0 (μ 0.03 sensitivity) | judged | — |
| Skin-on-skin friction | 0.5 | judged | — |
| Channel compressibility | calibrated to 50–70 % area loss at 1 kPa | derived | vessels round 3 |

**Papers to request** (added to `data-requests.md`; Flynn 2011 was already there):
- `neumann2019stiff` (per-site surface stiffness means and spreads; closed);
- `pettenuzzo2025` (CC BY per Crossref, but blocked to tools: open by hand);
- a same-subject relaxed-against-contracted arm-girth study, still to be found.

Already listed: `matsuki2020` full text, `cutti2005`, Obropta's thesis, `yoshitake2018`.

**Datasets** (sizes as known; each over 200 MB is the owner's):

| Dataset | Licence | Size | Use | Status |
|---|---|---|---|---|
| MULTIS in vitro whole-arm CT and 3 T MRI, nine donors | CC BY 4.0 | about 7–8 GB | M1–M3 | **approved by the owner; R24b downloading** into `local/research-data/multis-*-full/` |
| MULTIS in vitro configuration, ultrasound thickness and indentation per donor (`InVitroTissueThickness`, `LayerEffectOnStiffness`) | CC BY 4.0 | not stated (XML and force files; small, estimate under 200 MB without images) | per-donor sex, age, BMI; per-donor thickness and indentation for a donor-specific check of M1 and T-F3 | to fetch: a lane may if under 200 MB |
| MULTIS in vivo indentation trials (`_I-` files: manual thickness XML at load, force data) for 100 subjects | CC BY 4.0 | not stated; the XMLs are small, the ultrasound images large (fetch XML and force only) | T-F3, M4 | to fetch, XML and force only |
| Pallarès-López 2026 reaching set | CC BY 4.0 | about 2 GB | T-I4-like cross-fibre coupling | owner (listed) |
| BodyParts3D FJ2810 skin | CC BY 4.0 | small | cross-check only | listed (low) |

## 6. Build sequence, dependencies and cost

**Cost model** (computed here, `r25a_checks.py` section E):
- Step cost scales as n^1 to n^1.5 in the free coordinates (r22b 7.3). Today: about 9,300 coordinates and 3,399 bricks.
- Iterations rise with each new set of slides or membranes. Tissue round 18 measured ×1.49 for the sleeve and septa (11,957 against 8,043). That factor is taken for every membrane-and-slide part, and **judged** at 1.0–1.5 for interface-only parts.
- The baseline is the curl at 15–25 min (lead, 2026-11-28).
- Wall times under shared load ran 2–3 times the iteration ratio in tissue round 18, so these are lower bounds on wall time.

| Round | What | Waits on | New DOF | Curl factor | 2 kg curl |
|---|---|---|---|---|---|
| **ST0** (now, before F0) | section 7: nine-donor measurements M1–M3; indentation processing M4; OpenArm surface M5; constants table; standalone closed-form checks | the R24b download | — | — | — |
| **ST1** | filler as per-pair S T1 interfaces on the elbow bodies; subtendinous triceps bursa as a body-to-bone S T0 patch | F0 per-pair interface laws | 0 | ×1.0–1.5 | 15–38 min |
| **ST2** | cubital fossa fat (4 mm) and the three fat pads (2–3 mm) as bodies, the rigid pad retired | F0 local refinement; ST1; M3 for the pad check | about 3,000 | ×1.3–2.3 | 20–57 min |
| **ST3** | skin membrane (GOH, tension field, pre-stretch) on a prism fat layer; fat–fascia S T1 fitted to T-S5; olecranon bursa S T0; crease ties | F0 sheet bodies; new layer body, fibre law, tension field; M1 for the elbow profile; M4 for μ_fat | about 8,600 | ×2.9–4.0 | 43–99 min |
| ST3-forearm | the same sleeve over the forearm | forearm bodies F1–F4 and the forearm fascia as default (until then the forearm's inner face has no bodies under it) | (within ST3's count) | — | — |
| **ST4** | neurovascular channels as the vessel rod's channel plus a vein tube law; nerves' bed from ST1 | vessels round 3's channels; nerves in the solver | small (rods) | not estimated | — |
| **ST5** | outside contact: Coulomb friction, IPC barrier; cuff, table and grip tests (T-S9 and T-S10 of R14h) | ST3; R18g's friction law | 0 | not estimated | — |
| **ST6** | axillary fat | 3-D shoulder muscles (roadmap step 8) | — | — | — |

Other factors from the script:
- **Cumulative on today's bodies:** ST1 × ST2 × ST3 is ×3.8–13.6, so about 1–6 h for the curl.
- **The forearm bodies multiply this again:** ×2.0 at 8 mm and ×3.45 at 5 mm (r22b 7.3).
- **For comparison, fat as a lattice solid** (the rejected option): ×4.8–10 per step at 4 mm and ×25–123 at 2 mm, before the iteration factor.

**Order and gates.** Each round's part is a toggle until both its curl and its own checks pass (section 1's rule):
- ST1 gates on T-I2, T-I3 and the curl.
- ST2 gates on T-F4 and T-F5 and on the triceps no longer needing the rigid obstacle.
- ST3 gates on T-F1, T-S1, T-S4, T-S6, T-F3 (after the fit), T-S8 and the curl.

## 7. What can start before F0 lands (without `crates/arm_volume` or `crates/biomech/src/tissue/`)

1. **M1, fat and skin by site on nine donors** (`tools/research/r25a/` style, numpy, `-I`, read-only on `multis-*-full/`):
   - the 24 MULTIS sites located on each donor by the same landmarks as in vivo (segment thirds, four sides);
   - plus an elbow ring every 5 mm over ±40 mm of the axis;
   - fat from CT (−190 to −30 HU) with MRI T1 as the check;
   - per-donor sex, age and BMI from the configuration files.
   - **Output:** a measurement table with subject rows. This extends section 2.2 from three donors and replaces the interpolated elbow fat.
2. **M2, the filler budget by level:** subfascial non-muscle, non-bone, non-vessel area (fat on CT plus loose tissue as the remainder) at the R14f levels on nine donors, against the volume's 6.2 %.
3. **M3, fat pads and cubital fossa fat:** contoured on CT (fat connected to the fossa floor, parted from marrow by the cortex), checked on MRI; volumes per donor. Semi-automatic with a seed per pad, judged by check images. Section 2.2's automatic try shows why the seeds are needed.
4. **M4, MULTIS in vivo indentation:**
   - fetch the `_I-` XML and force files only (no images; size first);
   - tabulate force against bulk and layer thickness change per subject at the eight arm and leg sites;
   - split the subjects into fit and check halves.
   - A standalone layered-indentation model (axisymmetric, outside the solver, as a Python closed-form or small FE check) gives the first estimate of μ_fat and its sensitivity.
5. **M5, OpenArm 2.0's anterior surface:** the probe's contact surface in each volume (the shallowest tissue voxels), as a profile over the biceps at 0–90° with and without load, with its scatter. This is the only on-disk data on the arm's outer shape in flexion.
6. **Constants as a sourced table:**
   - a `[soft_tissue]` section in `models/arm/tissue-spec.toml`, or a new spec file read by nobody yet, holding sections 3.1–3.8's values with `kind` (measured, derived, judged) and source ids;
   - parameter-register entries for the abstract-depth inputs (I41).
7. **Closed-form checks for the new laws:**
   - GOH-with-dispersion membrane under uniform biaxial stretch and in tension-field compression (R14h T11);
   - the prism layer in simple shear and confined compression;
   - Python first, as the pass marks the Rust tests will use.
8. **Book:** the chapters R14f, R14h and R14e proposed ("What fills a limb", the area budget, skin as a pre-stretched membrane) can be drafted from the research now; numbers to be filled once built.

## 8. For the owner

1. **Fat as a prism layer or as a foundation?**
   - The prism layer (recommended) is a new body type. It costs ×2.9–4.0 on the curl with the skin, and it can be checked against MULTIS indentation and the fat's thickness change.
   - A spring foundation under the skin costs ×2.2–2.6 but cannot be compared like for like with indentation.
   - Which do you want first?
2. **Which subject sets the arm's fat stiffness?** The design fits μ_fat to the MULTIS in vivo indentation of all 95 subjects, split in halves. The alternative is the young lean men's subgroup only, which matches the thickness default but has fewer subjects (13 in the thickness subgroup). Should it be all 95, or only the young lean men?

## Corrections

| Where | Printed | Recomputed | Checked by |
|---|---|---|---|
| R14e 4.1, squeeze-film force at h 30 µm, η 0.01 Pa·s | 18 N | 17.45 N (the conclusion is unchanged) | `r25a_checks.py` |
| R14h 10.2, the skin fibre's tangent at stretch 1.3 and 1.4 | 78 and 1,560 MPa | 76 and 1,532 MPa as dσ/dλ of the uniaxial fibre stress with k₁ 0.13 MPa (within 3 %; the bracket holds) | `r25a_checks.py` |
| R14f's table of sources, `pettenuzzo2025` | closed | CC BY 4.0 per its Crossref licence record | Crossref, 2026-11-28 |

## Sources

Registered by this round in `reference/sources/soft-tissue-design.toml`:

| Id | Citation | Read | Use here |
|---|---|---|---|
| `neumann2019stiff` | Neumann, Owings, Erdemir (2019) J Biomech 95:109307 | registry | per-site indentation stiffness (lead; requested) |
| `obropta2020patent` | Obropta, Newman (2020) US Patent 10,555,697 | abstract (R14h's partial reading) | T-S3 lead |
| `maiti2016` | Maiti et al. (2016) JMBBM 62:556 | full (R14h) | T-S4 |
| `khatyr2004` | Khatyr et al. (2004) Skin Res Technol 10:96 | abstract (R14h) | skin fibre constants (derived), lead |
| `niannaidh2012b` | Ní Annaidh et al. (2012) Ann Biomed Eng 40:1666 | full (R14h) | κ |
| `johnswright1962` | Johns, Wright (1962) J Appl Physiol 17:824 | abstract (R14h) | T-S8 lead |
| `canoso1983` | Canoso et al. (1983) Ann Rheum Dis 42:171 | abstract (R14e) | healthy bursa gap |
| `draghi2007us` | Draghi et al. (2007) J Ultrasound 10:76 | full (R14e) | healthy bursa gap |
| `matsuki2020` | Matsuki et al. (2020) J Biomech 113:110120 | abstract (R14e) | T-B2 lead |
| `rausch2020press` | Rausch et al. (2020) J Hand Surg Am 45:776.e1 | abstract (R14e) | bicipitoradial pressure, order of magnitude |
| `pettenuzzo2025` | Pettenuzzo et al. (2025) Connect Tissue Res 66:272 | abstract (R14f) | fat-pad analogue |

**Already registered and used:**
- `neumann2023` (read again this round, through a page-summary tool);
- `neumann2018`, `multis-simtk`, `schimmoeller2020`, `choi2023`, `kulesh2015`, `kato2025`, `yamamoto2026`, `mercer2007`, `konschake2017`, `francalancia2026`, `gallagher2014`, `fisse2021`, `pirri2021`, `calvogallego2018`, `sommer2013fat`, `geerligs2010`, `iatridis2003`, `osamura2007`, `bernabei2016`, `flynn2011`, `zahouani2009`, `junker2023`, `derler2012`, `cutti2005`, `openarm_simtk`, `hallock2018`, `gray1918`, `eby2015`, `diridollou2000`, `niannaidh2012`, `tian2012`, `diong2019`, `pallareslopez2026`.

Cited from R14 reports and still unregistered (leads behind derived values; not inputs or acceptance targets here; to register when read): `yoshitake2018`, `feng2022oce`, `laiacona2019`, `ottenio2015`, `gerhardt2008`, `finni2017`.

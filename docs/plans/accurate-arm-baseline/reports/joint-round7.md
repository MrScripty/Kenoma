# Joint round 7: the notch's cartilage outline, a like-for-like T6, and the notch measured on MULTIS

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a3db3697dae514b44`, base `feature/accurate-arm-baseline` at `9b941036`. It follows `joint-round6.md` (JR6), `joint-round5-seating.md` (JR5) and `r18h-elbow-followups.md` (R18h), under the owner's approval of 2026-11-19 of three items.

**Labels.** "Measured" numbers come from this round's runs. The logs are in this worktree's `tmp/runs/` and are not committed. **Computed here** marks a script in `tools/research/jr7/`. **Derived** marks a value computed from sourced values plus a stated assumption. **(judgement)** marks a reading of the evidence. No helper agent was used. Every run used `RADIAL_PLAY=r17`, the seated default.

## Summary

1. **The notch is now modelled as its cartilage outline.** It is on by default in the seated elbow (`elbow-spec.toml [seated.outline] tip_cartilage_deg = [6, 9]`).
   - **Our own MRI measurement of the outline at the tips failed.** The MULTIS MRI slices are 3 mm apart along the arm. At the olecranon tip, which runs through the slices, that is about 16° of the notch's arc. The overhang to be measured is 1–2 mm.
   - **The adopted values are therefore `giannicola2015`'s medians** (MRI, 39 healthy elbows; abstract only): 6° at the olecranon and 9° at the coronoid.
   - **The same MRI does measure the combined cartilage.** Between the olecranon and the trochlea it is **1.5 mm** (slice medians 1.1–1.8; three donors). That is `miyamura2019`'s 0.78 + 0.82 = 1.60 mm for that part of the joint.
   - **Solitro's rig, height held, anterior bundle cut: FAIL**, 0.64 (light weight) and 0.88 N·m/° (heavy), against 0.94–1.58. Before this round it was 0.07 and 0.56. The angle at 5 N·m (8.8°, 6.8°) and the posterior bundle's tension (156, 130 N) now pass.
2. **T6 now compares like with like.** The film registers pressure only above a threshold. The film's own threshold is **162 kPa**: Tekscan 4041, listed maximum 2,000 psi (13.79 MPa), output 0–255 counts, default noise threshold 3 counts.
   - The model's area above 162 kPa is 12–30 % below its whole contact. The pressures over the contact are mostly above the threshold.
   - **T6: 6 of 12 pass (FAIL).** The failing areas are 117–152 mm² against a band of 44–110 mm².
3. **The notch was measured on the MULTIS CT** (three donors). Its bony area is **744–1,120 mm²**, or 11.0–12.4 times the square of the groove's radius. Eckstein's one notch, 1,090 mm², fits.
   - **The model's notch is a third smaller:** 8.3 r0² with bony tips and 8.9 with the cartilage tips (r0 is the groove's bony radius). The shortfall is on the lateral side. The real notch reaches 1.0–1.35 r0 lateral of the groove; the model reaches 0.67 r0, because its width is the atlas's fitted trochlea.
   - **The correction was staged as a test variant** (`ELBOW_VARIANT=lateral:D`), **not adopted**. Widening the notch laterally by 2.5 or 5 mm moves no test into its band. T4 gets worse (34.6 → 32.9 %) and T6 loses one pass. The trochlea beyond its fitted range is the profile's constructed continuation, so a real correction must first refit the humerus there.
   - **T1, T2, T4, T6, Geyer and Roth's valgus slope all still fail** (section 4).

## 1. The notch as its cartilage outline (owner's item 1)

### 1.1 The MRI, fetched as the CT was

- **Data:** MULTIS in vitro, donors 005–007 (CC BY 4.0, `multis-simtk`; the same arms as JR6's CT).
  - Fat-suppressed and T1 whole-arm series (`CMULTIS00x-1_WA_MRI_{FS,T1}.nii`): uint16, 512 × 432 pixels of 0.469 mm, 3.0 mm apart along the arm (from the NIfTI headers).
  - Fetched by HTTP range requests (jr6's `fetch_slices.py`): every 5th slice to find the elbow, then 45 slices about it. That is 220 MB of the 570 MB the six files hold.
  - Kept in the main checkout's git-ignored `local/research-data/multis-mri/` and read with `python3 -I` only.
- **What the images show** (judgement, from `crop_views.py`'s check images):
  - On the fat-suppressed series the marrow of both bones is dark. The articular cartilage, with any fluid, is a clear bright band between them.
  - On T1 the cartilage cannot be told from the cortex.
  - The elbows were scanned straight. The olecranon sits in its fossa and its articular face looks forward against the back of the trochlea, square to the slices. The olecranon's tip points along the arm, through the slices.

### 1.2 Cartilage thickness (computed here, `mri_cartilage.py`)

- **Method:**
  - In each slice through the olecranon's articular face (seven per donor, seeds in `mri_seeds.csv`), rays are cast every 2° from the centre of the olecranon's marrow. The marrow is found as a dark connected region.
  - The bright band's full width at half maximum is measured along each ray. Each width is corrected for the ray's tilt to the band within the slice. Rays tilted over 30° are dropped, and so are rays with contrast under 4 noise SDs.
  - The band holds both layers and any fluid. At 0.47 mm pixels the trochlea's and the notch's layers cannot be separated, so the trochlea's and the notch's thicknesses could not be measured apart. That part of the owner's item is a **FAIL**.

| Donor | Rays kept | All rays: median (IQR) | Slice medians: range; median |
|---|---|---|---|
| 005 | 380 | 1.56 (1.25–1.84) mm | 1.45–1.69; 1.56 mm |
| 006 | 374 | 1.60 (1.11–1.88) mm | 1.11–1.79; 1.48 mm |
| 007 | 446 | 1.58 (1.24–1.85) mm | 1.43–1.78; 1.60 mm |

- **Against the model** (judgement):
  - `miyamura2019` (full) gives 0.78 mm for the notch's olecranon part and 0.82 mm for the posterior trochlea: 1.60 mm combined. The images agree with it.
  - The model uses one combined 1.87 mm everywhere: the trochlea's 0.96 plus the mean of the notch's 1.04 and 0.78.
  - So at the olecranon part the model is 0.3 mm (17 %) thicker than these images. No change was made: the owner's item asked for a cross-check, and one uniform layer cannot follow both parts.
- **Limits:**
  - Where the band runs obliquely through the 3 mm slice it reads thicker. The least slice medians (1.45, 1.11, 1.43 mm) bound this.
  - Blurring by the image's resolution makes a band near 3 pixels read about right by FWHM, but not one near 2 pixels.
  - The donors are cadaver arms of 39–65 years (`schimmoeller2020`, as JR6 read it).

### 1.3 The cartilage at the tips: not resolved

- **Olecranon.** In each donor the last slice with the olecranon's dark marrow (005: z 124; 006: 101; 007: 107) still shows the band. The next slice shows the tip only partly: the bone is grey, with a short bright arc in 005. In other words, cartilage and bone end within the same 3 mm slice.
  - At the olecranon tip's 11–17 mm from the trochlear axis, 3 mm is 10–16° of arc.
  - `giannicola2015`'s 6° (2–12) is 1.2 mm of arc. The 12° that Solitro's slope would need (JR6) is 2.3 mm. Both are below the slice spacing.
  - **FAIL**: the open MULTIS MRI cannot give the olecranon cap.
- **Coronoid.** Its tip points forward, within the slices, so it could in principle be resolved. It was not attempted: JR6 showed the coronoid end does not affect the valgus rig.
- **What was adopted:**
  - The owner approved the outline as the model's notch. With our measurement failing, the medians of the only measurement found are used: `giannicola2015` (abstract), 6° and 9°.
  - It is recorded as a one-source, abstract-only input (`models/arm/register/elbow.toml`). `giannicola2015` is proposed for the registry (section 5).
  - Two derived checks agree in size. The olecranon tip's cartilage is 1.9 ± 1.0 mm thick laterally (`bexkens2019`, abstract) and the coronoid tip's 3.0 mm (`rafehi2012`, abstract). Wrapped over a tip 11–17 mm from the axis, those give caps of the order of 6–15° (judgement).

### 1.4 What was built

- **`arm_builder`** (`elbow/seating.rs`): `[seated.outline] tip_cartilage_deg`, with `tip_source` and `tip_note`.
  - The seated notch's patch is lengthened by the two caps at its ends: −111.67° → −117.67° at the olecranon, +79.68° → +88.68° at the coronoid (191.4° → 206.4°).
  - The incongruity's coronoid angle moves with the end, so the measured incongruity (`eckstein1993`, casts of the cartilage) is mapped over the cartilage's arc.
  - The articular outline (`articular_cells`) is widened by the caps: 584 → 594 of 640 cells.
  - A provenance entry is written.
- **Rebuilt:** `elbow-seated.json` and `elbow-seated-report.md`. `elbow.json`, `ligaments.json` and `cartilage.json` are unchanged.
- **The patch's area** (computed here, `model_notch.py`): 754 → 813 mm² at the cartilage surface. The outline the tests use is 663 → 794 mm².

### 1.5 Solitro's rig, hinge height held (`real_elbow_round5.rs`; `solitro2021` cut 0.94–1.58 N·m/°, 4.9–10.1° at 5 N·m above intact 0.5 N·m; posterior bundle under 158.9 N, `vantrigt2021`)

| Seated notch | Intact slope, light / heavy | Cut, light (1.5 kg): slope; at 5 N·m; PB | Cut, heavy (5 kg) | Verdict |
|---|---|---|---|---|
| Bony tips (JR6 default; `ELBOW_VARIANT=olecranon:-6+coronoid:-9` now) | 1.47 / 1.50 | 0.07; 45.0°; 290 N | 0.56; 10.4°; 174 N | FAIL |
| **Cartilage tips (default now)** | 1.67 / 1.72 | **0.64**; 8.8°; 156 N | **0.88**; 6.8°; 130 N | **FAIL** (slope); the angle and the tie pass |
| + `lateral:5` (section 3) | – | 0.68; 8.6°; 151 N | 0.89; 7.1°; 130 N | FAIL (slope) |

- The open-chain row (flexion held) gives a cut slope of 0.84 N·m/° (was 0.54), 7.2° at 5 N·m and 132 N. The slope still fails.
- **The round-3 Solitro row** (`valgus_rigs_at_90…`, no posterior wrap, capsule and LCL on):
  - intact 1.55 → 1.77 N·m/° (pass);
  - cut 0.58 → 0.94 N·m/° as printed, just under the band's lower edge, so FAIL (with `lateral:5` it rounds the other way and passes);
  - its neutral zone falls 2.16° → 1.68° (FAIL, 2.04–5.34);
  - its secant at 2 N·m rises 0.35 → 0.43 (FAIL, ≤ 0.41).

## 2. T6: the film's threshold (owner's item 2)

### 2.1 The threshold

- **Smithson's methods** (`smithson2021`, read in full again today, PMC HTML via the fetch tool):
  - "Pressure Mapping Sensor 4041, 0.178 mm thickness, two separate 12.7 mm × 31.5 mm sensing areas, Tekscan";
  - "calibrated and preconditioned per manufacturer recommendations";
  - 90 sensels per tab at 22.8 sensels/cm² (4.39 mm² each), sampled at 50 Hz;
  - area averaged over each 30 s trial.
  - **The paper states no threshold, pressure range or saturation.**
- **The film's specification:**
  - Tekscan's page for sensor 4041 (`tekscan4041`, new): maximum pressure 2,000 (U.S. units, so psi: 13.79 MPa); 15 × 6 sensels at 0.083 in pitch.
  - Tekscan's I-Scan start-up guide (`tekscan-iscan-startup`, new): "the maximum sensel output is 255 Raw DO"; the "factory default setting for noise threshold is 3 digital raw counts (out of 255)"; the full scale is chosen so that the peak reads about 240 counts.
  - Tekscan's sensor-selection note (`tekscan-select`, new): sensitivity can be adjusted so that one sensor covers "from 3x to 1/7 of the sensor's listed pressure rating".
- **Derived:**
  - 3 / 255 × 13.79 MPa = **162 kPa** at the listed rating. This is the asserted threshold (`FILM_THRESHOLD` in `real_elbow_round3.rs`).
  - Across the sensitivity range, 23–487 kPa, printed beside it.
  - If Smithson set the range as Tekscan advises (peak near 240 counts), the threshold is about 1.25 % of each trial's peak (judgement; not used).

### 2.2 Results (`t4_radial_share_with_free_alignment_and_t6_ulnar_area`, incongruent notch, 100 N; band 44–110 mm² from 77 ± 33)

| Rotation, flexion | JR6 default (bony tips): whole / above 162 kPa | **Now (cartilage tips): whole / above 162 kPa** | above 23 / 487 kPa (now) |
|---|---|---|---|
| −45°, 0 / 30 / 60 / 90° | 97, 93, 96, 96 / 80, 84, 80, 84 | 98, 100, 92, 100 / **86, 83, 79, 85** | 96, 99, 91, 97 / 65, 65, 65, 64 |
| 0°, 0 / 30 / 60 / 90° | 141, 159, 159, 158 / 118, 132, 138, 141 | 141, 146, 154, 160 / **106, 117, 126, 124** | 140, 144, 154, 155 / 58, 63, 77, 85 |
| +45°, 0 / 30 / 60 / 90° | 103, 114, 159, 176 / 81, 87, 135, 152 | 119, 140, 191, 187 / **101, 117, 152, 131** | 117, 137, 185, 185 / 53, 49, 68, 81 |
| Passes of 12 | whole 5; film 6 | whole 4; **film 6 (FAIL)** | 23 kPa: 4; 487 kPa: 12 |

- **Reading** (judgement):
  - The model's pressures stand mostly above the film's threshold. Thresholding removes 12–30 % of the area.
  - All twelve would pass only at the least sensitive setting (487 kPa), and nothing says Smithson used it.
  - The failures are the neutral and supinated rows at 30–90°, where the notch takes most of the load (T4's radial share there is 21–31 %, against 39–75). T6 and T4 fail together: too little load goes to the radial head (JR6's reading stands).
- **Not modelled:** the 0.178 mm film itself, which adds a stiff layer in the joint, and the sensel grid (4.39 mm² cells).

## 3. The notch's width, profile across the joint and area (owner's item 3)

### 3.1 Method (computed here, `ct_notch_map.py`, `notch_shape.py`)

- **The rays:** JR6's axis fit and rays on the same CT slabs (bone at 400–450 HU). Each 1 mm section perpendicular to the fitted trochlear axis holds the nearest ulnar bone along rays in 1° bins. The notch is the run of bins joined to the deepest point within 6 mm of it.
- **Width:** the axial extent of sections whose notch spans at least 90° (and at least 140°).
- **Profile across the joint:** per section, the deepest radius r0, the median radius over the central 60° and the humerus's outer radius there (`multis_notch_profile.csv`).
- **Area:** the exact element of the surface r(s, θ), √(r² + r_θ² + r² r_s²) ds dθ, after smoothing over 7° (and, as a check, 15°) and three sections. The cylindrical element r ds dθ is given as a lower bound. The surface is subchondral bone.

### 3.2 Results

| | 005 | 006 | 007 | Model (seated), bony tips → cartilage tips |
|---|---|---|---|---|
| Groove's bony radius r0 | 9.2 mm | 10.0 mm | 7.75 mm | 9.9 mm (cartilage surface + clearance + 0.91 mm) |
| Width, arcs ≥ 90° / ≥ 140° | 21 / 17 mm | 23 / 17 mm | 19 / 16 mm | 19.4 mm (the fitted trochlea's range) |
| Width / r0 | 2.28 | 2.30 | 2.45 | 1.95 |
| Medial / lateral of the groove, in r0 | 1.25 / 1.03 | 1.15 / 1.15 | 1.10 / 1.35 | 1.28 / **0.67** |
| Notch radius at the medial / lateral edge | 15.3 / 14.3 mm | 17.3 / 16.1 mm | 11.6 / 12.2 mm | 14.8 / 11.6 mm |
| Bony area (arcs ≥ 90°); smoothed 15° | 1054; 994 mm² | 1120; 1104 mm² | 744; 744 mm² | 817 → 881 mm² at bone (754 → 813 at the cartilage surface) |
| Area / r0² (smoothed) | 11.7 | 11.0 | 12.4 | 8.3 → 8.9 |
| Without r_θ; cylindrical | 921; 739 | 1070; 917 | 712; 602 | – |

- **Eckstein's one notch** (`eckstein1994`, as R17 read it): 1,090 mm² of articular surface traced on foil, against 11 r0² ≈ 1,080 mm² at the model's size. It is typical, not an outlier.
- **The profile across the joint** (judgement, from the profile table):
  - The notch's deepest radius climbs 5–6 mm from the groove to each edge in all three donors, as the trochlea's own radius does.
  - Medially the model matches: it reaches 1.28 r0 at 14.8 mm.
  - Laterally the model stops at its trochlea's lateral ridge, 6.7 mm from the groove at 11.6 mm. The real notch runs on 9.5–11.5 mm, climbing to 12–16 mm.
  - The model's notch width is the atlas trochlea's fitted width (`notch_along` = the profile's range, `elbow.rs`). On the lateral side, the atlas's surface beyond that range is the capitulotrochlear groove (R18h section 2).

### 3.3 The correction tried: `ELBOW_VARIANT=lateral:D` (not adopted)

- **What it does:** the notch's patch is widened laterally by D mm. Its surface there is the mate of the trochlea's continuation beyond the fit (the 2 mm curvature ramp, then straight). The incongruity's edge gap (×2.45) moves out to the new edge.
- **D = 5 mm** brings the lateral extent to 1.18 r0, the donors' mean, and the outline to 979 mm². **D = 2.5 mm** goes halfway.

| Seated notch | T1 at 90°, 100 N (≤ 20°) | T2 passes of 8 | T4 mean radial share (50–60 %) | T6 film-area passes of 12 | Geyer change (0.8–2.6 mm) | Solitro cut, round 3 / round 5 heavy | Roth intact secant, slides free (1.25–1.42) |
|---|---|---|---|---|---|---|---|
| Bony tips (JR6) | 23.9° | 1 | 35.1 % | 6 | +2.86 | 0.58 / 0.56 | 1.24 |
| **Cartilage tips (default)** | **25.1°** | **1** | **34.6 %** | **6** | **+2.83** | **0.94 / 0.88** | **1.50** |
| + lateral 2.5 mm | 25.4° | 1 | 33.5 % | 6 | +2.84 | 0.94 / 0.88 | 1.74 |
| + lateral 5 mm | 25.7° | 1 | 32.9 % | 5 | +2.84 | 0.94 / 0.89 | 1.84 |

All of these are **FAIL** except where marked pass in section 1.5. T3's 10 N contact fraction passes in every row (7.9 %, 10.7 %, 10.0 %, 8.3 %); its 1,280 N fraction fails in every row (52.6 %, 49.3 %, 48.0 %, 45.9 % against 55–80 %).

- **Reading** (judgement):
  - The measured width and area do not carry any of the failing tests. Widening adds contact that takes load from the radial head (T4 down), and the area goes up (T6 down).
  - Roth's intact slope with slides free moves out of its band (1.24 → 1.50 → 1.84 against 1.25–1.42). It was a pass only at JR6's 1.24, just outside the band. (The "valgus slope" the owner names is this row and Solitro's; both are listed.)
  - **Not adopted:** the extra lateral notch would mate a humeral surface that is constructed beyond the atlas's fit. The correction belongs first on the humerus: refit the trochlea's lateral flank to the capitulotrochlear groove, then let the notch follow it.

## 4. Re-tests (owner's item 3)

On the new default (cartilage tips), against JR6's numbers re-run today with `olecranon:-6+coronoid:-9`:

- **T1** (dish bearing): at 90° under 100 N, 23.9° → 25.1°, **FAIL** (≤ 20°). At 11.9° under 100 N, 6.0° → 9.2° (pass). Unloaded 30.4° (FAIL) both.
- **T2** (rotation sweep): **1 of 8, FAIL** both. Bearings 23.3–27.2° against a rim of 33.1°.
- **T4** (radial share): mean 35.1 → **34.6 %, FAIL** (50–60). The congruent notch gives 32.4 → 32.3 %.
- **T6:** section 2, **6 of 12, FAIL**.
- **Geyer (T5):** supination − pronation +2.86 → **+2.83 mm, FAIL** (0.8–2.6). The head travels 1.18 → 1.17 mm (FAIL, 1.5–2.5; the R18h-decided unloaded test is in `real_elbow_round5.rs` and is not re-run here).
- **Valgus slope:**
  - Solitro's intact slope passes in every rig (1.55–1.77 N·m/°).
  - The cut slope fails in every rig (section 1.5).
  - Roth's intact secant (slides free) is 1.50 N·m/°, **FAIL** (1.25–1.42; JR6: 1.24, also just outside). With all held it is 2.54, FAIL (JR6 2.37). Released slides free: 0.55 pass (JR6 0.46 pass).
- **T3** (Eckstein): 10 N 10.7 % (pass), 1,280 N 49.3 % (FAIL; JR6 52.6 %, FAIL). The two contacts still merge at 640 N (pass).
- **Biewener's 40 N:** 1.50 mm, pass.
- **Run times:** each of `real_elbow_round3` and `real_elbow_round5` runs in under 2 s (release).

## 5. Sources

| Id | Citation | URL | Licence | Read |
|---|---|---|---|---|
| `giannicola2015` (proposed; JR6 listed it) | Giannicola G et al. (2015). J Shoulder Elbow Surg 24:1934–1938. Cartilage and bony arcs of the trochlear notch on MRI | doi 10.1016/j.jse.2015.06.006 | closed | abstract; **now a model input** |
| `tekscan4041` (new) | Tekscan Inc. Pressure Mapping Sensor 4041, specification page | tekscan.com/products-solutions/pressure-mapping-sensors/4041 | manufacturer's page | full (dimensions, sensels, maximum pressure) |
| `tekscan-iscan-startup` (new) | Tekscan Inc. (2003). I-Scan System Start-Up for Reliable Pressure / Force / Area Data Collection (slides 10, 24, 38, 40) | slideserve.com/kaylee/how-to-select-a-tekscan-sensor-and-system | manufacturer's material, as hosted | full (the slides quoted) |
| `tekscan-select` (new) | Tekscan Inc. Five Factors to Help You Select a Pressure Mapping Sensor (blog) | tekscan.com/blog/pressure-mapping/five-factors-help-you-select-pressure-mapping-sensor | manufacturer's page | full |
| Existing | `smithson2021` (full, re-read for its methods), `multis-simtk`, `schimmoeller2020`, `miyamura2019`, `eckstein1993`, `eckstein1994`, `solitro2021`, `vantrigt2021`, `roth2021`, `geyer2025`, `bexkens2019` and `rafehi2012` (abstracts, proposed by JR6) | registry | as registry | as registry |

- **Data:** the MRI slabs (220 MB) are in the main checkout's git-ignored `local/research-data/multis-mri/`. `run_jr7.sh` re-fetches only what it needs. No paper's text was committed.
- **The film threshold** is a manufacturer default, not a value Smithson reports. Asking the authors for their sensitivity setting would settle it.

## 6. Checks

- `arm_builder` rebuilt: only `elbow-seated.json` and `elbow-seated-report.md` change. `sources.py check` passes, with `tip_cartilage_deg` registered in `models/arm/register/elbow.toml`.
- **Workspace tests** (release, all crates but `kenoma_desktop`, `--no-fail-fast`): 1,100 passed, 6 failed. Five are the known model disagreements: wrist strength, the supraspinatus fibre range, the evoked twitch, and the two 9 kg weight-curl tests. The sixth, `every_lab_source_is_in_the_registry`, fails on the grasp lab's note, which is not this round's.
- **The seated elbow's other long tests** (`real_elbow_seating.rs`, `real_elbow_round4.rs`, `--ignored`; run with the old and the new `elbow-seated.json`): the same tests pass and fail before and after.
  - Round 4's flexion-held Solitro row moves: cut 0.54 → 0.84 N·m/°, 10.7° → 7.2°, PB 177 → 132 N; the rigid radius gives 0.94.
  - T3 over the outline at 10 N moves 4.2–14.8 % → 8.2–18.0 % (band 5–20 %), and at 1,280 N 57.3–62.8 % → 53.8–58.2 % (55–80 %).
  - The seated carrying angle is −1.4° → −1.5° (FAIL, as before).
- **clippy** (`biomech_arm`, `arm_builder`, all targets): clean.
- **`arm_builder --check`**: passes. **`./book/build.sh`**: built. **labcheck**: 106 laboratories, 0 failed.
- `real_elbow_round3` and `real_elbow_round5` are ignored tests, run by hand as above. Each still fails on its bands, as before.

## 7. For the owner

1. **The olecranon cap.** The open MULTIS MRI cannot resolve it (3 mm slices). `giannicola2015`'s medians are now the model's input (abstract). A full text, or a 3-D cartilage-sensitive scan (sub-millimetre, any plane), would settle it. Even 12°, the top of its range, would only just reach Solitro's lower bound.
2. **T6.** At Tekscan's default threshold it still fails 6 of 12, with the failures where T4 fails. Keep T6 at 162 kPa? And should the authors be asked for their sensitivity?
3. **The notch's lateral extent.** MULTIS puts the notch 1.0–1.35 r0 lateral of the groove; the model stops at 0.67 r0. Approve a lateral refit of the trochlea (capitulotrochlear groove) before widening the notch? Widening alone moved no test into its band.
4. **Combined cartilage.** The MRI gives 1.5 mm at the olecranon part, where the model's uniform layer is 1.87 mm. Should the layer vary across the notch (`miyamura2019`'s regional values)?

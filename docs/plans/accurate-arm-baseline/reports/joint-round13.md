# Joint round 13: which bone carries the ulnar variance, and the radius pivoting on the distal radio-ulnar joint

Written on 2026-11-19 by one delegated implementation task (lane J), on branch `worktree-agent-a0e93171444e27ba8`. The base was `feature/accurate-arm-baseline` at `296b0534` (joint round 12 merged); `4de60844` (shoulder round 6) was merged before the final checks. Source: `joint-round12.md` section 5, with `carpus-round1.md`, `carpus-round2.md` and `r19a-carpal-kinematics.md`.

**Labels.**
- **Measured** numbers come from this round's runs (logs in this worktree's `tmp/runs/`, not committed).
- **Computed here** marks `tools/research/jr13/` (outputs committed as `out_*.txt`).
- **Derived** marks a value computed from sourced values plus a stated assumption.
- **Constructed** marks a rule chosen here.
- **(judgement)** marks a reading of the evidence.

One helper agent did the bone-length literature (section 1.1). Every elbow run used `RADIAL_PLAY=r17`, the seated default.

## Summary

1. **Joint round 12's +4.26 mm compared unlike frames.**
   - It read the atlas along the seated forearm's rotation axis and the CT wrists along each radius's own shaft. The atlas radius's distal shaft lies 13.0° off that rotation axis.
   - Read like for like, along each radius's own distal-shaft axis (as radiographs read variance), the atlas is **+2.69 mm** against **−0.58, −0.86 and −0.87 mm** in Andreassen's three wrists (mean −0.77).
   - The excess is 3.5 mm, not 5.15 mm.
2. **Which bone.**
   - **The lengths do not decide it.** The atlas radius is 237.5 mm and the ulna 255.1 mm (Martin's maximum length). Their ratio is 0.931, against 0.926–0.936 in Japanese, Korean and Thai men. Both bones are about 1 % under a Korean proportion of stature for 172.8 cm.
   - **The elbow end is as measured.** The radial head's top lies 0.57 mm proximal of the coronoid tip, against 0.8–0.9 mm measured (Doornberg 2006).
   - **The ulna's distal end does decide it.** In every CT ulna the styloid stands 1.3–2.9 mm beyond the head's central dome. In the atlas the dome reaches the most distal point.
   - **So the ulna is shortened** (section 1.3).
3. **The correction is limited by the same three wrists' carpus.**
   - Shortening by 3.88 mm would reach their mean variance. But it opens the lunate-to-ulna joint space to 6.72 mm, against their 2.04–4.71 mm.
   - Re-seating the carpus against that ulna leaves 7 of 17 joint spaces outside their windows.
   - **The model takes 1.70 mm**, the most that keeps all 17 inside (lunate–ulna 4.67 mm). The variance is then **+1.08 mm**: inside the healthy radiographic range, but above the three wrists. This is a known disagreement.
   - It is built reproducibly in the arm builder (`crates/arm_builder/src/ulna_length.rs`, `[ulna]` in `spec.toml`). The muscles that arise from the ulna go with it where they lie on it.
4. **What the shortening moves** (measured):
   - the wrist centre: nothing (it is on the capitate, seated on the radius);
   - the wrist flexion axis: 0.04°;
   - the forearm axis: 0.04°;
   - Garland's 12 wrist moment arms: all within 2 SD, as before (ECU deviation −1.8 → −1.6 SD);
   - wrist strength: within 0.2 N·m of the base;
   - the carpal joint spaces: 17 of 17 inside the CT range;
   - the four failing wrist tests: the base's four, as before.
5. **The radius's play now pivots on the distal radio-ulnar joint** (`ForearmPaths::PIVOTED`, section 2).
   - The play is two tilts about the forearm axis's point at the ulnar head, 230 mm from the radial head, so each fibre moves in proportion to its distance from that joint.
   - In Biewener's rig the fibres now carry **2.8 N** of the 40 N anterior load (14.9 N before), and the refitted ring is near the whole joint's: 25.6 / 24.0 / 55.6 N/mm, against R16's 25.8 / 25.8 / 57.1.
   - Biewener reads 1.50 / 0.70 / 1.61 mm (pass).
   - On every like-for-like test it equals or beats joint round 12's restrained forearm: T4k 51.3 % (50.5 %), T1 in Kahmann's rig 16.8° (17.1°), T4h 72.2 % (73.8 %), and Roth and Solitro the same. **It is the seated elbow's default.**
6. **T4h stays a known disagreement** (72.2 % against 44.8–70.8 %). The head's starting height was not tuned.

## 1. Which bone carries the atlas's ulnar variance (task item 1)

### 1.1 Measured lengths and ratios (helper; read as marked)

| Population, source | n, sex, age | Method | Radius M1 (mm) | Ulna M1 (mm) | Ratio of means | Read |
|---|---|---|---|---|---|---|
| Modern Japanese (Kinai), Kudaka 2013, Anthropol Sci 121:49 | 28 M, adult | dry bone | 223.8 ± 9.9 | – | – | full |
| Edo-period Japanese (Suzuki, Endo 1967; quoted in BNSM 31) | M, adult | dry bone | 224 ± 10.9 | 242 ± 12.5 | 0.926 | second-hand |
| Korean, Hong 2021, PLoS ONE (CC BY) | 71 M, 60 y, stature 164.1 cm | CT of cadavers | 228.6 ± 11.2 | 245.2 ± 10.9 | 0.932 | full |
| Thai (Chiang Mai), Duangto 2020, Anat Cell Biol | 114 M, 36–91 y | dry bone | 246.4 ± 12.1 | 264.0 ± 12.1 | 0.933 | full |
| Thai (Khon Kaen), Gocha 2013, J Forensic Sci | 49 M, about 62 y | dry bone | 242.3 ± 9.5 | 258.8 ± 10.0 | 0.936 | full |
| **Atlas** (BodyParts3D; Japanese man, 22 y, 172.8 cm, 65 kg, `nagaoka2002`) | 1 M | MRI-based surfaces, computed here | **237.5** | **255.1** | **0.931** | – |

- **Ulna minus radius.** The populations measure 16.5–18.0 mm. The atlas is 17.6 mm.
- **Against stature.**
  - The Korean proportions (radius 0.139, ulna 0.149 of stature) give 240 and 258 mm at 172.8 cm.
  - The atlas bones lie 2.5 and 2.4 mm under that, about 1 %. The regression SE is about 13 mm.
  - Trotter & Gleser's "Mongoloid" formulas (second-hand) solved for bone length give 256.5 and 274.0 mm, an upper bracket. Fujii 1960's Japanese coefficients were not found online.
- **Ratio spread.** No adult individual SD was found. Children's AP radiographs give SD 0.010–0.020 within each age group (Wu 2022, CC BY, full).
- **Reading (judgement).** Neither atlas bone lies outside the measured range in length, and their ratio is the populations' mean. A ratio alone cannot name the bone.

### 1.2 The atlas and the CT bones, like for like (computed here; `forearm_lengths.py`)

**The elbow end.** In the seated pose, along the forearm axis, measured from the radial head's top:

| Level | Atlas (mm) |
|---|---|
| Olecranon tip | −21.3 |
| Radial head fovea | +0.6 |
| Coronoid tip | +0.6 |
| Ulnar dome | +233.0 |
| Radius's rim at the ulna | +228.7 |

The radial head stands 0.57 mm proximal of the coronoid's tip. Doornberg 2006 (17 elbows, 3-D CT, abstract) measured 0.8–0.9 mm, and van Riet 2007 (8 arms, abstract) found the head's top level with the lesser sigmoid notch (−0.02 mm, range −1.24 to +0.97). So the radius is placed on the ulna as measured, and re-placing it is not indicated.

**The distal end, along each radius's own distal-shaft axis** (the centroid line of its slices 20–35 mm from its distal end; the CT slabs reach 38–46 mm):

| | Variance (mm) | Radial styloid beyond the rim (mm) | Ulna's central dome against its most distal point (mm) | Shaft axis against the frame's (°) |
|---|---|---|---|---|
| Andreassen P1 (F, 39 y) | −0.58 | 8.15 | −1.30 | 1.4 |
| Andreassen P2 (M, 38 y) | −0.86 | 6.56 | −2.00 | 0.5 |
| Andreassen P3 (F, 29 y) | −0.87 | 5.47 | −2.94 | 3.6 |
| **Atlas (seated)** | **+2.69** | 7.77 | **0.00** | 13.0 from the forearm axis |
| Atlas along the seated forearm axis (joint round 12's frame) | +4.26 | 5.53 | – | – |

- The CT radius frame's z (Coburn 2007's, `andreassen2026`) lies within 0.5–3.6° of each radius's distal shaft, so the CT readings barely depend on the frame.
- The atlas's do. Its distal shaft lies 13° from the rotation axis, which runs from the radial head to the ulnar head. Joint round 12's +4.26 mm and its 5.15 mm correction mixed the two frames.
- **The radius's distal end is in range.** Its styloid stands 7.77 mm beyond the rim, inside the wrists' 5.47–8.15 mm.
- **The ulna's distal end is not.** In each CT ulna, the most distal point (the styloid, 4.3–6.4 mm off the head's axis) stands 1.3–2.9 mm beyond the head's central dome. In the atlas, the dome is the most distal point.
- **(judgement)** So the excess sits in the ulna's distal end: its head reaches about 2 mm further than its own length implies.

### 1.3 The correction and its limit (computed here)

**Rule** (`crates/arm_builder/src/ulna_length.rs`, constructed):
- A point of the ulna at s along its line from the olecranon tip to the ulnar styloid tip moves by −c w(s) along that line.
- w = 0 over the first 30 % of the line, so the elbow's joint surfaces and the seated notch are untouched.
- w = 1 over the last 25 mm, so the head and styloid move rigidly and the distal radio-ulnar joint keeps its shape.
- w is linear between, so the shaft is shortened evenly.
- The ulnar styloid landmark moves with the bone.
- The surfaces of the muscles that arise from the ulna move with it where they lie on it: in full within the contact reach (2 mm), fading to nothing 10 mm beyond it. Without this, pronator quadratus's origin slid along its muscle and its pronation moment arm at 60° fell to 0.3–0.8 mm (test `forearm_and_wrist_muscles_act_as_anatomy_says`, which needs more than 1 mm).
- Muscle volumes, and so strengths, still come from the surfaces as drawn.

**How far** (`ulna_correction.py`, `joint_spaces_shortened.py`, `carpus_reseat.py --ulna-shortening`):

| Shortening c | Variance along the radius's shaft (CT −0.58 to −0.87) | Ulna M1, ratio, ulna − radius | Lunate–ulna joint space (CT window 2.04–4.71) | Joint spaces inside |
|---|---|---|---|---|
| 0 (atlas) | +2.69 mm | 255.1 mm, 0.931, 17.6 mm | 3.14 mm | 17 of 17 |
| **1.70 mm (adopted)** | **+1.08 mm** | 253.4 mm, 0.937, 15.9 mm | 4.67 mm | **17 of 17** |
| 3.88 mm (the CT mean) | −0.77 mm | 251.2 mm, 0.945, 13.7 mm | 6.72 mm | 16 of 17 |
| 3.88 mm, carpus re-seated against it | – | – | 4.60 mm | 10 of 17 (the relaxation does not converge; the hand would move 1.3 mm) |

- **The two measurements of the same three wrists disagree** about the atlas's distal ulna. Their variance asks for 3.88 mm; their lunate-to-ulna space allows 1.70.
- The owner's constraint (every joint space in the CT range) decides it: **1.70 mm** (`ULNAR_VARIANCE_CORRECTION`). It is the largest shortening towards the measured mean that keeps the carpus seated.
- **(judgement)** Part of the excess is probably in the head's shape rather than its level: a dome standing at the styloid's level, where a uniform shortening moves both. Correcting the head's shape would need the participants' ulnar heads registered to the atlas's, which is listed in section 5.
- +1.08 mm lies inside the healthy radiographic distribution (+0.2 ± 1.6 mm; men about 0 ± 1.6) and below its largest 3-D value (+2.4 mm, Waris 2023). But it is above all three CT wrists and the 3-D CT men's mean (−1.9 ± 1.5). **Known disagreement.**
- The shortened ulna's ratio is 0.937, at the populations' top (0.926–0.936). Ulna − radius is 15.9 mm, against 16.5–18.0.

### 1.4 What it moves (measured; built model, `arm_builder` rebuilt)

**Geometry** (`build-report.md`):
- **Wrist centre:** unchanged (the capitate, seated on the radius).
- **Ulnar head:** (115.9, 814.7, 239.7) → (115.5, 816.4, 239.5) mm.
- **Forearm axis:** turned 0.04°.
- **Wrist flexion axis:** turned 0.04°.
- **Reference pronation:** −77.39° → −77.37°.
- **Masses:** the ulna body and the radius body change by 0.4 g.

**Carpal seating:** 17 of 17 inside the CT range (`out_joint_spaces_1.70.txt`). The radius and carpus spaces are unchanged; lunate–ulna is 4.67 mm.

**Wrist moment arms** (`atlas_forearm.rs`, against `garland2018`): all 12 within 2 SD, as at the base.

| Muscle, direction | Base | Shortened | Measured (SD) |
|---|---|---|---|
| ECU deviation | 17.9 mm (−1.8 SD) | 18.4 (−1.6) | 23.7 (3.3) |
| ECU flexion | −3.8 (+0.2) | −4.0 (0.0) | −4.0 (0.9) |
| ECRB deviation | −8.1 | −8.0 | −10.0 (2.2) |
| FCR deviation | −6.4 | −6.5 | −10.2 (2.5) |
| FCU, ECRL, APL, flexion of the rest | unchanged to 0.1 mm | | |

**Wrist strength** (`delp1996`, peak):

| Direction | Base | Shortened | Measured (SD) |
|---|---|---|---|
| Flexion | 18.5 N·m at −25° (+1.7 SD) | 18.5 (+1.7) | 12.2 (3.7) |
| Extension | 6.5 (−0.3) | 6.5 (−0.3) | 7.1 (2.1) |
| Radial deviation | 7.2 (−1.9) | 7.4 (−1.8) | 11.0 (2.0) |
| Ulnar deviation | 7.3 (−1.0) | 7.4 (−0.9) | 9.5 (2.2) |

- Across studies (n-weighted SD): extension −1.67 → −1.64, radial deviation −1.51 → −1.49.
- Holzbaur's flexion ratio is 0.79 in both.
- The failing wrist tests are the base's four: the three wrist-strength tests and palmaris longus's fibre range.

**Pronator quadratus** (pronation moment arm, against the published models):

| Rotation | Base | Shortened | Published |
|---|---|---|---|
| −30° | 5.5 mm | 5.4 | 4.1–7.7 |
| 0° | 5.9 | 5.7 | 6.2–9.7 |
| 30° | 4.6 | 4.4 | 4.6–9.5 |

**The seated elbow** is rebuilt on the shortened ulna; its notch is untouched (w = 0). The forearm's paths keep `elbow-forearm-paths.json` (written from the atlas as drawn), and `ulnar_head_corrected` moves its ulnar head 1.70 mm along the forearm axis, as the bone moves (to 0.02 mm).

**Not moved: drawing.** The labs and the desktop draw the atlas ulna from its file with a rigid placement, so they still show it 1.70 mm longer at the head. A drawn deformation is listed in section 5.

## 2. The radius's play pivoting on the distal radio-ulnar joint (task item 2)

### 2.1 What was built (`real_elbow.rs`, `forearm_paths.rs`)

- **`ForearmPaths::pivot`.** With it, the seated play's two slides become two tilts (`PIVOT_TURNS`) of a massless body (`PIVOT_BODY`) between the ulna and the radius.
  - Its joint centre is the forearm axis's point at the ulnar head: the projection of `ulnar_head_corrected` on the axis, 230 mm from the radial head's centre.
  - A tilt about axis × direction moves the head by L θ along the direction, and a point of the radius at a fraction f of L from the pivot by f L θ. Each tilt's range is the play's 6 mm carried to the head.
  - The forearm's rotation, the axial slide, the ring and every rod are built as before. The balance solver steps a tilt by the turn that moves the head 1 mm (`ElbowCoordinates::pivot_length`).
- **Why this pivot (anatomy).** The forearm's rotation axis runs from the radial head through the ulnar head near the fovea, and the radius turns about the ulna there. In Biewener's rig (`biewener2019`, full) the distal ulna was clamped and the distal radio-ulnar joint kept, so a load on the radial head tilts the radius about its lower end.
- **What it leaves out.** The distal radio-ulnar joint is a perfect pin here. Its own laxity (a few millimetres of dorsal–palmar translation under 20–40 N) is not built.

### 2.2 The ring refitted (Biewener's rig, `radial_head_under_40_n_against_biewener`)

| Variant | Anterior / lateral / posterior travel (1.5 / 0.7 / 1.6 ± 0.15) | Fibres in tension, anterior 40 N |
|---|---|---|
| Restrained, slide, net ring (joint round 12) | 1.49 / 0.70 / 1.60 | membrane 4.5 + 4.4 N, accessory cord 13.9 N, distal bundle 4.9 N, capture 0.2 N |
| Pivot, whole-joint ring (25.8 / 25.8 / 57.1) | 1.49 / 0.68 / 1.50 | membrane 1.7 + 0.9 N, capture 0.2 N |
| **Pivot, refitted ring (`RING_NET_PIVOT`)** | **1.50 / 0.70 / 1.61 pass** | membrane 1.7 + 0.9 N, capture 0.2 N (lateral 1.4 + 0.6 N) |

- **Fitted** by the secant method in two steps (derived): anterior 25.6, posterior 24.0, lateral 55.6 N/mm. Medially the play's 57.1 N/mm is kept.
- **Reading.** Pivoting on the distal joint, the distal restraints barely move under a head load (the distal oblique bundle at 10 % of the radius moves a tenth as far), so they take their anatomical share, near none. The ring is then nearer R16's whole joint less the membrane, as joint round 12 expected.

### 2.3 The like-for-like tests (measured, rebuilt model)

| Test (band) | Restrained (joint round 12) | **Pivoted (new default)** |
|---|---|---|
| T4k, Kahmann's potted rig, 60° pronation, 1,000 N (39.0–75.4; mean 57.2) | 50.5 % | **51.3 % pass** |
| T1 in Kahmann's rig at 1,000 N (≤ 20°) | 17.1° | 16.8° pass |
| T1 at 11.9°, 100 N (≤ 20°) | 17.0° | 17.8° pass |
| Solitro intact / AOL cut (1.01–2.03 / 0.94–1.58) | 1.79 / 0.99 | 1.79 / 0.99 pass |
| Roth, slides free: secant (1.25–1.42) | 1.40 | 1.40 pass |
| Roth AB released, slides free (0.38–0.66) | 0.64 | 0.64 pass |
| Biewener (1.5 / 0.7 / 1.6 ± 0.15) | 1.49 / 0.70 / 1.60 | 1.50 / 0.70 / 1.61 pass |
| Markolf varus (7–27 %) | 22.9 % | 23.6 % pass |
| Markolf neutral (73–77) / free (88–93) | 77.6 / 73.0 | 77.7 / 73.7 FAIL (both) |
| T4h, hand-loaded, mean of 12 (44.8–70.8) | 73.8 % (T6h 7 of 12) | **72.2 % FAIL** (T6h 8 of 12) |
| T5m head travel at 0 N (R17 target 1.2–2.0) | 1.18 mm | 1.23 mm pass |

- The failing test functions are the same as joint round 12's: rounds 3 (6), 4 (1), 5 (1) and 9 (T4h); seating's carrying angle and axis distance. Each holds known failing verdicts.
- Round 8 passes.
- So `ElbowOptions::default_forearm` builds `ForearmPaths::PIVOTED` for the seated elbow.
- `FOREARM_PATHS` keys: `pivot`, `pivoted`, `ring-pivot`; `restrained` keeps joint round 12's.
- The structural test checks the pivot body, the two tilts and the 0.20–0.25 m lever.

## 3. T4h (task item 3)

T4h reads 72.2 % with the pivot, against Smithson's 57.8 ± 13.0 % (band 44.8–70.8). It is a known model disagreement, as in joint round 12. The cause read there (the membrane's small share with the head seated in vivo) is unchanged: the membrane carries 2.6–9.3 % of the load, against Pfaeffle's 19 %. The head's starting height was not tuned. Smithson's mounting and per-condition data are already in `data-requests.md`.

## 4. Checks

**Workspace** (measure profile, on the branch merged with `4de60844`, 19 min 46 s): 1,303 passed and 24 failed. Three were quotes of this round's own change, re-measured and re-pinned in `real_elbow.rs` and `atlas_shoulder.rs` (the two binaries re-run: pass, but supraspinatus). That leaves **21 failing**:
- **17 fail on the base too** (the same eight test binaries run on `feature/accurate-arm-baseline`):
  - the three wrist-strength tests;
  - palmaris longus's fibre range;
  - supraspinatus with the fixed girdle;
  - the triceps tissue body;
  - eleven `biomech_labs` chapter tests: `arm_part` 9, `arm_catchup` beside-the-bodies, and `joints` real-elbow agreement.
- **4 are chapter numbers this round moves**, listed for the book pass (`book-pass-numbers.md`):
  - `held_tendons_reproduces_the_worked_example`;
  - `grasp_reproduces_the_worked_example`;
  - `interfaces_remesh::the_laboratory_reproduces_the_chapter` (2,350 triangles against 2,344);
  - `flexion_moment_arms_on_the_real_elbow_are_those_the_chapter_gives` (11 muscles within 2 mm, not 12).

**Re-pinned here** (quotes of the shortened ulna, not comparisons with measurements):
- the real elbow's curl: the hinged arm 8.612 → 8.611 J and 890 → 884 steps; the real elbow 2008 → 1988 steps; the radius at the peak 60 → 61 N;
- brachialis at 20°: 2.01 mm from the hinged arm (1.97), held as triceps is;
- the whole arm with stretching tendons: 9.35 → 9.34 J and 8.48 → 8.47 J.

**Other checks:**
- `cargo clippy --workspace --all-targets -D warnings`: clean.
- `cargo fmt --check`: clean in this round's files. The base's `elbow/seating.rs` and `tests/joints.rs` differ, and were not reformatted.
- `./book/build.sh`: built (WASM).
- Labcheck: 109 laboratories, 0 failed.


- **Unit tests:**
  - `forearm_paths`: the pivot preset and its ring; the 1.70 mm correction and the head's move.
  - `arm_builder`: `the_elbow_end_stays_and_the_head_moves_by_the_shortening`.
- **Scripts:**
  - `carpus_reseat.py` without the new option reproduces the committed `carpus_seating.json` ("matches").
  - `arm_builder --check` passes.

## 5. For the owner

1. **The ulnar variance is corrected only to +1.08 mm.**
   - The three CT wrists' lunate-to-ulna space forbids more with the carpus as seated.
   - Closing the rest needs the atlas ulna's head reshaped (its dome lowered against its styloid), not moved. That needs the participants' ulnar heads registered onto the atlas ulna, as carpus round 1 did for the carpals, and then a re-seat. Approve that as the next step?
2. **Drawing the shortened ulna.** The labs and the desktop draw bones by rigid placement, so they show the ulna as drawn (1.70 mm longer at the head). Should the builder write the shortened surface as a model asset, or the definition carry the deformation?
3. **The distal radio-ulnar joint's laxity.** The pivot is a pin. Its measured dorsal–palmar translation could be a spring there, as the ring is at the proximal joint.
4. **T4h** stays a known disagreement until Smithson's rig is known.

## Sources

| Id | Citation | DOI / URL | Licence | Read |
|---|---|---|---|---|
| Registered | `biewener2019`, `andreassen2026data`, `andreassen2026`, `nagaoka2002`, `bodyparts3d-2009`, `kahmann2023`, `smithson2021`, `solitro2021`, `roth2021`, `pfaeffle2005`, `markolf1998`, `vanriet2007`, `garland2018`, `delp1996` | as registered | – | as registry |
| `kudaka2013` | Kudaka M et al. (2013). Anthropol Sci 121:49 | 10.1537/ase.121125 | open | full |
| `suzuki1967edo` | Suzuki H, Endo B et al. (1967), Edo-period Japanese long bones, as quoted in Bull Natl Mus Nat Sci D 31 | web.kahaku.go.jp/research/publication/anthropology/download/31/BNSM3101.pdf | – | second-hand |
| `hong2021` | Hong J, Kwak D, Kim D (2021). PLoS ONE 16:e0258232 | 10.1371/journal.pone.0258232 | CC BY 4.0 | full |
| `duangto2020` | Duangto P, Mahakkanukrauh P (2020). Anat Cell Biol | 10.5115/acb.19.179 | CC BY-NC | full |
| `gocha2013` | Gocha TP et al. (2013). J Forensic Sci | 10.1111/1556-4029.12231 | closed | full |
| `wu2022ru` | Wu et al. (2022). Front Pediatr | 10.3389/fped.2022.737823 | CC BY | full |
| `trotter1958` | Trotter M, Gleser GC (1958). Am J Phys Anthropol 16:79 | 10.1002/ajpa.1330160106 | closed | second-hand (coefficients) |
| `doornberg2006` | Doornberg JN, Linzel DS, Zurakowski D, Ring D (2006). J Hand Surg Am 31:53 | 10.1016/j.jhsa.2005.06.012 | closed | abstract |
| `coburn2007` | Coburn JC et al. (2007), the radius coordinate system used by `andreassen2026` | as cited there | – | second-hand |
| `waris2023uv` | joint round 12's | 10.1177/02841851231204875 | closed | abstract |

The ids above are proposals for the registry; the registry was not edited. Fujii 1960 (Bull School Phys Educ Juntendo Univ 3:49) was not found online; its Japanese coefficients would refine section 1.1 (`data-requests.md`).
